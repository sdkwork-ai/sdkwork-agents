//! Backend-admin HTTP surface for backend-maintained industry data templates
//! (`/backend/v3/api/ai/expert_data_templates`).

use axum::extract::rejection::JsonRejection;
use axum::extract::{Extension, Json, Path, State};
use axum::response::Response;
use axum::routing::{get, post};
use axum::Router;
use sdkwork_web_core::WebRequestContext;
use serde::Deserialize;

use crate::data_templates::{
    data_template_catalog, find_data_template, ApplyDataTemplateCommand, DataTemplateApplyResult,
    DataTemplateCatalog, DataTemplateItemRecord,
};
use crate::dto::UpdateAgentStatusRequestDto;
use crate::http::AgentHttpState;
use crate::response::{finish_api_json, ApiProblem, ApiResult, ResourceData};

use super::context::{AgentRequestContext, RequestScope};
use super::CreateAgentBody;

pub(crate) fn routes() -> Router<AgentHttpState> {
    Router::new()
        .route(
            "/backend/v3/api/ai/expert_data_templates",
            get(backend_retrieve_expert_data_templates),
        )
        .route(
            "/backend/v3/api/ai/expert_data_templates/{templateCode}/apply",
            post(backend_apply_expert_data_template),
        )
}

async fn backend_retrieve_expert_data_templates(
    Extension(web_ctx): Extension<WebRequestContext>,
) -> Response {
    let result: ApiResult<ResourceData<DataTemplateCatalog>> = Ok(ResourceData {
        item: data_template_catalog(),
    });
    finish_api_json(&web_ctx, result)
}

#[derive(Debug, Deserialize)]
pub struct ExpertDataTemplatePathParams {
    #[serde(rename = "templateCode")]
    pub template_code: String,
}

fn parse_locale(locale: Option<&str>) -> Result<bool, ApiProblem> {
    match locale.map(str::trim).filter(|value| !value.is_empty()) {
        None | Some("zh-CN") => Ok(false),
        Some("en-US") => Ok(true),
        Some(other) => Err(ApiProblem::validation(format!(
            "locale must be zh-CN or en-US: {other}"
        ))),
    }
}

/// Builds the backend-authored create request for one template expert. The
/// optional `managementProfile` fields are omitted rather than sent blank so
/// the create request satisfies `AgentManagementProfile`'s `minLength: 1`
/// contract. (The backend normalizes blank optional strings to absent for
/// tolerant clients, but generated requests should still omit them.)
fn expert_template_create_body(
    item: &DataTemplateItemRecord,
    slug: &str,
    english: bool,
    requested_at: &str,
) -> serde_json::Value {
    let agent_id = format!("agent.expert.{slug}");
    let name = if english {
        item.name_en.trim()
    } else {
        item.name.trim()
    };
    let description = if english {
        item.description_en.trim()
    } else {
        item.description.trim()
    };
    let division = item
        .category_code
        .strip_prefix("expert-")
        .unwrap_or(item.category_code.as_str());
    serde_json::json!({
        "agentId": agent_id,
        "code": format!("expert-{slug}"),
        "displayName": name,
        "description": description,
        "manifest": {
            "schema_version": "1.0.0",
            "manifest_type": "agent",
            "agent_id": agent_id,
            "name": agent_id,
            "display_name": name,
            "description": description,
            "version": "1.0.0",
            "domain": "experts",
            "required_capabilities": [{ "capability_id": "model.chat" }],
            "optional_capabilities": [],
            "event_families": ["agent.lifecycle"],
            "owner": { "name": "sdkwork" },
            "status": "active",
            "agent_kind": "conversation",
            "runtime": {
                "family": "rig",
                "engine": "rig",
                "implementation_kind": "typed-local-provider",
                "implementation_type": "rig-rust",
                "provider_id": "provider.rig.rust",
                "capabilities": ["model.chat", "tool.invoke", "knowledge.retrieve", "memory.retrieve", "session.resume"]
            },
            "category_code": item.category_code,
            "expert": {
                "slug": slug,
                "division_code": division,
                "emoji": "",
                "persona_locales": []
            },
            "enterprise_admin": {}
        },
        "managementProfile": {
            "categoryId": item.category_code,
            "systemPrompt": description,
            "suggestedPrompts": []
        },
        "implementationType": "rig-rust",
        "implementationKind": "typed-local-provider",
        "implementationProviderId": "provider.rig.rust",
        "visibility": "organization",
        "tags": item.tags,
        "allowedRoleCodes": [],
        "requestedAt": requested_at
    })
}

