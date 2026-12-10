//! Backend administration surface for connected devices and client instances
//! (`/backend/v3/api/ai/devices` and `/backend/v3/api/ai/client_instances`).
//!
//! The application surface already exposes the caller's own Host devices and
//! the realtime hub tracks every connected instance. Administration needs the
//! wider view: every device of the tenant, including revoked ones, and every
//! known client instance with its online state so an operator can terminate a
//! session that no longer belongs to anyone.
//!
//! # Scope and multi-replica limits
//!
//! Both stores are process-local collections behind the state
//! ([`DeviceRegistry`] and [`crate::realtime::ClientInstanceStore`]). Every
//! replica therefore answers only for the devices registered on, and the
//! connections held by, that process. Listing and force-disconnect are correct
//! for a single-replica deployment; a multi-replica deployment needs a shared
//! device store and a shared presence store plus a cross-replica control bus,
//! neither of which exists in this pass. This is documented rather than
//! guessed: the endpoints never claim a device or instance is absent
//! cluster-wide — they report what this authority knows.
//!
//! # Tenant scope
//!
//! The tenant is always resolved from the verified request context. An explicit
//! `tenantId` filter is accepted as a target selector only when it equals the
//! authenticated tenant; a foreign tenant is refused rather than silently
//! ignored (the device authority is not a platform-scope control plane yet).
//!
//! # Secrets
//!
//! The administration views never publish `identityKey` or any token material:
//! only the registry's token digests are retained, and they are not part of the
//! response shapes below.

use axum::extract::rejection::{PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::response::Response;
use axum::routing::{delete, get, post};
use axum::{Extension, Router};
use sdkwork_agents_remote_transport::{DeviceRegistry, DeviceRole, SavedDevice};
use sdkwork_utils_rust::http_api::cursor_window_page_info;
use sdkwork_web_core::WebRequestContext;
use serde::{Deserialize, Serialize};

use crate::http::AgentHttpState;
use crate::list_cursors::{
    admin_list_scope_fingerprint, decode_admin_list_cursor, encode_admin_list_cursor,
    AdminListCursor,
};
use crate::realtime::{ClientInstanceRecord, Topic};
use crate::response::{finish_api_json, ApiProblem, ApiResult, PageData, PageInfo, ResourceData};

use super::context::AgentRequestContext;

const DEFAULT_LIST_LIMIT: i64 = 50;
const MAX_LIST_LIMIT: i64 = 200;
const DEVICE_CURSOR_KIND: &str = "admin.device";
const CLIENT_INSTANCE_CURSOR_KIND: &str = "admin.client_instance";

/// Query parameters of the administration device list.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AdminDeviceListQuery {
    /// Target tenant filter; must equal the authenticated tenant when present.
    #[serde(default, alias = "tenant_id")]
    tenant_id: Option<String>,
    /// `host` or `client`.
    #[serde(default)]
    role: Option<String>,
    /// Whether to list only revoked (`true`) or active (`false`) devices.
    #[serde(default)]
    revoked: Option<bool>,
    #[serde(default)]
    cursor: Option<String>,
    #[serde(default)]
    limit: Option<i64>,
}

/// One device as the administration surface reports it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AdminDeviceSummary {
    device_id: String,
    role: DeviceRole,
    name: String,
    platform: String,
    tenant_id: String,
    owner_user_id: String,
    revoked: bool,
    /// Epoch milliseconds; `null` for a device that never authenticated.
    last_seen_at: Option<i64>,
    membership_id: String,
}

/// Query parameters of the administration client-instance list.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AdminClientInstanceListQuery {
    /// Target tenant filter; must equal the authenticated tenant when present.
    #[serde(default, alias = "tenant_id")]
    tenant_id: Option<String>,
    #[serde(default, alias = "device_id")]
    device_id: Option<String>,
    /// Whether to report only online (`true`) or only offline (`false`)
    /// instances; omitted reports both.
    #[serde(default)]
    online: Option<bool>,
    #[serde(default)]
    cursor: Option<String>,
    #[serde(default)]
    limit: Option<i64>,
}

