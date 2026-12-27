//! Expert catalog read surface (`/app/v3/api/ai/expert_divisions`, `/experts`,
//! `/expert_teams`, `/expert_collections`) and its backend-admin mirror.
//!
//! The catalog is read-only: it is authored in `sdkwork-specs` and seeded into
//! the managed-agent tables, so this module never writes. List endpoints follow
//! the standard offset pagination contract; detail endpoints add the localized
//! persona (expert) or the localized team shape.
//!
//! The backend-admin surface (`/backend/v3/api/ai/...`) mounts the very same
//! handlers through [`backend_routes`]: an administration read of seeded data is
//! the same query as the app read, so it must not grow a second implementation.
//! The surfaces differ only in their route prefix and in the IAM permission the
//! route manifest enforces (`ai.agents.read` on backend-admin).

use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Query, State};
use axum::response::Response;
use axum::routing::{get, post, put};
use axum::{Extension, Json, Router};
use sdkwork_agent_kernel::KernelErrorKind;
use sdkwork_utils_rust::data_visibility::VisibilityViewer;
use sdkwork_web_core::{WebApiSurface, WebRequestContext};
use serde::{Deserialize, Serialize};

use crate::expert_catalog::{
    normalize_catalog_locale, persona_locale_candidates, public_import_expert_slug,
    summarize_expert_rows, validate_shelf_code, ExpertCatalogStore, ExpertCollectionRow,
    ExpertDivisionRecord, ExpertFeaturedShelfCommand, ExpertFeaturedShelfMemberCommand,
    ExpertFeaturedShelfRecord, ExpertPageFilter, ExpertPersonaRecord,
    ExpertPublicMarketPublicationRecord, ExpertRecord, ExpertTeamCommand, ExpertTeamMemberRow,
    ExpertTeamRow, EXPERT_CATALOG_LOCALES,
};
use crate::expert_catalog::{team_row_from_command, validate_expert_team_command};
use crate::http::AgentHttpState;
use crate::response::{
    finish_api_json, finish_api_response, finish_created_api_json, no_content, ApiProblem,
    ApiResult, PageData, PageInfo, PageMode, ResourceData,
};

use super::context::{AgentRequestContext, RequestScope};

const DEFAULT_PAGE: i64 = 1;
const DEFAULT_PAGE_SIZE: i64 = 20;
const MAX_PAGE_SIZE: i64 = 200;
const MAX_PAGE: i64 = 10_000;

/// App router fragment owned by the expert catalog read surface.
pub(crate) fn routes() -> Router<AgentHttpState> {
    Router::new()
        .route(
            "/app/v3/api/ai/expert_divisions",
            get(list_expert_divisions),
        )
        .route("/app/v3/api/ai/experts", get(list_experts))
        .route("/app/v3/api/ai/experts/{slug}", get(retrieve_expert))
        .route("/app/v3/api/ai/expert_teams", get(list_expert_teams))
        .route("/app/v3/api/ai/expert_personas", get(list_expert_personas))
        .route(
            "/app/v3/api/ai/expert_collections",
            get(list_expert_collections),
        )
        .route(
            "/app/v3/api/ai/expert_teams/{teamId}",
            get(retrieve_expert_team),
        )
}

/// Backend-admin router fragment mirroring the catalog read surface and adding
/// the unified featured-shelf curation writes.
///
/// Every route mounts the exact handler the app surface mounts: the catalog is
/// seeded read-only data, so the administration view is the same query. The
/// backend OpenAPI authority declares `x-sdkwork-permission: ai.agents.read`
/// for these operations, and `sdkwork-web-framework` enforces that declared
/// permission against the route manifest.
pub(crate) fn backend_routes() -> Router<AgentHttpState> {
    Router::new()
        .route(
            "/backend/v3/api/ai/expert_divisions",
            get(list_expert_divisions),
        )
        .route("/backend/v3/api/ai/experts", get(list_experts))
        .route("/backend/v3/api/ai/experts/summary", get(summarize_experts))
        .route(
            "/backend/v3/api/ai/experts/public",
            get(list_public_experts),
        )
        .route(
            "/backend/v3/api/ai/experts/public/{slug}/import",
            post(import_public_expert),
        )
        .route(
            "/backend/v3/api/ai/experts/public/publications",
            get(list_public_expert_publications),
        )
        .route(
            "/backend/v3/api/ai/experts/public/{slug}/publish",
            post(publish_public_expert),
        )
        .route(
            "/backend/v3/api/ai/experts/public/{slug}/unpublish",
            post(unpublish_public_expert),
        )
        .route("/backend/v3/api/ai/experts/{slug}", get(retrieve_expert))
        .route(
            "/backend/v3/api/ai/expert_teams",
            get(list_expert_teams).post(create_expert_team),
        )
        .route(
            "/backend/v3/api/ai/expert_personas",
            get(list_expert_personas),
        )
        .route(
            "/backend/v3/api/ai/expert_collections",
            get(list_expert_collections),
        )
        .route(
            "/backend/v3/api/ai/expert_teams/{teamId}",
            get(retrieve_expert_team)
                .put(update_expert_team)
                .delete(delete_expert_team),
        )
        .route(
            "/backend/v3/api/ai/expert_teams/{teamId}/roles",
            put(update_expert_team_roles),
        )
        .route(
            "/backend/v3/api/experts/featured_shelves",
            get(list_featured_shelves),
        )
        .route(
            "/backend/v3/api/experts/featured_shelves/public",
            get(list_public_featured_shelves),
        )
        .route(
            "/backend/v3/api/experts/featured_shelves/public/{shelfCode}/import",
            post(import_public_featured_shelf),
        )
        .route(
            "/backend/v3/api/experts/featured_shelves/{scope}/{shelfCode}",
            put(upsert_featured_shelf).delete(delete_featured_shelf),
        )
}

/// Standard offset list query plus the expert filters.
#[derive(Debug, Default, Deserialize)]
pub struct ExpertListQuery {
    #[serde(default)]
    pub page: Option<i64>,
    #[serde(default)]
    pub page_size: Option<i64>,
    #[serde(default)]
    pub division: Option<String>,
    #[serde(default)]
    pub q: Option<String>,
}

/// `agents.experts.summary.retrieve` accepts the list filters but not
/// pagination: the counters always describe every matching expert row.
#[derive(Debug, Default, Deserialize)]
pub struct ExpertSummaryQuery {
    #[serde(default)]
    pub division: Option<String>,
    #[serde(default)]
    pub q: Option<String>,
}

/// List query for the divider/team endpoints.
#[derive(Debug, Default, Deserialize)]
pub struct ExpertCatalogListQuery {
    #[serde(default)]
    pub page: Option<i64>,
    #[serde(default)]
    pub page_size: Option<i64>,
    /// Optional catalog division filter (`expert-<division>` or the bare code).
    #[serde(default)]
    pub division: Option<String>,
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub locale: Option<String>,
}

/// Detail query: the persona/team locale selector.
#[derive(Debug, Default, Deserialize)]
pub struct ExpertDetailQuery {
    #[serde(default)]
    pub locale: Option<String>,
}

/// One localized team member.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ExpertTeamMemberResponse {
    expert_slug: String,
    expert_agent_id: String,
    duty: String,
    instructions: String,
}

/// One localized team.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ExpertTeamResponse {
    team_id: String,
    /// The team's catalog division (bare code). Cross-division builtin teams
    /// leave it absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    division_code: Option<String>,
    /// The team's avatar locator (Drive node reference or `https://` URL);
    /// `null` when no avatar was uploaded and the client renders its
    /// deterministic fallback.
    avatar_uri: Option<String>,
    name: String,
    description: String,
    tags: Vec<String>,
    goal: String,
    /// The team's shared constraints; authored in one language by the catalog.
    constraints: String,
    delivery_requirements: String,
    examples: Vec<String>,
    coordinator_mode: String,
    coordinator_template_id: String,
    /// A custom coordinator's prompt; empty for a template coordinator.
    coordinator_prompt: String,
    /// IAM role codes allowed to see this team; empty means every role.
    allowed_role_codes: Vec<String>,
    locale: String,
    members: Vec<ExpertTeamMemberResponse>,
}

/// One localized expert detail with the persona served for the resolved locale.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ExpertDetailResponse {
    slug: String,
    agent_id: String,
    name: String,
    name_en: String,
    description: String,
    description_en: String,
    emoji: String,
    division_code: String,
    tags: Vec<String>,
    usage_count: i32,
    badge_code: Option<String>,
    sort_order: i32,
    published_at: Option<String>,
    persona: String,
    persona_locale: String,
    persona_locales: Vec<&'static str>,
    content_sha256: String,
}

