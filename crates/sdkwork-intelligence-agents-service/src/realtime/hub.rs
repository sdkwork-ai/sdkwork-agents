//! Per-process realtime fan-out: connections, topic subscriptions, sequence
//! numbers, the resume ring and the heartbeat/presence TTL.
//!
//! The hub is deliberately process-local and in-memory. A replica only knows
//! the sockets it accepted, so a client connected to replica A does not receive
//! events published on replica B. Multi-replica fan-out needs a shared bus (or a
//! sticky route at the ingress); see the module docs for the limitation this
//! pass documents rather than solves.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use sdkwork_agents_remote_transport::DeviceRole;
use tokio::sync::mpsc::{self, error::TrySendError};

use super::frame::{
    PresenceSnapshot, RealtimeSurface, RealtimeTransport, ServerFrame, SubscriptionRejection,
    Topic, MAX_TOPICS_PER_FRAME,
};

/// Operational bounds of one hub instance.
#[derive(Debug, Clone, Copy)]
pub struct RealtimeHubConfig {
    /// Bounded outbound channel per connection: a slow consumer is dropped, not
    /// allowed to grow the process heap.
    pub outbound_capacity: usize,
    /// Frames buffered per connection for a resume request.
    pub replay_capacity: usize,
    /// How often the server pings (and reports the cadence to the client).
    pub heartbeat_interval_ms: u64,
    /// How long a connection may go without any client activity before it is
    /// considered gone.
    pub heartbeat_timeout_ms: u64,
    /// Topics one connection may hold at the same time.
    pub max_topics_per_connection: usize,
}

impl Default for RealtimeHubConfig {
    fn default() -> Self {
        Self {
            outbound_capacity: 256,
            replay_capacity: 128,
            heartbeat_interval_ms: 15_000,
            heartbeat_timeout_ms: 45_000,
            max_topics_per_connection: 64,
        }
    }
}

impl RealtimeHubConfig {
    fn normalized(self) -> Self {
        Self {
            outbound_capacity: self.outbound_capacity.max(1),
            replay_capacity: self.replay_capacity.max(1),
            heartbeat_interval_ms: self.heartbeat_interval_ms.max(1_000),
            heartbeat_timeout_ms: self.heartbeat_timeout_ms.max(self.heartbeat_interval_ms),
            max_topics_per_connection: self.max_topics_per_connection.max(1),
        }
    }
}

/// Opaque identity of one accepted realtime connection.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConnectionId(String);

impl ConnectionId {
    /// Wraps an explicit id (a presence store restoring a record, and tests).
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ConnectionId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Who is behind a connection.
///
/// A device connection is registered before it authenticates (it must receive
/// `hello` first), so [`ConnectionIdentity::pending`] carries empty identifiers
/// until `auth.init` resolves them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionIdentity {
    pub tenant_id: String,
    pub user_id: String,
    pub device_id: Option<String>,
    pub instance_id: String,
    pub role: Option<DeviceRole>,
    pub surface: RealtimeSurface,
    pub transport: RealtimeTransport,
}

impl ConnectionIdentity {
    /// A connection that has upgraded but not yet proven who it is.
    pub fn pending(surface: RealtimeSurface, instance_id: impl Into<String>) -> Self {
        Self {
            tenant_id: String::new(),
            user_id: String::new(),
            device_id: None,
            instance_id: instance_id.into(),
            role: None,
            surface,
            transport: RealtimeTransport::WebSocket,
        }
    }

    /// A verified dual-token user session (browser or agent surface).
    pub fn user(
        tenant_id: impl Into<String>,
        user_id: impl Into<String>,
        instance_id: impl Into<String>,
        surface: RealtimeSurface,
    ) -> Self {
        Self {
            tenant_id: tenant_id.into(),
            user_id: user_id.into(),
            device_id: None,
            instance_id: instance_id.into(),
            role: None,
            surface,
            transport: RealtimeTransport::WebSocket,
        }
    }

    /// A verified device credential.
    pub fn device(
        tenant_id: impl Into<String>,
        user_id: impl Into<String>,
        device_id: impl Into<String>,
        instance_id: impl Into<String>,
        role: DeviceRole,
        surface: RealtimeSurface,
    ) -> Self {
        Self {
            tenant_id: tenant_id.into(),
            user_id: user_id.into(),
            device_id: Some(device_id.into()),
            instance_id: instance_id.into(),
            role: Some(role),
            surface,
            transport: RealtimeTransport::WebSocket,
        }
    }

    pub fn is_authenticated(&self) -> bool {
        !self.tenant_id.is_empty() && !self.user_id.is_empty()
    }
}

