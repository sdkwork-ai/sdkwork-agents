//! Adapter that mirrors a running turn onto the realtime hub.
//!
//! The per-turn SSE stream stays authoritative for the caller that opened the
//! turn; this adapter is a best-effort fan-out to sockets already subscribed to
//! the session, agent or user. Publishing never blocks, never fails the turn and
//! never adds payloads the SSE encoder would redact: `event` frames are built by
//! the same `kernel-v1` builder, which replaces Secret/Regulated payloads with
//! `{"redacted": true}` before encoding.

use sdkwork_agent_kernel::KernelEvent;
use serde_json::Value;

use super::frame::{ServerFrame, Topic, REALTIME_PROTOCOL_VERSION};
use super::hub::{PublishReport, RealtimeHub};

/// Mirrors one turn onto the hub for the session, agent and user topics.
#[derive(Clone)]
pub struct RealtimeTurnPublisher {
    hub: RealtimeHub,
    tenant_id: String,
    user_id: String,
    agent_id: String,
}

impl std::fmt::Debug for RealtimeTurnPublisher {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RealtimeTurnPublisher")
            .field("tenant_id", &self.tenant_id)
            .field("user_id", &self.user_id)
            .field("agent_id", &self.agent_id)
            .finish_non_exhaustive()
    }
}

impl RealtimeTurnPublisher {
    pub fn new(
        hub: RealtimeHub,
        tenant_id: impl Into<String>,
        user_id: impl Into<String>,
        agent_id: impl Into<String>,
    ) -> Self {
        Self {
            hub,
            tenant_id: tenant_id.into(),
            user_id: user_id.into(),
            agent_id: agent_id.into(),
        }
    }

    /// The topics one turn publishes to, most specific first.
    pub fn topics(&self, session_id: &str) -> Vec<Topic> {
        let mut topics = Vec::with_capacity(3);
        if !session_id.trim().is_empty() {
            topics.push(Topic::session(session_id));
        }
        if !self.agent_id.trim().is_empty() {
            topics.push(Topic::agent(self.agent_id.clone()));
        }
        if !self.user_id.trim().is_empty() {
            topics.push(Topic::user(self.user_id.clone()));
        }
        topics
    }

    /// Publishes one assistant output delta.
    pub fn publish_delta(
        &self,
        session_id: &str,
        turn_id: &str,
        index: u64,
        delta: &str,
    ) -> PublishReport {
        let topics = self.topics(session_id);
        if topics.is_empty() {
            return PublishReport::default();
        }
        let frame = ServerFrame::Delta {
            v: REALTIME_PROTOCOL_VERSION,
            seq: 0,
            topic: topics[0].to_wire(),
            session_id: session_id.to_owned(),
            turn_id: turn_id.to_owned(),
            index,
            delta: delta.to_owned(),
        };
        self.hub.publish(&topics, frame)
    }

    /// Publishes one `kernel-v1` agent event.
    ///
    /// A payload that cannot be encoded is dropped: a realtime subscriber must
    /// never observe a half-built event.
    pub fn publish_event(
        &self,
        sequence: usize,
        session_id: &str,
        turn_id: &str,
        event: &KernelEvent,
    ) -> PublishReport {
        let topics = self.topics(session_id);
        if topics.is_empty() {
            return PublishReport::default();
        }
        let Ok(event) = crate::http::kernel_v1_event_inner(sequence, event, session_id, turn_id)
        else {
            return PublishReport::default();
        };
        let frame = ServerFrame::Event {
            v: REALTIME_PROTOCOL_VERSION,
            seq: 0,
            topic: topics[0].to_wire(),
            event,
        };
        self.hub.publish(&topics, frame)
    }

    /// Publishes the terminal turn envelope (the same body the SSE stream ends
    /// with).
    pub fn publish_completion(
        &self,
        session_id: &str,
        turn_id: &str,
        response: Value,
    ) -> PublishReport {
        let topics = self.topics(session_id);
        if topics.is_empty() {
            return PublishReport::default();
        }
        let frame = ServerFrame::Completion {
            v: REALTIME_PROTOCOL_VERSION,
            seq: 0,
            topic: topics[0].to_wire(),
            session_id: session_id.to_owned(),
            turn_id: turn_id.to_owned(),
            response,
        };
        self.hub.publish(&topics, frame)
    }

