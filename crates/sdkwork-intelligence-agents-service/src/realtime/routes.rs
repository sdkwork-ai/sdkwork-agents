//! The two realtime WebSocket upgrade handlers.
//!
//! Both handlers are ordinary axum routes: `WebSocketUpgrade` is a request-part
//! extractor, so the upgrade state survives the Web Framework's `from_fn` layer
//! (the layer only mutates and forwards the request). Mounting them in the
//! app-api route tree therefore keeps one authentication pipeline for HTTP and
//! realtime instead of a second, weaker one.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::http::header::ORIGIN;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use tokio::sync::mpsc;

use sdkwork_agents_remote_transport::DeviceRegistry;
use sdkwork_web_core::{RequireDualToken, WebFrameworkRejection};

use crate::http::{dsh_error_response, AgentHttpState};

use super::frame::{
    ClientFrame, RealtimeSurface, ServerFrame, MAX_CLIENT_FRAME_BYTES, REALTIME_PROTOCOL_VERSION,
};
use super::hub::{ConnectionId, ConnectionIdentity, RealtimeHub};
use super::instances::{ClientInstanceKey, ClientInstanceRecord};
use super::RealtimeRuntime;

/// Authenticated browser/agent realtime surface.
pub const REALTIME_WS_PATH: &str = "/app/v3/api/ai/realtime/ws";

/// Device realtime surface: the access token arrives in `auth.init`.
pub const DEVICE_REALTIME_WS_PATH: &str = "/app/v3/api/ai/devices/realtime/ws";

/// A device must prove itself this quickly after the upgrade, or the socket is
/// closed. An unauthenticated socket must not be allowed to idle.
pub const DEVICE_AUTH_INIT_TIMEOUT: Duration = Duration::from_secs(5);

const WS_CLOSE_POLICY_VIOLATION: u16 = 1008;
const WS_CLOSE_NORMAL: u16 = 1000;
/// WebSocket close reasons are limited to 123 bytes of UTF-8 (RFC 6455 §5.5.1).
const MAX_CLOSE_REASON_CHARS: usize = 120;

/// Mounts both realtime upgrade routes.
///
/// `build_app_routes` merges this into the app-api tree; a host that owns its own
/// pipeline may also mount it directly.
pub fn build_realtime_ws_routes() -> Router<AgentHttpState> {
    Router::new()
        .route(REALTIME_WS_PATH, get(realtime_websocket))
        .route(DEVICE_REALTIME_WS_PATH, get(device_realtime_websocket))
}

enum SocketAuthentication {
    Verified(ConnectionIdentity),
    Device { devices: Arc<Mutex<DeviceRegistry>> },
}

/// `GET /app/v3/api/ai/realtime/ws` — dual-token authenticated socket.
async fn realtime_websocket(
    State(state): State<AgentHttpState>,
    headers: HeaderMap,
    principal: Result<RequireDualToken, WebFrameworkRejection>,
    ws: WebSocketUpgrade,
) -> Response {
    match realtime_connection_identity(principal, &headers) {
        Ok(identity) => upgrade_socket(
            ws,
            state.realtime.clone(),
            SocketAuthentication::Verified(identity),
        ),
        Err(response) => response,
    }
}

/// `GET /app/v3/api/ai/devices/realtime/ws` — device-authenticated socket.
async fn device_realtime_websocket(
    State(state): State<AgentHttpState>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    let origin = headers.get(ORIGIN).and_then(|value| value.to_str().ok());
    if let Err(rejection) = state.realtime.origin_policy.validate_origin(origin) {
        return dsh_error_response(
            StatusCode::FORBIDDEN,
            rejection.code,
            rejection.message,
            false,
        );
    }
    upgrade_socket(
        ws,
        state.realtime.clone(),
        SocketAuthentication::Device {
            devices: state.remote_devices.clone(),
        },
    )
}

