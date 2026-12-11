use axum::body::Body;
use axum::http::{Request, StatusCode};
use sdkwork_agents_contract::env_test_lock;
use sdkwork_iam_web_adapter::IamWebRequestContextResolver;
use sdkwork_intelligence_agents_service::{
    AgentHttpState, IamGatedPolicyProvider, InMemoryAgentAuditSink, InMemoryAgentRepository,
};
use sdkwork_routes_agents_backend_api::{
    backend_route_manifest, build_router, wrap_router_with_web_framework,
};
use sdkwork_web_core::{auth_token_jwt, encode_unsigned_test_jwt};
use serde_json::json;
use tower::util::ServiceExt;

const AGENTS_APP_ID: &str = "sdkwork-agents";
const DEFAULT_TENANT_ID: &str = "100001";
const DEFAULT_SESSION_ID: &str = "s-1";

fn test_state() -> AgentHttpState {
    AgentHttpState::new(
        InMemoryAgentRepository::new(),
        InMemoryAgentAuditSink::default(),
        IamGatedPolicyProvider::new("policy.agents.test.iam-gated"),
    )
}

fn test_app() -> axum::Router {
    wrap_router_with_web_framework(
        IamWebRequestContextResolver::new(None),
        backend_route_manifest(),
        build_router().with_state(test_state()),
    )
}

fn agents_auth_token_bearer(user_id: &str) -> String {
    format!(
        "Bearer {}",
        auth_token_jwt(
            DEFAULT_TENANT_ID,
            user_id,
            DEFAULT_SESSION_ID,
            AGENTS_APP_ID
        )
    )
}

fn agents_access_token(user_id: &str) -> String {
    encode_unsigned_test_jwt(json!({
        "token_type": "access",
        "tenant_id": DEFAULT_TENANT_ID,
        "user_id": user_id,
        "session_id": DEFAULT_SESSION_ID,
        "app_id": AGENTS_APP_ID,
        "environment": "dev",
        "deployment_mode": "saas",
        "login_scope": "TENANT",
        // token-claims-gate: legacy-fixture — constructs a pre-slimming credential so this
        // test can assert the claim is no longer an authorization source.
        "permission_scope": ["ai.agents.manage"]
    }))
}

/// Access token carrying only the read capability: the backend usage surface
/// declares `x-sdkwork-permission: ai.agents.read`, so reading usage must not
/// require the management permission.
fn agents_read_access_token(user_id: &str) -> String {
    encode_unsigned_test_jwt(json!({
        "token_type": "access",
        "tenant_id": DEFAULT_TENANT_ID,
        "user_id": user_id,
        "session_id": DEFAULT_SESSION_ID,
        "app_id": AGENTS_APP_ID,
        "environment": "dev",
        "deployment_mode": "saas",
        "login_scope": "TENANT",
        "permission_scope": ["ai.agents.read"]
    }))
}

async fn backend_read_response(uri: &str) -> (StatusCode, String) {
    let app = test_app();
    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(uri)
                .header("Authorization", agents_auth_token_bearer("30001"))
                .header("Access-Token", agents_read_access_token("30001"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    (status, String::from_utf8_lossy(&body).into_owned())
}

#[test]
fn backend_usage_routes_are_served_with_agents_read_permission() {
    let _guard = env_test_lock();
    std::env::set_var("SDKWORK_ENV", "dev");
    std::env::set_var("SDKWORK_IAM_ALLOW_DEV_AUTH_FALLBACK", "true");
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        for uri in [
            "/backend/v3/api/ai/usage/summary",
            "/backend/v3/api/ai/usage/records",
        ] {
            let (status, body) = backend_read_response(uri).await;
            assert_eq!(status, StatusCode::OK, "{uri}: {body}");
            assert!(
                body.contains("\"data\""),
                "{uri} must answer the SdkWorkApiResponse envelope: {body}"
            );
        }

        // The member/application dimensions are accepted, and `group_by`
        // produces grouped totals (an empty repository answers with an empty
        // array rather than inventing attribution).
        let (status, body) =
            backend_read_response("/backend/v3/api/ai/usage/summary?group_by=application").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert!(body.contains("\"groups\":[]"), "{body}");

        // A department filter is rejected: no durable department attribution
        // exists, and returning a tenant total would fabricate one.
        let (status, body) = backend_read_response(
            "/backend/v3/api/ai/usage/summary?department_id=dept.engineering",
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert!(body.contains("department"), "{body}");

        // An unknown grouping dimension is a validation error.
        let (status, body) =
            backend_read_response("/backend/v3/api/ai/usage/summary?group_by=tenant").await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert!(body.contains("group_by"), "{body}");
    });
}

#[test]
fn backend_expert_catalog_routes_are_served_to_administration_reads() {
    let _guard = env_test_lock();
    std::env::set_var("SDKWORK_ENV", "dev");
    std::env::set_var("SDKWORK_IAM_ALLOW_DEV_AUTH_FALLBACK", "true");
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        // The in-memory state carries an empty catalog, so list endpoints answer
        // an empty page. What this proves is that the routes exist on the
        // backend surface and are authorized by the agent read permission the
        // route manifest declares (a missing permission would be a 403 here).
        for uri in [
            "/backend/v3/api/ai/expert_divisions",
            "/backend/v3/api/ai/experts",
            "/backend/v3/api/ai/expert_teams",
            "/backend/v3/api/ai/expert_personas",
            "/backend/v3/api/ai/expert_collections",
            "/backend/v3/api/experts/featured_shelves?scope=expert",
        ] {
            let (status, body) = backend_read_response(uri).await;
            assert_eq!(status, StatusCode::OK, "{uri}: {body}");
            assert!(body.contains("\"data\""), "{uri}: {body}");
            assert!(body.contains("\"items\""), "{uri}: {body}");
        }

        // Detail reads reach the handler and report the catalog miss honestly.
        for uri in [
            "/backend/v3/api/ai/experts/not-a-real-expert",
            "/backend/v3/api/ai/expert_teams/team-not-a-real-team",
        ] {
            let (status, body) = backend_read_response(uri).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{uri}: {body}");
            assert!(body.contains("40401"), "{uri}: {body}");
        }
    });
}

