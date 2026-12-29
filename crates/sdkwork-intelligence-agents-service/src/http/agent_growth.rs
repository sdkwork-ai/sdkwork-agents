//! Per-agent growth HTTP surface owned by `sdkwork-agents`.
//!
//! Growth is a reusable agent capability (electronic pets, simulated
//! characters, assistants, hardware-bound agents), keyed by
//! `(tenantId, organizationId, agentId)` — never by device id. The same agent
//! snapshot is consumed by AIoT dialogue, pet apps, and every other client.
//!
//! Routes:
//! - `GET  {prefix}/ai/agents/{agentId}/growth`
//! - `POST {prefix}/ai/agents/{agentId}/growth/interactions`

use std::str::FromStr;

use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use sdkwork_web_core::WebRequestContext;
use serde::{Deserialize, Serialize};

use crate::http::{
    ensure_agent_in_request_organization, ensure_app_agent_readable, AgentHttpState,
};
use crate::response::{created_json, finish_api_json, ApiProblem, ApiResult, ResourceData};
use crate::{
    AgentGrowthError, AgentGrowthInteractionCommand, AgentGrowthInteractionKind,
    AgentGrowthInteractionOutcome, AgentGrowthKey, AgentGrowthPolicy, AgentGrowthService,
    AgentGrowthStage, AgentGrowthState, AgentGrowthStore,
};

use super::context::{AgentRequestContext, RequestScope};

const MAX_IDEMPOTENCY_KEY_LENGTH: usize = 128;
const MAX_SOURCE_LENGTH: usize = 128;

/// Open-api (`/agent/v3/api`, API-key/developer surface) growth routes.
pub(crate) fn open_routes() -> Router<AgentHttpState> {
    Router::new()
        .route(
            "/agent/v3/api/ai/agents/{agentId}/growth",
            get(open_get_agent_growth),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/growth/interactions",
            post(open_create_agent_growth_interaction),
        )
}

/// App (`/app/v3/api`, signed-in app client) growth routes.
pub(crate) fn app_routes() -> Router<AgentHttpState> {
    Router::new()
        .route(
            "/app/v3/api/ai/agents/{agentId}/growth",
            get(app_get_agent_growth),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/growth/interactions",
            post(app_create_agent_growth_interaction),
        )
}

/// Interaction body for `POST .../growth/interactions`.
///
/// `kind` accepts the pet-raising interactions (`feed`, `groom`, `play`,
/// `train`, `rest`, `chat`, `heal`, `task_complete`) plus their documented
/// aliases (`talk`, `clean`, `sleep`, `treat`, ...). `idempotencyKey` is
/// echoed for correlation; `source` identifies the calling product
/// (`aiot_dialogue`, `pet_app`, ...).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AgentGrowthInteractionRequest {
    kind: String,
    #[serde(default)]
    idempotency_key: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    traits: Vec<String>,
}

/// Serialized interaction outcome. `state` carries the full updated agent
/// growth snapshot so consumers can update prompts/UI without a second read.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentGrowthInteractionResponse {
    state: AgentGrowthState,
    kind: AgentGrowthInteractionKind,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    experience_gained: i64,
    stage_before: AgentGrowthStage,
    stage_after: AgentGrowthStage,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    level_before: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    level_after: i64,
    evolved: bool,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    decay_applied: i64,
    low_care_penalty: bool,
}

impl From<AgentGrowthInteractionOutcome> for AgentGrowthInteractionResponse {
    fn from(outcome: AgentGrowthInteractionOutcome) -> Self {
        Self {
            state: outcome.state,
            kind: outcome.kind,
            experience_gained: outcome.experience_gained,
            stage_before: outcome.stage_before,
            stage_after: outcome.stage_after,
            level_before: outcome.level_before,
            level_after: outcome.level_after,
            evolved: outcome.evolved,
            decay_applied: outcome.decay_applied,
            low_care_penalty: outcome.low_care_penalty,
        }
    }
}

fn growth_service(
    store: &std::sync::Arc<dyn AgentGrowthStore>,
) -> ApiResult<AgentGrowthService<std::sync::Arc<dyn AgentGrowthStore>>> {
    AgentGrowthService::new(std::sync::Arc::clone(store), AgentGrowthPolicy::default())
        .map_err(problem_from_growth_error)
}