/// One ordered member of a curated collection, both display locales.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ExpertCollectionExpertResponse {
    expert_slug: String,
    expert_agent_id: String,
    label: String,
    label_en: String,
}

/// One curated expert collection, both display locales.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ExpertCollectionResponse {
    collection_code: String,
    name: String,
    name_en: String,
    description: String,
    description_en: String,
    cover_key: String,
    sort_order: i32,
    experts: Vec<ExpertCollectionExpertResponse>,
}

/// One collection as served for the requested locale.
///
/// `name`/`description` and each member `label` follow the request's locale,
/// exactly as the team payload does, while the `…En` fields keep the English
/// text available to a client that renders a mixed-language list.
fn collection_response(collection: &ExpertCollectionRow, locale: &str) -> ExpertCollectionResponse {
    let (name, description) = collection.localized(locale);
    ExpertCollectionResponse {
        collection_code: collection.collection_code.clone(),
        name: name.to_owned(),
        name_en: collection.name_en.clone(),
        description: description.to_owned(),
        description_en: collection.description_en.clone(),
        cover_key: collection.cover_key.clone(),
        sort_order: collection.sort_order,
        experts: collection
            .items
            .iter()
            .map(|item| ExpertCollectionExpertResponse {
                expert_slug: item.expert_slug.clone(),
                expert_agent_id: item.expert_agent_id.clone(),
                label: item.localized(locale).to_owned(),
                label_en: item.label_en.clone(),
            })
            .collect(),
    }
}

fn localized_team(team: &ExpertTeamRow, locale: &str) -> ExpertTeamResponse {
    let (name, description, tags, goal, delivery, examples) = team.localized(locale);
    ExpertTeamResponse {
        team_id: team.team_id.clone(),
        division_code: team
            .category_code
            .as_deref()
            .map(|code| code.strip_prefix("expert-").unwrap_or(code).to_owned()),
        avatar_uri: team.avatar_uri.clone(),
        name: name.to_owned(),
        description: description.to_owned(),
        tags: tags.to_vec(),
        goal: goal.to_owned(),
        constraints: team.constraints.clone(),
        delivery_requirements: delivery.to_owned(),
        examples: examples.to_vec(),
        coordinator_mode: team.coordinator_mode.clone(),
        coordinator_template_id: team.coordinator_template_id.clone(),
        coordinator_prompt: team.coordinator_prompt.clone(),
        allowed_role_codes: team.allowed_role_codes.clone(),
        locale: locale.to_owned(),
        members: team
            .members
            .iter()
            .map(|member| {
                let (duty, instructions) = member.localized(locale);
                ExpertTeamMemberResponse {
                    expert_slug: member.expert_slug.clone(),
                    expert_agent_id: member.expert_agent_id.clone(),
                    duty: duty.to_owned(),
                    instructions: instructions.to_owned(),
                }
            })
            .collect(),
    }
}

fn normalize_keyword(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_lowercase())
}

/// Normalizes the documented expert-division filter (API_SPEC-visible
/// description: "`expert-<division>` or the bare division code") to the bare
/// stored division code. Expert rows store the bare code while catalog division
/// rows store the `expert-` prefixed code, so a consumer that passes the
/// division record's own `code` must still match the expert rows it counted.
fn normalize_division_filter(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            value
                .strip_prefix("expert-")
                .unwrap_or(value)
                .to_ascii_lowercase()
        })
}

fn expert_matches(expert: &ExpertRecord, division: Option<&str>, keyword: Option<&str>) -> bool {
    if let Some(division) = division {
        if expert.division_code != division {
            return false;
        }
    }
    let Some(keyword) = keyword else {
        return true;
    };
    expert.slug.to_lowercase().contains(keyword)
        || expert.name.to_lowercase().contains(keyword)
        || expert.name_en.to_lowercase().contains(keyword)
        || expert.description.to_lowercase().contains(keyword)
        || expert.description_en.to_lowercase().contains(keyword)
        || expert
            .tags
            .iter()
            .any(|tag| tag.to_lowercase().contains(keyword))
}

/// Clamp the documented offset-page parameters to their accepted bounds.
fn resolve_page(page: Option<i64>, page_size: Option<i64>) -> (i64, i64) {
    let page = page.unwrap_or(DEFAULT_PAGE).clamp(1, MAX_PAGE);
    let page_size = page_size
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    (page, page_size)
}

/// Build the standard offset envelope for an already-selected page.
///
/// One helper serves both page sources: the in-process lists that paginate a
/// projection they just assembled, and the store-selected catalog page that
/// carries its exact total from SQL. `totalItems`/`totalPages` therefore stay
/// the same shape for every expert-catalog list.
fn page_data<T>(items: Vec<T>, page: i64, page_size: i64, total_items: u64) -> PageData<T> {
    let has_more = (page as u64) * (page_size as u64) < total_items;
    let total_pages = if total_items == 0 {
        0
    } else {
        ((total_items as i64 + page_size - 1) / page_size) as i32
    };
    PageData {
        items,
        page_info: PageInfo {
            mode: PageMode::Offset,
            page: Some(page as i32),
            page_size: Some(page_size as i32),
            total_items: Some(total_items.to_string()),
            total_pages: Some(total_pages),
            next_cursor: None,
            has_more: Some(has_more),
        },
    }
}

fn paginate<T>(items: Vec<T>, page: Option<i64>, page_size: Option<i64>) -> PageData<T> {
    let (page, page_size) = resolve_page(page, page_size);
    let total_items = items.len() as u64;
    let offset = ((page - 1) * page_size) as usize;
    let page_items = items
        .into_iter()
        .skip(offset)
        .take(page_size as usize)
        .collect::<Vec<_>>();
    page_data(page_items, page, page_size, total_items)
}

/// Resolve the single organization lane from the verified request context.
fn target_organization(context: &AgentRequestContext) -> ApiResult<u64> {
    let scope = RequestScope::from_context(context.clone());
    scope.organization_id_u64()
}

fn scope_ids(context: AgentRequestContext) -> ApiResult<(u64, u64)> {
    let scope = RequestScope::from_context(context);
    Ok((scope.tenant_id_u64()?, scope.organization_id_u64()?))
}

/// Role-based visibility of the seeded expert catalog.
///
/// The model is the agent catalog's: a per-verified-lane restriction switch,
/// and a per-row `allowed_role_codes` list where empty means every role. App
/// requests honour both; the backend administration mirror always sees the
/// whole catalog, so an operator can inspect and assign what a viewer cannot.
struct ExpertViewer {
    restricted: bool,
    viewer: VisibilityViewer,
}

impl ExpertViewer {
    /// The unrestricted viewer (backend administration, and any surface that
    /// must not hide catalog rows from its operator).
    fn all() -> Self {
        Self {
            restricted: false,
            viewer: VisibilityViewer::default(),
        }
    }

    /// Whether a viewer may see a row carrying `allowed_role_codes`.
    fn visible(&self, allowed_role_codes: &[String]) -> bool {
        if !self.restricted {
            return true;
        }
        self.viewer
            .allows(!allowed_role_codes.is_empty(), allowed_role_codes)
    }

    /// The authorization filter a page-selecting store must apply.
    ///
    /// [`None`] means every published row is visible when the tenant switch is
    /// off. When it is on, the page statement keeps rows with no role list or
    /// with an intersection, so a page never hides rows from its own total.
    fn role_filter(&self) -> Option<Vec<String>> {
        if self.restricted {
            Some(self.viewer.role_codes().to_vec())
        } else {
            None
        }
    }
}

/// Expert ids the app surface may show in team rosters: the published
/// catalog (the store fill already pins `status = active`) narrowed by the
/// viewer's role visibility. `None` on the backend mirror, which always sees
/// every member so team editing stays complete.
fn app_visible_expert_ids(
    state: &AgentHttpState,
    surface: WebApiSurface,
    viewer: &ExpertViewer,
    tenant_id: u64,
    organization_id: u64,
) -> ApiResult<Option<std::collections::HashSet<String>>> {
    if surface != WebApiSurface::AppApi {
        return Ok(None);
    }
    Ok(Some(
        state
            .expert_catalog_store
            .experts(tenant_id, organization_id)
            .map_err(ApiProblem::from_kernel_error)?
            .into_iter()
            .filter(|expert| viewer.visible(&expert.allowed_role_codes))
            .map(|expert| expert.agent_id)
            .collect(),
    ))
}