#[tokio::test]
async fn backend_router_web_framework_rejects_unauthenticated_requests() {
    let app = test_app();

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/backend/v3/api/ai/agents?tenant_id=100001")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[test]
fn backend_router_web_framework_accepts_dev_jwt_dual_tokens() {
    let _guard = env_test_lock();
    std::env::set_var("SDKWORK_ENV", "dev");
    std::env::set_var("SDKWORK_IAM_ALLOW_DEV_AUTH_FALLBACK", "true");
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let app = test_app();
        let response = app
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/backend/v3/api/ai/agents?tenant_id=100001")
                    .header("Authorization", agents_auth_token_bearer("30001"))
                    .header("Access-Token", agents_access_token("30001"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_ne!(response.status(), StatusCode::UNAUTHORIZED);
    });
}

/// The hand-declared administration routes are mounted on the backend surface
/// and reach their handlers. The manifest permission gate itself is exercised
/// by `backend_administration_manifest_policy_refuses_a_read_only_mutation`
/// below, because the development web-framework runtime installed here allows
/// all requests and leaves authorization to the composed deployment / service
/// layer.
#[test]
fn backend_administration_routes_are_served_by_the_backend_router() {
    let _guard = env_test_lock();
    std::env::set_var("SDKWORK_ENV", "dev");
    std::env::set_var("SDKWORK_IAM_ALLOW_DEV_AUTH_FALLBACK", "true");
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        async fn send(
            method: &str,
            uri: &str,
            access_token: String,
            body: Option<serde_json::Value>,
        ) -> (StatusCode, String) {
            let app = test_app();
            let mut builder = Request::builder()
                .method(method)
                .uri(uri)
                .header("Authorization", agents_auth_token_bearer("30001"))
                .header("Access-Token", access_token);
            if body.is_some() {
                builder = builder.header("content-type", "application/json");
            }
            let response = app
                .oneshot(
                    builder
                        .body(body.map_or_else(Body::empty, |value| Body::from(value.to_string())))
                        .unwrap(),
                )
                .await
                .unwrap();
            let status = response.status();
            let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap();
            (status, String::from_utf8_lossy(&bytes).into_owned())
        }

        // Reads pass with the read capability alone.
        for uri in [
            "/backend/v3/api/ai/devices",
            "/backend/v3/api/ai/client_instances",
        ] {
            let (status, body) = send("GET", uri, agents_read_access_token("30001"), None).await;
            assert_eq!(StatusCode::OK, status, "{uri}: {body}");
            assert!(body.contains("\"items\""), "{uri}: {body}");
        }

        // An unknown target is the handler's 404/400, not a routing miss.
        let (status, body) = send(
            "DELETE",
            "/backend/v3/api/ai/agents/agent.missing",
            agents_access_token("30001"),
            None,
        )
        .await;
        assert_eq!(StatusCode::NOT_FOUND, status, "{body}");
        let (status, body) = send(
            "POST",
            "/backend/v3/api/ai/devices/device.missing/revoke",
            agents_access_token("30001"),
            None,
        )
        .await;
        assert_eq!(StatusCode::NOT_FOUND, status, "{body}");
        let (status, body) = send(
            "DELETE",
            "/backend/v3/api/ai/client_instances/instance.missing",
            agents_access_token("30001"),
            None,
        )
        .await;
        assert_eq!(StatusCode::NOT_FOUND, status, "{body}");
        // An empty id list is the tenant-wide mode, which only accepts the
        // active/disabled pair; `deleted` stays explicit-ids-only.
        let (status, body) = send(
            "POST",
            "/backend/v3/api/ai/agents/bulk_status",
            agents_access_token("30001"),
            Some(serde_json::json!({"agentIds": [], "targetStatus": "deleted"})),
        )
        .await;
        assert_eq!(StatusCode::BAD_REQUEST, status, "{body}");

        // The agent mutations still pass the service-layer IAM gate: a
        // read-only caller is refused even though this test runtime's
        // manifest authorization is allow-all.
        let (status, body) = send(
            "DELETE",
            "/backend/v3/api/ai/agents/agent.missing",
            agents_read_access_token("30001"),
            None,
        )
        .await;
        assert_eq!(StatusCode::FORBIDDEN, status, "{body}");
        let (status, body) = send(
            "POST",
            "/backend/v3/api/ai/agents/bulk_status",
            agents_read_access_token("30001"),
            Some(serde_json::json!({"agentIds": ["agent.missing"], "targetStatus": "active"})),
        )
        .await;
        assert_eq!(StatusCode::OK, status, "{body}");
        assert_eq!(1, body.matches("\"failed\":1").count(), "{body}");
    });
}

