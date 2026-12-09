//! Wire codec for the agents realtime WebSocket protocol (`v: 1`).
//!
//! The protocol has one client-to-server frame enum and one server-to-client
//! frame enum so the direction of every frame is decided by its type, never by
//! the connection that carried it:
//!
//! * client → server: `auth.init`, `subscribe`, `unsubscribe`, `ack`, `ping`
//! * server → client: `hello`, `auth.ok`, `subscribed`, `event`, `delta`,
//!   `completion`, `error`, `presence`, `pong`
//!
//! `auth.init` is only accepted on the device surface
//! (`GET /app/v3/api/ai/devices/realtime/ws`), whose access token cannot ride a
//! credential header; every other surface authenticates the HTTP handshake.
//!
//! An `event` payload reuses the `kernel-v1` event inner object the per-turn SSE
//! stream already publishes (see `crate::http::kernel_v1_event_inner`), so both
//! transports describe an agent event identically and the Secret/Regulated
//! redaction rule is applied once, in that shared builder.

use std::fmt;
use std::str::FromStr;

use sdkwork_agents_remote_transport::DeviceRole;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The only protocol version this server speaks.
pub const REALTIME_PROTOCOL_VERSION: u8 = 1;

/// Largest client frame the server will decode.
///
/// The bound is applied to the WebSocket message size at upgrade time as well,
/// so an oversized frame is refused by the transport before it is buffered.
pub const MAX_CLIENT_FRAME_BYTES: usize = 64 * 1024;

/// Maximum topics one `subscribe`/`unsubscribe` frame may carry.
pub const MAX_TOPICS_PER_FRAME: usize = 64;

/// Maximum wire length of one topic string (`prefix:id`).
pub const MAX_TOPIC_BYTES: usize = 200;

/// Maximum length of the identifiers carried by `auth.init` and `hello`.
pub const MAX_ID_BYTES: usize = 128;

fn default_protocol_version() -> u8 {
    REALTIME_PROTOCOL_VERSION
}

/// Which client surface opened the socket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RealtimeSurface {
    /// The DSH Host: the computer a remote session connects to.
    Host,
    /// The DSH Client: the application that connects to a Host.
    Client,
    /// A browser session on the agents app-api surface.
    Browser,
    /// An in-process agent surface.
    Agent,
}

impl RealtimeSurface {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Host => "host",
            Self::Client => "client",
            Self::Browser => "browser",
            Self::Agent => "agent",
        }
    }

    /// Whether this surface is coherent with a registered device role.
    ///
    /// A device token proves which side of the tunnel the device is; a client
    /// that claims the other surface is refused rather than trusted.
    pub fn matches_device_role(self, role: DeviceRole) -> bool {
        matches!(
            (self, role),
            (Self::Host, DeviceRole::Host) | (Self::Client, DeviceRole::Client)
        )
    }
}

/// Transport that carries a presence record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RealtimeTransport {
    WebSocket,
}

impl RealtimeTransport {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::WebSocket => "websocket",
        }
    }
}

/// A frame that failed validation, carrying the stable wire code to report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameError {
    pub code: &'static str,
    pub message: String,
}

impl FrameError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    fn unsupported_version(version: u8) -> Self {
        Self::new(
            "UNSUPPORTED_PROTOCOL_VERSION",
            format!("protocol version {version} is not supported"),
        )
    }
}

impl fmt::Display for FrameError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for FrameError {}

/// A realtime subscription topic.
///
/// Topics are exactly the three scopes the protocol publishes to:
/// `session:<id>`, `agent:<id>` and `user:<id>`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Topic {
    Session(String),
    Agent(String),
    User(String),
}

impl Topic {
    pub fn session(id: impl Into<String>) -> Self {
        Self::Session(id.into())
    }

    pub fn agent(id: impl Into<String>) -> Self {
        Self::Agent(id.into())
    }

    pub fn user(id: impl Into<String>) -> Self {
        Self::User(id.into())
    }

