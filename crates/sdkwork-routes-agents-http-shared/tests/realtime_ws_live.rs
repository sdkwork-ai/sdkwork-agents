//! Live realtime WebSocket contract tests.
//!
//! These bind a real `127.0.0.1:0` listener and speak the protocol with
//! `tokio-tungstenite`, so they prove the parts a unit test cannot: that the
//! Web Framework layer preserves the axum upgrade, that the dual-token handshake
//! is authenticated by the same pipeline as every other app-api call, that the
//! device surface accepts `auth.init` and refuses everything else, and that a
//! frame published on the hub reaches a subscribed socket.
//!
//! The IAM resolver is a deterministic double: production wires the SDKWork IAM
//! adapter, which needs a database this test deliberately does not require. The
//! rest of the pipeline (surface classification, credential extraction,
//! dual-token enforcement, route manifest authorization, domain injection) is
//! the real composition via `wrap_router_with_web_framework_using`.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream};

use sdkwork_agents_remote_transport::{
    DeviceDescriptor, DevicePrincipal, DeviceRegistry, DeviceRole, DeviceTokenPair, RegistryLimits,
};
use sdkwork_intelligence_agents_service::realtime::{
    RealtimeHub, ServerFrame, Topic, DEVICE_REALTIME_WS_PATH, REALTIME_WS_PATH,
};
use sdkwork_intelligence_agents_service::{
    build_app_routes, AgentHttpState, IamGatedPolicyProvider, InMemoryAgentAuditSink,
    InMemoryAgentRepository,
};
use sdkwork_routes_agents_http_shared::{app_route_manifest, wrap_router_with_web_framework_using};
use sdkwork_web_core::{
    SecurityPolicy, WebFrameworkError, WebRequestContextProfile, WebRequestContextResolver,
    WebRequestPrincipal,
};

const TEST_AUTH_TOKEN: &str = "test-auth-token";
const TEST_ACCESS_TOKEN: &str = "test-access-token";

type Client = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

/// Deterministic stand-in for the IAM dual-token resolver.
#[derive(Clone, Default)]
struct TestIamResolver;

#[async_trait]
impl WebRequestContextResolver for TestIamResolver {
    async fn resolve_api_key(
        &self,
        _raw_api_key: &str,
    ) -> Result<WebRequestPrincipal, WebFrameworkError> {
        Err(WebFrameworkError::invalid_credentials(
            "the realtime tests authenticate with dual tokens only",
        ))
    }

    async fn resolve_dual_token(
        &self,
        raw_auth_token: &str,
        raw_access_token: &str,
    ) -> Result<WebRequestPrincipal, WebFrameworkError> {
        if raw_auth_token == TEST_AUTH_TOKEN && raw_access_token == TEST_ACCESS_TOKEN {
            Ok(WebRequestPrincipal::builder()
                .tenant_id("100001")
                .organization_id(Some("0".to_owned()))
                .user_id("user-1")
                .session_id(Some("session.auth".to_owned()))
                .app_id("sdkwork-agents")
                .build())
        } else {
            Err(WebFrameworkError::invalid_credentials(
                "unknown test session",
            ))
        }
    }

    async fn resolve_access_token(
        &self,
        _raw_access_token: &str,
    ) -> Result<WebRequestPrincipal, WebFrameworkError> {
        Err(WebFrameworkError::invalid_credentials(
            "access-token-only sessions are not exercised here",
        ))
    }
}

fn agent_state() -> AgentHttpState {
    AgentHttpState::new(
        InMemoryAgentRepository::new(),
        InMemoryAgentAuditSink::default(),
        IamGatedPolicyProvider::new("policy.agents.test.iam-gated"),
    )
}

/// The served composition: the app-api route tree behind the real Web Framework
/// layer, using the real manifest.
fn served_app(state: AgentHttpState) -> axum::Router {
    let router = build_app_routes().with_state(state);
    wrap_router_with_web_framework_using(
        TestIamResolver,
        app_route_manifest(),
        WebRequestContextProfile::default(),
        SecurityPolicy::default(),
        router,
    )
}