/// Decides whether an identity may subscribe to a topic.
///
/// The default authorizer is deliberately narrow: a session belongs to the
/// person who authenticated, and a device credential proves a tunnel peer, not
/// an account-wide read grant. A deployment that needs cross-device session
/// fan-out installs an authorizer backed by the session repository.
pub trait RealtimeTopicAuthorizer: Send + Sync {
    fn authorize(&self, identity: &ConnectionIdentity, topic: &Topic) -> bool;
}

/// Self-only topic authorization; see [`RealtimeTopicAuthorizer`].
#[derive(Debug, Clone, Copy, Default)]
pub struct DefaultTopicAuthorizer;

impl RealtimeTopicAuthorizer for DefaultTopicAuthorizer {
    fn authorize(&self, identity: &ConnectionIdentity, topic: &Topic) -> bool {
        if !identity.is_authenticated() {
            return false;
        }
        match topic {
            // Presence is published to the owning user and nobody else.
            Topic::User(user_id) => *user_id == identity.user_id,
            // Session and agent events are readable by the authenticated person
            // only, never by a device token.
            Topic::Session(_) | Topic::Agent(_) => identity.device_id.is_none(),
        }
    }
}

/// The result of one publish attempt.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PublishReport {
    /// Connections the frame was enqueued for.
    pub delivered: usize,
    /// Connections whose bounded channel was full; the frame is in their ring
    /// buffer and a resume can still recover it.
    pub dropped: usize,
    /// Connections that had gone away and were removed.
    pub removed: usize,
}

/// Why an enqueue failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnqueueError {
    /// The connection is not (or no longer) registered.
    UnknownConnection,
    /// The outbound channel is full.
    Overflow,
    /// The receiver is gone.
    Closed,
}

/// The result of a `subscribe`/`unsubscribe` request.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SubscriptionOutcome {
    pub granted: Vec<Topic>,
    pub removed: Vec<Topic>,
    pub rejected: Vec<SubscriptionRejection>,
    pub resumed_from: Option<u64>,
    pub replayed: usize,
    pub gap: bool,
}

struct RingEntry {
    seq: u64,
    frame: ServerFrame,
}

struct Connection {
    identity: ConnectionIdentity,
    sender: mpsc::Sender<ServerFrame>,
    next_seq: u64,
    last_delivered_seq: Option<u64>,
    last_acked_seq: Option<u64>,
    ring: VecDeque<RingEntry>,
    subscriptions: BTreeSet<Topic>,
    connected_at: i64,
    last_heartbeat_at: i64,
}

impl std::fmt::Debug for Connection {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Connection")
            .field("identity", &self.identity)
            .field("next_seq", &self.next_seq)
            .field("last_delivered_seq", &self.last_delivered_seq)
            .field("last_acked_seq", &self.last_acked_seq)
            .field("buffered", &self.ring.len())
            .field("subscriptions", &self.subscriptions.len())
            .field("last_heartbeat_at", &self.last_heartbeat_at)
            .finish()
    }
}

#[derive(Default)]
struct HubState {
    connections: BTreeMap<ConnectionId, Connection>,
    /// Topic → subscribers, so a publish never scans every connection.
    topics: BTreeMap<Topic, BTreeSet<ConnectionId>>,
    next_ordinal: u64,
}

struct HubInner {
    state: Mutex<HubState>,
    authorizer: Arc<dyn RealtimeTopicAuthorizer>,
    dropped_frames: AtomicU64,
}

/// In-memory realtime hub. Cloning shares the same connections.
#[derive(Clone)]
pub struct RealtimeHub {
    inner: Arc<HubInner>,
    config: RealtimeHubConfig,
    clock: Arc<dyn Fn() -> i64 + Send + Sync>,
}

impl std::fmt::Debug for RealtimeHub {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RealtimeHub")
            .field("config", &self.config)
            .finish()
    }
}

impl Default for RealtimeHub {
    fn default() -> Self {
        Self::new(RealtimeHubConfig::default())
    }
}

/// A registered connection, owned by the task that serves its socket.
pub struct RegisteredConnection {
    pub connection_id: ConnectionId,
    pub frames: mpsc::Receiver<ServerFrame>,
    hub: RealtimeHub,
}

impl RegisteredConnection {
    /// Splits the handle into the connection id, the outbound receiver and the
    /// shared hub, so a socket task can hold the receiver mutably while still
    /// calling hub methods for the same connection.
    pub fn into_parts(self) -> (ConnectionId, mpsc::Receiver<ServerFrame>, RealtimeHub) {
        (self.connection_id, self.frames, self.hub)
    }

    /// Adds topics and optionally replays buffered frames newer than a cursor.
    ///
    /// Buffered frames are re-sent with their original sequence numbers and the
    /// `subscribed` confirmation is stamped last, so the client sees a
    /// monotonically increasing tail before the confirmation that summarises it.
    pub fn subscribe(&self, topics: &[String], resume_from: Option<u64>) -> SubscriptionOutcome {
        self.hub.subscribe(&self.connection_id, topics, resume_from)
    }