/// Initializes one industry expert data template into the caller's exact login
/// scope. The matching category template MUST already exist; all missing
/// prerequisite categories fail before any expert is created.
async fn backend_apply_expert_data_template(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    path: Result<Path<ExpertDataTemplatePathParams>, axum::extract::rejection::PathRejection>,
    body: Result<Json<ApplyDataTemplateCommand>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<DataTemplateApplyResult>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let english = parse_locale(body.locale.as_deref())?;
        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        let template = find_data_template(path.template_code.trim()).ok_or_else(|| {
            ApiProblem::not_found(format!(
                "expert data template {}",
                path.template_code.trim()
            ))
        })?;
        let categories = state
            .agent_category_store
            .list(tenant_id, organization_id)
            .map_err(ApiProblem::from_kernel_error)?;
        let existing_categories: std::collections::HashSet<String> = categories
            .into_iter()
            .map(|record| record.category_code)
            .collect();
        let missing: Vec<&str> = template
            .required_category_codes
            .iter()
            .map(String::as_str)
            .filter(|code| !existing_categories.contains(*code))
            .collect();
        if !missing.is_empty() {
            return Err(ApiProblem::validation(format!(
                "initialize the matching industry category template first; missing category codes: {}",
                missing.join(", ")
            )));
        }

        let mut created_count = 0_u32;
        let mut reused_count = 0_u32;
        for item in &template.items {
            let base_slug = item
                .item_code
                .strip_prefix("expert-")
                .unwrap_or(item.item_code.as_str());
            // `ai_agent` identities are unique per tenant, so the deterministic
            // expert slug carries the resolved organization like public-market
            // imports; the same organization reuses its row across applies and
            // sibling organizations never collide on one tenant-wide agent_id.
            let slug = format!("{base_slug}-org-{organization_id}");
            let agent_id = format!("agent.expert.{slug}");
            if let Ok(existing) = state.service.find_agent_record(tenant_id, &agent_id) {
                if existing.organization_id == organization_id && !existing.is_deleted() {
                    reused_count = reused_count.saturating_add(1);
                    continue;
                }
            }
            let requested_at = super::server_requested_at();
            let create_body =
                expert_template_create_body(item, &slug, english, &requested_at);
            let body: CreateAgentBody = serde_json::from_value(create_body).map_err(|error| {
                ApiProblem::validation(format!("invalid expert template create body: {error}"))
            })?;
            let created = super::execute_create(state.clone(), scope.clone(), body).await?;
            let status_command = UpdateAgentStatusRequestDto {
                tenant_id: scope.tenant_id.clone(),
                agent_id: created.item.agent_id.clone(),
                expected_version: Some(created.item.version.clone()),
                target_status: "active".to_string(),
                requested_at: super::server_requested_at(),
            }
            .into_command(scope.subject.clone())
            .map_err(ApiProblem::from_kernel_error)?;
            super::with_service(&state, move |service| {
                service.change_status_in_organization(status_command, organization_id)
            })
            .await?;
            created_count = created_count.saturating_add(1);
        }
        Ok(ResourceData {
            item: DataTemplateApplyResult {
                template_code: template.template_code,
                template_version: template.version,
                industry_code: template.industry_code,
                created_count,
                reused_count,
                total_count: u32::try_from(template.items.len()).unwrap_or(u32::MAX),
            },
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expert_template_create_body_passes_management_profile_validation() {
        let template = find_data_template("experts-education").expect("education template");
        let item = template.items.first().expect("template item");
        let body_value = expert_template_create_body(
            item,
            "education-teaching-research-advisor-org-1",
            false,
            "2026-12-26T00:00:00Z",
        );
        assert!(body_value["managementProfile"].get("model").is_none());
        let body: CreateAgentBody =
            serde_json::from_value(body_value).expect("template create body shape");
        body.management_profile
            .expect("template item authors a management profile")
            .into_validated_dto()
            .expect("management profile satisfies the backend contract");
    }
}
