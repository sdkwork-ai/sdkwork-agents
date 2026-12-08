#![cfg(feature = "http-axum")]
//! Contract tests for the remote-transport device authority routes.
//!
//! `ds-harness-remote` registers a DSH device through the embedding
//! application's verified SDKWork IAM dual-token session and then rotates the
//! device pair without IAM. Production mounts those handlers behind the Web
//! Framework; these tests inject the same verified-session projection the
//! pipeline installs at the raw route boundary.

use axum::body::{to_bytes, Body};
use axum::http::header::CONTENT_TYPE;
use axum::http::{Request, StatusCode};
use axum::Extension;
use sdkwork_intelligence_agents_service::testing::test_web_context;
use sdkwork_intelligence_agents_service::{
    build_combined_routes, AgentHttpState, IamGatedPolicyProvider, InMemoryAgentAuditSink,
    InMemoryAgentRepository,
};
use sdkwork_web_core::{WebAuthMode, WebRequestContext, WebRequestPrincipal};
use serde_json::{json, Value};
use tower::ServiceExt;

/// The device authority lives on the app-api surface: the Web Framework
/// resolves the dual-token profile (and the credential-free refresh profile)
/// from that surface, and any other prefix classifies as an unclassified
/// surface the pipeline refuses before the handler runs.
const REGISTER_PATH: &str = "/app/v3/api/ai/devices/register";
const REFRESH_PATH: &str = "/app/v3/api/ai/devices/refresh";
const LIST_PATH: &str = "/app/v3/api/ai/devices";

fn delete_path(device_id: &str) -> String {
    format!("/app/v3/api/ai/devices/{device_id}")
}

fn test_state() -> AgentHttpState {
    AgentHttpState::new(
        InMemoryAgentRepository::new(),
        InMemoryAgentAuditSink::default(),
        IamGatedPolicyProvider::new("policy.agents.test.iam-gated"),
    )
}

/// The projection the Web Framework installs after verifying a dual-token IAM
/// session.
fn verified_session_context(user_id: &str) -> WebRequestContext {
    let mut context = test_web_context();
    context.auth_mode = WebAuthMode::DualToken;
    context.principal = Some(
        WebRequestPrincipal::builder()
            .tenant_id("100001")
            .organization_id(Some("0".to_owned()))
            .user_id(user_id)
            .session_id(Some(format!("session.{user_id}")))
            .app_id("sdkwork-agents")
            .build(),
    );
    context
}

/// A request the pipeline resolved without credentials (for example an
/// unclassified route that fell back to the public path).
fn anonymous_context() -> WebRequestContext {
    let mut context = test_web_context();
    context.auth_mode = WebAuthMode::Public;
    context.principal = None;
    context
}

fn app_with_context(state: AgentHttpState, context: WebRequestContext) -> axum::Router {
    build_combined_routes()
        .with_state(state)
        .layer(Extension(context))
}