    pub fn unsubscribe(&self, topics: &[String]) -> SubscriptionOutcome {
        self.hub.unsubscribe(&self.connection_id, topics)
    }

    pub fn acknowledge(&self, seq: u64) -> Option<u64> {
        self.hub.acknowledge(&self.connection_id, seq)
    }

    /// Records client liveness (any inbound frame counts).
    pub fn heartbeat(&self) -> i64 {
        let now = self.hub.now_ms();
        self.hub.touch(&self.connection_id, now);
        now
    }

    /// Queues one frame on this connection (server-originated replies).
    pub fn send(&self, frame: ServerFrame) -> Result<u64, EnqueueError> {
        self.hub.enqueue(&self.connection_id, frame)
    }

    /// Whether the connection has been silent for longer than the TTL.
    pub fn is_stale(&self, now_ms: i64) -> bool {
        self.hub.is_stale(&self.connection_id, now_ms)
    }

    pub fn subscriptions(&self) -> Vec<Topic> {
        self.hub.subscriptions_of(&self.connection_id)
    }

    pub fn close(&self) {
        self.hub.close(&self.connection_id);
    }
}

impl RealtimeHub {
    pub fn new(config: RealtimeHubConfig) -> Self {
        Self::with_authorizer(config, Arc::new(DefaultTopicAuthorizer))
    }

    pub fn with_authorizer(
        config: RealtimeHubConfig,
        authorizer: Arc<dyn RealtimeTopicAuthorizer>,
    ) -> Self {
        Self::with_clock_and_authorizer(config, authorizer, Arc::new(system_now_ms))
    }

    /// A hub whose clock is injected (tests).
    pub fn with_clock(
        config: RealtimeHubConfig,
        clock: Arc<dyn Fn() -> i64 + Send + Sync>,
    ) -> Self {
        Self::with_clock_and_authorizer(config, Arc::new(DefaultTopicAuthorizer), clock)
    }

    pub fn with_clock_and_authorizer(
        config: RealtimeHubConfig,
        authorizer: Arc<dyn RealtimeTopicAuthorizer>,
        clock: Arc<dyn Fn() -> i64 + Send + Sync>,
    ) -> Self {
        Self {
            inner: Arc::new(HubInner {
                state: Mutex::new(HubState::default()),
                authorizer,
                dropped_frames: AtomicU64::new(0),
            }),
            config: config.normalized(),
            clock,
        }
    }

    pub fn config(&self) -> RealtimeHubConfig {
        self.config
    }

    pub fn now_ms(&self) -> i64 {
        (self.clock)()
    }