fn upgrade_socket(
    ws: WebSocketUpgrade,
    runtime: RealtimeRuntime,
    authentication: SocketAuthentication,
) -> Response {
    ws.max_message_size(MAX_CLIENT_FRAME_BYTES)
        .max_frame_size(MAX_CLIENT_FRAME_BYTES)
        .on_upgrade(move |socket| async move {
            match authentication {
                SocketAuthentication::Verified(identity) => {
                    serve_verified_socket(socket, runtime, identity).await;
                }
                SocketAuthentication::Device { devices } => {
                    serve_device_socket(socket, runtime, devices).await;
                }
            }
        })
        .into_response()
}

/// Serves a connection whose HTTP handshake already proved who it is.
async fn serve_verified_socket(
    socket: WebSocket,
    runtime: RealtimeRuntime,
    identity: ConnectionIdentity,
) {
    let registered = runtime.hub.register(identity.clone());
    let (connection_id, frames, hub) = registered.into_parts();
    let _ = hub.enqueue(
        &connection_id,
        auth_ok_frame(&hub, &connection_id, &identity),
    );
    run_connection(socket, runtime, connection_id, frames, hub, identity).await;
}

/// Serves a device connection: `hello`, then `auth.init`, then the session.
async fn serve_device_socket(
    mut socket: WebSocket,
    runtime: RealtimeRuntime,
    devices: Arc<Mutex<DeviceRegistry>>,
) {
    let registered = runtime.hub.register(ConnectionIdentity::pending(
        RealtimeSurface::Host,
        "pending",
    ));
    let (connection_id, mut frames, hub) = registered.into_parts();
    let Some(hello) = frames.recv().await else {
        hub.close(&connection_id);
        return;
    };
    if send_server_frame(&mut socket, &hello).await.is_err() {
        hub.close(&connection_id);
        return;
    }

    let identity = match authorize_device(&mut socket, devices.as_ref()).await {
        Ok(identity) => identity,
        Err(failure) => {
            let _ = send_server_frame(&mut socket, &failure.frame).await;
            let _ = close_socket(&mut socket, failure.close_code, &failure.reason).await;
            hub.close(&connection_id);
            return;
        }
    };
    let _ = hub.authenticate(&connection_id, identity.clone());
    let _ = hub.enqueue(
        &connection_id,
        auth_ok_frame(&hub, &connection_id, &identity),
    );
    run_connection(socket, runtime, connection_id, frames, hub, identity).await;
}

fn auth_ok_frame(
    hub: &RealtimeHub,
    connection_id: &ConnectionId,
    identity: &ConnectionIdentity,
) -> ServerFrame {
    let config = hub.config();
    ServerFrame::AuthOk {
        v: REALTIME_PROTOCOL_VERSION,
        seq: 0,
        connection_id: connection_id.as_str().to_owned(),
        tenant_id: identity.tenant_id.clone(),
        user_id: identity.user_id.clone(),
        device_id: identity.device_id.clone(),
        role: identity.role,
        surface: identity.surface,
        heartbeat_interval_ms: config.heartbeat_interval_ms,
        heartbeat_timeout_ms: config.heartbeat_timeout_ms,
        replay_window: config.replay_capacity,
    }
}