/// One realtime client instance as the administration surface reports it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AdminClientInstanceSummary {
    instance_id: String,
    tenant_id: String,
    user_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    device_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    role: Option<DeviceRole>,
    surface: crate::realtime::RealtimeSurface,
    transport: crate::realtime::RealtimeTransport,
    connection_id: String,
    /// Derived from the presence TTL at read time, never stored as a flag.
    online: bool,
    connected_at: i64,
    last_heartbeat_at: i64,
    subscriptions: Vec<String>,
}

/// Response of a terminal administration mutation.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AdminCommandStatus {
    status: &'static str,
}

/// Backend router fragment owned by device and client-instance administration.
pub(crate) fn routes() -> Router<AgentHttpState> {
    Router::new()
        .route("/backend/v3/api/ai/devices", get(backend_list_devices))
        .route(
            "/backend/v3/api/ai/devices/{deviceId}",
            get(backend_get_device),
        )
        .route(
            "/backend/v3/api/ai/devices/{deviceId}/revoke",
            post(backend_revoke_device),
        )
        .route(
            "/backend/v3/api/ai/client_instances",
            get(backend_list_client_instances),
        )
        .route(
            "/backend/v3/api/ai/client_instances/{instanceId}",
            delete(backend_delete_client_instance),
        )
}