    /// Publishes a terminal failure for a turn that already had an identity.
    pub fn publish_error(
        &self,
        session_id: &str,
        turn_id: &str,
        code: impl Into<String>,
        message: impl Into<String>,
        retryable: bool,
    ) -> PublishReport {
        let topics = self.topics(session_id);
        if topics.is_empty() {
            return PublishReport::default();
        }
        let frame = ServerFrame::Error {
            v: REALTIME_PROTOCOL_VERSION,
            seq: 0,
            code: code.into(),
            message: message.into(),
            retryable,
            session_id: Some(session_id.to_owned()),
            turn_id: Some(turn_id.to_owned()),
        };
        self.hub.publish(&topics, frame)
    }
}

#[cfg(test)]
mod tests {
    use super::super::frame::RealtimeSurface;
    use super::super::hub::{ConnectionIdentity, RealtimeHub, RealtimeHubConfig};
    use super::*;

    fn subscribed_hub() -> (RealtimeHub, RegisteredConnectionForTest) {
        let hub = RealtimeHub::new(RealtimeHubConfig::default());
        let registered = hub.register(ConnectionIdentity::user(
            "100001",
            "user-1",
            "instance.1",
            RealtimeSurface::Browser,
        ));
        registered.subscribe(
            &["session:session.1".to_owned(), "agent:agent.1".to_owned()],
            None,
        );
        (hub, RegisteredConnectionForTest { registered })
    }

    struct RegisteredConnectionForTest {
        registered: super::super::hub::RegisteredConnection,
    }

    #[test]
    fn a_turn_publisher_targets_the_session_agent_and_user_topics() {
        let publisher =
            RealtimeTurnPublisher::new(RealtimeHub::default(), "100001", "user-1", "agent.1");
        assert_eq!(
            vec![
                Topic::session("session.1"),
                Topic::agent("agent.1"),
                Topic::user("user-1")
            ],
            publisher.topics("session.1")
        );
        // An empty session publishes to the agent/user topics only.
        assert_eq!(
            vec![Topic::agent("agent.1"), Topic::user("user-1")],
            publisher.topics("")
        );
    }

    #[test]
    fn deltas_reach_a_subscribed_socket_once() {
        let (hub, mut subscriber) = subscribed_hub();
        let publisher = RealtimeTurnPublisher::new(hub.clone(), "100001", "user-1", "agent.1");
        let report = publisher.publish_delta("session.1", "turn.1", 0, "hello");
        assert_eq!(1, report.delivered, "both topics dedupe to one connection");

        let frames: Vec<ServerFrame> =
            std::iter::from_fn(|| subscriber.registered.frames.try_recv().ok()).collect();
        assert!(frames
            .iter()
            .any(|frame| matches!(frame, ServerFrame::Delta { delta, .. } if delta == "hello")));
    }

    #[test]
    fn a_redacted_event_carries_the_redaction_marker_not_the_payload() {
        use sdkwork_agent_kernel::{
            KernelEvent, KernelEventRedaction, KernelEventSeverity, KernelEventSource,
        };

        let (hub, mut subscriber) = subscribed_hub();
        let publisher = RealtimeTurnPublisher::new(hub, "100001", "user-1", "agent.1");
        let mut event = KernelEvent::new(
            "event.secret.1",
            "agent.message.updated",
            KernelEventSeverity::Info,
            "{\"apiKey\":\"sk-live-secret\"}",
        );
        event.source = KernelEventSource::Model;
        event.step_id = Some("item.1".to_owned());
        event.session_id = Some("session.1".to_owned());
        event.occurred_at = Some("2026-01-01T00:00:00Z".to_owned());
        event.redaction_classification = KernelEventRedaction::Secret;
        let report = publisher.publish_event(3, "session.1", "turn.1", &event);
        assert_eq!(1, report.delivered);

        let frames: Vec<ServerFrame> =
            std::iter::from_fn(|| subscriber.registered.frames.try_recv().ok()).collect();
        let event = frames
            .iter()
            .find_map(|frame| match frame {
                ServerFrame::Event { event, .. } => Some(event),
                _ => None,
            })
            .expect("an event frame");
        assert_eq!(
            serde_json::json!({"redacted": true}),
            event["payload"],
            "a Secret payload is replaced before it reaches the socket"
        );
        assert_eq!(
            "secret",
            event["redactionClassification"]
                .as_str()
                .unwrap_or_default()
        );
        assert!(!serde_json::to_string(event)
            .expect("event json")
            .contains("sk-live-secret"));
    }
}