    pub fn prefix(&self) -> &'static str {
        match self {
            Self::Session(_) => "session",
            Self::Agent(_) => "agent",
            Self::User(_) => "user",
        }
    }

    pub fn id(&self) -> &str {
        match self {
            Self::Session(id) | Self::Agent(id) | Self::User(id) => id,
        }
    }

    /// The wire form, `prefix:id`.
    pub fn to_wire(&self) -> String {
        format!("{}:{}", self.prefix(), self.id())
    }

    /// Parses and validates one topic string.
    pub fn parse(raw: &str) -> Result<Self, FrameError> {
        if raw.len() > MAX_TOPIC_BYTES {
            return Err(FrameError::new("INVALID_TOPIC", "topic is too long"));
        }
        let Some((prefix, id)) = raw.split_once(':') else {
            return Err(FrameError::new(
                "INVALID_TOPIC",
                "topic must be `<session|agent|user>:<id>`",
            ));
        };
        if id.is_empty()
            || id.len() > MAX_ID_BYTES
            || id.contains(':')
            || id
                .chars()
                .any(|character| character.is_control() || character.is_whitespace())
        {
            return Err(FrameError::new(
                "INVALID_TOPIC",
                "topic id must be a non-empty, whitespace-free identifier without `:`",
            ));
        }
        match prefix {
            "session" => Ok(Self::Session(id.to_owned())),
            "agent" => Ok(Self::Agent(id.to_owned())),
            "user" => Ok(Self::User(id.to_owned())),
            _ => Err(FrameError::new(
                "INVALID_TOPIC",
                "topic prefix must be session, agent or user",
            )),
        }
    }
}

impl fmt::Display for Topic {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.to_wire())
    }
}

impl FromStr for Topic {
    type Err = FrameError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        Self::parse(raw)
    }
}

impl Serialize for Topic {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_wire())
    }
}

impl<'de> Deserialize<'de> for Topic {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(serde::de::Error::custom)
    }
}

/// One refused subscription, with the stable code that explains it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionRejection {
    pub topic: String,
    pub code: String,
}

/// What one client subscribes to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ClientFrame {
    /// Device-surface authentication, sent as the first frame after upgrade.
    #[serde(rename = "auth.init")]
    AuthInit {
        v: u8,
        device_id: String,
        access_token: String,
        #[serde(default = "default_protocol_version")]
        protocol_version: u8,
        instance_id: String,
        surface: RealtimeSurface,
    },
    /// Replaces nothing and adds the listed topics; `resumeFrom` replays newer
    /// buffered frames before the confirmation that follows.
    Subscribe {
        v: u8,
        topics: Vec<String>,
        #[serde(default)]
        resume_from: Option<u64>,
    },
    /// Removes the listed topics.
    Unsubscribe { v: u8, topics: Vec<String> },
    /// Acknowledges every frame up to and including `seq`.
    Ack { v: u8, seq: u64 },
    /// Application keepalive; the server answers with `pong`.
    Ping {
        v: u8,
        #[serde(default)]
        nonce: Option<String>,
    },
}

impl ClientFrame {
    /// Decodes and validates one client frame.
    pub fn decode(text: &str) -> Result<Self, FrameError> {
        if text.len() > MAX_CLIENT_FRAME_BYTES {
            return Err(FrameError::new(
                "FRAME_TOO_LARGE",
                format!("client frames must not exceed {MAX_CLIENT_FRAME_BYTES} bytes"),
            ));
        }
        let frame: Self = serde_json::from_str(text)
            .map_err(|error| FrameError::new("INVALID_FRAME", format!("invalid frame: {error}")))?;
        frame.validate()?;
        Ok(frame)
    }

    /// The protocol version carried by this frame.
    pub fn protocol_version(&self) -> u8 {
        match self {
            Self::AuthInit { v, .. }
            | Self::Subscribe { v, .. }
            | Self::Unsubscribe { v, .. }
            | Self::Ack { v, .. }
            | Self::Ping { v, .. } => *v,
        }
    }

    /// Rejects anything this server cannot interpret safely.
    pub fn validate(&self) -> Result<(), FrameError> {
        require_protocol_version(self.protocol_version())?;
        match self {
            Self::AuthInit {
                device_id,
                access_token,
                protocol_version,
                instance_id,
                surface,
                ..
            } => {
                if *protocol_version != REALTIME_PROTOCOL_VERSION {
                    return Err(FrameError::unsupported_version(*protocol_version));
                }
                require_identifier("deviceId", device_id)?;
                require_identifier("instanceId", instance_id)?;
                if access_token.trim().is_empty() || access_token.len() > 512 {
                    return Err(FrameError::new(
                        "INVALID_FRAME",
                        "accessToken must be a non-empty token",
                    ));
                }
                if !matches!(surface, RealtimeSurface::Host | RealtimeSurface::Client) {
                    return Err(FrameError::new(
                        "INVALID_FRAME",
                        "auth.init surface must be host or client",
                    ));
                }
                Ok(())
            }
            Self::Subscribe { topics, .. } | Self::Unsubscribe { topics, .. } => {
                if topics.len() > MAX_TOPICS_PER_FRAME {
                    return Err(FrameError::new(
                        "INVALID_FRAME",
                        format!("at most {MAX_TOPICS_PER_FRAME} topics are accepted per frame"),
                    ));
                }
                Ok(())
            }
            Self::Ack { .. } | Self::Ping { .. } => Ok(()),
        }
    }

