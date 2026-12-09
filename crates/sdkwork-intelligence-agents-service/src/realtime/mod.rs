//! Realtime WebSocket transport for the agents app-api surface.
//!
//! # Surfaces
//!
//! * `GET /app/v3/api/ai/realtime/ws` — `DualToken`. The HTTP handshake is the
//!   authentication; the identity comes from the verified IAM session the Web
//!   Framework resolved before the handler ran. Browser and agent surfaces
//!   subscribe here.
//! * `GET /app/v3/api/ai/devices/realtime/ws` — `Public`. A device access token
//!   may not ride a credential header on a public route, so it arrives in the
//!   first frame: `auth.init {deviceId, accessToken, protocolVersion,
//!   instanceId, surface}`, which must land within five seconds and is verified
//!   through [`sdkwork_agents_remote_transport::DeviceRegistry::authenticate`].
//!   `Origin` is re-checked against the deployment's security policy before the
//!   upgrade, because a WebSocket handshake is a credential-bearing simple
//!   request that never runs a CORS preflight.
//!
//! Both handlers are mounted in the same route tree as the rest of the app-api
//! surface, so a host that owns the single Web Framework layer (the canonical
//! composition) authenticates and classifies them before they run. A host that
//! wants the upgrade outside its pipeline can mount
//! [`build_realtime_ws_routes`] on its own; the handlers then answer refusals
//! themselves with the DSH envelope (`{ "error": { code, message, retryable } }`).
//! Either way, browser access to the device surface requires the deployment's
//! CORS allowlist: install [`CorsOriginPolicy`] with
//! [`AgentHttpState::with_realtime_origin_policy`](crate::AgentHttpState::with_realtime_origin_policy).
//! The served combined router (`build_served_combined_router`) does that
//! automatically. A raw-tree host that installs nothing keeps
//! [`DenyBrowserOrigins`], which still admits native clients.
//!
//! # Wire protocol (`v: 1`)
//!
//! Client → server: `auth.init`, `subscribe`, `unsubscribe`, `ack`, `ping`.
//! Server → client: `hello`, `auth.ok`, `subscribed`, `event`, `delta`,
//! `completion`, `error`, `presence`, `pong`.
//!
//! Every server frame carries a per-connection `seq`. `hello` is always `seq` 0.
//! A client acknowledges what it has applied with `ack`; the hub drops the
//! acknowledged prefix of its resume ring and replays whatever the ring still
//! holds when the client reconnects with `subscribe {resumeFrom, ...}`. A cursor
//! older than the ring is answered with `gap: true` instead of pretending the
//! missed frames can be recovered.
//!
//! The serving socket enforces the heartbeat itself: it pings every interval,
//! and any inbound frame (including the transport's automatic `pong`) refreshes
//! the connection; a silent connection is closed and its presence removed.
//! [`RealtimeHub::expire_idle`] exposes the same rule as a sweep for a
//! composition that would rather expire from a timer.
//!
//! An `event` frame reuses the `kernel-v1` event inner object the per-turn SSE
//! stream publishes, including its redaction rule: a `Secret` or `Regulated`
//! payload is replaced by `{"redacted": true}` before it is encoded, so no
//! realtime subscriber can observe a payload the SSE transport would hide.
//!
//! # Deliberate limitations of this pass
//!
//! * The hub, the presence registry and the replay ring are process-local. A
//!   client connected to replica A does not receive an event published on
//!   replica B, and the replay window survives neither a restart nor a
//!   connection that lands on another replica. Multi-replica fan-out needs a
//!   shared bus plus a shared presence/replay store; neither exists yet, and no
//!   database table is added in this pass.
//! * A device connection may subscribe to its own `user:<id>` presence only. The
//!   repository-backed authorizer that would prove session ownership for
//!   `session:<id>`/`agent:<id>` per device is the same missing persistent
//!   store, so device session fan-out stays closed rather than guessed.

mod frame;
mod hub;
mod instances;
mod origin;
mod publisher;
mod routes;