fn growth_key(scope: &RequestScope, agent_id: &str) -> ApiResult<AgentGrowthKey> {
    let agent_id = agent_id.trim();
    if agent_id.is_empty() {
        return Err(ApiProblem::invalid_parameter("agentId must not be empty"));
    }
    let tenant_id = scope.tenant_id_u64()?;
    let organization_id = scope.organization_id_u64()?;
    let tenant_id = i64::try_from(tenant_id)
        .map_err(|_| ApiProblem::invalid_parameter("tenantId out of range"))?;
    let organization_id = i64::try_from(organization_id)
        .map_err(|_| ApiProblem::invalid_parameter("organizationId out of range"))?;
    Ok(AgentGrowthKey::new(tenant_id, organization_id, agent_id))
}

fn now_rfc3339() -> String {
    sdkwork_utils_rust::format_datetime(sdkwork_utils_rust::now(), None)
}

fn parse_interaction_command(
    request: AgentGrowthInteractionRequest,
) -> ApiResult<AgentGrowthInteractionCommand> {
    let kind = AgentGrowthInteractionKind::from_str(request.kind.as_str())
        .map_err(ApiProblem::invalid_parameter)?;
    let idempotency_key = request
        .idempotency_key
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    if let Some(value) = idempotency_key.as_deref() {
        if value.len() > MAX_IDEMPOTENCY_KEY_LENGTH {
            return Err(ApiProblem::invalid_parameter(format!(
                "idempotencyKey must be at most {MAX_IDEMPOTENCY_KEY_LENGTH} characters"
            )));
        }
    }
    let source = request
        .source
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    if let Some(value) = source.as_deref() {
        if value.len() > MAX_SOURCE_LENGTH {
            return Err(ApiProblem::invalid_parameter(format!(
                "source must be at most {MAX_SOURCE_LENGTH} characters"
            )));
        }
    }
    Ok(AgentGrowthInteractionCommand {
        kind,
        idempotency_key,
        source,
        traits: request.traits,
    })
}

fn problem_from_growth_error(error: AgentGrowthError) -> ApiProblem {
    match error {
        AgentGrowthError::InvalidPolicy(_)
        | AgentGrowthError::InvalidState(_)
        | AgentGrowthError::InvalidTimestamp(_) => ApiProblem::invalid_parameter(error.to_string()),
        AgentGrowthError::VersionConflict { .. } | AgentGrowthError::StaleInteraction(_) => {
            ApiProblem::conflict(error.to_string())
        }
        AgentGrowthError::Store(_) => ApiProblem::dependency_unavailable(error.to_string()),
    }
}