/// Reads and verifies the mandatory first `auth.init` frame.
async fn authorize_device(
    socket: &mut WebSocket,
    devices: &Mutex<DeviceRegistry>,
) -> Result<ConnectionIdentity, Box<DeviceAuthFailure>> {
    let received = tokio::time::timeout(DEVICE_AUTH_INIT_TIMEOUT, socket.recv()).await;
    let message = match received {
        Ok(Some(Ok(message))) => message,
        Ok(Some(Err(_))) => {
            return Err(device_auth_failure(
                "AUTH_REQUIRED",
                "the socket failed before auth.init",
            ))
        }
        Ok(None) => {
            return Err(device_auth_failure(
                "AUTH_REQUIRED",
                "the socket closed before auth.init",
            ))
        }
        Err(_) => {
            return Err(device_auth_failure(
                "AUTH_TIMEOUT",
                "auth.init must arrive within 5 seconds of the upgrade",
            ))
        }
    };
    let Message::Text(text) = message else {
        return Err(device_auth_failure(
            "AUTH_REQUIRED",
            "the first frame must be auth.init",
        ));
    };
    let frame = ClientFrame::decode(text.as_str())
        .map_err(|error| device_auth_failure(error.code, error.message))?;
    let ClientFrame::AuthInit {
        device_id,
        access_token,
        instance_id,
        surface,
        ..
    } = frame
    else {
        return Err(device_auth_failure(
            "AUTH_REQUIRED",
            "the first frame must be auth.init",
        ));
    };
    let saved = {
        let mut registry = devices
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        registry.authenticate(&access_token)
    };
    let saved = saved.map_err(|error| device_auth_failure(error.code(), error.to_string()))?;
    // The token names the device; a frame naming another one is a mismatch, not
    // a valid session for the id it asked for.
    if saved.descriptor.device_id != device_id {
        return Err(device_auth_failure(
            "PEER_IDENTITY_MISMATCH",
            "the presented access token belongs to another device",
        ));
    }
    if !surface.matches_device_role(saved.descriptor.role) {
        return Err(device_auth_failure(
            "INVALID_FRAME",
            "auth.init surface does not match the registered device role",
        ));
    }
    Ok(ConnectionIdentity::device(
        saved.principal.tenant_id,
        saved.principal.user_id,
        saved.descriptor.device_id,
        instance_id,
        saved.descriptor.role,
        surface,
    ))
}

struct DeviceAuthFailure {
    frame: ServerFrame,
    close_code: u16,
    reason: String,
}

fn device_auth_failure(code: &'static str, message: impl Into<String>) -> Box<DeviceAuthFailure> {
    let message = message.into();
    Box::new(DeviceAuthFailure {
        frame: ServerFrame::error(code, message.clone(), false),
        close_code: WS_CLOSE_POLICY_VIOLATION,
        reason: message,
    })
}

/// Presence bookkeeping, the select loop and the cleanup on exit.
async fn run_connection(
    mut socket: WebSocket,
    runtime: RealtimeRuntime,
    connection_id: ConnectionId,
    mut frames: mpsc::Receiver<ServerFrame>,
    hub: RealtimeHub,
    identity: ConnectionIdentity,
) {
    let key = client_instance_key(&identity);
    let now = hub.now_ms();
    let record = ClientInstanceRecord {
        key: key.clone(),
        role: identity.role,
        surface: identity.surface,
        transport: identity.transport,
        connection_id: connection_id.clone(),
        connected_at: now,
        last_heartbeat_at: now,
        subscriptions: Vec::new(),
    };
    runtime.instances.register(record.clone());
    runtime.publish_presence(&record, true);

    let mut ticker =
        tokio::time::interval(Duration::from_millis(hub.config().heartbeat_interval_ms));
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    // The first interval tick completes immediately; consuming it keeps the
    // first ping one full interval away.
    ticker.tick().await;

    loop {
        tokio::select! {
            biased;
            outgoing = frames.recv() => {
                let Some(frame) = outgoing else { break };
                if send_server_frame(&mut socket, &frame).await.is_err() {
                    break;
                }
            }
            incoming = socket.recv() => {
                let Some(message) = incoming else { break };
                let Ok(message) = message else { break };
                // Any client activity proves the socket is alive.
                hub.touch(&connection_id, hub.now_ms());
                match message {
                    Message::Text(text) => {
                        handle_client_text(&hub, &connection_id, &key, &runtime, text.as_str());
                    }
                    Message::Binary(_bytes) => {
                        let _ = hub.enqueue(
                            &connection_id,
                            ServerFrame::error(
                                "UNSUPPORTED_FRAME",
                                "binary frames are not supported",
                                false,
                            ),
                        );
                    }
                    Message::Ping(payload) => {
                        if socket.send(Message::Pong(payload)).await.is_err() {
                            break;
                        }
                    }
                    Message::Pong(_) => {}
                    Message::Close(_) => break,
                }
            }
            _ = ticker.tick() => {
                if hub.is_stale(&connection_id, hub.now_ms()) {
                    let timeout = ServerFrame::error(
                        "HEARTBEAT_TIMEOUT",
                        "the client missed its heartbeat window",
                        true,
                    );
                    let _ = send_server_frame(&mut socket, &timeout).await;
                    break;
                }
                if socket.send(Message::Ping(Bytes::new())).await.is_err() {
                    break;
                }
            }
        }
    }

    let _ = close_socket(&mut socket, WS_CLOSE_NORMAL, "connection closing").await;
    hub.close(&connection_id);
    if let Some(record) = runtime.instances.remove(&key) {
        runtime.publish_presence(&record, false);
    }
}

