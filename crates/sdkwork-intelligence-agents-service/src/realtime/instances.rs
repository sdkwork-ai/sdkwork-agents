//! The client-instance registry: who is connected right now, and on what.
//!
//! Presence is derived, never stored as a mutable flag: a record is `online`
//! while its last heartbeat is inside the TTL. A record therefore cannot claim
//! liveness a dead socket did not prove.
//!
//! The default implementation is process-local. A deployment that must answer
//! presence across replicas supplies a store backed by shared storage; the
//! record shape and the TTL rule are the contract either way.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use sdkwork_agents_remote_transport::DeviceRole;

use super::frame::{PresenceSnapshot, RealtimeSurface, RealtimeTransport, Topic};
use super::hub::ConnectionId;

/// Identity of one client instance: the tuple presence is keyed by.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClientInstanceKey {
    pub tenant_id: String,
    pub user_id: String,
    pub device_id: String,
    pub instance_id: String,
}

impl ClientInstanceKey {
    pub fn new(
        tenant_id: impl Into<String>,
        user_id: impl Into<String>,
        device_id: impl Into<String>,
        instance_id: impl Into<String>,
    ) -> Self {
        Self {
            tenant_id: tenant_id.into(),
            user_id: user_id.into(),
            device_id: device_id.into(),
            instance_id: instance_id.into(),
        }
    }
}

/// One connected (or recently connected) client instance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientInstanceRecord {
    pub key: ClientInstanceKey,
    pub role: Option<DeviceRole>,
    pub surface: RealtimeSurface,
    pub transport: RealtimeTransport,
    pub connection_id: ConnectionId,
    pub connected_at: i64,
    pub last_heartbeat_at: i64,
    pub subscriptions: Vec<Topic>,
}

impl ClientInstanceRecord {
    /// Whether this instance counts as online at `now_ms`.
    pub fn is_online(&self, now_ms: i64, ttl_ms: i64) -> bool {
        now_ms.saturating_sub(self.last_heartbeat_at) <= ttl_ms
    }

    /// The presence view published to `user:<userId>`.
    pub fn snapshot(&self, online: bool) -> PresenceSnapshot {
        PresenceSnapshot {
            tenant_id: self.key.tenant_id.clone(),
            user_id: self.key.user_id.clone(),
            device_id: (!self.key.device_id.is_empty()).then(|| self.key.device_id.clone()),
            instance_id: self.key.instance_id.clone(),
            role: self.role,
            surface: self.surface,
            transport: self.transport,
            connection_id: self.connection_id.as_str().to_owned(),
            online,
            connected_at: self.connected_at,
            last_heartbeat_at: self.last_heartbeat_at,
            topics: self.subscriptions.iter().map(Topic::to_wire).collect(),
        }
    }
}

/// Presence store behind the realtime hub.
pub trait ClientInstanceStore: Send + Sync {
    /// How long a silent record stays online.
    fn ttl_ms(&self) -> i64;

    /// Inserts or replaces one instance record.
    fn register(&self, record: ClientInstanceRecord);

    /// Records a heartbeat; returns whether the instance was known.
    fn touch(&self, key: &ClientInstanceKey, at_ms: i64) -> bool;

    /// Replaces the instance's subscription list; returns whether it was known.
    fn set_subscriptions(&self, key: &ClientInstanceKey, subscriptions: Vec<Topic>) -> bool;

    /// Removes one instance and returns the record it held.
    fn remove(&self, key: &ClientInstanceKey) -> Option<ClientInstanceRecord>;

    fn get(&self, key: &ClientInstanceKey) -> Option<ClientInstanceRecord>;

    /// Every instance of one person, online or not.
    fn list_for_user(&self, tenant_id: &str, user_id: &str) -> Vec<ClientInstanceRecord>;

    /// Every instance the store knows about, across tenants and users.
    ///
    /// This is the administration view behind
    /// `GET /backend/v3/api/ai/client_instances`. Callers must apply their own
    /// tenant scope; the store does not infer one.
    fn list_all(&self) -> Vec<ClientInstanceRecord>;

    /// Every instance of one tenant, online or not.
    fn list_for_tenant(&self, tenant_id: &str) -> Vec<ClientInstanceRecord>;

    /// The instances of one person that are inside the TTL.
    fn online_for_user(
        &self,
        tenant_id: &str,
        user_id: &str,
        now_ms: i64,
    ) -> Vec<ClientInstanceRecord>;

    /// Removes and returns every record that fell outside the TTL.
    fn remove_expired(&self, now_ms: i64) -> Vec<ClientInstanceRecord>;
}