pub use frame::{
    ClientFrame, FrameError, PresenceSnapshot, RealtimeSurface, RealtimeTransport, ServerFrame,
    SubscriptionRejection, Topic, MAX_CLIENT_FRAME_BYTES, MAX_ID_BYTES, MAX_TOPICS_PER_FRAME,
    MAX_TOPIC_BYTES, REALTIME_PROTOCOL_VERSION,
};
pub use hub::{
    ConnectionId, ConnectionIdentity, DefaultTopicAuthorizer, EnqueueError, PublishReport,
    RealtimeHub, RealtimeHubConfig, RealtimeTopicAuthorizer, RegisteredConnection,
    SubscriptionOutcome,
};
pub use instances::{
    ClientInstanceKey, ClientInstanceRecord, ClientInstanceStore, InMemoryClientInstanceRegistry,
};
pub use origin::{CorsOriginPolicy, DenyBrowserOrigins, OriginRejection, RealtimeOriginPolicy};
pub use publisher::RealtimeTurnPublisher;
pub use routes::{build_realtime_ws_routes, DEVICE_REALTIME_WS_PATH, REALTIME_WS_PATH};

use std::sync::Arc;

/// Per-process realtime dependencies wired into [`AgentHttpState`].
///
/// The default is a fully in-memory runtime: a hub with the default bounds, an
/// in-memory presence registry with the same TTL, and an origin policy that
/// refuses every browser origin until the composition root installs the
/// deployment's CORS policy.
#[derive(Clone)]
pub struct RealtimeRuntime {
    pub(crate) hub: RealtimeHub,
    pub(crate) instances: Arc<dyn ClientInstanceStore>,
    pub(crate) origin_policy: Arc<dyn RealtimeOriginPolicy>,
}

impl std::fmt::Debug for RealtimeRuntime {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RealtimeRuntime")
            .field("hub", &self.hub)
            .field("ttl_ms", &self.instances.ttl_ms())
            .finish_non_exhaustive()
    }
}

impl Default for RealtimeRuntime {
    fn default() -> Self {
        let config = RealtimeHubConfig::default();
        Self {
            hub: RealtimeHub::new(config),
            instances: Arc::new(InMemoryClientInstanceRegistry::new(
                config.heartbeat_timeout_ms as i64,
            )),
            origin_policy: Arc::new(DenyBrowserOrigins),
        }
    }
}

impl RealtimeRuntime {
    pub fn new(
        hub: RealtimeHub,
        instances: Arc<dyn ClientInstanceStore>,
        origin_policy: Arc<dyn RealtimeOriginPolicy>,
    ) -> Self {
        Self {
            hub,
            instances,
            origin_policy,
        }
    }

    pub fn hub(&self) -> &RealtimeHub {
        &self.hub
    }

    pub fn instances(&self) -> &Arc<dyn ClientInstanceStore> {
        &self.instances
    }

    pub fn origin_policy(&self) -> &Arc<dyn RealtimeOriginPolicy> {
        &self.origin_policy
    }

    pub fn with_hub(mut self, hub: RealtimeHub) -> Self {
        self.hub = hub;
        self
    }

    pub fn with_instance_store(mut self, instances: Arc<dyn ClientInstanceStore>) -> Self {
        self.instances = instances;
        self
    }

    pub fn with_origin_policy(mut self, origin_policy: Arc<dyn RealtimeOriginPolicy>) -> Self {
        self.origin_policy = origin_policy;
        self
    }

    /// Publishes the online/offline view of one instance to `user:<userId>`.
    pub fn publish_presence(&self, record: &ClientInstanceRecord, online: bool) {
        if record.key.user_id.is_empty() {
            return;
        }
        let topic = Topic::user(record.key.user_id.clone());
        let frame = ServerFrame::Presence {
            v: REALTIME_PROTOCOL_VERSION,
            seq: 0,
            topic: topic.to_wire(),
            instance: record.snapshot(online),
        };
        self.hub.publish(&[topic], frame);
    }

    /// Publishes a `session`/`agent`/`user` event to every interested socket.
    pub fn publish(&self, topics: &[Topic], frame: ServerFrame) -> PublishReport {
        self.hub.publish(topics, frame)
    }

