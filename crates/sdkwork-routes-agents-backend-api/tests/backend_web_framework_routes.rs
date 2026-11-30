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