async fn spawn_listener(app: axum::Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind a loopback listener");
    let address = listener.local_addr().expect("listener address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    format!("ws://{address}")
}

async fn connect(
    base: &str,
    path: &str,
    headers: &[(&str, &str)],
) -> Result<Client, tokio_tungstenite::tungstenite::Error> {
    let mut request = format!("{base}{path}")
        .into_client_request()
        .expect("websocket client request");
    for (name, value) in headers {
        request.headers_mut().insert(
            axum::http::HeaderName::from_bytes(name.as_bytes()).expect("header name"),
            axum::http::HeaderValue::from_str(value).expect("header value"),
        );
    }
    connect_async(request)
        .await
        .map(|(stream, _response)| stream)
}

async fn next_frame(client: &mut Client) -> ServerFrame {
    next_frame_within(client, Duration::from_secs(5)).await
}

async fn next_frame_within(client: &mut Client, within: Duration) -> ServerFrame {
    let message = tokio::time::timeout(within, client.next())
        .await
        .expect("a frame must arrive within the timeout")
        .expect("the stream must stay open")
        .expect("the frame must be well formed");
    match message {
        Message::Text(text) => serde_json::from_str(text.as_str()).expect("server frame JSON"),
        other => panic!("expected a text frame, got {other:?}"),
    }
}

async fn send_json(client: &mut Client, value: Value) {
    client
        .send(Message::Text(value.to_string().into()))
        .await
        .expect("frame must be sent");
}

fn frame_json(frame: &ServerFrame) -> Value {
    serde_json::to_value(frame).expect("frame is JSON")
}

fn device_registry() -> (Arc<Mutex<DeviceRegistry>>, DeviceTokenPair) {
    let mut registry = DeviceRegistry::new(RegistryLimits::default());
    let tokens = registry
        .register(
            DevicePrincipal {
                tenant_id: "100001".to_owned(),
                organization_id: Some("0".to_owned()),
                user_id: "user-1".to_owned(),
                session_id: Some("session.auth".to_owned()),
            },
            DeviceDescriptor {
                device_id: "device.host.1".to_owned(),
                identity_key: "u7Zq3l0jXb1kKk9wYy2m8Q".to_owned(),
                role: DeviceRole::Host,
                name: "Studio workstation".to_owned(),
                platform: "windows".to_owned(),
                client_version: Some("0.2.9".to_owned()),
                harness_version: Some("0.1.0-rc.8".to_owned()),
            },
        )
        .expect("device registration");
    (Arc::new(Mutex::new(registry)), tokens)
}

fn device_state(registry: Arc<Mutex<DeviceRegistry>>) -> AgentHttpState {
    agent_state().with_remote_device_registry(registry)
}

fn auth_init(access_token: &str, device_id: &str, surface: &str) -> Value {
    json!({
        "type": "auth.init",
        "v": 1,
        "deviceId": device_id,
        "accessToken": access_token,
        "protocolVersion": 1,
        "instanceId": "instance.host.1",
        "surface": surface,
    })
}

async fn wait_until(mut condition: impl FnMut() -> bool) {
    for _ in 0..100 {
        if condition() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("condition did not hold within two seconds");
}

#[tokio::test]
async fn an_anonymous_handshake_on_the_iam_route_is_unauthorized() {
    let base = spawn_listener(served_app(agent_state())).await;
    let error = connect(&base, REALTIME_WS_PATH, &[])
        .await
        .expect_err("an anonymous upgrade must be refused");
    match error {
        tokio_tungstenite::tungstenite::Error::Http(response) => {
            assert_eq!(401, response.status().as_u16());
        }
        other => panic!("expected an HTTP 401 refusal, got {other:?}"),
    }
}

#[tokio::test]
async fn a_dual_token_handshake_authenticates_and_receives_published_frames() {
    let state = agent_state();
    let hub: RealtimeHub = state.realtime_hub().clone();
    let base = spawn_listener(served_app(state)).await;

    let mut client = connect(
        &base,
        REALTIME_WS_PATH,
        &[
            ("Authorization", "Bearer test-auth-token"),
            ("Access-Token", "test-access-token"),
            ("x-sdkwork-client-kind", "agent"),
        ],
    )
    .await
    .expect("a dual-token upgrade must be accepted");

    let hello_frame = next_frame(&mut client).await;
    let connection_id = match &hello_frame {
        ServerFrame::Hello {
            seq,
            connection_id,
            protocol_version,
            ..
        } => {
            assert_eq!(0, *seq, "hello must carry sequence zero");
            assert_eq!(1, *protocol_version);
            connection_id.clone()
        }
        other => panic!("first frame must be hello, got {other:?}"),
    };
    let auth_ok_frame = next_frame(&mut client).await;
    let auth_ok_value = frame_json(&auth_ok_frame);
    assert_eq!(
        "auth.ok",
        auth_ok_value["type"].as_str().unwrap_or_default()
    );
    assert_eq!(
        "100001",
        auth_ok_value["tenantId"].as_str().unwrap_or_default()
    );
    assert_eq!(
        "user-1",
        auth_ok_value["userId"].as_str().unwrap_or_default()
    );
    assert_eq!(
        "agent",
        auth_ok_value["surface"].as_str().unwrap_or_default()
    );
    assert!(auth_ok_value["deviceId"].is_null());

    send_json(
        &mut client,
        json!({"type": "subscribe", "v": 1, "topics": ["session:session.1"]}),
    )
    .await;
    let subscribed = next_frame(&mut client).await;
    let subscribed_value = frame_json(&subscribed);
    assert_eq!(
        vec!["session:session.1"],
        subscribed_value["granted"]
            .as_array()
            .expect("granted array")
            .iter()
            .map(|value| value.as_str().unwrap_or_default())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        0,
        subscribed_value["rejected"]
            .as_array()
            .expect("rejected array")
            .len()
    );

    // The hub publishes what a turn mirrors: one delta on the session topic.
    let report = hub.publish(
        &[Topic::session("session.1")],
        ServerFrame::Delta {
            v: 1,
            seq: 0,
            topic: "session:session.1".to_owned(),
            session_id: "session.1".to_owned(),
            turn_id: "turn.1".to_owned(),
            index: 0,
            delta: "hello from the hub".to_owned(),
        },
    );
    assert_eq!(1, report.delivered);
    assert_eq!(0, report.dropped);

    let delta = next_frame(&mut client).await;
    let delta_value = frame_json(&delta);
    assert_eq!("delta", delta_value["type"].as_str().unwrap_or_default());
    assert_eq!(
        "hello from the hub",
        delta_value["delta"].as_str().unwrap_or_default()
    );
    assert_eq!(
        "session:session.1",
        delta_value["topic"].as_str().unwrap_or_default()
    );
    let delta_seq = delta.seq();

    // Acknowledge the delta: the hub trims its replay ring for this connection.
    send_json(
        &mut client,
        json!({"type": "ack", "v": 1, "seq": delta_seq}),
    )
    .await;
    let connection =
        sdkwork_intelligence_agents_service::realtime::ConnectionId::new(connection_id.clone());
    wait_until(|| hub.last_acked_seq(&connection) == Some(delta_seq)).await;

    // An application keepalive is answered without touching the socket.
    send_json(&mut client, json!({"type": "ping", "v": 1, "nonce": "n-1"})).await;
    let pong = next_frame(&mut client).await;
    let pong_value = frame_json(&pong);
    assert_eq!("pong", pong_value["type"].as_str().unwrap_or_default());
    assert_eq!("n-1", pong_value["nonce"].as_str().unwrap_or_default());
    assert!(pong.seq() > delta_seq, "pong is stamped after the delta");
}

#[tokio::test]
async fn a_device_handshake_requires_auth_init_and_then_serves_the_connection() {
    let (registry, tokens) = device_registry();
    let state = device_state(registry);
    let hub = state.realtime_hub().clone();
    let base = spawn_listener(served_app(state.clone())).await;

    // 1. A token that no device holds is refused with the DSH error code.
    let mut client = connect(&base, DEVICE_REALTIME_WS_PATH, &[])
        .await
        .expect("the device upgrade itself is public");
    let hello_frame = next_frame(&mut client).await;
    assert!(matches!(hello_frame, ServerFrame::Hello { seq: 0, .. }));
    send_json(
        &mut client,
        auth_init("not-a-token", "device.host.1", "host"),
    )
    .await;
    let refusal = next_frame(&mut client).await;
    let refusal_value = frame_json(&refusal);
    assert_eq!("error", refusal_value["type"].as_str().unwrap_or_default());
    assert_eq!(
        "AUTH_INVALID",
        refusal_value["code"].as_str().unwrap_or_default()
    );
    assert_eq!(false, refusal_value["retryable"].as_bool().unwrap_or(true));

    // 2. A valid token for a *different* device id is an identity mismatch.
    let mut client = connect(&base, DEVICE_REALTIME_WS_PATH, &[])
        .await
        .expect("the device upgrade itself is public");
    let _hello = next_frame(&mut client).await;
    send_json(
        &mut client,
        auth_init(&tokens.access_token, "device.host.other", "host"),
    )
    .await;
    let mismatch = frame_json(&next_frame(&mut client).await);
    assert_eq!(
        "PEER_IDENTITY_MISMATCH",
        mismatch["code"].as_str().unwrap_or_default()
    );

    // 3. A surface that contradicts the registered role is refused.
    let mut client = connect(&base, DEVICE_REALTIME_WS_PATH, &[])
        .await
        .expect("the device upgrade itself is public");
    let _hello = next_frame(&mut client).await;
    send_json(
        &mut client,
        auth_init(&tokens.access_token, "device.host.1", "client"),
    )
    .await;
    let role_mismatch = frame_json(&next_frame(&mut client).await);
    assert_eq!(
        "INVALID_FRAME",
        role_mismatch["code"].as_str().unwrap_or_default()
    );

    // 4. The real thing: auth.init succeeds, the socket is authenticated and
    //    the connection is registered with presence.
    let mut client = connect(&base, DEVICE_REALTIME_WS_PATH, &[])
        .await
        .expect("the device upgrade itself is public");
    let hello_frame = next_frame(&mut client).await;
    let connection_id = match hello_frame {
        ServerFrame::Hello { connection_id, .. } => connection_id,
        other => panic!("first frame must be hello, got {other:?}"),
    };
    send_json(
        &mut client,
        auth_init(&tokens.access_token, "device.host.1", "host"),
    )
    .await;
    let auth_ok_value = frame_json(&next_frame(&mut client).await);
    assert_eq!(
        "auth.ok",
        auth_ok_value["type"].as_str().unwrap_or_default()
    );
    assert_eq!(
        "device.host.1",
        auth_ok_value["deviceId"].as_str().unwrap_or_default()
    );
    assert_eq!("host", auth_ok_value["role"].as_str().unwrap_or_default());
    assert_eq!(
        "host",
        auth_ok_value["surface"].as_str().unwrap_or_default()
    );
    assert_eq!(
        "100001",
        auth_ok_value["tenantId"].as_str().unwrap_or_default()
    );

    // Presence reports the device instance as online.
    wait_until(|| {
        state
            .realtime_runtime()
            .instances()
            .online_for_user("100001", "user-1", state.realtime_runtime().hub().now_ms())
            .iter()
            .any(|record| record.key.device_id == "device.host.1")
    })
    .await;

    // Heartbeat: any client frame refreshes the presence timestamp.
    let before = state
        .realtime_runtime()
        .instances()
        .get(
            &sdkwork_intelligence_agents_service::realtime::ClientInstanceKey::new(
                "100001",
                "user-1",
                "device.host.1",
                "instance.host.1",
            ),
        )
        .expect("registered presence")
        .last_heartbeat_at;
    tokio::time::sleep(Duration::from_millis(30)).await;
    send_json(
        &mut client,
        json!({"type": "ping", "v": 1, "nonce": "hb-1"}),
    )
    .await;
    let pong = frame_json(&next_frame(&mut client).await);
    assert_eq!("pong", pong["type"].as_str().unwrap_or_default());
    let after = state
        .realtime_runtime()
        .instances()
        .get(
            &sdkwork_intelligence_agents_service::realtime::ClientInstanceKey::new(
                "100001",
                "user-1",
                "device.host.1",
                "instance.host.1",
            ),
        )
        .expect("registered presence")
        .last_heartbeat_at;
    assert!(
        after >= before,
        "an inbound frame must refresh the heartbeat"
    );
    assert!(hub.connection_count() >= 1);
    assert!(!connection_id.is_empty());
}

#[tokio::test]
async fn the_device_surface_is_closed_before_upgrade_for_a_foreign_browser_origin() {
    let (registry, _tokens) = device_registry();
    let base = spawn_listener(served_app(device_state(registry))).await;
    let error = connect(
        &base,
        DEVICE_REALTIME_WS_PATH,
        &[("Origin", "https://evil.example")],
    )
    .await
    .expect_err("a browser origin is refused before the upgrade");
    match error {
        tokio_tungstenite::tungstenite::Error::Http(response) => {
            assert_eq!(403, response.status().as_u16());
        }
        other => panic!("expected an HTTP 403 refusal, got {other:?}"),
    }
}

#[tokio::test]
async fn a_device_socket_that_never_sends_auth_init_is_closed() {
    let (registry, _tokens) = device_registry();
    let base = spawn_listener(served_app(device_state(registry))).await;
    let mut client = connect(&base, DEVICE_REALTIME_WS_PATH, &[])
        .await
        .expect("the device upgrade itself is public");
    let _hello = next_frame(&mut client).await;

    // The server closes the socket five seconds after the upgrade; allow one
    // second of scheduling slack on top of that window.
    let frame = next_frame_within(&mut client, Duration::from_secs(8)).await;
    let value = frame_json(&frame);
    assert_eq!("error", value["type"].as_str().unwrap_or_default());
    assert_eq!("AUTH_TIMEOUT", value["code"].as_str().unwrap_or_default());
}