/// Process-local presence store.
#[derive(Clone)]
pub struct InMemoryClientInstanceRegistry {
    ttl_ms: i64,
    clock: Arc<dyn Fn() -> i64 + Send + Sync>,
    instances: Arc<Mutex<BTreeMap<ClientInstanceKey, ClientInstanceRecord>>>,
}

impl std::fmt::Debug for InMemoryClientInstanceRegistry {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("InMemoryClientInstanceRegistry")
            .field("ttl_ms", &self.ttl_ms)
            .finish_non_exhaustive()
    }
}

impl Default for InMemoryClientInstanceRegistry {
    fn default() -> Self {
        Self::new(super::hub::RealtimeHubConfig::default().heartbeat_timeout_ms as i64)
    }
}

impl InMemoryClientInstanceRegistry {
    pub fn new(ttl_ms: i64) -> Self {
        Self::with_clock(ttl_ms, Arc::new(system_now_ms))
    }

    /// A registry whose clock is injected (tests).
    pub fn with_clock(ttl_ms: i64, clock: Arc<dyn Fn() -> i64 + Send + Sync>) -> Self {
        Self {
            ttl_ms: ttl_ms.max(1_000),
            clock,
            instances: Arc::new(Mutex::new(BTreeMap::new())),
        }
    }

    pub fn now_ms(&self) -> i64 {
        (self.clock)()
    }

    pub fn len(&self) -> usize {
        self.lock().len()
    }