    /// Force-disconnects every connection carrying `instance_id` in `tenant_id`.
    ///
    /// This is the administration verb behind
    /// `DELETE /backend/v3/api/ai/client_instances/{instanceId}`. It closes the
    /// hub connection when one is still present (which also ends the serving
    /// socket task) and removes the presence record, then publishes the
    /// offline presence view. It returns the records it removed so the caller
    /// can distinguish "never connected" from "closed now".
    ///
    /// The store is process-local, exactly like the hub: a connection on
    /// another replica is not visible here and cannot be closed from this
    /// process. A shared presence store and a cross-replica control bus are
    /// required before this can be a cluster-wide force-disconnect.
    pub fn disconnect_instance(
        &self,
        tenant_id: &str,
        instance_id: &str,
    ) -> Vec<ClientInstanceRecord> {
        let instance_id = instance_id.trim();
        if tenant_id.trim().is_empty() || instance_id.is_empty() {
            return Vec::new();
        }
        let records: Vec<ClientInstanceRecord> = self
            .instances
            .list_for_tenant(tenant_id)
            .into_iter()
            .filter(|record| record.key.instance_id == instance_id)
            .collect();
        for record in &records {
            // Closing the connection drops the outbound sender, which wakes the
            // socket task and lets it tear its own side down.
            self.hub.close(&record.connection_id);
        }
        for record in &records {
            self.instances.remove(&record.key);
        }
        for record in &records {
            self.publish_presence(record, false);
        }
        records
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicI64, Ordering};

    #[test]
    fn the_default_runtime_is_in_memory_and_fails_closed_for_browsers() {
        let runtime = RealtimeRuntime::default();
        assert_eq!(0, runtime.hub().connection_count());
        assert_eq!(
            RealtimeHubConfig::default().heartbeat_timeout_ms as i64,
            runtime.instances().ttl_ms()
        );
        assert!(runtime.origin_policy().validate_origin(None).is_ok());
        assert!(runtime
            .origin_policy()
            .validate_origin(Some("https://evil.example"))
            .is_err());
    }

    #[test]
    fn builders_replace_each_part_independently() {
        let clock = Arc::new(AtomicI64::new(5));
        let reader = clock.clone();
        let hub = RealtimeHub::with_clock(
            RealtimeHubConfig::default(),
            Arc::new(move || reader.load(Ordering::SeqCst)),
        );
        let runtime = RealtimeRuntime::default()
            .with_hub(hub.clone())
            .with_instance_store(Arc::new(InMemoryClientInstanceRegistry::new(1_000)));
        assert_eq!(5, runtime.hub().now_ms());
        assert_eq!(1_000, runtime.instances().ttl_ms());
    }

    #[test]
    fn force_disconnect_closes_the_connection_and_removes_presence() {
        let runtime = RealtimeRuntime::default();
        let connection = runtime.hub().register(ConnectionIdentity::user(
            "100001",
            "user-1",
            "instance.1",
            RealtimeSurface::Browser,
        ));
        let key = ClientInstanceKey::new("100001", "user-1", "", "instance.1");
        let now = runtime.hub().now_ms();
        runtime.instances().register(ClientInstanceRecord {
            key: key.clone(),
            role: None,
            surface: RealtimeSurface::Browser,
            transport: RealtimeTransport::WebSocket,
            connection_id: connection.connection_id.clone(),
            connected_at: now,
            last_heartbeat_at: now,
            subscriptions: vec![Topic::user("user-1")],
        });
        assert_eq!(1, runtime.hub().connection_count());

        let removed = runtime.disconnect_instance("100001", "instance.1");
        assert_eq!(1, removed.len());
        assert_eq!(0, runtime.hub().connection_count());
        assert!(runtime.instances().get(&key).is_none());

        // A foreign tenant cannot address the instance, and a second attempt is
        // an empty result the handler maps to 404.
        runtime.instances().register(ClientInstanceRecord {
            key: key.clone(),
            role: None,
            surface: RealtimeSurface::Browser,
            transport: RealtimeTransport::WebSocket,
            connection_id: ConnectionId::new("conn-unknown"),
            connected_at: now,
            last_heartbeat_at: now,
            subscriptions: Vec::new(),
        });
        assert!(runtime
            .disconnect_instance("200002", "instance.1")
            .is_empty());
        assert!(runtime.instances().get(&key).is_some());
        assert_eq!(1, runtime.disconnect_instance("100001", "instance.1").len());
        assert!(runtime
            .disconnect_instance("100001", "instance.1")
            .is_empty());
    }
}
