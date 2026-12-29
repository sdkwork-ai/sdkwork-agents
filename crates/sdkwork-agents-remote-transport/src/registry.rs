//! The device authority: who may register, what a presented token proves, and
//! when a device stops being usable.
//!
//! Only token digests are retained. A copy of this state therefore cannot be
//! replayed to authenticate, and a leaked dump does not hand over live
//! credentials.

use std::collections::BTreeMap;
use std::sync::Arc;

use base64::Engine as _;
use rand::RngCore as _;
use sha2::{Digest as _, Sha256};

use crate::device::{DeviceDescriptor, DeviceTokenPair, RemoteTransportError};

/// Which SDKWork IAM principal a device acts for.
///
/// Resolved by this authority from the verified session, never accepted from the
/// request: a client must not be able to name its own tenant or organization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevicePrincipal {
    pub tenant_id: String,
    pub organization_id: Option<String>,
    pub user_id: String,
    pub session_id: Option<String>,
}

impl DevicePrincipal {
    /// The membership this device belongs to, derived server-side.
    pub fn membership_id(&self) -> String {
        match self.organization_id.as_deref() {
            Some(organization) if !organization.is_empty() && organization != "0" => {
                format!("org:{}:{}", self.tenant_id, organization)
            }
            _ => format!("tenant:{}", self.tenant_id),
        }
    }

    /// Whether both principals own the same tenant/organization/user scope.
    ///
    /// The IAM session id proves the login session of each request, but a
    /// device survives re-login: ownership is the person and organization,
    /// never the login session.
    pub fn same_owner(&self, other: &Self) -> bool {
        self.tenant_id == other.tenant_id
            && self.user_id == other.user_id
            && owner_organization(&self.organization_id) == owner_organization(&other.organization_id)
    }
}

fn owner_organization(value: &Option<String>) -> Option<&str> {
    value
        .as_deref()
        .filter(|organization| !organization.is_empty() && *organization != "0")
}

/// A registered device as the authority remembers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedDevice {
    pub descriptor: DeviceDescriptor,
    pub principal: DevicePrincipal,
    pub revoked: bool,
    pub last_seen_at: i64,
}

/// Operational bounds of one authority instance.
#[derive(Debug, Clone, Copy)]
pub struct RegistryLimits {
    /// Devices one principal may register.
    pub max_devices: usize,
    /// Lifetime of an issued access token.
    pub access_ttl_ms: i64,
    /// Lifetime of an issued refresh token from its last rotation.
    pub refresh_ttl_ms: i64,
}

impl Default for RegistryLimits {
    fn default() -> Self {
        Self {
            // A person has a handful of devices; 256 leaves room for a shared
            // workstation pool without letting one account exhaust memory.
            max_devices: 256,
            access_ttl_ms: 60 * 60 * 1_000,
            refresh_ttl_ms: 30 * 24 * 60 * 60 * 1_000,
        }
    }
}

#[derive(Debug, Clone)]
struct SavedToken {
    device_id: String,
    access: bool,
    expires_at: i64,
    used: bool,
}

/// In-memory device authority.
///
/// A deployment that must survive a restart supplies persistence behind this
/// type; the token rules above are the contract either way.
pub struct DeviceRegistry {
    limits: RegistryLimits,
    devices: BTreeMap<String, SavedDevice>,
    /// Token digest (hex) → the token's record.
    tokens: BTreeMap<String, SavedToken>,
    now: Arc<dyn Fn() -> i64 + Send + Sync>,
}

impl std::fmt::Debug for DeviceRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DeviceRegistry")
            .field("limits", &self.limits)
            .field("devices", &self.devices.len())
            .field("tokens", &self.tokens.len())
            .finish()
    }
}