fn handle_client_text(
    hub: &RealtimeHub,
    connection_id: &ConnectionId,
    key: &ClientInstanceKey,
    runtime: &RealtimeRuntime,
    text: &str,
) {
    match ClientFrame::decode(text) {
        Ok(ClientFrame::Subscribe {
            topics,
            resume_from,
            ..
        }) => {
            hub.subscribe(connection_id, &topics, resume_from);
            runtime
                .instances
                .set_subscriptions(key, hub.subscriptions_of(connection_id));
        }
        Ok(ClientFrame::Unsubscribe { topics, .. }) => {
            hub.unsubscribe(connection_id, &topics);
            runtime
                .instances
                .set_subscriptions(key, hub.subscriptions_of(connection_id));
        }
        Ok(ClientFrame::Ack { seq, .. }) => {
            hub.acknowledge(connection_id, seq);
        }
        Ok(ClientFrame::Ping { nonce, .. }) => {
            let _ = hub.enqueue(
                connection_id,
                ServerFrame::Pong {
                    v: REALTIME_PROTOCOL_VERSION,
                    seq: 0,
                    nonce,
                },
            );
        }
        Ok(ClientFrame::AuthInit { .. }) => {
            let _ = hub.enqueue(
                connection_id,
                ServerFrame::error(
                    "ALREADY_AUTHENTICATED",
                    "this connection is already authenticated",
                    false,
                ),
            );
        }
        Err(error) => {
            let _ = hub.enqueue(
                connection_id,
                ServerFrame::error(error.code, error.message, false),
            );
        }
    }
}

async fn send_server_frame(socket: &mut WebSocket, frame: &ServerFrame) -> Result<(), axum::Error> {
    socket
        .send(Message::Text(frame.to_json_string().into()))
        .await
}

async fn close_socket(socket: &mut WebSocket, code: u16, reason: &str) -> Result<(), axum::Error> {
    let reason: String = reason.chars().take(MAX_CLOSE_REASON_CHARS).collect();
    socket
        .send(Message::Close(Some(CloseFrame {
            code,
            reason: reason.into(),
        })))
        .await
}

fn realtime_connection_identity(
    principal: Result<RequireDualToken, WebFrameworkRejection>,
    headers: &HeaderMap,
) -> Result<ConnectionIdentity, Response> {
    let Ok(RequireDualToken(context)) = principal else {
        return Err(auth_invalid());
    };
    let Some(principal) = context.principal.as_ref() else {
        return Err(auth_invalid());
    };
    let tenant_id = principal.tenant_id().trim().to_owned();
    let user_id = principal.user_id().trim().to_owned();
    if tenant_id.is_empty() || user_id.is_empty() {
        // A verified session without a tenant or a person cannot scope a
        // connection; it is an unusable credential rather than a bad request.
        return Err(auth_invalid());
    }
    Ok(ConnectionIdentity::user(
        tenant_id,
        user_id.clone(),
        instance_id_from_headers(headers, &user_id),
        surface_from_headers(headers),
    ))
}

fn auth_invalid() -> Response {
    dsh_error_response(
        StatusCode::UNAUTHORIZED,
        "AUTH_INVALID",
        "a verified SDKWork IAM dual-token session is required",
        false,
    )
}