    /// Frames discarded because a connection's bounded channel was full.
    pub fn dropped_frames(&self) -> u64 {
        self.inner.dropped_frames.load(Ordering::Relaxed)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HubState> {
        self.inner
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Registers a new connection, queues `hello` at `seq` 0 and hands the task
    /// the receiving end of its bounded outbound channel.
    pub fn register(&self, identity: ConnectionIdentity) -> RegisteredConnection {
        let now = self.now_ms();
        let (sender, receiver) = mpsc::channel(self.config.outbound_capacity);
        let connection_id = {
            let mut state = self.lock();
            let connection_id = ConnectionId(format!("conn-{}", state.next_ordinal));
            state.next_ordinal += 1;
            state.connections.insert(
                connection_id.clone(),
                Connection {
                    identity,
                    sender,
                    next_seq: 0,
                    last_delivered_seq: None,
                    last_acked_seq: None,
                    ring: VecDeque::new(),
                    subscriptions: BTreeSet::new(),
                    connected_at: now,
                    last_heartbeat_at: now,
                },
            );
            connection_id
        };
        let hello = ServerFrame::hello(
            connection_id.0.clone(),
            now,
            self.config.heartbeat_interval_ms,
            self.config.heartbeat_timeout_ms,
            self.config.replay_capacity,
        );
        let _ = self.enqueue(&connection_id, hello);
        RegisteredConnection {
            connection_id,
            frames: receiver,
            hub: self.clone(),
        }
    }

    /// Replaces a pending identity with the verified one.
    pub fn authenticate(
        &self,
        connection: &ConnectionId,
        identity: ConnectionIdentity,
    ) -> Result<(), EnqueueError> {
        let mut state = self.lock();
        let Some(entry) = state.connections.get_mut(connection) else {
            return Err(EnqueueError::UnknownConnection);
        };
        entry.identity = identity;
        Ok(())
    }

    pub fn identity(&self, connection: &ConnectionId) -> Option<ConnectionIdentity> {
        self.lock()
            .connections
            .get(connection)
            .map(|entry| entry.identity.clone())
    }

    /// Adds subscriptions, replaying buffered frames newer than `resume_from`.
    pub fn subscribe(
        &self,
        connection: &ConnectionId,
        topics: &[String],
        resume_from: Option<u64>,
    ) -> SubscriptionOutcome {
        let mut outcome = SubscriptionOutcome {
            resumed_from: resume_from,
            ..SubscriptionOutcome::default()
        };
        let mut replay: Vec<ServerFrame> = Vec::new();
        {
            let mut guard = self.lock();
            let state = &mut *guard;
            let authorizer = self.inner.authorizer.clone();
            let max_topics = self.config.max_topics_per_connection;
            let Some(entry) = state.connections.get_mut(connection) else {
                return outcome;
            };
            let identity = entry.identity.clone();
            for raw in topics.iter().take(MAX_TOPICS_PER_FRAME) {
                let topic = match Topic::parse(raw) {
                    Ok(topic) => topic,
                    Err(error) => {
                        outcome.rejected.push(SubscriptionRejection {
                            topic: raw.clone(),
                            code: error.code.to_owned(),
                        });
                        continue;
                    }
                };
                if !authorizer.authorize(&identity, &topic) {
                    outcome.rejected.push(SubscriptionRejection {
                        topic: topic.to_wire(),
                        code: "TOPIC_FORBIDDEN".to_owned(),
                    });
                    continue;
                }
                if !entry.subscriptions.contains(&topic) && entry.subscriptions.len() >= max_topics
                {
                    outcome.rejected.push(SubscriptionRejection {
                        topic: topic.to_wire(),
                        code: "TOPIC_LIMIT".to_owned(),
                    });
                    continue;
                }
                entry.subscriptions.insert(topic.clone());
                state
                    .topics
                    .entry(topic.clone())
                    .or_default()
                    .insert(connection.clone());
                outcome.granted.push(topic);
            }
            if let Some(cursor) = resume_from {
                let oldest = entry.ring.front().map(|buffered| buffered.seq);
                outcome.gap = oldest.is_some_and(|oldest| oldest > cursor.saturating_add(1));
                replay.extend(
                    entry
                        .ring
                        .iter()
                        .filter(|buffered| buffered.seq > cursor)
                        .map(|buffered| buffered.frame.clone()),
                );
            }
        }
        // Replay outside the lock: enqueueing takes it again per frame.
        for frame in replay {
            if self.send_raw(connection, frame).is_ok() {
                outcome.replayed += 1;
            }
        }
        let confirmation = ServerFrame::Subscribed {
            v: super::frame::REALTIME_PROTOCOL_VERSION,
            seq: 0,
            granted: outcome.granted.iter().map(Topic::to_wire).collect(),
            removed: Vec::new(),
            rejected: outcome.rejected.clone(),
            resumed_from: outcome.resumed_from,
            replayed: outcome.replayed,
            gap: outcome.gap,
        };
        let _ = self.enqueue(connection, confirmation);
        outcome
    }

    /// Removes subscriptions; the acknowledgement frame lists what went away.
    pub fn unsubscribe(&self, connection: &ConnectionId, topics: &[String]) -> SubscriptionOutcome {
        let mut outcome = SubscriptionOutcome::default();
        {
            let mut guard = self.lock();
            let state = &mut *guard;
            let Some(entry) = state.connections.get_mut(connection) else {
                return outcome;
            };
            for raw in topics.iter().take(MAX_TOPICS_PER_FRAME) {
                let topic = match Topic::parse(raw) {
                    Ok(topic) => topic,
                    Err(error) => {
                        outcome.rejected.push(SubscriptionRejection {
                            topic: raw.clone(),
                            code: error.code.to_owned(),
                        });
                        continue;
                    }
                };
                if entry.subscriptions.remove(&topic) {
                    if let Some(subscribers) = state.topics.get_mut(&topic) {
                        subscribers.remove(connection);
                        if subscribers.is_empty() {
                            state.topics.remove(&topic);
                        }
                    }
                    outcome.removed.push(topic);
                }
            }
        }
        let confirmation = ServerFrame::Subscribed {
            v: super::frame::REALTIME_PROTOCOL_VERSION,
            seq: 0,
            granted: Vec::new(),
            removed: outcome.removed.iter().map(Topic::to_wire).collect(),
            rejected: outcome.rejected.clone(),
            resumed_from: None,
            replayed: 0,
            gap: false,
        };
        let _ = self.enqueue(connection, confirmation);
        outcome
    }

    /// Records the highest sequence the client has acknowledged and drops the
    /// replay entries it can no longer need.
    pub fn acknowledge(&self, connection: &ConnectionId, seq: u64) -> Option<u64> {
        let mut state = self.lock();
        let entry = state.connections.get_mut(connection)?;
        let capped = entry
            .last_delivered_seq
            .map_or(seq, |delivered| seq.min(delivered));
        let acknowledged = entry
            .last_acked_seq
            .map_or(capped, |current| current.max(capped));
        entry.last_acked_seq = Some(acknowledged);
        while entry
            .ring
            .front()
            .is_some_and(|buffered| buffered.seq <= acknowledged)
        {
            entry.ring.pop_front();
        }
        Some(acknowledged)
    }

    /// Marks a connection alive at `now_ms`.
    pub fn touch(&self, connection: &ConnectionId, now_ms: i64) {
        if let Some(entry) = self.lock().connections.get_mut(connection) {
            entry.last_heartbeat_at = now_ms;
        }
    }

    /// Whether the connection missed its heartbeat window.
    pub fn is_stale(&self, connection: &ConnectionId, now_ms: i64) -> bool {
        self.lock()
            .connections
            .get(connection)
            .is_some_and(|entry| {
                now_ms.saturating_sub(entry.last_heartbeat_at)
                    > self.config.heartbeat_timeout_ms as i64
            })
    }

    /// Removes and returns every connection that outlived the heartbeat TTL.
    ///
    /// Dropping the connection drops its sender, which ends the socket task.
    pub fn expire_idle(&self, now_ms: i64) -> Vec<ConnectionId> {
        let stale: Vec<ConnectionId> = {
            let state = self.lock();
            state
                .connections
                .iter()
                .filter(|(_, entry)| {
                    now_ms.saturating_sub(entry.last_heartbeat_at)
                        > self.config.heartbeat_timeout_ms as i64
                })
                .map(|(connection_id, _)| connection_id.clone())
                .collect()
        };
        for connection_id in &stale {
            self.close(connection_id);
        }
        stale
    }

    /// Removes a connection and every subscription index entry it held.
    pub fn close(&self, connection: &ConnectionId) {
        let mut state = self.lock();
        let Some(entry) = state.connections.remove(connection) else {
            return;
        };
        for topic in entry.subscriptions {
            if let Some(subscribers) = state.topics.get_mut(&topic) {
                subscribers.remove(connection);
                if subscribers.is_empty() {
                    state.topics.remove(&topic);
                }
            }
        }
    }

    /// Publishes one frame to every connection subscribed to at least one of
    /// `topics`.
    ///
    /// The frame is cloned per connection because each one stamps its own
    /// sequence number.
    pub fn publish(&self, topics: &[Topic], frame: ServerFrame) -> PublishReport {
        let mut report = PublishReport::default();
        let mut targets: BTreeSet<ConnectionId> = BTreeSet::new();
        {
            let state = self.lock();
            for topic in topics {
                if let Some(subscribers) = state.topics.get(topic) {
                    targets.extend(subscribers.iter().cloned());
                }
            }
        }
        for connection_id in targets {
            match self.enqueue(&connection_id, frame.clone()) {
                Ok(_) => report.delivered += 1,
                Err(EnqueueError::Overflow) => report.dropped += 1,
                Err(_) => {
                    report.removed += 1;
                    self.close(&connection_id);
                }
            }
        }
        report
    }

    /// Stamps the next sequence number, buffers the frame for resume and
    /// queues it on the connection.
    pub fn enqueue(
        &self,
        connection: &ConnectionId,
        frame: ServerFrame,
    ) -> Result<u64, EnqueueError> {
        let replay_capacity = self.config.replay_capacity;
        let (seq, sender, queued) = {
            let mut state = self.lock();
            let Some(entry) = state.connections.get_mut(connection) else {
                return Err(EnqueueError::UnknownConnection);
            };
            let seq = entry.next_seq;
            entry.next_seq = seq.saturating_add(1);
            entry.last_delivered_seq = Some(seq);
            let mut frame = frame;
            frame.set_seq(seq);
            entry.ring.push_back(RingEntry {
                seq,
                frame: frame.clone(),
            });
            while entry.ring.len() > replay_capacity {
                entry.ring.pop_front();
            }
            (seq, entry.sender.clone(), frame)
        };
        match sender.try_send(queued) {
            Ok(()) => Ok(seq),
            Err(TrySendError::Full(_)) => {
                self.inner.dropped_frames.fetch_add(1, Ordering::Relaxed);
                Err(EnqueueError::Overflow)
            }
            Err(TrySendError::Closed(_)) => Err(EnqueueError::Closed),
        }
    }

    /// Sends a frame that already carries its sequence number (resume replay).
    fn send_raw(&self, connection: &ConnectionId, frame: ServerFrame) -> Result<(), EnqueueError> {
        let sender = {
            let state = self.lock();
            let Some(entry) = state.connections.get(connection) else {
                return Err(EnqueueError::UnknownConnection);
            };
            entry.sender.clone()
        };
        match sender.try_send(frame) {
            Ok(()) => Ok(()),
            Err(TrySendError::Full(_)) => {
                self.inner.dropped_frames.fetch_add(1, Ordering::Relaxed);
                Err(EnqueueError::Overflow)
            }
            Err(TrySendError::Closed(_)) => Err(EnqueueError::Closed),
        }
    }

    pub fn connection_count(&self) -> usize {
        self.lock().connections.len()
    }

    pub fn connections(&self) -> Vec<ConnectionId> {
        self.lock().connections.keys().cloned().collect()
    }

    pub fn subscriptions_of(&self, connection: &ConnectionId) -> Vec<Topic> {
        self.lock()
            .connections
            .get(connection)
            .map(|entry| entry.subscriptions.iter().cloned().collect())
            .unwrap_or_default()
    }

    pub fn subscribers_of(&self, topic: &Topic) -> usize {
        self.lock()
            .topics
            .get(topic)
            .map(BTreeSet::len)
            .unwrap_or(0)
    }

    /// Buffered (unacknowledged or undelivered) frames held for a resume.
    pub fn buffered_frames(&self, connection: &ConnectionId) -> usize {
        self.lock()
            .connections
            .get(connection)
            .map(|entry| entry.ring.len())
            .unwrap_or(0)
    }

    pub fn last_delivered_seq(&self, connection: &ConnectionId) -> Option<u64> {
        self.lock()
            .connections
            .get(connection)
            .and_then(|entry| entry.last_delivered_seq)
    }

    pub fn last_acked_seq(&self, connection: &ConnectionId) -> Option<u64> {
        self.lock()
            .connections
            .get(connection)
            .and_then(|entry| entry.last_acked_seq)
    }

    pub fn connected_at(&self, connection: &ConnectionId) -> Option<i64> {
        self.lock()
            .connections
            .get(connection)
            .map(|entry| entry.connected_at)
    }

    /// Presence view of one live connection.
    pub fn presence_of(&self, connection: &ConnectionId, now_ms: i64) -> Option<PresenceSnapshot> {
        let state = self.lock();
        let entry = state.connections.get(connection)?;
        Some(PresenceSnapshot {
            tenant_id: entry.identity.tenant_id.clone(),
            user_id: entry.identity.user_id.clone(),
            device_id: entry.identity.device_id.clone(),
            instance_id: entry.identity.instance_id.clone(),
            role: entry.identity.role,
            surface: entry.identity.surface,
            transport: entry.identity.transport,
            connection_id: connection.0.clone(),
            online: now_ms.saturating_sub(entry.last_heartbeat_at)
                <= self.config.heartbeat_timeout_ms as i64,
            connected_at: entry.connected_at,
            last_heartbeat_at: entry.last_heartbeat_at,
            topics: entry.subscriptions.iter().map(Topic::to_wire).collect(),
        })
    }
}

fn system_now_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicI64;

    fn fixed_clock(start: i64) -> (Arc<AtomicI64>, Arc<dyn Fn() -> i64 + Send + Sync>) {
        let shared = Arc::new(AtomicI64::new(start));
        let reader = shared.clone();
        (shared, Arc::new(move || reader.load(Ordering::SeqCst)))
    }

    fn test_hub() -> (RealtimeHub, Arc<AtomicI64>) {
        let (clock, reader) = fixed_clock(1_000);
        (
            RealtimeHub::with_clock(RealtimeHubConfig::default(), reader),
            clock,
        )
    }

    fn user_identity(user_id: &str) -> ConnectionIdentity {
        ConnectionIdentity::user(
            "100001",
            user_id,
            format!("instance.{user_id}"),
            RealtimeSurface::Browser,
        )
    }

    fn drain(receiver: &mut mpsc::Receiver<ServerFrame>) -> Vec<ServerFrame> {
        let mut frames = Vec::new();
        while let Ok(frame) = receiver.try_recv() {
            frames.push(frame);
        }
        frames
    }

    fn delta(topic: &Topic, index: u64) -> ServerFrame {
        ServerFrame::Delta {
            v: 1,
            seq: 0,
            topic: topic.to_wire(),
            session_id: "session.1".to_owned(),
            turn_id: "turn.1".to_owned(),
            index,
            delta: format!("chunk-{index}"),
        }
    }

    #[test]
    fn registration_stamps_hello_with_sequence_zero() {
        let (hub, _) = test_hub();
        let mut registered = hub.register(user_identity("user-1"));
        let frames = drain(&mut registered.frames);
        assert_eq!(1, frames.len());
        match &frames[0] {
            ServerFrame::Hello {
                seq, connection_id, ..
            } => {
                assert_eq!(0, *seq);
                assert_eq!(registered.connection_id.as_str(), connection_id);
            }
            other => panic!("first frame must be hello, got {other:?}"),
        }
        assert_eq!(1, hub.connection_count());
    }

    #[test]
    fn subscriptions_route_only_to_the_subscribed_connection() {
        let (hub, _) = test_hub();
        let subscriber = hub.register(user_identity("user-1"));
        let other = hub.register(user_identity("user-1"));
        let topic = Topic::session("session.1");
        let outcome = subscriber.subscribe(&[topic.to_wire()], None);
        assert_eq!(vec![topic.clone()], outcome.granted);
        assert!(outcome.rejected.is_empty());
        assert_eq!(1, hub.subscribers_of(&topic));

        let report = hub.publish(std::slice::from_ref(&topic), delta(&topic, 0));
        assert_eq!(1, report.delivered);

        let mut subscriber = subscriber;
        let mut other = other;
        let received = drain(&mut subscriber.frames);
        let delivered: Vec<&ServerFrame> = received
            .iter()
            .filter(|frame| matches!(frame, ServerFrame::Delta { .. }))
            .collect();
        assert_eq!(1, delivered.len());
        assert!(drain(&mut other.frames)
            .iter()
            .all(|frame| !matches!(frame, ServerFrame::Delta { .. })));

        // The confirmation is the last frame on the wire.
        assert!(received
            .iter()
            .any(|frame| matches!(frame, ServerFrame::Subscribed { .. })));
    }

    #[test]
    fn a_connection_cannot_subscribe_to_another_users_presence() {
        let (hub, _) = test_hub();
        let registered = hub.register(user_identity("user-1"));
        let outcome = registered.subscribe(&["user:user-2".to_owned()], None);
        assert!(outcome.granted.is_empty());
        assert_eq!(
            "TOPIC_FORBIDDEN", outcome.rejected[0].code,
            "presence topics are self-only"
        );
        assert_eq!(0, hub.subscribers_of(&Topic::user("user-2")));
    }

    #[test]
    fn a_device_credential_cannot_read_session_topics() {
        let (hub, _) = test_hub();
        let registered = hub.register(ConnectionIdentity::device(
            "100001",
            "user-1",
            "device.host.1",
            "instance.1",
            DeviceRole::Host,
            RealtimeSurface::Host,
        ));
        let outcome = registered.subscribe(&["session:session.1".to_owned()], None);
        assert!(outcome.granted.is_empty());
        assert_eq!("TOPIC_FORBIDDEN", outcome.rejected[0].code);

        let presence = registered.subscribe(&["user:user-1".to_owned()], None);
        assert_eq!(1, presence.granted.len());
    }

    #[test]
    fn sequence_numbers_are_per_connection_and_acknowledgement_trims_the_ring() {
        let (hub, _) = test_hub();
        let first = hub.register(user_identity("user-1"));
        let second = hub.register(user_identity("user-1"));
        let topic = Topic::session("session.1");
        first.subscribe(&[topic.to_wire()], None);
        second.subscribe(&[topic.to_wire()], None);

        for index in 0..3 {
            hub.publish(std::slice::from_ref(&topic), delta(&topic, index));
        }
        // hello(0) + subscribed(1) + three deltas(2,3,4)
        assert_eq!(Some(4), hub.last_delivered_seq(&first.connection_id));
        assert_eq!(Some(4), hub.last_delivered_seq(&second.connection_id));

        assert_eq!(
            Some(4),
            first.acknowledge(4),
            "acknowledging the tail returns the acknowledged cursor"
        );
        assert_eq!(0, hub.buffered_frames(&first.connection_id));
        assert_eq!(
            5,
            hub.buffered_frames(&second.connection_id),
            "an unacknowledged connection keeps its whole ring"
        );
        // A late ack never rewinds the cursor.
        assert_eq!(Some(4), first.acknowledge(1));
    }

    #[test]
    fn resume_replays_frames_after_the_cursor_without_rewriting_sequences() {
        let (hub, _) = test_hub();
        let mut subscriber = hub.register(user_identity("user-1"));
        let topic = Topic::session("session.1");
        subscriber.subscribe(&[topic.to_wire()], None);
        for index in 0..3 {
            hub.publish(std::slice::from_ref(&topic), delta(&topic, index));
        }
        // Client saw 2 and 3 but not 4; it reconnects and resumes after 3.
        subscriber.acknowledge(3);
        // Discard what the live connection already received; only the replay
        // that follows the reconnect matters.
        drain(&mut subscriber.frames);
        let resumed = subscriber.subscribe(&[topic.to_wire()], Some(3));
        assert_eq!(Some(3), resumed.resumed_from);
        assert_eq!(1, resumed.replayed);
        assert!(!resumed.gap);
        let frames = drain(&mut subscriber.frames);
        let replayed: Vec<u64> = frames
            .iter()
            .filter(|frame| matches!(frame, ServerFrame::Delta { .. }))
            .map(ServerFrame::seq)
            .collect();
        assert_eq!(vec![4], replayed, "the replay keeps its original sequence");
        assert!(matches!(
            frames.last(),
            Some(ServerFrame::Subscribed { replayed: 1, .. })
        ));
    }

    #[test]
    fn resume_past_the_ring_reports_a_gap() {
        let (hub, _) = test_hub();
        let subscriber = hub.register(user_identity("user-1"));
        let topic = Topic::session("session.1");
        subscriber.subscribe(&[topic.to_wire()], None);
        for index in 0..4 {
            hub.publish(std::slice::from_ref(&topic), delta(&topic, index));
        }
        // hello(0), subscribed(1), four deltas (2..=5).
        subscriber.acknowledge(5);
        // Nothing buffered after the tail: a resume at 4 has nothing to replay.
        let caught_up = subscriber.subscribe(&[], Some(5));
        assert_eq!(0, caught_up.replayed);
        assert!(!caught_up.gap);

        // A cursor older than the oldest buffered frame is a gap.
        let gap = subscriber.subscribe(&[], Some(0));
        assert!(gap.gap, "a cursor older than the ring must report a gap");
    }

    #[test]
    fn unsubscribe_removes_the_topic_index() {
        let (hub, _) = test_hub();
        let registered = hub.register(user_identity("user-1"));
        let topic = Topic::session("session.1");
        registered.subscribe(&[topic.to_wire()], None);
        let outcome = registered.unsubscribe(&[topic.to_wire()]);
        assert_eq!(vec![topic.clone()], outcome.removed);
        assert_eq!(0, hub.subscribers_of(&topic));
        assert_eq!(0, registered.subscriptions().len());
    }

    #[test]
    fn presence_ttl_expires_idle_connections() {
        let (hub, clock) = test_hub();
        let idle = hub.register(user_identity("user-1"));
        let alive = hub.register(user_identity("user-2"));

        clock.store(1_000 + 60_000, Ordering::SeqCst);
        hub.touch(&alive.connection_id, 1_000 + 60_000);
        assert!(idle.is_stale(1_000 + 60_000));
        assert!(!alive.is_stale(1_000 + 60_000));

        let expired = hub.expire_idle(1_000 + 60_000);
        assert_eq!(vec![idle.connection_id.clone()], expired);
        assert_eq!(1, hub.connection_count());
        // The removed connection no longer holds state or subscriptions.
        assert!(hub.last_delivered_seq(&idle.connection_id).is_none());
        assert_eq!(0, hub.subscribers_of(&Topic::user("user-1")));
    }

    #[test]
    fn presence_snapshots_derive_online_from_the_ttl() {
        let (hub, clock) = test_hub();
        let registered = hub.register(ConnectionIdentity::device(
            "100001",
            "user-1",
            "device.host.1",
            "instance.1",
            DeviceRole::Host,
            RealtimeSurface::Host,
        ));
        let snapshot = hub
            .presence_of(&registered.connection_id, 1_000)
            .expect("registered connection");
        assert!(snapshot.online);
        assert_eq!(
            "device.host.1",
            snapshot.device_id.clone().unwrap_or_default()
        );
        assert_eq!("host", snapshot.surface.as_str());

        clock.store(1_000 + 60_000, Ordering::SeqCst);
        let stale = hub
            .presence_of(&registered.connection_id, 1_000 + 60_000)
            .expect("registered connection");
        assert!(!stale.online);
    }

    #[test]
    fn a_full_outbound_channel_drops_the_frame_but_keeps_it_for_resume() {
        let clock = Arc::new(AtomicI64::new(1_000));
        let hub = RealtimeHub::with_clock(
            RealtimeHubConfig {
                outbound_capacity: 1,
                ..RealtimeHubConfig::default()
            },
            {
                let reader = clock.clone();
                Arc::new(move || reader.load(Ordering::SeqCst))
            },
        );
        let registered = hub.register(user_identity("user-1"));
        let topic = Topic::session("session.1");
        registered.subscribe(&[topic.to_wire()], None);
        // hello occupies the single slot and the confirmation is dropped, then
        // the publish overflows as well.
        let report = hub.publish(std::slice::from_ref(&topic), delta(&topic, 0));
        assert_eq!(1, report.dropped);
        assert_eq!(2, hub.dropped_frames());
        assert!(
            hub.buffered_frames(&registered.connection_id) >= 1,
            "an overflowed frame stays in the resume ring"
        );
    }
}