async fn backend_list_devices(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    query: Result<Query<AdminDeviceListQuery>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AdminDeviceSummary>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let tenant_id = admin_tenant_scope(&context, query.tenant_id.as_deref())?;
        let role = parse_device_role(query.role.as_deref())?;
        let limit = normalize_list_limit(query.limit)?;
        let fingerprint = admin_list_scope_fingerprint(
            DEVICE_CURSOR_KIND,
            serde_json::json!({
                "tenantId": tenant_id.clone(),
                "role": role.map(device_role_code),
                "revoked": query.revoked,
            }),
        );
        let after = admin_cursor_after(query.cursor.as_deref(), DEVICE_CURSOR_KIND, &fingerprint)?;

        let mut devices: Vec<SavedDevice> = {
            let registry = lock_devices(&state);
            registry
                .list_all()
                .into_iter()
                .filter(|device| device.principal.tenant_id == tenant_id)
                .filter(|device| role.is_none_or(|role| device.descriptor.role == role))
                .filter(|device| {
                    query
                        .revoked
                        .is_none_or(|revoked| device.revoked == revoked)
                })
                .collect()
        };
        devices.sort_by(|left, right| left.descriptor.device_id.cmp(&right.descriptor.device_id));
        if let Some(after) = after.as_deref() {
            devices.retain(|device| device.descriptor.device_id.as_str() > after);
        }
        let items: Vec<AdminDeviceSummary> = devices.iter().map(admin_device_summary).collect();
        Ok(admin_page(
            items,
            limit,
            DEVICE_CURSOR_KIND,
            &fingerprint,
            |item: &AdminDeviceSummary| item.device_id.clone(),
        )?)
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_get_device(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    device_id: Result<Path<String>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AdminDeviceSummary>> = async {
        let Path(device_id) = device_id.map_err(ApiProblem::from_path_rejection)?;
        let tenant_id = admin_tenant_scope(&context, None)?;
        let device = admin_device(&state, &tenant_id, &device_id)?;
        Ok(ResourceData {
            item: admin_device_summary(&device),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_revoke_device(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    device_id: Result<Path<String>, PathRejection>,
) -> Response {
    let result: ApiResult<AdminCommandStatus> = async {
        let Path(device_id) = device_id.map_err(ApiProblem::from_path_rejection)?;
        let tenant_id = admin_tenant_scope(&context, None)?;
        // Ownership of a *tenant* device, not of the caller's own device: the
        // administration surface may revoke any device of its tenant. Reading
        // it first keeps an unknown id a 404 instead of a silent no-op.
        let _ = admin_device(&state, &tenant_id, &device_id)?;
        let mut registry = lock_devices(&state);
        registry
            .revoke(&device_id)
            .map_err(|error| ApiProblem::validation(error.to_string()))?;
        Ok(AdminCommandStatus { status: "revoked" })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_list_client_instances(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    query: Result<Query<AdminClientInstanceListQuery>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AdminClientInstanceSummary>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let tenant_id = admin_tenant_scope(&context, query.tenant_id.as_deref())?;
        let device_id = query
            .device_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let limit = normalize_list_limit(query.limit)?;
        let fingerprint = admin_list_scope_fingerprint(
            CLIENT_INSTANCE_CURSOR_KIND,
            serde_json::json!({
                "tenantId": tenant_id.clone(),
                "deviceId": device_id.clone(),
                "online": query.online,
            }),
        );
        let after = admin_cursor_after(
            query.cursor.as_deref(),
            CLIENT_INSTANCE_CURSOR_KIND,
            &fingerprint,
        )?;

        let runtime = state.realtime_runtime();
        let now_ms = runtime.hub().now_ms();
        let ttl_ms = runtime.instances().ttl_ms();
        let mut records: Vec<ClientInstanceRecord> = runtime
            .instances()
            .list_for_tenant(&tenant_id)
            .into_iter()
            .filter(|record| {
                device_id
                    .as_deref()
                    .is_none_or(|device_id| record.key.device_id == device_id)
            })
            .filter(|record| {
                query
                    .online
                    .is_none_or(|online| record.is_online(now_ms, ttl_ms) == online)
            })
            .collect();
        records.sort_by(|left, right| {
            client_instance_position(left).cmp(&client_instance_position(right))
        });
        if let Some(after) = after.as_deref() {
            records.retain(|record| client_instance_position(record).as_str() > after);
        }
        let items: Vec<AdminClientInstanceSummary> = records
            .iter()
            .map(|record| admin_client_instance_summary(record, now_ms, ttl_ms))
            .collect();
        Ok(admin_page(
            items,
            limit,
            CLIENT_INSTANCE_CURSOR_KIND,
            &fingerprint,
            |item: &AdminClientInstanceSummary| client_instance_summary_position(item),
        )?)
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_delete_client_instance(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<WebRequestContext>,
    instance_id: Result<Path<String>, PathRejection>,
) -> Response {
    let result: ApiResult<AdminCommandStatus> = async {
        let Path(instance_id) = instance_id.map_err(ApiProblem::from_path_rejection)?;
        let tenant_id = admin_tenant_scope(&context, None)?;
        let removed = state
            .realtime_runtime()
            .disconnect_instance(&tenant_id, instance_id.trim());
        if removed.is_empty() {
            return Err(ApiProblem::not_found("client instance not found"));
        }
        Ok(AdminCommandStatus {
            status: "disconnected",
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Resolves the administration tenant scope from the verified request context.
fn admin_tenant_scope(
    context: &AgentRequestContext,
    requested: Option<&str>,
) -> Result<String, ApiProblem> {
    let caller = context.tenant_id.trim();
    if caller.is_empty() {
        return Err(ApiProblem::forbidden(
            "the request context carries no tenant scope",
        ));
    }
    match requested.map(str::trim).filter(|value| !value.is_empty()) {
        Some(requested) if requested != caller => Err(ApiProblem::forbidden(
            "cross-tenant administration is not supported by this deployment",
        )),
        _ => Ok(caller.to_owned()),
    }
}

fn lock_devices(state: &AgentHttpState) -> std::sync::MutexGuard<'_, DeviceRegistry> {
    state
        .remote_devices
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// One device of the tenant, including a revoked one; a device of another
/// tenant reads as absent so the endpoint cannot probe foreign ids.
fn admin_device(
    state: &AgentHttpState,
    tenant_id: &str,
    device_id: &str,
) -> ApiResult<SavedDevice> {
    let registry = lock_devices(state);
    registry
        .find_including_revoked(device_id)
        .filter(|device| device.principal.tenant_id == tenant_id)
        .ok_or_else(|| ApiProblem::not_found("device not found"))
}

fn admin_device_summary(device: &SavedDevice) -> AdminDeviceSummary {
    AdminDeviceSummary {
        device_id: device.descriptor.device_id.clone(),
        role: device.descriptor.role,
        name: device.descriptor.name.clone(),
        platform: device.descriptor.platform.clone(),
        tenant_id: device.principal.tenant_id.clone(),
        owner_user_id: device.principal.user_id.clone(),
        revoked: device.revoked,
        last_seen_at: (device.last_seen_at > 0).then_some(device.last_seen_at),
        membership_id: device.principal.membership_id(),
    }
}

fn admin_client_instance_summary(
    record: &ClientInstanceRecord,
    now_ms: i64,
    ttl_ms: i64,
) -> AdminClientInstanceSummary {
    AdminClientInstanceSummary {
        instance_id: record.key.instance_id.clone(),
        tenant_id: record.key.tenant_id.clone(),
        user_id: record.key.user_id.clone(),
        device_id: (!record.key.device_id.is_empty()).then(|| record.key.device_id.clone()),
        role: record.role,
        surface: record.surface,
        transport: record.transport,
        connection_id: record.connection_id.as_str().to_owned(),
        online: record.is_online(now_ms, ttl_ms),
        connected_at: record.connected_at,
        last_heartbeat_at: record.last_heartbeat_at,
        subscriptions: record.subscriptions.iter().map(Topic::to_wire).collect(),
    }
}

/// Stable sort key of a client instance: the full composition key, so two
/// users' identically named instances paginate deterministically.
fn client_instance_position(record: &ClientInstanceRecord) -> String {
    client_instance_key_position(
        &record.key.tenant_id,
        &record.key.user_id,
        &record.key.device_id,
        &record.key.instance_id,
    )
}

fn client_instance_summary_position(item: &AdminClientInstanceSummary) -> String {
    client_instance_key_position(
        &item.tenant_id,
        &item.user_id,
        item.device_id.as_deref().unwrap_or_default(),
        &item.instance_id,
    )
}

/// The unit separator is not a legal identifier character, so it cannot make
/// two different keys encode to the same position string.
fn client_instance_key_position(
    tenant_id: &str,
    user_id: &str,
    device_id: &str,
    instance_id: &str,
) -> String {
    format!("{tenant_id}\u{1f}{user_id}\u{1f}{device_id}\u{1f}{instance_id}")
}

fn device_role_code(role: DeviceRole) -> &'static str {
    match role {
        DeviceRole::Host => "host",
        DeviceRole::Client => "client",
    }
}

fn parse_device_role(value: Option<&str>) -> ApiResult<Option<DeviceRole>> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok(None),
        Some(value) => match value.to_ascii_lowercase().as_str() {
            "host" => Ok(Some(DeviceRole::Host)),
            "client" => Ok(Some(DeviceRole::Client)),
            other => Err(ApiProblem::validation(format!(
                "role must be host or client: {other}"
            ))),
        },
    }
}

fn normalize_list_limit(value: Option<i64>) -> ApiResult<usize> {
    let limit = value.unwrap_or(DEFAULT_LIST_LIMIT);
    if limit <= 0 {
        return Err(ApiProblem::validation("limit must be a positive integer"));
    }
    Ok(limit.min(MAX_LIST_LIMIT) as usize)
}

fn admin_cursor_after(
    cursor: Option<&str>,
    kind: &str,
    fingerprint: &str,
) -> ApiResult<Option<String>> {
    let Some(cursor) = cursor.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let decoded = decode_admin_list_cursor(cursor, kind).map_err(ApiProblem::from_kernel_error)?;
    if decoded.scope_fingerprint != fingerprint {
        return Err(ApiProblem::validation(
            "cursor does not belong to this query scope",
        ));
    }
    Ok(Some(decoded.after))
}

fn admin_page<T>(
    mut items: Vec<T>,
    limit: usize,
    kind: &str,
    fingerprint: &str,
    position: impl Fn(&T) -> String,
) -> ApiResult<PageData<T>> {
    let has_more = items.len() > limit;
    items.truncate(limit);
    let next_cursor = if has_more {
        items
            .last()
            .map(|last| {
                encode_admin_list_cursor(
                    kind,
                    &AdminListCursor {
                        after: position(last),
                        scope_fingerprint: fingerprint.to_owned(),
                    },
                )
                .map_err(ApiProblem::from_kernel_error)
            })
            .transpose()?
    } else {
        None
    };
    let page_info: PageInfo = cursor_window_page_info(Some(limit), next_cursor, has_more);
    Ok(PageData { items, page_info })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::testing::test_web_context;
    use crate::{
        build_combined_routes, IamGatedPolicyProvider, InMemoryAgentAuditSink,
        InMemoryAgentRepository,
    };
    use axum::body::{to_bytes, Body};
    use axum::http::header::CONTENT_TYPE;
    use axum::http::{Request, StatusCode};
    use sdkwork_agents_remote_transport::{DeviceDescriptor, DevicePrincipal, RegistryLimits};
    use serde_json::{json, Value};
    use std::sync::{Arc, Mutex};
    use tower::ServiceExt;

    const TENANT: &str = "100001";
    const OTHER_TENANT: &str = "200002";

    fn context_for(tenant_id: &str) -> AgentRequestContext {
        AgentRequestContext::new(tenant_id, "30001")
            .with_organization_id("0")
            .with_subject_id("30001")
            .with_roles(["ai.agents.manage"])
    }

    fn router(state: AgentHttpState, context: AgentRequestContext) -> axum::Router {
        build_combined_routes()
            .with_state(state)
            .layer(Extension(context))
            .layer(Extension(test_web_context()))
    }

    fn test_state() -> AgentHttpState {
        AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            IamGatedPolicyProvider::new("policy.agents.test.iam-gated"),
        )
    }

    fn principal(tenant_id: &str, user_id: &str) -> DevicePrincipal {
        DevicePrincipal {
            tenant_id: tenant_id.to_owned(),
            organization_id: Some("0".to_owned()),
            user_id: user_id.to_owned(),
            session_id: None,
        }
    }

    fn descriptor(device_id: &str, role: DeviceRole, identity_key: &str) -> DeviceDescriptor {
        DeviceDescriptor {
            device_id: device_id.to_owned(),
            identity_key: identity_key.to_owned(),
            role,
            name: "Studio workstation".to_owned(),
            platform: "windows".to_owned(),
            client_version: Some("0.2.9".to_owned()),
            harness_version: None,
        }
    }

    /// A registry with two tenant devices (one revoked) and one foreign device.
    fn device_state() -> (AgentHttpState, Arc<Mutex<DeviceRegistry>>) {
        let mut registry = DeviceRegistry::new(RegistryLimits::default());
        registry
            .register(
                principal(TENANT, "user-1"),
                descriptor("device.host.1", DeviceRole::Host, "ownerKeyAAAAAAAAAAAAAA"),
            )
            .expect("host registration");
        registry
            .register(
                principal(TENANT, "user-2"),
                descriptor(
                    "device.client.1",
                    DeviceRole::Client,
                    "ownerKeyBBBBBBBBBBBBBB",
                ),
            )
            .expect("client registration");
        registry
            .register(
                principal(OTHER_TENANT, "user-3"),
                descriptor("device.host.9", DeviceRole::Host, "foreignKeyCCCCCCCCCCCC"),
            )
            .expect("foreign registration");
        registry.revoke("device.host.1").expect("revocation");
        let registry = Arc::new(Mutex::new(registry));
        (
            test_state().with_remote_device_registry(registry.clone()),
            registry,
        )
    }

    async fn send(
        app: &axum::Router,
        method: &str,
        uri: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut builder = Request::builder().method(method).uri(uri);
        let body = match body {
            Some(body) => {
                builder = builder.header(CONTENT_TYPE, "application/json");
                Body::from(body.to_string())
            }
            None => Body::empty(),
        };
        let response = app
            .clone()
            .oneshot(builder.body(body).expect("request should be built"))
            .await
            .expect("request should succeed");
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("response body should be readable");
        let value = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).expect("response body should be JSON")
        };
        (status, value)
    }

    #[tokio::test]
    async fn administration_lists_every_device_of_the_tenant_including_revoked_ones() {
        let (state, _registry) = device_state();
        let app = router(state, context_for(TENANT));

        let (status, body) = send(&app, "GET", "/backend/v3/api/ai/devices", None).await;
        assert_eq!(StatusCode::OK, status, "{body}");
        let items = body["data"]["items"]
            .as_array()
            .expect("device items must be an array");
        assert_eq!(
            2,
            items.len(),
            "only the tenant's devices are listed: {body}"
        );
        let ids: Vec<&str> = items
            .iter()
            .map(|item| item["deviceId"].as_str().unwrap_or_default())
            .collect();
        assert_eq!(vec!["device.client.1", "device.host.1"], ids);
        let revoked = items
            .iter()
            .find(|item| item["deviceId"] == "device.host.1")
            .expect("revoked device is listed");
        assert_eq!(true, revoked["revoked"].as_bool().unwrap_or(false));
        assert_eq!(TENANT, revoked["tenantId"].as_str().unwrap_or_default());
        assert_eq!(
            "user-1",
            revoked["ownerUserId"].as_str().unwrap_or_default()
        );
        assert_eq!("host", revoked["role"].as_str().unwrap_or_default());
        assert_eq!(
            "tenant:100001",
            revoked["membershipId"].as_str().unwrap_or_default()
        );
        assert!(revoked["lastSeenAt"].is_null());

        // The administration view never publishes identity material.
        let text = body.to_string();
        for secret in ["ownerKey", "foreignKey", "accessToken", "refreshToken"] {
            assert!(!text.contains(secret), "response leaked {secret}: {text}");
        }

        // Filters: role, revocation state.
        let (status, body) = send(
            &app,
            "GET",
            "/backend/v3/api/ai/devices?role=host&revoked=false",
            None,
        )
        .await;
        assert_eq!(StatusCode::OK, status, "{body}");
        assert_eq!(
            0,
            body["data"]["items"].as_array().expect("items").len(),
            "no active host device is left: {body}"
        );
        let (status, body) = send(
            &app,
            "GET",
            "/backend/v3/api/ai/devices?role=host&revoked=true",
            None,
        )
        .await;
        assert_eq!(StatusCode::OK, status, "{body}");
        assert_eq!(
            vec!["device.host.1"],
            body["data"]["items"]
                .as_array()
                .expect("items")
                .iter()
                .map(|item| item["deviceId"].as_str().unwrap_or_default())
                .collect::<Vec<_>>()
        );
    }

    #[tokio::test]
    async fn administration_device_list_paginates_with_scope_bound_cursors() {
        let (state, _registry) = device_state();
        let app = router(state, context_for(TENANT));

        let (status, first) = send(&app, "GET", "/backend/v3/api/ai/devices?limit=1", None).await;
        assert_eq!(StatusCode::OK, status, "{first}");
        assert_eq!(1, first["data"]["items"].as_array().expect("items").len());
        assert_eq!(
            true,
            first["data"]["pageInfo"]["hasMore"]
                .as_bool()
                .unwrap_or(false)
        );
        let cursor = first["data"]["pageInfo"]["nextCursor"]
            .as_str()
            .expect("next cursor")
            .to_owned();

        let (status, second) = send(
            &app,
            "GET",
            &format!("/backend/v3/api/ai/devices?limit=1&cursor={cursor}"),
            None,
        )
        .await;
        assert_eq!(StatusCode::OK, status, "{second}");
        assert_eq!(
            vec!["device.host.1"],
            second["data"]["items"]
                .as_array()
                .expect("items")
                .iter()
                .map(|item| item["deviceId"].as_str().unwrap_or_default())
                .collect::<Vec<_>>()
        );
        assert_eq!(
            false,
            second["data"]["pageInfo"]["hasMore"]
                .as_bool()
                .unwrap_or(true)
        );

        // The cursor is bound to the filter scope it was minted for.
        let (status, body) = send(
            &app,
            "GET",
            &format!("/backend/v3/api/ai/devices?limit=1&role=client&cursor={cursor}"),
            None,
        )
        .await;
        assert_eq!(StatusCode::BAD_REQUEST, status, "{body}");
    }

    #[tokio::test]
    async fn administration_reads_one_device_and_hides_a_foreign_tenant_device() {
        let (state, _registry) = device_state();
        let app = router(state, context_for(TENANT));

        let (status, body) = send(
            &app,
            "GET",
            "/backend/v3/api/ai/devices/device.host.1",
            None,
        )
        .await;
        assert_eq!(StatusCode::OK, status, "{body}");
        assert_eq!(
            "device.host.1",
            body["data"]["item"]["deviceId"]
                .as_str()
                .unwrap_or_default()
        );
        assert_eq!(
            true,
            body["data"]["item"]["revoked"].as_bool().unwrap_or(false)
        );

        let (status, body) = send(
            &app,
            "GET",
            "/backend/v3/api/ai/devices/device.unknown",
            None,
        )
        .await;
        assert_eq!(StatusCode::NOT_FOUND, status, "{body}");

        let (status, body) = send(
            &app,
            "GET",
            "/backend/v3/api/ai/devices/device.host.9",
            None,
        )
        .await;
        assert_eq!(
            StatusCode::NOT_FOUND,
            status,
            "a foreign tenant device must read as absent: {body}"
        );

        // A foreign tenant target selector is refused rather than ignored.
        let (status, body) = send(
            &app,
            "GET",
            &format!("/backend/v3/api/ai/devices?tenantId={OTHER_TENANT}"),
            None,
        )
        .await;
        assert_eq!(StatusCode::FORBIDDEN, status, "{body}");
    }

    #[tokio::test]
    async fn administration_revokes_any_device_of_its_tenant_idempotently() {
        let (state, registry) = device_state();
        let app = router(state, context_for(TENANT));

        let (status, body) = send(
            &app,
            "POST",
            "/backend/v3/api/ai/devices/device.client.1/revoke",
            None,
        )
        .await;
        assert_eq!(StatusCode::OK, status, "{body}");
        assert_eq!(
            "revoked",
            body["data"]["status"].as_str().unwrap_or_default()
        );
        assert!(
            registry
                .lock()
                .expect("registry")
                .find_including_revoked("device.client.1")
                .expect("device")
                .revoked
        );

        // Terminal: revoking again is a success, not a state error.
        let (status, body) = send(
            &app,
            "POST",
            "/backend/v3/api/ai/devices/device.client.1/revoke",
            None,
        )
        .await;
        assert_eq!(StatusCode::OK, status, "{body}");

        let (status, body) = send(
            &app,
            "POST",
            "/backend/v3/api/ai/devices/device.unknown/revoke",
            None,
        )
        .await;
        assert_eq!(StatusCode::NOT_FOUND, status, "{body}");

        let (status, body) = send(
            &app,
            "POST",
            "/backend/v3/api/ai/devices/device.host.9/revoke",
            None,
        )
        .await;
        assert_eq!(
            StatusCode::NOT_FOUND,
            status,
            "a foreign tenant device must not be revocable: {body}"
        );
        assert!(
            !registry
                .lock()
                .expect("registry")
                .find_including_revoked("device.host.9")
                .expect("device")
                .revoked
        );
    }

    fn instance_record(
        tenant_id: &str,
        user_id: &str,
        device_id: &str,
        instance_id: &str,
        connected_at: i64,
        last_heartbeat_at: i64,
    ) -> ClientInstanceRecord {
        ClientInstanceRecord {
            key: crate::realtime::ClientInstanceKey::new(
                tenant_id,
                user_id,
                device_id,
                instance_id,
            ),
            role: None,
            surface: crate::realtime::RealtimeSurface::Browser,
            transport: crate::realtime::RealtimeTransport::WebSocket,
            connection_id: crate::realtime::ConnectionId::new(format!("conn-{instance_id}")),
            connected_at,
            last_heartbeat_at,
            subscriptions: vec![Topic::user(user_id)],
        }
    }

    #[tokio::test]
    async fn administration_lists_client_instances_with_ttl_derived_online_state() {
        let state = test_state();
        let runtime = state.realtime_runtime().clone();
        let now = runtime.hub().now_ms();
        runtime.instances().register(instance_record(
            TENANT,
            "user-1",
            "device.host.1",
            "instance.1",
            now,
            now,
        ));
        // A record that fell outside the heartbeat TTL is reported offline but
        // stays visible to administration until the sweep removes it.
        runtime.instances().register(instance_record(
            TENANT,
            "user-2",
            "",
            "instance.2",
            now - 10 * 60 * 1_000,
            now - 10 * 60 * 1_000,
        ));
        runtime.instances().register(instance_record(
            OTHER_TENANT,
            "user-3",
            "",
            "instance.3",
            now,
            now,
        ));
        let app = router(state, context_for(TENANT));

        let (status, body) = send(&app, "GET", "/backend/v3/api/ai/client_instances", None).await;
        assert_eq!(StatusCode::OK, status, "{body}");
        let items = body["data"]["items"]
            .as_array()
            .expect("instance items must be an array");
        assert_eq!(2, items.len(), "only this tenant's instances: {body}");
        let online = items
            .iter()
            .find(|item| item["instanceId"] == "instance.1")
            .expect("online instance");
        assert_eq!(true, online["online"].as_bool().unwrap_or(false));
        assert_eq!(TENANT, online["tenantId"].as_str().unwrap_or_default());
        assert_eq!("user-1", online["userId"].as_str().unwrap_or_default());
        assert_eq!(
            "device.host.1",
            online["deviceId"].as_str().unwrap_or_default()
        );
        assert_eq!(
            "websocket",
            online["transport"].as_str().unwrap_or_default()
        );
        assert_eq!(
            vec!["user:user-1"],
            online["subscriptions"]
                .as_array()
                .expect("subscriptions")
                .iter()
                .map(|value| value.as_str().unwrap_or_default())
                .collect::<Vec<_>>()
        );
        let offline = items
            .iter()
            .find(|item| item["instanceId"] == "instance.2")
            .expect("offline instance");
        assert_eq!(false, offline["online"].as_bool().unwrap_or(true));

        // Online filter.
        let (status, body) = send(
            &app,
            "GET",
            "/backend/v3/api/ai/client_instances?online=false",
            None,
        )
        .await;
        assert_eq!(StatusCode::OK, status, "{body}");
        assert_eq!(
            vec!["instance.2"],
            body["data"]["items"]
                .as_array()
                .expect("items")
                .iter()
                .map(|item| item["instanceId"].as_str().unwrap_or_default())
                .collect::<Vec<_>>()
        );

        // Device filter.
        let (status, body) = send(
            &app,
            "GET",
            "/backend/v3/api/ai/client_instances?deviceId=device.host.1",
            None,
        )
        .await;
        assert_eq!(StatusCode::OK, status, "{body}");
        assert_eq!(
            vec!["instance.1"],
            body["data"]["items"]
                .as_array()
                .expect("items")
                .iter()
                .map(|item| item["instanceId"].as_str().unwrap_or_default())
                .collect::<Vec<_>>()
        );

        // A foreign tenant target selector is refused rather than ignored.
        let (status, body) = send(
            &app,
            "GET",
            &format!("/backend/v3/api/ai/client_instances?tenantId={OTHER_TENANT}"),
            None,
        )
        .await;
        assert_eq!(StatusCode::FORBIDDEN, status, "{body}");
    }

    #[tokio::test]
    async fn administration_force_disconnects_a_client_instance() {
        let state = test_state();
        let runtime = state.realtime_runtime().clone();
        let now = runtime.hub().now_ms();
        let connection = runtime
            .hub()
            .register(crate::realtime::ConnectionIdentity::user(
                TENANT,
                "user-1",
                "instance.1",
                crate::realtime::RealtimeSurface::Browser,
            ));
        let mut record = instance_record(TENANT, "user-1", "", "instance.1", now, now);
        record.connection_id = connection.connection_id.clone();
        runtime.instances().register(record.clone());
        runtime.instances().register(instance_record(
            OTHER_TENANT,
            "user-3",
            "",
            "instance.9",
            now,
            now,
        ));
        let app = router(state, context_for(TENANT));

        assert_eq!(1, runtime.hub().connection_count());
        let (status, body) = send(
            &app,
            "DELETE",
            "/backend/v3/api/ai/client_instances/instance.1",
            None,
        )
        .await;
        assert_eq!(StatusCode::OK, status, "{body}");
        assert_eq!(
            "disconnected",
            body["data"]["status"].as_str().unwrap_or_default()
        );
        assert_eq!(0, runtime.hub().connection_count(), "the socket must close");
        assert!(runtime.instances().get(&record.key).is_none());

        // Terminal: a second delete is a 404, and a foreign instance id is not
        // addressable from this tenant.
        let (status, body) = send(
            &app,
            "DELETE",
            "/backend/v3/api/ai/client_instances/instance.1",
            None,
        )
        .await;
        assert_eq!(StatusCode::NOT_FOUND, status, "{body}");
        let (status, body) = send(
            &app,
            "DELETE",
            "/backend/v3/api/ai/client_instances/instance.9",
            None,
        )
        .await;
        assert_eq!(StatusCode::NOT_FOUND, status, "{body}");
        assert!(runtime
            .instances()
            .get(&crate::realtime::ClientInstanceKey::new(
                OTHER_TENANT,
                "user-3",
                "",
                "instance.9"
            ))
            .is_some());
    }
}