    pub fn is_empty(&self) -> bool {
        self.lock().is_empty()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, BTreeMap<ClientInstanceKey, ClientInstanceRecord>> {
        self.instances
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl ClientInstanceStore for InMemoryClientInstanceRegistry {
    fn ttl_ms(&self) -> i64 {
        self.ttl_ms
    }

    fn register(&self, record: ClientInstanceRecord) {
        self.lock().insert(record.key.clone(), record);
    }

    fn touch(&self, key: &ClientInstanceKey, at_ms: i64) -> bool {
        match self.lock().get_mut(key) {
            Some(record) => {
                record.last_heartbeat_at = at_ms;
                true
            }
            None => false,
        }
    }

    fn set_subscriptions(&self, key: &ClientInstanceKey, subscriptions: Vec<Topic>) -> bool {
        match self.lock().get_mut(key) {
            Some(record) => {
                record.subscriptions = subscriptions;
                true
            }
            None => false,
        }
    }

    fn remove(&self, key: &ClientInstanceKey) -> Option<ClientInstanceRecord> {
        self.lock().remove(key)
    }

    fn get(&self, key: &ClientInstanceKey) -> Option<ClientInstanceRecord> {
        self.lock().get(key).cloned()
    }

    fn list_for_user(&self, tenant_id: &str, user_id: &str) -> Vec<ClientInstanceRecord> {
        self.lock()
            .values()
            .filter(|record| record.key.tenant_id == tenant_id && record.key.user_id == user_id)
            .cloned()
            .collect()
    }

    fn list_all(&self) -> Vec<ClientInstanceRecord> {
        self.lock().values().cloned().collect()
    }

    fn list_for_tenant(&self, tenant_id: &str) -> Vec<ClientInstanceRecord> {
        self.lock()
            .values()
            .filter(|record| record.key.tenant_id == tenant_id)
            .cloned()
            .collect()
    }

    fn online_for_user(
        &self,
        tenant_id: &str,
        user_id: &str,
        now_ms: i64,
    ) -> Vec<ClientInstanceRecord> {
        let ttl = self.ttl_ms;
        self.list_for_user(tenant_id, user_id)
            .into_iter()
            .filter(|record| record.is_online(now_ms, ttl))
            .collect()
    }

    fn remove_expired(&self, now_ms: i64) -> Vec<ClientInstanceRecord> {
        let ttl = self.ttl_ms;
        let mut guard = self.lock();
        let expired: Vec<ClientInstanceKey> = guard
            .iter()
            .filter(|(_, record)| !record.is_online(now_ms, ttl))
            .map(|(key, _)| key.clone())
            .collect();
        expired
            .into_iter()
            .filter_map(|key| guard.remove(&key))
            .collect()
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
    use std::sync::atomic::{AtomicI64, Ordering};

    fn registry() -> (InMemoryClientInstanceRegistry, Arc<AtomicI64>) {
        let clock = Arc::new(AtomicI64::new(10_000));
        let reader = clock.clone();
        (
            InMemoryClientInstanceRegistry::with_clock(
                30_000,
                Arc::new(move || reader.load(Ordering::SeqCst)),
            ),
            clock,
        )
    }

    fn record(key: ClientInstanceKey) -> ClientInstanceRecord {
        ClientInstanceRecord {
            key,
            role: None,
            surface: RealtimeSurface::Browser,
            transport: RealtimeTransport::WebSocket,
            connection_id: ConnectionId::new("conn-1"),
            connected_at: 10_000,
            last_heartbeat_at: 10_000,
            subscriptions: vec![Topic::session("session.1")],
        }
    }

    #[test]
    fn instances_are_keyed_by_tenant_user_device_and_instance() {
        let (store, _) = registry();
        store.register(record(ClientInstanceKey::new(
            "100001",
            "user-1",
            "",
            "instance.1",
        )));
        store.register(record(ClientInstanceKey::new(
            "100001",
            "user-1",
            "",
            "instance.2",
        )));
        store.register(record(ClientInstanceKey::new(
            "100001",
            "user-2",
            "",
            "instance.1",
        )));
        store.register(record(ClientInstanceKey::new(
            "200002",
            "user-1",
            "",
            "instance.1",
        )));
        assert_eq!(4, store.len());
        assert_eq!(2, store.list_for_user("100001", "user-1").len());
        assert!(store
            .get(&ClientInstanceKey::new(
                "200002",
                "user-1",
                "",
                "instance.1"
            ))
            .is_some());
        assert!(store
            .get(&ClientInstanceKey::new(
                "200002",
                "user-2",
                "",
                "instance.1"
            ))
            .is_none());
    }

    #[test]
    fn online_is_derived_from_the_ttl_and_heartbeats() {
        let (store, clock) = registry();
        let key = ClientInstanceKey::new("100001", "user-1", "", "instance.1");
        store.register(record(key.clone()));

        clock.store(30_000, Ordering::SeqCst);
        assert_eq!(1, store.online_for_user("100001", "user-1", 30_000).len());
        assert!(
            !store
                .get(&key)
                .expect("record")
                .is_online(30_000 + 30_001, 30_000),
            "a record past the TTL is offline"
        );

        assert!(store.touch(&key, 30_000));
        assert_eq!(1, store.online_for_user("100001", "user-1", 30_000).len());
        assert!(!store.touch(&ClientInstanceKey::new("100001", "user-9", "", "x"), 1));
    }

    #[test]
    fn expired_records_are_removed_and_reported() {
        let (store, _) = registry();
        let live = ClientInstanceKey::new("100001", "user-1", "", "instance.1");
        let dead = ClientInstanceKey::new("100001", "user-1", "", "instance.2");
        store.register(record(live.clone()));
        store.register(record(dead.clone()));
        assert!(store.touch(&live, 100_000));

        let expired = store.remove_expired(100_000);
        assert_eq!(1, expired.len());
        assert_eq!(dead, expired[0].key);
        assert!(store.get(&live).is_some());
        assert!(store.get(&dead).is_none());
    }

    #[test]
    fn subscriptions_round_trip_into_the_presence_snapshot() {
        let (store, _) = registry();
        let key = ClientInstanceKey::new("100001", "user-1", "device.host.1", "instance.1");
        let mut entry = record(key.clone());
        entry.role = Some(DeviceRole::Host);
        entry.surface = RealtimeSurface::Host;
        store.register(entry);
        assert!(store.set_subscriptions(&key, vec![Topic::user("user-1"), Topic::agent("agent.1")]));

        let stored = store.get(&key).expect("record");
        let snapshot = stored.snapshot(true);
        assert_eq!(
            vec!["user:user-1".to_owned(), "agent:agent.1".to_owned()],
            snapshot.topics
        );
        assert_eq!(Some(DeviceRole::Host), snapshot.role);
        assert_eq!(Some("device.host.1".to_owned()), snapshot.device_id);
        assert!(snapshot.online);
    }

    #[test]
    fn removal_returns_the_record_it_held() {
        let (store, _) = registry();
        let key = ClientInstanceKey::new("100001", "user-1", "", "instance.1");
        store.register(record(key.clone()));
        assert!(store.remove(&key).is_some());
        assert!(store.remove(&key).is_none());
        assert!(store.is_empty());
    }

    #[test]
    fn the_administration_views_report_every_tenant_and_one_tenant() {
        let (store, _) = registry();
        store.register(record(ClientInstanceKey::new(
            "100001",
            "user-1",
            "device.host.1",
            "instance.1",
        )));
        store.register(record(ClientInstanceKey::new(
            "100001",
            "user-2",
            "",
            "instance.2",
        )));
        store.register(record(ClientInstanceKey::new(
            "200002",
            "user-1",
            "",
            "instance.1",
        )));

        assert_eq!(3, store.list_all().len());
        let tenant = store.list_for_tenant("100001");
        assert_eq!(2, tenant.len());
        assert!(tenant.iter().all(|record| record.key.tenant_id == "100001"));
        assert!(store.list_for_tenant("300003").is_empty());
    }
}