    /// Serializes this frame (used by tests and by clients mirroring the
    /// server's own encoder).
    pub fn to_json_string(&self) -> Result<String, FrameError> {
        serde_json::to_string(self)
            .map_err(|error| FrameError::new("INVALID_FRAME", error.to_string()))
    }
}

fn require_protocol_version(version: u8) -> Result<(), FrameError> {
    if version == REALTIME_PROTOCOL_VERSION {
        Ok(())
    } else {
        Err(FrameError::unsupported_version(version))
    }
}

fn require_identifier(field: &'static str, value: &str) -> Result<(), FrameError> {
    if value.trim().is_empty() || value.len() > MAX_ID_BYTES {
        return Err(FrameError::new(
            "INVALID_FRAME",
            format!("{field} must be a non-empty identifier of at most {MAX_ID_BYTES} bytes"),
        ));
    }
    Ok(())
}

/// A presence view of one client instance, published to `user:<userId>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresenceSnapshot {
    pub tenant_id: String,
    pub user_id: String,
    pub device_id: Option<String>,
    pub instance_id: String,
    pub role: Option<DeviceRole>,
    pub surface: RealtimeSurface,
    pub transport: RealtimeTransport,
    pub connection_id: String,
    pub online: bool,
    pub connected_at: i64,
    pub last_heartbeat_at: i64,
    pub topics: Vec<String>,
}

/// One server-to-client frame.
///
/// Every frame carries the per-connection `seq` it was stamped with, so a
/// client can detect gaps and acknowledge up to a known point. A connection's
/// first frame is `hello` at `seq` 0.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ServerFrame {
    /// First frame on every connection: identity of the connection and the
    /// heartbeat/resume contract it must honour.
    Hello {
        v: u8,
        seq: u64,
        connection_id: String,
        server_time_ms: i64,
        heartbeat_interval_ms: u64,
        heartbeat_timeout_ms: u64,
        replay_window: usize,
        protocol_version: u8,
    },
    /// The connection is authenticated.
    #[serde(rename = "auth.ok")]
    AuthOk {
        v: u8,
        seq: u64,
        connection_id: String,
        tenant_id: String,
        user_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        device_id: Option<String>,
        role: Option<DeviceRole>,
        surface: RealtimeSurface,
        heartbeat_interval_ms: u64,
        heartbeat_timeout_ms: u64,
        replay_window: usize,
    },
    /// Result of a `subscribe`/`unsubscribe` request.
    Subscribed {
        v: u8,
        seq: u64,
        granted: Vec<String>,
        #[serde(default)]
        removed: Vec<String>,
        #[serde(default)]
        rejected: Vec<SubscriptionRejection>,
        #[serde(default)]
        resumed_from: Option<u64>,
        replayed: usize,
        gap: bool,
    },
    /// One `kernel-v1` agent event.
    Event {
        v: u8,
        seq: u64,
        topic: String,
        event: Value,
    },
    /// One assistant output delta.
    Delta {
        v: u8,
        seq: u64,
        topic: String,
        session_id: String,
        turn_id: String,
        index: u64,
        delta: String,
    },
    /// Terminal completion of one turn.
    Completion {
        v: u8,
        seq: u64,
        topic: String,
        session_id: String,
        turn_id: String,
        response: Value,
    },
    /// A refused operation. `retryable` mirrors the DSH error envelope.
    Error {
        v: u8,
        seq: u64,
        code: String,
        message: String,
        retryable: bool,
        /// Present when the refusal belongs to one turn.
        #[serde(skip_serializing_if = "Option::is_none")]
        session_id: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        turn_id: Option<String>,
    },
    /// A client instance came online or went offline.
    Presence {
        v: u8,
        seq: u64,
        topic: String,
        instance: PresenceSnapshot,
    },
    /// Answer to a client `ping`.
    Pong {
        v: u8,
        seq: u64,
        #[serde(default)]
        nonce: Option<String>,
    },
}