fn expert_viewer(
    store: &dyn ExpertCatalogStore,
    surface: WebApiSurface,
    role_codes: Vec<String>,
    tenant_id: u64,
    organization_id: u64,
) -> ApiResult<ExpertViewer> {
    if surface != WebApiSurface::AppApi {
        return Ok(ExpertViewer::all());
    }
    let restricted = store
        .role_restriction_enabled(tenant_id, organization_id)
        .map_err(ApiProblem::from_kernel_error)?;
    Ok(ExpertViewer {
        restricted,
        viewer: VisibilityViewer::new(role_codes),
    })
}

/// Resolve the requested persona locale with the catalog fallback order.
fn resolve_persona(
    store: &dyn ExpertCatalogStore,
    tenant_id: u64,
    organization_id: u64,
    expert_agent_id: &str,
    locale: &str,
) -> ApiResult<Option<ExpertPersonaRecord>> {
    for candidate in persona_locale_candidates(locale) {
        if let Some(persona) = store
            .persona(tenant_id, organization_id, expert_agent_id, candidate)
            .map_err(ApiProblem::from_kernel_error)?
        {
            return Ok(Some(persona));
        }
    }
    Ok(None)
}

/// Serves both `/app` and `/backend` expert division lists.
async fn list_expert_divisions(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    query: Result<Query<ExpertCatalogListQuery>, axum::extract::rejection::QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<ExpertDivisionRecord>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let role_codes = context.viewer_role_codes.clone();
        let tenant_id = RequestScope::from_context(context.clone()).tenant_id_u64()?;
        let organization_id = target_organization(&context)?;
        let viewer = expert_viewer(
            state.expert_catalog_store.as_ref(),
            web_ctx.api_surface.clone(),
            role_codes,
            tenant_id,
            organization_id,
        )?;
        let divisions = state
            .expert_catalog_store
            .divisions(tenant_id, organization_id)
            .map_err(ApiProblem::from_kernel_error)?;
        // The taxonomy statement already counts the published experts per
        // division, and an unrestricted viewer sees exactly those rows, so the
        // stored count is served as is. Only a role-restricted viewer needs the
        // counts recomputed from the rows it can see; that is the one case that
        // still reads the catalog.
        let counts = if viewer.role_filter().is_some() {
            let experts = state
                .expert_catalog_store
                .experts(tenant_id, organization_id)
                .map_err(ApiProblem::from_kernel_error)?;
            let mut counts = std::collections::HashMap::<String, u64>::new();
            for expert in experts
                .iter()
                .filter(|expert| viewer.visible(&expert.allowed_role_codes))
            {
                *counts.entry(expert.division_code.clone()).or_default() += 1;
            }
            Some(counts)
        } else {
            None
        };
        let mut items: Vec<ExpertDivisionRecord> = divisions
            .into_iter()
            .map(|division| ExpertDivisionRecord {
                expert_count: counts
                    .as_ref()
                    .map(|counts| counts.get(&division.code).copied().unwrap_or(0))
                    .unwrap_or(division.expert_count),
                ..division
            })
            // No expert_count filter: the taxonomy is the full division list
            // (EXPERTS_CATALOG_SPEC: the 24 divisions). A division with zero
            // experts yet must stay listed — it is a creation target, and
            // hiding it makes its first expert impossible to create.
            .collect();
        if let Some(keyword) = normalize_keyword(query.q.as_deref()) {
            items.retain(|division| {
                division.code.to_lowercase().contains(&keyword)
                    || division.name.to_lowercase().contains(&keyword)
                    || division.name_en.to_lowercase().contains(&keyword)
            });
        }
        Ok(paginate(items, query.page, query.page_size))
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn list_experts(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    query: Result<Query<ExpertListQuery>, axum::extract::rejection::QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<ExpertRecord>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let role_codes = context.viewer_role_codes.clone();
        let tenant_id = RequestScope::from_context(context.clone()).tenant_id_u64()?;
        let organization_id = target_organization(&context)?;
        let viewer = expert_viewer(
            state.expert_catalog_store.as_ref(),
            web_ctx.api_surface.clone(),
            role_codes,
            tenant_id,
            organization_id,
        )?;
        let division = normalize_division_filter(query.division.as_deref());
        let keyword = normalize_keyword(query.q.as_deref());
        if keyword.is_some() {
            // A keyword search reads the localized name/description and the
            // served tag chips, which live across the translation rows and the
            // agent manifest. The seeded catalog is only a few hundred rows, so
            // the search filters the aggregated fill read rather than
            // duplicating that text matching in SQL.
            let items = state
                .expert_catalog_store
                .experts(tenant_id, organization_id)
                .map_err(ApiProblem::from_kernel_error)?
                .into_iter()
                .filter(|expert| viewer.visible(&expert.allowed_role_codes))
                .filter(|expert| expert_matches(expert, division.as_deref(), keyword.as_deref()))
                .collect::<Vec<_>>();
            return Ok(paginate(items, query.page, query.page_size));
        }
        // The catalog list is selected and sliced by SQL: the page statement
        // applies the division and viewer-role filters before LIMIT, so both
        // the page and its exact total describe the rows this viewer can see.
        let (page_number, page_size) = resolve_page(query.page, query.page_size);
        let selected = state
            .expert_catalog_store
            .expert_page(
                tenant_id,
                organization_id,
                &ExpertPageFilter {
                    division_code: division,
                    viewer_role_codes: viewer.role_filter(),
                },
                page_number,
                page_size,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        Ok(page_data(
            selected.items,
            page_number,
            page_size,
            selected.total_items,
        ))
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Public-market expert page: active experts of the verified tenant's
/// tenant-global tier (`organization_id = 0`). An organization login browses
/// the same public tier through the declared base-data fallback.
async fn list_public_experts(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    query: Result<Query<ExpertListQuery>, axum::extract::rejection::QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<ExpertRecord>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let tenant_id = RequestScope::from_context(context).tenant_id_u64()?;
        let division = normalize_division_filter(query.division.as_deref());
        let keyword = normalize_keyword(query.q.as_deref());
        if keyword.is_some() {
            let items = state
                .expert_catalog_store
                .experts(tenant_id, 0)
                .map_err(ApiProblem::from_kernel_error)?
                .into_iter()
                .filter(|expert| expert_matches(expert, division.as_deref(), keyword.as_deref()))
                .collect::<Vec<_>>();
            return Ok(paginate(items, query.page, query.page_size));
        }
        let (page_number, page_size) = resolve_page(query.page, query.page_size);
        let selected = state
            .expert_catalog_store
            .expert_page(
                tenant_id,
                0,
                &ExpertPageFilter {
                    division_code: division,
                    viewer_role_codes: None,
                },
                page_number,
                page_size,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        Ok(page_data(
            selected.items,
            page_number,
            page_size,
            selected.total_items,
        ))
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Clones one active public-market expert (with translations, personas and
/// editorial profile) into the caller's organization.
async fn import_public_expert(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    slug: Result<Path<String>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<ExpertRecord>> = async {
        let Path(slug) = slug.map_err(ApiProblem::from_path_rejection)?;
        let slug = slug.trim();
        if slug.is_empty() {
            return Err(ApiProblem::invalid_parameter("expert slug is required"));
        }
        let scope = RequestScope::from_context(context.clone());
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        if organization_id == 0 {
            return Err(ApiProblem::organization_access_denied(
                "importing a public expert requires an ORGANIZATION login",
            ));
        }
        let operator_id = context.owner_user_id.parse::<u64>().unwrap_or(0);
        let imported = state
            .expert_catalog_store
            .import_public_expert(tenant_id, organization_id, operator_id, slug)
            .map_err(ApiProblem::from_kernel_error)?;
        Ok(ResourceData { item: imported })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Query of the organization's public-market expert publications.
#[derive(Debug, Default, Deserialize)]
struct PublicExpertPublicationListQuery {
    #[serde(default)]
    page: Option<i64>,
    #[serde(default)]
    page_size: Option<i64>,
}

#[derive(Debug, Serialize)]
struct ExpertCommandAccepted {
    accepted: bool,
}

/// Organization-owned expert publications driving the row action label.
async fn list_public_expert_publications(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    query: Result<
        Query<PublicExpertPublicationListQuery>,
        axum::extract::rejection::QueryRejection,
    >,
) -> Response {
    let result: ApiResult<PageData<ExpertPublicMarketPublicationRecord>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        let items = state
            .expert_catalog_store
            .public_expert_publications(tenant_id, organization_id)
            .map_err(ApiProblem::from_kernel_error)?;
        Ok(paginate(items, query.page, query.page_size))
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Publishes one organization-owned active expert into the verified tenant's
/// tenant-global public market.
async fn publish_public_expert(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    slug: Result<Path<String>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<ExpertPublicMarketPublicationRecord>> = async {
        let Path(slug) = slug.map_err(ApiProblem::from_path_rejection)?;
        let slug = slug.trim();
        if slug.is_empty() {
            return Err(ApiProblem::invalid_parameter("expert slug is required"));
        }
        let scope = RequestScope::from_context(context.clone());
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        if organization_id == 0 {
            return Err(ApiProblem::organization_access_denied(
                "publishing an expert to the public market requires an ORGANIZATION login",
            ));
        }
        let operator_id = context.owner_user_id.parse::<u64>().unwrap_or(0);
        let publication = state
            .expert_catalog_store
            .publish_public_expert(tenant_id, organization_id, operator_id, slug)
            .map_err(ApiProblem::from_kernel_error)?;
        Ok(ResourceData { item: publication })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Unpublishes the public-market clone of one organization-owned expert.
async fn unpublish_public_expert(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    slug: Result<Path<String>, PathRejection>,
) -> Response {
    let result: ApiResult<ExpertCommandAccepted> = async {
        let Path(slug) = slug.map_err(ApiProblem::from_path_rejection)?;
        let slug = slug.trim();
        if slug.is_empty() {
            return Err(ApiProblem::invalid_parameter("expert slug is required"));
        }
        let scope = RequestScope::from_context(context.clone());
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        if organization_id == 0 {
            return Err(ApiProblem::organization_access_denied(
                "unpublishing an expert from the public market requires an ORGANIZATION login",
            ));
        }
        state
            .expert_catalog_store
            .unpublish_public_expert(tenant_id, organization_id, slug)
            .map_err(ApiProblem::from_kernel_error)?;
        Ok(ExpertCommandAccepted { accepted: true })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ExpertSummaryResponse {
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    total: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    featured: u64,
}

/// `agents.experts.summary.retrieve`: count every expert catalog row matching
/// the list filters, across all pages, within the same resolved tenant and
/// organization scope as `agents.experts.list`.
async fn summarize_experts(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    query: Result<Query<ExpertSummaryQuery>, axum::extract::rejection::QueryRejection>,
) -> Response {
    let result: ApiResult<ExpertSummaryResponse> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let role_codes = context.viewer_role_codes.clone();
        let tenant_id = RequestScope::from_context(context.clone()).tenant_id_u64()?;
        let organization_id = target_organization(&context)?;
        let viewer = expert_viewer(
            state.expert_catalog_store.as_ref(),
            web_ctx.api_surface.clone(),
            role_codes,
            tenant_id,
            organization_id,
        )?;
        let division = normalize_division_filter(query.division.as_deref());
        let keyword = normalize_keyword(query.q.as_deref());
        let summary = if keyword.is_some() {
            // A keyword search reads the localized name/description and tags,
            // exactly like the list's `q` path, so the same in-memory filter
            // over every row defines both the page and its counters.
            let rows = state
                .expert_catalog_store
                .experts(tenant_id, organization_id)
                .map_err(ApiProblem::from_kernel_error)?
                .into_iter()
                .filter(|expert| viewer.visible(&expert.allowed_role_codes))
                .filter(|expert| expert_matches(expert, division.as_deref(), keyword.as_deref()))
                .collect::<Vec<_>>();
            summarize_expert_rows(rows.iter())
        } else {
            let filter = ExpertPageFilter {
                division_code: division,
                viewer_role_codes: viewer.role_filter(),
            };
            state
                .expert_catalog_store
                .expert_summary(tenant_id, organization_id, &filter)
                .map_err(ApiProblem::from_kernel_error)?
        };
        Ok(ExpertSummaryResponse {
            total: summary.total,
            featured: summary.featured,
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Serves both `/app` and `/backend` expert details.
async fn retrieve_expert(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    slug: Result<Path<String>, PathRejection>,
    query: Result<Query<ExpertDetailQuery>, axum::extract::rejection::QueryRejection>,
) -> Response {
    let result: ApiResult<ResourceData<ExpertDetailResponse>> = async {
        let Path(slug) = slug.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let role_codes = context.viewer_role_codes.clone();
        let tenant_id = RequestScope::from_context(context.clone()).tenant_id_u64()?;
        let organization_id = target_organization(&context)?;
        let viewer = expert_viewer(
            state.expert_catalog_store.as_ref(),
            web_ctx.api_surface.clone(),
            role_codes,
            tenant_id,
            organization_id,
        )?;
        let expert = state
            .expert_catalog_store
            .expert(tenant_id, organization_id, slug.trim())
            .map_err(ApiProblem::from_kernel_error)?
            .filter(|expert| viewer.visible(&expert.allowed_role_codes))
            .ok_or_else(|| ApiProblem::not_found("expert not found"))?;
        let requested = normalize_catalog_locale(query.locale.as_deref());
        let persona = resolve_persona(
            state.expert_catalog_store.as_ref(),
            tenant_id,
            organization_id,
            &expert.agent_id,
            requested,
        )?
        .ok_or_else(|| ApiProblem::not_found("expert persona not found"))?;
        Ok(ResourceData {
            item: ExpertDetailResponse {
                slug: expert.slug,
                agent_id: expert.agent_id,
                name: expert.name,
                name_en: expert.name_en,
                description: expert.description,
                description_en: expert.description_en,
                emoji: expert.emoji,
                division_code: expert.division_code,
                tags: expert.tags,
                usage_count: expert.usage_count,
                badge_code: expert.badge_code,
                sort_order: expert.sort_order,
                published_at: expert.published_at,
                persona: persona.persona_text,
                persona_locale: persona.locale,
                persona_locales: EXPERT_CATALOG_LOCALES.to_vec(),
                content_sha256: persona.content_sha256,
            },
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Serves both `/app` and `/backend` expert team lists.
async fn list_expert_teams(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    query: Result<Query<ExpertCatalogListQuery>, axum::extract::rejection::QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<ExpertTeamResponse>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let role_codes = context.viewer_role_codes.clone();
        let tenant_id = RequestScope::from_context(context.clone()).tenant_id_u64()?;
        let organization_id = target_organization(&context)?;
        let viewer = expert_viewer(
            state.expert_catalog_store.as_ref(),
            web_ctx.api_surface.clone(),
            role_codes,
            tenant_id,
            organization_id,
        )?;
        let locale = normalize_catalog_locale(query.locale.as_deref());
        let keyword = normalize_keyword(query.q.as_deref());
        let division = normalize_division_filter(query.division.as_deref());
        // A cross-division builtin team carries no category of its own; it is
        // matched through the divisions its members belong to, so a category
        // filter never hides a team that actually staffs that division.
        let member_divisions: std::collections::HashMap<String, String> = if division.is_some() {
            state
                .expert_catalog_store
                .experts(tenant_id, organization_id)
                .map_err(ApiProblem::from_kernel_error)?
                .into_iter()
                .filter(|expert| viewer.visible(&expert.allowed_role_codes))
                .map(|expert| (expert.agent_id, expert.division_code))
                .collect()
        } else {
            std::collections::HashMap::new()
        };
        let visible_experts = app_visible_expert_ids(
            &state,
            web_ctx.api_surface.clone(),
            &viewer,
            tenant_id,
            organization_id,
        )?;
        let mut teams = state
            .expert_catalog_store
            .teams(tenant_id, organization_id)
            .map_err(ApiProblem::from_kernel_error)?;
        if let Some(visible) = &visible_experts {
            // A closed expert leaves the roster on the app surface; the team
            // row itself stays (its own role gate above decides visibility).
            for team in &mut teams {
                team.members
                    .retain(|member| visible.contains(&member.expert_agent_id));
            }
        }
        let items = teams
            .iter()
            .filter(|team| viewer.visible(&team.allowed_role_codes))
            .filter(|team| {
                let Some(division) = division.as_deref() else {
                    return true;
                };
                match team.category_code.as_deref() {
                    Some(category) => {
                        category.strip_prefix("expert-").unwrap_or(category) == division
                    }
                    None => team.members.iter().any(|member| {
                        member_divisions
                            .get(&member.expert_agent_id)
                            .is_some_and(|member_division| member_division == division)
                    }),
                }
            })
            .map(|team| localized_team(team, locale))
            .filter(|team| {
                keyword.as_deref().is_none_or(|keyword| {
                    team.team_id.to_lowercase().contains(keyword)
                        || team.name.to_lowercase().contains(keyword)
                        || team.description.to_lowercase().contains(keyword)
                })
            })
            .collect::<Vec<_>>();
        Ok(paginate(items, query.page, query.page_size))
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Curated collections (the market's featured shelf). The payload carries both
/// display locales; the resolved locale selects which language the keyword
/// filter reads.
/// Serves both `/app` and `/backend` curated collection lists.
async fn list_expert_collections(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    query: Result<Query<ExpertCatalogListQuery>, axum::extract::rejection::QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<ExpertCollectionResponse>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let role_codes = context.viewer_role_codes.clone();
        let tenant_id = RequestScope::from_context(context.clone()).tenant_id_u64()?;
        let organization_id = target_organization(&context)?;
        let viewer = expert_viewer(
            state.expert_catalog_store.as_ref(),
            web_ctx.api_surface.clone(),
            role_codes,
            tenant_id,
            organization_id,
        )?;
        let visible_experts: std::collections::HashSet<String> = state
            .expert_catalog_store
            .experts(tenant_id, organization_id)
            .map_err(ApiProblem::from_kernel_error)?
            .into_iter()
            .filter(|expert| viewer.visible(&expert.allowed_role_codes))
            .map(|expert| expert.agent_id)
            .collect();
        let locale = normalize_catalog_locale(query.locale.as_deref());
        let keyword = normalize_keyword(query.q.as_deref());
        let mut items = Vec::new();
        for collection in state
            .expert_catalog_store
            .collections(tenant_id, organization_id)
            .map_err(ApiProblem::from_kernel_error)?
        {
            // The collection/shelf is itself a security boundary: its own
            // granted roles must admit the viewer before any member is served.
            if !viewer.visible(&collection.allowed_role_codes) {
                continue;
            }
            // A shelf whose members are all hidden from this viewer would be
            // an empty, unexplained row: the market drops the shelf instead.
            let mut scoped = collection.clone();
            scoped
                .items
                .retain(|item| visible_experts.contains(&item.expert_agent_id));
            if scoped.items.is_empty() {
                continue;
            }
            items.push(collection_response(&scoped, locale));
        }
        items.retain(|collection| {
            keyword.as_deref().is_none_or(|keyword| {
                let (name, description) = if locale == "en-US" {
                    (&collection.name_en, &collection.description_en)
                } else {
                    (&collection.name, &collection.description)
                };
                collection.collection_code.to_lowercase().contains(keyword)
                    || name.to_lowercase().contains(keyword)
                    || description.to_lowercase().contains(keyword)
                    || collection.experts.iter().any(|expert| {
                        expert.label.to_lowercase().contains(keyword)
                            || expert.label_en.to_lowercase().contains(keyword)
                    })
            })
        });
        Ok(paginate(items, query.page, query.page_size))
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Serves both `/app` and `/backend` expert team details.
async fn retrieve_expert_team(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    team_id: Result<Path<String>, PathRejection>,
    query: Result<Query<ExpertDetailQuery>, axum::extract::rejection::QueryRejection>,
) -> Response {
    let result: ApiResult<ResourceData<ExpertTeamResponse>> = async {
        let Path(team_id) = team_id.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let role_codes = context.viewer_role_codes.clone();
        let tenant_id = RequestScope::from_context(context.clone()).tenant_id_u64()?;
        let organization_id = target_organization(&context)?;
        let viewer = expert_viewer(
            state.expert_catalog_store.as_ref(),
            web_ctx.api_surface.clone(),
            role_codes,
            tenant_id,
            organization_id,
        )?;
        let locale = normalize_catalog_locale(query.locale.as_deref());
        let mut team = state
            .expert_catalog_store
            .team(tenant_id, organization_id, team_id.trim())
            .map_err(ApiProblem::from_kernel_error)?
            .filter(|team| viewer.visible(&team.allowed_role_codes))
            .ok_or_else(|| ApiProblem::not_found("expert team not found"))?;
        if let Some(visible) = app_visible_expert_ids(
            &state,
            web_ctx.api_surface.clone(),
            &viewer,
            tenant_id,
            organization_id,
        )? {
            team.members
                .retain(|member| visible.contains(&member.expert_agent_id));
        }
        Ok(ResourceData {
            item: localized_team(&team, locale),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Query of the unified featured-shelf list.
#[derive(Debug, Deserialize)]
pub struct FeaturedShelfListQuery {
    pub scope: String,
    #[serde(default)]
    pub page: Option<i64>,
    #[serde(default)]
    pub page_size: Option<i64>,
}

/// Query of the public-market featured-shelf list.
#[derive(Debug, Deserialize)]
pub struct PublicFeaturedShelfListQuery {
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub page: Option<i64>,
    #[serde(default)]
    pub page_size: Option<i64>,
}

/// Body of the team role-assignment write: the complete allowed role list.
#[derive(Debug, Deserialize)]
struct ExpertTeamRolesUpdateRequest {
    #[serde(rename = "allowedRoleCodes", default)]
    allowed_role_codes: Vec<String>,
}

/// Normalize and validate the role codes an operator assigns to a team.
///
/// An empty list means every role. Codes are trimmed, deduplicated, limited to
/// the catalog's role-code alphabet and to 64 entries, so the app-side filter
/// can compare them verbatim against the viewer's IAM roles.
fn normalize_team_role_codes(codes: &[String]) -> ApiResult<Vec<String>> {
    if codes.len() > 64 {
        return Err(ApiProblem::invalid_parameter(
            "allowedRoleCodes may carry at most 64 role codes",
        ));
    }
    let mut normalized: Vec<String> = Vec::new();
    for code in codes {
        let trimmed = code.trim();
        if trimmed.is_empty()
            || trimmed.len() > 64
            || !trimmed.chars().all(|value| {
                value.is_ascii_alphanumeric() || matches!(value, '.' | '_' | ':' | '-')
            })
        {
            return Err(ApiProblem::invalid_parameter(format!(
                "invalid role code: {code}"
            )));
        }
        if !normalized.iter().any(|existing| existing == trimmed) {
            normalized.push(trimmed.to_owned());
        }
    }
    Ok(normalized)
}

/// Replace one team's allowed role codes (backend administration).
async fn update_expert_team_roles(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    team_id: Result<Path<String>, PathRejection>,
    query: Result<Query<ExpertDetailQuery>, axum::extract::rejection::QueryRejection>,
    body: Result<Json<ExpertTeamRolesUpdateRequest>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<ExpertTeamResponse>> = async {
        let Path(team_id) = team_id.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let roles = normalize_team_role_codes(&body.allowed_role_codes)?;
        let tenant_id = RequestScope::from_context(context.clone()).tenant_id_u64()?;
        let organization_id = target_organization(&context)?;
        let found = state
            .expert_catalog_store
            .set_team_role_codes(tenant_id, organization_id, team_id.trim(), &roles)
            .map_err(ApiProblem::from_kernel_error)?;
        if !found {
            return Err(ApiProblem::not_found("expert team not found"));
        }
        let locale = normalize_catalog_locale(query.locale.as_deref());
        let team = state
            .expert_catalog_store
            .team(tenant_id, organization_id, team_id.trim())
            .map_err(ApiProblem::from_kernel_error)?
            .ok_or_else(|| ApiProblem::not_found("expert team not found"))?;
        Ok(ResourceData {
            item: localized_team(&team, locale),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Normalize one team write body against the route it arrived on.
///
/// The role list is normalized first (same alphabet the app-side filter
/// compares verbatim), then the whole command is validated against the column
/// bounds of `ai_expert_team`, so an over-long goal or a missing member fails
/// with a 400 instead of a database error.
fn normalize_team_command(
    mut command: ExpertTeamCommand,
    route_team_id: Option<&str>,
) -> ApiResult<ExpertTeamCommand> {
    if let Some(team_id) = route_team_id {
        let body_team_id = command.team_id.trim();
        if !body_team_id.is_empty() && body_team_id != team_id {
            return Err(ApiProblem::invalid_parameter(
                "teamId in the body must match the route",
            ));
        }
        command.team_id = team_id.to_owned();
    }
    command.team_id = command.team_id.trim().to_owned();
    command.allowed_role_codes = normalize_team_role_codes(&command.allowed_role_codes)?;
    validate_expert_team_command(&command).map_err(ApiProblem::from_kernel_error)?;
    Ok(command)
}

/// Resolve the command's member slugs to managed-agent ids.
///
/// The administration client names an expert by its catalog slug only. The id a
/// team stores (`agent.expert.<slug>`) is read from the tenant's own catalog
/// here, so a foreign or mistyped member is rejected instead of written into
/// the membership table.
fn resolve_team_member_ids(
    store: &dyn ExpertCatalogStore,
    tenant_id: u64,
    organization_id: u64,
    command: &ExpertTeamCommand,
) -> ApiResult<Vec<(String, String)>> {
    let mut resolved = Vec::with_capacity(command.members.len());
    for member in &command.members {
        let slug = member.expert_slug.trim();
        let expert = store
            .expert(tenant_id, organization_id, slug)
            .map_err(ApiProblem::from_kernel_error)?
            .ok_or_else(|| ApiProblem::invalid_parameter(format!("unknown expert slug: {slug}")))?;
        resolved.push((expert.agent_id, expert.slug));
    }
    Ok(resolved)
}

/// Reject a team write that names a division the tenant's catalog does not own.
///
/// The empty string clears the classification and an absent field keeps the
/// stored one, so only a non-empty value is checked. The database enforces the
/// same relation through a composite foreign key; this check turns it into a
/// 400 instead of a provider error.
fn ensure_team_division(
    store: &dyn ExpertCatalogStore,
    tenant_id: u64,
    organization_id: u64,
    command: &ExpertTeamCommand,
) -> ApiResult<()> {
    let Some(raw) = command.division_code.as_deref() else {
        return Ok(());
    };
    let division = raw.trim();
    if division.is_empty() {
        return Ok(());
    }
    let known = store
        .divisions(tenant_id, organization_id)
        .map_err(ApiProblem::from_kernel_error)?
        .iter()
        .any(|record| record.code == division);
    if known {
        Ok(())
    } else {
        Err(ApiProblem::invalid_parameter(format!(
            "unknown divisionCode: {division}"
        )))
    }
}

/// Create one expert team (backend administration).
async fn create_expert_team(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    query: Result<Query<ExpertDetailQuery>, axum::extract::rejection::QueryRejection>,
    body: Result<Json<ExpertTeamCommand>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<ExpertTeamResponse>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let command = normalize_team_command(body, None)?;
        if command.team_id.is_empty() {
            return Err(ApiProblem::invalid_parameter(
                "teamId is required to create an expert team",
            ));
        }
        let operator_id = context.owner_user_id.parse::<u64>().unwrap_or(0);
        let tenant_id = RequestScope::from_context(context.clone()).tenant_id_u64()?;
        let organization_id = target_organization(&context)?;
        ensure_team_division(
            state.expert_catalog_store.as_ref(),
            tenant_id,
            organization_id,
            &command,
        )?;
        let members = resolve_team_member_ids(
            state.expert_catalog_store.as_ref(),
            tenant_id,
            organization_id,
            &command,
        )?;
        let locale = normalize_catalog_locale(query.locale.as_deref());
        let team = team_row_from_command(None, &command, &members, locale);
        state
            .expert_catalog_store
            .insert_team(tenant_id, organization_id, operator_id, &team)
            .map_err(ApiProblem::from_kernel_error)?;
        let stored = state
            .expert_catalog_store
            .team(tenant_id, organization_id, &team.team_id)
            .map_err(ApiProblem::from_kernel_error)?
            .ok_or_else(|| ApiProblem::not_found("expert team not found after create"))?;
        Ok(ResourceData {
            item: localized_team(&stored, locale),
        })
    }
    .await;
    finish_created_api_json(&web_ctx, result)
}

/// Replace one expert team's definition and member set (backend administration).
async fn update_expert_team(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    team_id: Result<Path<String>, PathRejection>,
    query: Result<Query<ExpertDetailQuery>, axum::extract::rejection::QueryRejection>,
    body: Result<Json<ExpertTeamCommand>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<ExpertTeamResponse>> = async {
        let Path(team_id) = team_id.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let team_id = team_id.trim().to_owned();
        let command = normalize_team_command(body, Some(&team_id))?;
        let operator_id = context.owner_user_id.parse::<u64>().unwrap_or(0);
        let tenant_id = RequestScope::from_context(context.clone()).tenant_id_u64()?;
        let organization_id = target_organization(&context)?;
        ensure_team_division(
            state.expert_catalog_store.as_ref(),
            tenant_id,
            organization_id,
            &command,
        )?;
        let existing = state
            .expert_catalog_store
            .team(tenant_id, organization_id, &team_id)
            .map_err(ApiProblem::from_kernel_error)?
            .ok_or_else(|| ApiProblem::not_found("expert team not found"))?;
        let members = resolve_team_member_ids(
            state.expert_catalog_store.as_ref(),
            tenant_id,
            organization_id,
            &command,
        )?;
        let locale = normalize_catalog_locale(query.locale.as_deref());
        let team = team_row_from_command(Some(&existing), &command, &members, locale);
        let replaced = state
            .expert_catalog_store
            .replace_team(tenant_id, organization_id, operator_id, &team)
            .map_err(ApiProblem::from_kernel_error)?;
        if !replaced {
            return Err(ApiProblem::not_found("expert team not found"));
        }
        let stored = state
            .expert_catalog_store
            .team(tenant_id, organization_id, &team.team_id)
            .map_err(ApiProblem::from_kernel_error)?
            .ok_or_else(|| ApiProblem::not_found("expert team not found after update"))?;
        Ok(ResourceData {
            item: localized_team(&stored, locale),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Remove one expert team and its members (backend administration).
async fn delete_expert_team(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    team_id: Result<Path<String>, PathRejection>,
) -> Response {
    let result: ApiResult<Response> = async {
        let Path(team_id) = team_id.map_err(ApiProblem::from_path_rejection)?;
        let operator_id = context.owner_user_id.parse::<u64>().unwrap_or(0);
        let tenant_id = RequestScope::from_context(context.clone()).tenant_id_u64()?;
        let organization_id = target_organization(&context)?;
        let removed = state
            .expert_catalog_store
            .delete_team(tenant_id, organization_id, operator_id, team_id.trim())
            .map_err(ApiProblem::from_kernel_error)?;
        if !removed {
            return Err(ApiProblem::not_found("expert team not found"));
        }
        no_content(&web_ctx)
    }
    .await;
    finish_api_response(&web_ctx, result)
}

fn ensure_expert_scope(scope: &str) -> ApiResult<()> {
    if scope == "expert" {
        Ok(())
    } else {
        Err(ApiProblem::invalid_parameter(format!(
            "unsupported featured scope: {scope}"
        )))
    }
}

/// List the expert catalog's curated shelves through the unified featured
/// shelf contract.
async fn list_featured_shelves(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    query: Result<Query<FeaturedShelfListQuery>, axum::extract::rejection::QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<ExpertFeaturedShelfRecord>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        ensure_expert_scope(query.scope.trim())?;
        let role_codes = context.viewer_role_codes.clone();
        let tenant_id = RequestScope::from_context(context.clone()).tenant_id_u64()?;
        let organization_id = target_organization(&context)?;
        let viewer = expert_viewer(
            state.expert_catalog_store.as_ref(),
            web_ctx.api_surface.clone(),
            role_codes,
            tenant_id,
            organization_id,
        )?;
        let mut shelves = state
            .expert_catalog_store
            .featured_shelves(tenant_id, organization_id)
            .map_err(ApiProblem::from_kernel_error)?;
        if web_ctx.api_surface == WebApiSurface::AppApi {
            let visible_experts: std::collections::HashSet<String> = state
                .expert_catalog_store
                .experts(tenant_id, organization_id)
                .map_err(ApiProblem::from_kernel_error)?
                .into_iter()
                .filter(|expert| viewer.visible(&expert.allowed_role_codes))
                .map(|expert| expert.agent_id)
                .collect();
            shelves.retain_mut(|shelf| {
                if !viewer.visible(&shelf.allowed_role_codes) {
                    return false;
                }
                shelf
                    .shelf
                    .items
                    .retain(|item| visible_experts.contains(&item.item_key));
                !shelf.shelf.items.is_empty()
            });
        }
        Ok(paginate(shelves, query.page, query.page_size))
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Public-market curated expert shelves: tenant-global shelves of the verified
/// tenant (`organization_id = 0`), readable under either login scope.
async fn list_public_featured_shelves(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    query: Result<Query<PublicFeaturedShelfListQuery>, axum::extract::rejection::QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<ExpertFeaturedShelfRecord>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = query.scope.as_deref().unwrap_or("expert").trim();
        ensure_expert_scope(scope)?;
        let tenant_id = RequestScope::from_context(context).tenant_id_u64()?;
        let keyword = normalize_keyword(query.q.as_deref());
        let mut shelves = state
            .expert_catalog_store
            .featured_shelves(tenant_id, 0)
            .map_err(ApiProblem::from_kernel_error)?;
        if let Some(keyword) = keyword.as_deref() {
            shelves.retain(|record| {
                record.shelf.shelf_code.to_lowercase().contains(keyword)
                    || record.shelf.title.to_lowercase().contains(keyword)
                    || record
                        .shelf
                        .description
                        .as_deref()
                        .is_some_and(|description| description.to_lowercase().contains(keyword))
                    || record.shelf.items.iter().any(|item| {
                        item.item_key.to_lowercase().contains(keyword)
                            || item
                                .display_name
                                .as_deref()
                                .is_some_and(|name| name.to_lowercase().contains(keyword))
                    })
            });
        }
        Ok(paginate(shelves, query.page, query.page_size))
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Clones one public-market curated expert shelf into the caller's
/// organization. Existing organization experts are reused, missing public
/// experts are auto-cloned, and unresolvable members are dropped.
async fn import_public_featured_shelf(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    shelf_code: Result<Path<String>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<ExpertFeaturedShelfRecord>> = async {
        let Path(shelf_code) = shelf_code.map_err(ApiProblem::from_path_rejection)?;
        let shelf_code = shelf_code.trim();
        validate_shelf_code(shelf_code).map_err(ApiProblem::from_kernel_error)?;
        let scope = RequestScope::from_context(context.clone());
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        if organization_id == 0 {
            return Err(ApiProblem::organization_access_denied(
                "importing a public featured shelf requires an ORGANIZATION login",
            ));
        }
        let operator_id = context.owner_user_id.parse::<u64>().unwrap_or(0);
        let source = state
            .expert_catalog_store
            .featured_shelves(tenant_id, 0)
            .map_err(ApiProblem::from_kernel_error)?
            .into_iter()
            .find(|record| record.shelf.shelf_code == shelf_code)
            .ok_or_else(|| ApiProblem::not_found("public featured shelf not found"))?;
        let existing = state
            .expert_catalog_store
            .featured_shelves(tenant_id, organization_id)
            .map_err(ApiProblem::from_kernel_error)?;
        if existing
            .iter()
            .any(|record| record.shelf.shelf_code == shelf_code)
        {
            return Err(ApiProblem::conflict(format!(
                "featured shelf already exists in this organization: {shelf_code}"
            )));
        }
        let mut members = Vec::new();
        for item in &source.shelf.items {
            let Some(source_slug) = item.item_key.strip_prefix("agent.expert.") else {
                continue;
            };
            let target_slug = public_import_expert_slug(organization_id, source_slug);
            let mut target = state
                .expert_catalog_store
                .expert(tenant_id, organization_id, &target_slug)
                .map_err(ApiProblem::from_kernel_error)?;
            if target.is_none()
                && state
                    .expert_catalog_store
                    .expert(tenant_id, 0, source_slug)
                    .map_err(ApiProblem::from_kernel_error)?
                    .is_some()
            {
                match state.expert_catalog_store.import_public_expert(
                    tenant_id,
                    organization_id,
                    operator_id,
                    source_slug,
                ) {
                    Ok(imported) => target = Some(imported),
                    Err(error) if error.kind() == KernelErrorKind::Conflict => {
                        target = state
                            .expert_catalog_store
                            .expert(tenant_id, organization_id, &target_slug)
                            .map_err(ApiProblem::from_kernel_error)?;
                    }
                    Err(error) => return Err(ApiProblem::from_kernel_error(error)),
                }
            }
            let Some(target) = target else {
                continue;
            };
            members.push(ExpertFeaturedShelfMemberCommand {
                item_key: target.agent_id,
                sort_order: item.sort_order,
                install_with_collection: item.install_with_collection,
                display_name: item.display_name.clone(),
                display_description: item.display_description.clone(),
            });
        }
        if members.is_empty() || (source.shelf.kind == "item" && members.len() != 1) {
            return Err(ApiProblem::invalid_parameter(
                "public featured shelf has no importable members",
            ));
        }
        let command = ExpertFeaturedShelfCommand {
            scope: "expert".to_owned(),
            shelf_code: shelf_code.to_owned(),
            kind: source.shelf.kind.clone(),
            title: source.shelf.title.clone(),
            description: source.shelf.description.clone(),
            title_locales: source.shelf.title_locales.clone(),
            description_locales: source.shelf.description_locales.clone(),
            artwork_url: source.shelf.artwork_url.clone(),
            sort_order: source.shelf.sort_order,
            visibility: Some(source.visibility.clone()),
            allowed_role_codes: source.allowed_role_codes.clone(),
            members,
            expected_version: None,
        };
        let stored = state
            .expert_catalog_store
            .upsert_featured_shelf(tenant_id, organization_id, operator_id, &command)
            .map_err(ApiProblem::from_kernel_error)?;
        Ok(ResourceData { item: stored })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Place or replace one expert shelf and its whole member set.
async fn upsert_featured_shelf(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    body: Result<Json<ExpertFeaturedShelfCommand>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<ExpertFeaturedShelfRecord>> = async {
        let Path((scope, shelf_code)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(mut command) = body.map_err(ApiProblem::from_json_rejection)?;
        ensure_expert_scope(scope.trim())?;
        if !command.scope.trim().is_empty() && command.scope.trim() != scope.trim() {
            return Err(ApiProblem::invalid_parameter(
                "featured command scope must match the route scope",
            ));
        }
        if !command.shelf_code.trim().is_empty() && command.shelf_code.trim() != shelf_code.trim() {
            return Err(ApiProblem::invalid_parameter(
                "featured command shelfCode must match the route shelf code",
            ));
        }
        command.scope = "expert".to_owned();
        command.shelf_code = shelf_code.trim().to_owned();
        let operator_id = context.owner_user_id.parse::<u64>().unwrap_or(0);
        let tenant_id = RequestScope::from_context(context.clone()).tenant_id_u64()?;
        let organization_id = target_organization(&context)?;
        let shelf = state
            .expert_catalog_store
            .upsert_featured_shelf(tenant_id, organization_id, operator_id, &command)
            .map_err(ApiProblem::from_kernel_error)?;
        Ok(ResourceData { item: shelf })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Remove one expert shelf and its members. A missing shelf is a no-op.
async fn delete_featured_shelf(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
) -> Response {
    let result: ApiResult<Response> = async {
        let Path((scope, shelf_code)) = path.map_err(ApiProblem::from_path_rejection)?;
        ensure_expert_scope(scope.trim())?;
        let tenant_id = RequestScope::from_context(context.clone()).tenant_id_u64()?;
        let organization_id = target_organization(&context)?;
        state
            .expert_catalog_store
            .delete_featured_shelf(tenant_id, organization_id, shelf_code.trim())
            .map_err(ApiProblem::from_kernel_error)?;
        no_content(&web_ctx)
    }
    .await;
    finish_api_response(&web_ctx, result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::expert_catalog::ExpertCollectionItemRow;

    fn team(_locale: &str) -> ExpertTeamRow {
        ExpertTeamRow {
            id: 1,
            created_at: "2026-11-20T00:00:00.000Z".to_owned(),
            team_id: "team-product".to_owned(),
            category_code: Some("expert-product".to_owned()),
            avatar_uri: Some("drive://spaces/space-1/nodes/avatar-1".to_owned()),
            name: "产品评审团".to_owned(),
            name_en: "Product Review Team".to_owned(),
            description: "中文".to_owned(),
            description_en: "English".to_owned(),
            tags: vec!["需求".to_owned()],
            tags_en: vec!["requirements".to_owned()],
            goal: "目标".to_owned(),
            goal_en: "goal".to_owned(),
            constraints: "only review".to_owned(),
            delivery_requirements: "交付".to_owned(),
            delivery_requirements_en: "delivery".to_owned(),
            examples: vec!["示例".to_owned()],
            examples_en: vec!["example".to_owned()],
            coordinator_mode: "template".to_owned(),
            coordinator_template_id: "product".to_owned(),
            coordinator_prompt: String::new(),
            sort_order: 10,
            allowed_role_codes: Vec::new(),
            members: vec![ExpertTeamMemberRow {
                expert_agent_id: "agent.expert.product-manager".to_owned(),
                expert_slug: "product-manager".to_owned(),
                position: 0,
                duty: "需求".to_owned(),
                duty_en: "requirements".to_owned(),
                instructions: "检查".to_owned(),
                instructions_en: "check".to_owned(),
            }],
        }
    }

    #[test]
    fn paginates_with_offset_metadata() {
        let data = paginate(vec![1, 2, 3], Some(2), Some(2));
        assert_eq!(data.items, vec![3]);
        assert_eq!(data.page_info.total_items.as_deref(), Some("3"));
        assert_eq!(data.page_info.total_pages, Some(2));
        assert_eq!(data.page_info.has_more, Some(false));
    }

    #[test]
    fn localizes_teams_and_members() {
        let zh = localized_team(&team("zh-CN"), "zh-CN");
        assert_eq!(zh.name, "产品评审团");
        assert_eq!(zh.members[0].duty, "需求");
        assert_eq!(zh.locale, "zh-CN");
        // The avatar is a single locale-independent locator on the row.
        assert_eq!(
            zh.avatar_uri.as_deref(),
            Some("drive://spaces/space-1/nodes/avatar-1")
        );
        // The shared constraints are authored once, so both locales serve them.
        assert_eq!(zh.constraints, "only review");
        let en = localized_team(&team("en-US"), "en-US");
        assert_eq!(en.name, "Product Review Team");
        assert_eq!(en.members[0].duty, "requirements");
        assert_eq!(en.locale, "en-US");
        assert_eq!(en.constraints, "only review");
    }

    #[test]
    fn matches_experts_by_division_and_keyword() {
        let expert = ExpertRecord {
            slug: "product-manager".to_owned(),
            agent_id: "agent.expert.product-manager".to_owned(),
            name: "产品经理".to_owned(),
            name_en: "Product Manager".to_owned(),
            description: "负责需求与路线图".to_owned(),
            description_en: "Owns requirements and the roadmap".to_owned(),
            emoji: "🧩".to_owned(),
            division_code: "product".to_owned(),
            tags: vec!["roadmap".to_owned()],
            usage_count: 0,
            badge_code: None,
            sort_order: 0,
            published_at: None,
            allowed_role_codes: Vec::new(),
        };
        assert!(expert_matches(&expert, Some("product"), Some("经理")));
        assert!(expert_matches(&expert, Some("product"), Some("manager")));
        assert!(expert_matches(&expert, None, Some("roadmap")));
        assert!(!expert_matches(&expert, Some("engineering"), None));
        assert!(!expert_matches(&expert, None, Some("missing")));
    }

    #[test]
    fn expert_viewer_normalizes_mixed_case_legacy_role_grants() {
        let viewer = ExpertViewer {
            restricted: true,
            viewer: VisibilityViewer::new(vec![" ORG_FINANCE ".to_owned()]),
        };
        assert!(viewer.visible(&["ORG_FINANCE".to_owned()]));
        assert!(viewer.visible(&[]));
        assert!(!viewer.visible(&["org_admin".to_owned()]));
        assert_eq!(viewer.role_filter(), Some(vec!["org_finance".to_owned()]));
        let unrestricted = ExpertViewer {
            restricted: false,
            viewer: VisibilityViewer::default(),
        };
        assert!(unrestricted.visible(&["org_admin".to_owned()]));
    }

    #[test]
    fn normalizes_the_documented_division_filter_to_the_stored_code() {
        // The API serves the bare division code, while the documented filter
        // also accepts the storage spelling `expert-<code>`.
        assert_eq!(
            normalize_division_filter(Some("expert-engineering")).as_deref(),
            Some("engineering")
        );
        assert_eq!(
            normalize_division_filter(Some(" engineering ")).as_deref(),
            Some("engineering")
        );
        assert_eq!(
            normalize_division_filter(Some("Engineering")).as_deref(),
            Some("engineering")
        );
        assert_eq!(normalize_division_filter(Some("   ")), None);
        assert_eq!(normalize_division_filter(None), None);
    }

    #[test]
    fn serves_collections_with_both_locales_and_ordered_members() {
        let collection = ExpertCollectionRow {
            id: 1,
            created_at: "2026-11-20T00:00:00.000Z".to_owned(),
            uuid: "uuid-collection-ecommerce".to_owned(),
            tenant_id: 1,
            organization_id: 0,
            collection_code: "collection-ecommerce".to_owned(),
            kind: "collection".to_owned(),
            name: "电商运营".to_owned(),
            name_en: "E-commerce Operations".to_owned(),
            description: "精选电商运营专家。".to_owned(),
            description_en: "Curated e-commerce operators.".to_owned(),
            cover_key: "collection-ecommerce".to_owned(),
            artwork_url: None,
            visibility: "public".to_owned(),
            allowed_role_codes: Vec::new(),
            version: 1,
            sort_order: 10,
            items: vec![
                ExpertCollectionItemRow {
                    expert_agent_id: "agent.expert.marketing-ecommerce-operator".to_owned(),
                    expert_slug: "marketing-ecommerce-operator".to_owned(),
                    position: 0,
                    label: "电商运营专家".to_owned(),
                    label_en: "E-commerce Operations Specialist".to_owned(),
                    display_description: None,
                    install_with_collection: true,
                },
                ExpertCollectionItemRow {
                    expert_agent_id: "agent.expert.marketing-cross-border-ecommerce".to_owned(),
                    expert_slug: "marketing-cross-border-ecommerce".to_owned(),
                    position: 1,
                    label: "跨境电商顾问".to_owned(),
                    label_en: "Cross-Border E-Commerce Specialist".to_owned(),
                    display_description: None,
                    install_with_collection: true,
                },
            ],
        };
        let response = collection_response(&collection, "zh-CN");
        assert_eq!(response.collection_code, "collection-ecommerce");
        assert_eq!(response.name, "电商运营");
        assert_eq!(response.name_en, "E-commerce Operations");
        assert_eq!(response.cover_key, "collection-ecommerce");
        assert_eq!(response.experts.len(), 2);
        assert_eq!(
            response.experts[0].expert_slug,
            "marketing-ecommerce-operator"
        );
        assert_eq!(response.experts[0].label, "电商运营专家");
        assert_eq!(
            response.experts[0].label_en,
            "E-commerce Operations Specialist"
        );
        assert_eq!(
            response.experts[1].expert_agent_id,
            "agent.expert.marketing-cross-border-ecommerce"
        );

        // The same collection served for English localizes the display fields
        // while keeping the English text addressable.
        let english = collection_response(&collection, "en-US");
        assert_eq!(english.name, "E-commerce Operations");
        assert_eq!(english.experts[0].label, "E-commerce Operations Specialist");
        assert_eq!(
            english.experts[0].label_en,
            "E-commerce Operations Specialist"
        );

        let value = serde_json::to_value(&response).unwrap();
        assert_eq!(
            value["experts"][0]["expertSlug"],
            "marketing-ecommerce-operator"
        );
        assert!(value["experts"][0]["expertAgentId"].is_string());
        assert_eq!(value["descriptionEn"], "Curated e-commerce operators.");
        assert_eq!(value["sortOrder"], 10);
    }
}

/// One expert persona row for the locale bulk-sync endpoint.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ExpertPersonaResponse {
    expert_slug: String,
    agent_id: String,
    locale: String,
    persona: String,
    content_sha256: String,
}

/// Serves both `/app` and `/backend` persona sync lists.
async fn list_expert_personas(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    query: Result<Query<ExpertCatalogListQuery>, axum::extract::rejection::QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<ExpertPersonaResponse>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let role_codes = context.viewer_role_codes.clone();
        let (tenant_id, organization_id) = scope_ids(context)?;
        let viewer = expert_viewer(
            state.expert_catalog_store.as_ref(),
            web_ctx.api_surface.clone(),
            role_codes,
            tenant_id,
            organization_id,
        )?;
        let visible_experts: std::collections::HashSet<String> = state
            .expert_catalog_store
            .experts(tenant_id, organization_id)
            .map_err(ApiProblem::from_kernel_error)?
            .into_iter()
            .filter(|expert| viewer.visible(&expert.allowed_role_codes))
            .map(|expert| expert.agent_id)
            .collect();
        let locale = normalize_catalog_locale(query.locale.as_deref());
        let items = state
            .expert_catalog_store
            .personas(tenant_id, organization_id, locale)
            .map_err(ApiProblem::from_kernel_error)?
            .into_iter()
            .filter(|persona| visible_experts.contains(&persona.expert_agent_id))
            .map(
                |persona: crate::expert_catalog::ExpertPersonaRecord| ExpertPersonaResponse {
                    expert_slug: persona.expert_slug,
                    agent_id: persona.expert_agent_id,
                    locale: persona.locale,
                    persona: persona.persona_text,
                    content_sha256: persona.content_sha256,
                },
            )
            .collect::<Vec<_>>();
        Ok(paginate(items, query.page, query.page_size))
    }
    .await;
    finish_api_json(&web_ctx, result)
}