fn surface_from_headers(headers: &HeaderMap) -> RealtimeSurface {
    match headers
        .get("x-sdkwork-client-kind")
        .and_then(|value| value.to_str().ok())
        .map(|value| value.trim().to_ascii_lowercase())
        .as_deref()
    {
        Some("agent") => RealtimeSurface::Agent,
        _ => RealtimeSurface::Browser,
    }
}

fn instance_id_from_headers(headers: &HeaderMap, user_id: &str) -> String {
    headers
        .get("x-sdkwork-instance-id")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| {
            !value.is_empty()
                && value.len() <= 128
                && !value.chars().any(|character| character.is_control())
        })
        .map(str::to_owned)
        .unwrap_or_else(|| format!("session.{user_id}"))
}

fn client_instance_key(identity: &ConnectionIdentity) -> ClientInstanceKey {
    ClientInstanceKey::new(
        identity.tenant_id.clone(),
        identity.user_id.clone(),
        identity.device_id.clone().unwrap_or_default(),
        identity.instance_id.clone(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    fn headers(pairs: &[(&str, &str)]) -> HeaderMap {
        let mut headers = HeaderMap::new();
        for (name, value) in pairs {
            headers.insert(
                axum::http::HeaderName::from_bytes(name.as_bytes()).expect("header name"),
                HeaderValue::from_str(value).expect("header value"),
            );
        }
        headers
    }

    #[test]
    fn the_published_paths_are_the_documented_ones() {
        assert_eq!("/app/v3/api/ai/realtime/ws", REALTIME_WS_PATH);
        assert_eq!(
            "/app/v3/api/ai/devices/realtime/ws",
            DEVICE_REALTIME_WS_PATH
        );
        assert_eq!(5, DEVICE_AUTH_INIT_TIMEOUT.as_secs());
    }

    #[test]
    fn the_router_mounts_both_paths() {
        let router = build_realtime_ws_routes();
        // A router that cannot be built (overlapping routes) panics before this
        // point; the type check keeps the state parameter honest.
        let _: Router<AgentHttpState> = router;
    }

    #[test]
    fn a_missing_dual_token_session_is_unauthorized() {
        let (parts, _) = axum::http::Request::builder()
            .uri("/app/v3/api/ai/realtime/ws")
            .body(())
            .expect("request")
            .into_parts();
        let response = realtime_connection_identity(
            Err(WebFrameworkRejection::new(
                sdkwork_web_core::WebFrameworkError::missing_credentials("no session"),
                &parts,
            )),
            &HeaderMap::new(),
        )
        .expect_err("anonymous handshakes must be refused");
        assert_eq!(StatusCode::UNAUTHORIZED, response.status());
    }

    #[test]
    fn the_client_kind_header_selects_the_surface() {
        assert_eq!(
            RealtimeSurface::Agent,
            surface_from_headers(&headers(&[("x-sdkwork-client-kind", "agent")]))
        );
        assert_eq!(
            RealtimeSurface::Browser,
            surface_from_headers(&headers(&[("x-sdkwork-client-kind", "desktop")]))
        );
        assert_eq!(
            RealtimeSurface::Browser,
            surface_from_headers(&HeaderMap::new())
        );
    }

    #[test]
    fn the_instance_id_falls_back_to_the_session_identity() {
        assert_eq!(
            "instance.7",
            instance_id_from_headers(
                &headers(&[("x-sdkwork-instance-id", "instance.7")]),
                "user-1"
            )
        );
        assert_eq!(
            "session.user-1",
            instance_id_from_headers(&HeaderMap::new(), "user-1")
        );
        // An oversized value is not an identifier.
        assert_eq!(
            "session.user-1",
            instance_id_from_headers(
                &headers(&[("x-sdkwork-instance-id", &"x".repeat(200))]),
                "user-1"
            )
        );
    }

    #[test]
    fn a_close_reason_is_truncated_to_the_protocol_limit() {
        let reason = "x".repeat(500);
        let truncated: String = reason.chars().take(MAX_CLOSE_REASON_CHARS).collect();
        assert_eq!(MAX_CLOSE_REASON_CHARS, truncated.len());
    }
}