/// Pins the production manifest gate for the administration routes: reads are
/// satisfied by `ai.agents.read`, mutations require `ai.agents.manage`, and a
/// read-only scope is refused a mutation before any handler runs.
#[test]
fn backend_administration_manifest_policy_refuses_a_read_only_mutation() {
    use sdkwork_web_core::{
        AuthorizationPolicy, ManifestAuthorizationPolicy, ServerRequestId, WebApiSurface,
        WebAuthMode, WebRequestContext, WebRequestPrincipal, WebTransportFacts,
    };

    fn context(method: &str, path: &str, permissions: &[&str]) -> WebRequestContext {
        WebRequestContext {
            request_id: ServerRequestId("req-admin-manifest".to_owned()),
            api_surface: WebApiSurface::BackendApi,
            auth_mode: WebAuthMode::DualToken,
            principal: Some(
                WebRequestPrincipal::builder()
                    .tenant_id(DEFAULT_TENANT_ID)
                    .organization_id(Some("0".to_owned()))
                    .user_id("30001")
                    .session_id(Some(DEFAULT_SESSION_ID.to_owned()))
                    .app_id(AGENTS_APP_ID)
                    .permission_scope(permissions.iter().map(|value| value.to_string()).collect())
                    .build(),
            ),
            transport: WebTransportFacts {
                path: path.to_owned(),
                method: method.to_owned(),
                auth_token_present: true,
                access_token_present: true,
                api_key_present: false,
                ingress_token_present: false,
                oauth_bearer_present: false,
                agent_token_present: false,
            },
            locale: None,
            client_kind: None,
            operation: None,
            trace_id: None,
            idempotency_key: None,
        }
    }

    let policy = ManifestAuthorizationPolicy::new(backend_route_manifest());
    let read = ["ai.agents.read"];
    let manage = ["ai.agents.manage"];

    for path in [
        "/backend/v3/api/ai/devices",
        "/backend/v3/api/ai/devices/device.host.1",
        "/backend/v3/api/ai/client_instances",
    ] {
        policy
            .authorize(&context("GET", path, &read), None)
            .unwrap_or_else(|error| panic!("GET {path} must accept ai.agents.read: {error}"));
    }

    for (method, path) in [
        ("DELETE", "/backend/v3/api/ai/agents/agent.1"),
        ("POST", "/backend/v3/api/ai/agents/bulk_status"),
        ("POST", "/backend/v3/api/ai/devices/device.host.1/revoke"),
        ("DELETE", "/backend/v3/api/ai/client_instances/instance.1"),
    ] {
        let error = policy
            .authorize(&context(method, path, &read), None)
            .expect_err(&format!("{method} {path} must refuse a read-only scope"));
        assert!(
            error.message.contains("ai.agents.manage"),
            "{method} {path}: {error}"
        );
        policy
            .authorize(&context(method, path, &manage), None)
            .unwrap_or_else(|error| {
                panic!("{method} {path} must accept ai.agents.manage: {error}")
            });
    }
}