impl ServerFrame {
    pub fn hello(
        connection_id: String,
        now_ms: i64,
        heartbeat_interval_ms: u64,
        heartbeat_timeout_ms: u64,
        replay_window: usize,
    ) -> Self {
        Self::Hello {
            v: REALTIME_PROTOCOL_VERSION,
            seq: 0,
            connection_id,
            server_time_ms: now_ms,
            heartbeat_interval_ms,
            heartbeat_timeout_ms,
            replay_window,
            protocol_version: REALTIME_PROTOCOL_VERSION,
        }
    }

    /// A pre-connection refusal (used before `hello` is stamped, so `seq` is 0).
    pub fn error(code: impl Into<String>, message: impl Into<String>, retryable: bool) -> Self {
        Self::Error {
            v: REALTIME_PROTOCOL_VERSION,
            seq: 0,
            code: code.into(),
            message: message.into(),
            retryable,
            session_id: None,
            turn_id: None,
        }
    }

    /// The sequence number currently carried by this frame.
    pub fn seq(&self) -> u64 {
        match self {
            Self::Hello { seq, .. }
            | Self::AuthOk { seq, .. }
            | Self::Subscribed { seq, .. }
            | Self::Event { seq, .. }
            | Self::Delta { seq, .. }
            | Self::Completion { seq, .. }
            | Self::Error { seq, .. }
            | Self::Presence { seq, .. }
            | Self::Pong { seq, .. } => *seq,
        }
    }

    /// Stamps the connection's next sequence number onto this frame.
    pub fn set_seq(&mut self, value: u64) {
        match self {
            Self::Hello { seq, .. }
            | Self::AuthOk { seq, .. }
            | Self::Subscribed { seq, .. }
            | Self::Event { seq, .. }
            | Self::Delta { seq, .. }
            | Self::Completion { seq, .. }
            | Self::Error { seq, .. }
            | Self::Presence { seq, .. }
            | Self::Pong { seq, .. } => *seq = value,
        }
    }