/// Mirrors the plugin payload, including the descriptor fields this authority
/// does not store (`clientVersion`, `harnessVersion`).
fn register_body(device_id: &str, role: &str, identity_key: &str) -> Value {
    json!({
        "v": 1,
        "device": {
            "deviceId": device_id,
            "identityKey": identity_key,
            "role": role,
            "name": "Studio workstation",
            "platform": "windows",
            "clientVersion": "0.1.0",
            "harnessVersion": "0.1.0",
        }
    })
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

async fn register(
    app: &axum::Router,
    device_id: &str,
    role: &str,
    identity_key: &str,
) -> (StatusCode, Value) {
    send(
        app,
        "POST",
        REGISTER_PATH,
        Some(register_body(device_id, role, identity_key)),
    )
    .await
}

fn assert_dsh_error(body: &Value, code: &str, retryable: bool) {
    assert_eq!(code, body["error"]["code"].as_str().unwrap_or_default());
    assert!(!body["error"]["message"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
    assert_eq!(
        retryable,
        body["error"]["retryable"].as_bool().unwrap_or(true)
    );
}

#[tokio::test]
async fn a_verified_session_registers_a_device_and_gets_its_own_token_pair() {
    let app = app_with_context(test_state(), verified_session_context("user-1"));

    let (status, body) = register(&app, "device.host.1", "host", "u7Zq3l0jXb1kKk9wYy2m8Q").await;
    assert_eq!(StatusCode::OK, status);
    let access_token = body["accessToken"]
        .as_str()
        .expect("accessToken must be a string");
    let refresh_token = body["refreshToken"]
        .as_str()
        .expect("refreshToken must be a string");
    assert!(!access_token.is_empty());
    assert!(!refresh_token.is_empty());
    assert_ne!(access_token, refresh_token);
    assert!(body["accessTokenExpiresAt"].as_i64().unwrap_or(0) > 0);
    assert!(body["refreshTokenExpiresAt"].as_i64().unwrap_or(0) > 0);
    // The pair is the whole response: no SDKWork envelope wraps it.
    assert!(body.get("data").is_none());
    assert!(body.get("code").is_none());
}

#[tokio::test]
async fn a_registration_without_dual_tokens_is_unauthorized() {
    let app = app_with_context(test_state(), anonymous_context());

    let (status, body) = register(&app, "device.host.1", "host", "u7Zq3l0jXb1kKk9wYy2m8Q").await;
    assert_eq!(StatusCode::UNAUTHORIZED, status);
    assert_dsh_error(&body, "AUTH_INVALID", false);

    // A refresh token alone is also not an IAM session.
    let (refresh_status, refresh_body) = send(
        &app,
        "POST",
        REFRESH_PATH,
        Some(json!({"deviceId": "device.host.1", "refreshToken": "unknown"})),
    )
    .await;
    assert_eq!(StatusCode::UNAUTHORIZED, refresh_status);
    assert_dsh_error(&refresh_body, "AUTH_INVALID", false);
}

#[tokio::test]
async fn a_session_that_cannot_scope_a_device_is_unauthorized() {
    // The bootstrap sentinel user id is not a person, so the session cannot own
    // a device even though the token pair itself verified.
    let mut context = verified_session_context("0");
    if let Some(principal) = context.principal.as_mut() {
        principal.tenancy.tenant_id = String::new();
    }
    let app = app_with_context(test_state(), context);

    let (status, body) = register(&app, "device.host.1", "host", "u7Zq3l0jXb1kKk9wYy2m8Q").await;
    assert_eq!(StatusCode::UNAUTHORIZED, status);
    assert_dsh_error(&body, "AUTH_INVALID", false);
}

#[tokio::test]
async fn refreshing_rotates_the_device_pair_and_retires_the_old_token() {
    let app = app_with_context(test_state(), verified_session_context("user-1"));
    let (_, registered) = register(&app, "device.host.1", "host", "u7Zq3l0jXb1kKk9wYy2m8Q").await;
    let refresh_token = registered["refreshToken"]
        .as_str()
        .expect("refreshToken")
        .to_owned();

    let (status, rotated) = send(
        &app,
        "POST",
        REFRESH_PATH,
        Some(json!({"deviceId": "device.host.1", "refreshToken": refresh_token})),
    )
    .await;
    assert_eq!(StatusCode::OK, status);
    assert_ne!(
        registered["accessToken"], rotated["accessToken"],
        "rotation must issue a fresh access token"
    );
    assert_ne!(
        registered["refreshToken"], rotated["refreshToken"],
        "rotation must issue a fresh refresh token"
    );

    // A refresh token is single-use: replaying the redeemed one is a refusal.
    let (replay_status, replay_body) = send(
        &app,
        "POST",
        REFRESH_PATH,
        Some(json!({"deviceId": "device.host.1", "refreshToken": refresh_token})),
    )
    .await;
    assert_eq!(StatusCode::UNAUTHORIZED, replay_status);
    assert_dsh_error(&replay_body, "AUTH_INVALID", false);

    // An access token is not a refresh token, even when unexpired.
    let (access_status, access_body) = send(
        &app,
        "POST",
        REFRESH_PATH,
        Some(json!({
            "deviceId": "device.host.1",
            "refreshToken": rotated["accessToken"],
        })),
    )
    .await;
    assert_eq!(StatusCode::UNAUTHORIZED, access_status);
    assert_dsh_error(&access_body, "AUTH_INVALID", false);
}

#[tokio::test]
async fn listing_reports_only_the_callers_host_devices_without_identity_keys() {
    let state = test_state();
    let owner = app_with_context(state.clone(), verified_session_context("user-1"));
    let other = app_with_context(state, verified_session_context("user-2"));

    register(&owner, "device.host.1", "host", "ownerKeyAAAAAAAAAAAAAA").await;
    register(
        &owner,
        "device.client.1",
        "client",
        "ownerKeyBBBBBBBBBBBBBB",
    )
    .await;
    register(&other, "device.host.2", "host", "otherKeyAAAAAAAAAAAAAA").await;

    let (status, body) = send(&owner, "GET", LIST_PATH, None).await;
    assert_eq!(StatusCode::OK, status);
    let items = body["items"].as_array().expect("items must be an array");
    assert_eq!(
        vec!["device.host.1"],
        items
            .iter()
            .map(|item| item["deviceId"].as_str().unwrap_or_default())
            .collect::<Vec<_>>(),
        "only the caller's own Host devices are connectable peers"
    );
    let item = &items[0];
    assert_eq!("host", item["role"].as_str().unwrap_or_default());
    assert_eq!(
        "tenant:100001",
        item["membershipId"].as_str().unwrap_or_default()
    );
    assert!(item.get("identityKey").is_none());
    assert!(body["nextCursor"].is_null());
}

#[tokio::test]
async fn deleting_enforces_device_ownership() {
    let state = test_state();
    let owner = app_with_context(state.clone(), verified_session_context("user-1"));
    let other = app_with_context(state, verified_session_context("user-2"));

    register(&owner, "device.host.1", "host", "ownerKeyAAAAAAAAAAAAAA").await;
    register(&other, "device.host.2", "host", "otherKeyAAAAAAAAAAAAAA").await;

    // A device that belongs to somebody else reads as absent, so the endpoint
    // cannot be used to probe foreign device ids.
    let (foreign_status, foreign_body) =
        send(&owner, "DELETE", &delete_path("device.host.2"), None).await;
    assert_eq!(StatusCode::NOT_FOUND, foreign_status);
    assert_dsh_error(&foreign_body, "DEVICE_NOT_FOUND", false);

    let (status, body) = send(&owner, "DELETE", &delete_path("device.host.1"), None).await;
    assert_eq!(StatusCode::OK, status);
    assert_eq!("revoked", body["status"].as_str().unwrap_or_default());

    // A revoked device is no longer listed, and deleting it again reports the
    // revocation instead of pretending it never existed.
    let (_, listed) = send(&owner, "GET", LIST_PATH, None).await;
    assert!(listed["items"]
        .as_array()
        .expect("items")
        .iter()
        .all(|item| item["deviceId"] != "device.host.1"));
    let (repeated_status, repeated_body) =
        send(&owner, "DELETE", &delete_path("device.host.1"), None).await;
    assert_eq!(StatusCode::FORBIDDEN, repeated_status);
    assert_dsh_error(&repeated_body, "DEVICE_REVOKED", false);
}

#[tokio::test]
async fn an_invalid_descriptor_is_a_bad_request() {
    let app = app_with_context(test_state(), verified_session_context("user-1"));

    // An empty device id cannot be an identity.
    let (status, body) = send(
        &app,
        "POST",
        REGISTER_PATH,
        Some(json!({
            "v": 1,
            "device": {
                "deviceId": "",
                "identityKey": "u7Zq3l0jXb1kKk9wYy2m8Q",
                "role": "host",
                "name": "Studio workstation",
                "platform": "windows",
            }
        })),
    )
    .await;
    assert_eq!(StatusCode::BAD_REQUEST, status);
    assert_dsh_error(&body, "INVALID_MESSAGE", false);

    // An unknown descriptor version is refused rather than interpreted.
    let (version_status, version_body) = send(
        &app,
        "POST",
        REGISTER_PATH,
        Some(json!({
            "v": 2,
            "device": {
                "deviceId": "device.host.1",
                "identityKey": "u7Zq3l0jXb1kKk9wYy2m8Q",
                "role": "host",
                "name": "Studio workstation",
                "platform": "windows",
            }
        })),
    )
    .await;
    assert_eq!(StatusCode::BAD_REQUEST, version_status);
    assert_dsh_error(&version_body, "INVALID_MESSAGE", false);

    // An unknown role is a malformed descriptor, not a server error.
    let (role_status, role_body) = send(
        &app,
        "POST",
        REGISTER_PATH,
        Some(register_body(
            "device.host.1",
            "peer",
            "u7Zq3l0jXb1kKk9wYy2m8Q",
        )),
    )
    .await;
    assert_eq!(StatusCode::BAD_REQUEST, role_status);
    assert_dsh_error(&role_body, "INVALID_MESSAGE", false);
}

#[tokio::test]
async fn re_registering_a_device_with_another_identity_key_fails_closed() {
    let app = app_with_context(test_state(), verified_session_context("user-1"));
    register(&app, "device.host.1", "host", "u7Zq3l0jXb1kKk9wYy2m8Q").await;

    let (status, body) = register(&app, "device.host.1", "host", "anotherKeyAAAAAAAAAAAA").await;
    assert_eq!(StatusCode::CONFLICT, status);
    assert_dsh_error(&body, "PEER_IDENTITY_MISMATCH", false);
}

#[tokio::test]
async fn a_device_cannot_be_moved_to_another_person_by_re_registering_it() {
    let state = test_state();
    let owner = app_with_context(state.clone(), verified_session_context("user-1"));
    let intruder = app_with_context(state, verified_session_context("user-2"));
    register(&owner, "device.host.1", "host", "u7Zq3l0jXb1kKk9wYy2m8Q").await;

    let (status, body) =
        register(&intruder, "device.host.1", "host", "u7Zq3l0jXb1kKk9wYy2m8Q").await;
    assert_eq!(StatusCode::CONFLICT, status);
    assert_dsh_error(&body, "PEER_IDENTITY_MISMATCH", false);
}