fn digest(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn secret() -> String {
    let mut bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

impl DeviceRegistry {
    /// A registry with the given limits, reading time from the system clock.
    pub fn new(limits: RegistryLimits) -> Self {
        Self::with_clock(limits, Arc::new(system_now_ms))
    }

    /// A registry whose clock is injected (tests).
    pub fn with_clock(limits: RegistryLimits, now: Arc<dyn Fn() -> i64 + Send + Sync>) -> Self {
        Self {
            limits,
            devices: BTreeMap::new(),
            tokens: BTreeMap::new(),
            now,
        }
    }

    fn now_ms(&self) -> i64 {
        (self.now)()
    }

    /// Registers a device (or renews one that already exists) and returns its
    /// tokens.
    ///
    /// Re-registering the same id with the same identity and role is how a
    /// device recovers after losing its tokens; any other reuse of an id is an
    /// identity conflict and fails closed.
    pub fn register(
        &mut self,
        principal: DevicePrincipal,
        descriptor: DeviceDescriptor,
    ) -> Result<DeviceTokenPair, RemoteTransportError> {
        descriptor.validate()?;
        if let Some(existing) = self.devices.get(&descriptor.device_id) {
            if existing.revoked {
                return Err(RemoteTransportError::DeviceRevoked);
            }
            if existing.descriptor.identity_key != descriptor.identity_key
                || existing.descriptor.role != descriptor.role
            {
                return Err(RemoteTransportError::IdentityMismatch);
            }
            if !existing.principal.same_owner(&principal) {
                // A device cannot be moved to another person/organization by
                // re-registering the same id.
                return Err(RemoteTransportError::IdentityMismatch);
            }
        } else {
            let owned = self
                .devices
                .values()
                .filter(|device| !device.revoked && device.principal.same_owner(&principal))
                .count();
            if owned >= self.limits.max_devices {
                return Err(RemoteTransportError::RateLimited);
            }
        }

        let device_id = descriptor.device_id.clone();
        let previous_seen = self.devices.get(&device_id).map_or(0, |d| d.last_seen_at);
        self.devices.insert(
            device_id.clone(),
            SavedDevice {
                descriptor,
                principal,
                revoked: false,
                last_seen_at: previous_seen,
            },
        );
        // A fresh registration retires whatever that id held before.
        self.tokens.retain(|_, token| token.device_id != device_id);
        Ok(self.issue(&device_id))
    }

    /// Issues — and returns — a new token pair bound to `device_id`.
    fn issue(&mut self, device_id: &str) -> DeviceTokenPair {
        let now = self.now_ms();
        // Retired tokens of revoked devices are kept only long enough to
        // explain a refusal; drop the expired ones so they cannot accumulate.
        self.tokens.retain(|_, token| token.expires_at > now);
        let access_token = secret();
        let refresh_token = secret();
        let access_expires = now + self.limits.access_ttl_ms;
        let refresh_expires = now + self.limits.refresh_ttl_ms;
        self.tokens.insert(
            digest(&access_token),
            SavedToken {
                device_id: device_id.to_owned(),
                access: true,
                expires_at: access_expires,
                used: false,
            },
        );
        self.tokens.insert(
            digest(&refresh_token),
            SavedToken {
                device_id: device_id.to_owned(),
                access: false,
                expires_at: refresh_expires,
                used: false,
            },
        );
        DeviceTokenPair {
            access_token,
            access_token_expires_at: access_expires,
            refresh_token,
            refresh_token_expires_at: refresh_expires,
        }
    }

    /// Resolves a presented access token to its device.
    pub fn authenticate(
        &mut self,
        access_token: &str,
    ) -> Result<SavedDevice, RemoteTransportError> {
        let now = self.now_ms();
        let key = digest(access_token);
        let record = self
            .tokens
            .get(&key)
            .ok_or(RemoteTransportError::AccessTokenInvalid)?;
        if !record.access || record.expires_at <= now {
            return Err(RemoteTransportError::AccessTokenInvalid);
        }
        let device_id = record.device_id.clone();
        let device = self
            .devices
            .get_mut(&device_id)
            .ok_or(RemoteTransportError::DeviceNotFound)?;
        if device.revoked {
            return Err(RemoteTransportError::DeviceRevoked);
        }
        device.last_seen_at = now;
        Ok(device.clone())
    }

    /// Rotates a refresh token into a new pair.
    ///
    /// A refresh token is single-use: it is retired as soon as it is redeemed,
    /// so a replay is a refusal rather than a second valid session.
    pub fn rotate(
        &mut self,
        device_id: &str,
        refresh_token: &str,
    ) -> Result<DeviceTokenPair, RemoteTransportError> {
        let now = self.now_ms();
        let key = digest(refresh_token);
        let (is_access, used, expires_at, bound_device) = {
            let record = self
                .tokens
                .get(&key)
                .ok_or(RemoteTransportError::RefreshTokenInvalid)?;
            (
                record.access,
                record.used,
                record.expires_at,
                record.device_id.clone(),
            )
        };
        if is_access || used || expires_at <= now || bound_device != device_id {
            return Err(RemoteTransportError::RefreshTokenInvalid);
        }
        match self.devices.get_mut(device_id) {
            None => return Err(RemoteTransportError::DeviceNotFound),
            Some(device) if device.revoked => return Err(RemoteTransportError::DeviceRevoked),
            Some(device) => device.last_seen_at = now,
        }
        if let Some(record) = self.tokens.get_mut(&key) {
            record.used = true;
        }
        self.tokens
            .retain(|_, token| token.device_id != device_id || token.expires_at > now);
        Ok(self.issue(device_id))
    }

    /// Revokes a device and retires its tokens.
    pub fn revoke(&mut self, device_id: &str) -> Result<(), RemoteTransportError> {
        let device = self
            .devices
            .get_mut(device_id)
            .ok_or(RemoteTransportError::DeviceNotFound)?;
        device.revoked = true;
        // The pair is left to expire rather than deleted: a client presenting
        // it must learn "this device was revoked" (re-register) instead of
        // "unknown token" (refresh). Neither can ever authenticate, because the
        // device record is checked on every use.
        Ok(())
    }

    /// Every device that is still usable.
    pub fn list(&self) -> Vec<SavedDevice> {
        self.devices
            .values()
            .filter(|device| !device.revoked)
            .cloned()
            .collect()
    }

    /// One device by id.
    pub fn get(&self, device_id: &str) -> Result<SavedDevice, RemoteTransportError> {
        let device = self
            .devices
            .get(device_id)
            .ok_or(RemoteTransportError::DeviceNotFound)?;
        if device.revoked {
            return Err(RemoteTransportError::DeviceRevoked);
        }
        Ok(device.clone())
    }

    /// Every registered device, including revoked ones.
    ///
    /// This is the administration view. The caller-scoped peer discovery and
    /// authentication paths keep using [`Self::list`] and [`Self::get`], which
    /// hide revoked devices exactly as a client needs them to.
    pub fn list_all(&self) -> Vec<SavedDevice> {
        self.devices.values().cloned().collect()
    }

    /// One device by id, including a revoked one.
    ///
    /// `None` means the id was never registered; a revoked device is still
    /// returned with `revoked = true`, so administration can inspect and
    /// re-revoke it instead of guessing whether the id ever existed.
    pub fn find_including_revoked(&self, device_id: &str) -> Option<SavedDevice> {
        self.devices.get(device_id).cloned()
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
    use crate::device::DeviceRole;

    fn principal(user_id: &str) -> DevicePrincipal {
        DevicePrincipal {
            tenant_id: "100001".to_owned(),
            organization_id: Some("0".to_owned()),
            user_id: user_id.to_owned(),
            session_id: None,
        }
    }

    fn descriptor(device_id: &str, role: DeviceRole) -> DeviceDescriptor {
        DeviceDescriptor {
            device_id: device_id.to_owned(),
            identity_key: "u7Zq3l0jXb1kKk9wYy2m8Q".to_owned(),
            role,
            name: "Studio workstation".to_owned(),
            platform: "windows".to_owned(),
            client_version: Some("0.2.9".to_owned()),
            harness_version: (role == DeviceRole::Host).then(|| "0.1.0-rc.8".to_owned()),
        }
    }

    #[test]
    fn the_administration_view_keeps_revoked_devices_visible() {
        let mut registry = DeviceRegistry::new(RegistryLimits::default());
        registry
            .register(
                principal("user-1"),
                descriptor("device.host.1", DeviceRole::Host),
            )
            .expect("registration");
        registry
            .register(
                principal("user-2"),
                descriptor("device.client.1", DeviceRole::Client),
            )
            .expect("registration");
        registry.revoke("device.host.1").expect("revocation");

        // The client-facing view hides the revoked device.
        assert_eq!(1, registry.list().len());
        assert!(registry.get("device.host.1").is_err());

        // The administration view reports both, with the revoked flag.
        let all = registry.list_all();
        assert_eq!(2, all.len());
        let revoked = registry
            .find_including_revoked("device.host.1")
            .expect("revoked device stays inspectable");
        assert!(revoked.revoked);
        assert!(all.iter().any(|device| device.revoked));
        assert!(registry.find_including_revoked("device.unknown").is_none());
    }
}