async fn open_get_agent_growth(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentGrowthState>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        ensure_agent_in_request_organization(&state, &scope, &agent_id).await?;
        let key = growth_key(&scope, &agent_id)?;
        let service = growth_service(&state.agent_growth_store)?;
        let growth = service
            .get_or_create(&key, &now_rfc3339())
            .map_err(problem_from_growth_error)?;
        Ok(ResourceData { item: growth })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_get_agent_growth(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentGrowthState>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        ensure_app_agent_readable(&state, &scope, &agent_id).await?;
        let key = growth_key(&scope, &agent_id)?;
        let service = growth_service(&state.agent_growth_store)?;
        let growth = service
            .get_or_create(&key, &now_rfc3339())
            .map_err(problem_from_growth_error)?;
        Ok(ResourceData { item: growth })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn open_create_agent_growth_interaction(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
    body: Result<Json<AgentGrowthInteractionRequest>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentGrowthInteractionResponse>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        ensure_agent_in_request_organization(&state, &scope, &agent_id).await?;
        apply_interaction(&state, &scope, &agent_id, body)
    }
    .await;
    match result {
        Ok(data) => created_json(&web_ctx, data)
            .unwrap_or_else(|problem| problem.into_response_for(&web_ctx)),
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn app_create_agent_growth_interaction(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
    body: Result<Json<AgentGrowthInteractionRequest>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentGrowthInteractionResponse>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        ensure_app_agent_readable(&state, &scope, &agent_id).await?;
        apply_interaction(&state, &scope, &agent_id, body)
    }
    .await;
    match result {
        Ok(data) => created_json(&web_ctx, data)
            .unwrap_or_else(|problem| problem.into_response_for(&web_ctx)),
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

fn apply_interaction(
    state: &AgentHttpState,
    scope: &RequestScope,
    agent_id: &str,
    body: AgentGrowthInteractionRequest,
) -> ApiResult<ResourceData<AgentGrowthInteractionResponse>> {
    let command = parse_interaction_command(body)?;
    let key = growth_key(scope, agent_id)?;
    let service = growth_service(&state.agent_growth_store)?;
    let outcome = service
        .apply_interaction(&key, &command, &now_rfc3339())
        .map_err(problem_from_growth_error)?;
    Ok(ResourceData {
        item: AgentGrowthInteractionResponse::from(outcome),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AgentGrowthInteractionKind, AgentGrowthPolicy, InMemoryAgentGrowthStore};

    fn scope(tenant_id: &str, organization_id: &str) -> RequestScope {
        RequestScope::from_context(
            AgentRequestContext::new(tenant_id, "30001").with_organization_id(organization_id),
        )
    }

    #[test]
    fn growth_key_uses_tenant_organization_and_agent_without_device() {
        let key = growth_key(&scope("100001", "200001"), "agent.pet.mochi").expect("key");
        assert_eq!(key.tenant_id, 100_001);
        assert_eq!(key.organization_id, 200_001);
        assert_eq!(key.agent_id, "agent.pet.mochi");
        assert!(growth_key(&scope("100001", "0"), "  ").is_err());
    }

    #[test]
    fn interaction_parsing_accepts_aliases_and_rejects_unsupported_kinds() {
        let command = parse_interaction_command(AgentGrowthInteractionRequest {
            kind: " talk ".to_string(),
            idempotency_key: Some(" key-1 ".to_string()),
            source: Some(" aiot ".to_string()),
            traits: vec!["curious".to_string()],
        })
        .expect("command");
        assert_eq!(command.kind, AgentGrowthInteractionKind::Chat);
        assert_eq!(command.idempotency_key.as_deref(), Some("key-1"));
        assert_eq!(command.source.as_deref(), Some("aiot"));
        assert_eq!(command.traits, vec!["curious".to_string()]);

        let error = parse_interaction_command(AgentGrowthInteractionRequest {
            kind: "teleport".to_string(),
            idempotency_key: None,
            source: None,
            traits: Vec::new(),
        })
        .expect_err("unsupported kind");
        assert_eq!(error.status(), axum::http::StatusCode::BAD_REQUEST);

        let error = parse_interaction_command(AgentGrowthInteractionRequest {
            kind: "chat".to_string(),
            idempotency_key: Some("x".repeat(MAX_IDEMPOTENCY_KEY_LENGTH + 1)),
            source: None,
            traits: Vec::new(),
        })
        .expect_err("oversized idempotency key");
        assert_eq!(error.status(), axum::http::StatusCode::BAD_REQUEST);
    }

    #[test]
    fn interaction_response_serializes_int64_fields_as_decimal_strings() {
        let store = std::sync::Arc::new(InMemoryAgentGrowthStore::new());
        let service = AgentGrowthService::new(store, AgentGrowthPolicy::default()).expect("svc");
        let key = AgentGrowthKey::new(100_001, 200_001, "agent.pet.mochi");
        let outcome = service
            .apply_interaction(
                &key,
                &AgentGrowthInteractionCommand {
                    kind: AgentGrowthInteractionKind::Chat,
                    idempotency_key: Some("key-1".to_string()),
                    source: Some("aiot_dialogue".to_string()),
                    traits: Vec::new(),
                },
                "2026-12-28T00:00:00Z",
            )
            .expect("interaction");
        let value =
            serde_json::to_value(AgentGrowthInteractionResponse::from(outcome)).expect("serialize");
        assert_eq!(value["state"]["tenantId"], "100001");
        assert_eq!(value["state"]["organizationId"], "200001");
        assert_eq!(value["state"]["stage"], "egg");
        assert_eq!(value["state"]["experiencePoints"], "10");
        assert_eq!(value["state"]["traits"][0], "social");
        assert_eq!(value["experienceGained"], "10");
        assert_eq!(value["levelAfter"], "1");
    }
}