    /// Encodes the frame for the WebSocket text channel.
    pub fn to_json_string(&self) -> String {
        // Every variant is plain JSON data; serializing cannot fail.
        serde_json::to_string(self).unwrap_or_else(|_| {
            String::from(
                "{\"type\":\"error\",\"v\":1,\"seq\":0,\"code\":\"ENCODE_FAILED\",\"message\":\"realtime frame encoding failed\",\"retryable\":false}",
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topics_round_trip_through_the_wire_form() {
        for (raw, expected) in [
            ("session:session.1", Topic::session("session.1")),
            ("agent:agent.1", Topic::agent("agent.1")),
            ("user:100", Topic::user("100")),
        ] {
            assert_eq!(expected, Topic::parse(raw).expect("valid topic"));
            assert_eq!(raw, expected.to_wire());
            assert_eq!(raw, expected.to_string());
        }
        assert_eq!(
            "\"session:session.1\"",
            serde_json::to_string(&Topic::session("session.1")).expect("serialize")
        );
        assert_eq!(
            Topic::session("session.1"),
            serde_json::from_str("\"session:session.1\"").expect("deserialize")
        );
    }

    #[test]
    fn malformed_topics_are_refused() {
        for raw in [
            "",
            "session",
            "session:",
            "conversation:1",
            "session:a:b",
            "session:with space",
            "session:control\u{7}",
        ] {
            assert!(
                Topic::parse(raw).is_err(),
                "{raw} must not parse as a topic"
            );
        }
        assert!(
            Topic::parse(&format!("session:{}", "a".repeat(MAX_ID_BYTES + 1))).is_err(),
            "an id longer than the identifier bound cannot be a topic"
        );
    }

    #[test]
    fn client_frames_decode_with_the_expected_shape() {
        let frame = ClientFrame::decode(
            r#"{"type":"subscribe","v":1,"topics":["session:s1"],"resumeFrom":7}"#,
        )
        .expect("valid subscribe");
        assert_eq!(
            ClientFrame::Subscribe {
                v: 1,
                topics: vec!["session:s1".to_owned()],
                resume_from: Some(7),
            },
            frame
        );

        let ping = ClientFrame::decode(r#"{"type":"ping","v":1}"#).expect("valid ping");
        assert_eq!(ClientFrame::Ping { v: 1, nonce: None }, ping);

        let ack = ClientFrame::decode(r#"{"type":"ack","v":1,"seq":4}"#).expect("valid ack");
        assert_eq!(ClientFrame::Ack { v: 1, seq: 4 }, ack);
    }

    #[test]
    fn client_frames_reject_an_unknown_protocol_version() {
        let error = ClientFrame::decode(r#"{"type":"ack","v":2,"seq":4}"#)
            .expect_err("version 2 must be refused");
        assert_eq!("UNSUPPORTED_PROTOCOL_VERSION", error.code);

        let missing = ClientFrame::decode(r#"{"type":"ack","seq":4}"#)
            .expect_err("a frame without v must be refused");
        assert_eq!("INVALID_FRAME", missing.code);
    }

    #[test]
    fn client_frames_reject_malformed_bodies() {
        for raw in [
            "",
            "not json",
            r#"{"type":"unknown","v":1}"#,
            r#"{"type":"subscribe","v":1,"topics":"session:s1"}"#,
        ] {
            let error = ClientFrame::decode(raw).expect_err("frame must be refused");
            assert_eq!("INVALID_FRAME", error.code, "for {raw}");
        }
    }

    #[test]
    fn client_frames_reject_oversized_frames() {
        let raw = format!(
            r#"{{"type":"ping","v":1,"nonce":"{}"}}"#,
            "a".repeat(MAX_CLIENT_FRAME_BYTES)
        );
        let error = ClientFrame::decode(&raw).expect_err("oversized frame must be refused");
        assert_eq!("FRAME_TOO_LARGE", error.code);
    }

    #[test]
    fn auth_init_requires_a_device_surface_and_a_token() {
        let valid = ClientFrame::decode(
            r#"{"type":"auth.init","v":1,"deviceId":"device.host.1","accessToken":"token","protocolVersion":1,"instanceId":"instance.1","surface":"host"}"#,
        )
        .expect("valid auth.init");
        assert_eq!(1, valid.protocol_version());

        for raw in [
            // Browser surfaces never authenticate with a device token.
            r#"{"type":"auth.init","v":1,"deviceId":"d","accessToken":"t","instanceId":"i","surface":"browser"}"#,
            // An empty access token proves nothing.
            r#"{"type":"auth.init","v":1,"deviceId":"d","accessToken":"  ","instanceId":"i","surface":"host"}"#,
            // The registration version must be the one this server speaks.
            r#"{"type":"auth.init","v":1,"deviceId":"d","accessToken":"t","protocolVersion":2,"instanceId":"i","surface":"host"}"#,
            // The device id is a required identity.
            r#"{"type":"auth.init","v":1,"deviceId":"","accessToken":"t","instanceId":"i","surface":"host"}"#,
        ] {
            assert!(ClientFrame::decode(raw).is_err(), "{raw} must be refused");
        }
    }

    #[test]
    fn server_frames_round_trip_and_stamp_sequence_numbers() {
        let mut frame =
            ServerFrame::hello("conn-0".to_owned(), 1_700_000_000_000, 15_000, 45_000, 128);
        assert_eq!(0, frame.seq());
        frame.set_seq(7);
        assert_eq!(7, frame.seq());
        let encoded = frame.to_json_string();
        let value: Value = serde_json::from_str(&encoded).expect("frame is JSON");
        assert_eq!("hello", value["type"].as_str().unwrap_or_default());
        assert_eq!(7, value["seq"].as_u64().unwrap_or_default());
        assert_eq!(1, value["v"].as_u64().unwrap_or_default());

        let decoded: ServerFrame = serde_json::from_str(&encoded).expect("decode");
        assert_eq!(frame, decoded);
    }

    #[test]
    fn server_error_frames_carry_the_dsh_retryable_flag() {
        let frame = ServerFrame::error("AUTH_INVALID", "no session", false);
        let value: Value = serde_json::from_str(&frame.to_json_string()).expect("frame is JSON");
        assert_eq!("error", value["type"].as_str().unwrap_or_default());
        assert_eq!("AUTH_INVALID", value["code"].as_str().unwrap_or_default());
        assert!(!value["retryable"].as_bool().unwrap_or(true));
    }
}
