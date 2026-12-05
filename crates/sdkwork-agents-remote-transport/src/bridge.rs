//! Turning a verified SDKWork IAM session into device credentials.
//!
//! This is the one place the two authorities meet. The application signs the
//! person in through SDKWork IAM exactly once; the tunnel then needs only a
//! device identity. Bridging here keeps that promise: the tunnel never grows a
//! second user login, and the device is always bound to a real, complete
//! session rather than to a profile object or an id passed in the request.

use crate::device::{DeviceDescriptor, DeviceTokenPair, RemoteTransportError};
use crate::registry::{DevicePrincipal, DeviceRegistry};

/// The parts of a verified IAM session this authority binds a device to.
///
/// Callers build this from the framework's verified session projection. A
/// client request must never be able to supply these values: they are the
/// server's answer, not the caller's claim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionPrincipal {
    pub tenant_id: String,
    pub organization_id: Option<String>,
    pub user_id: String,
    pub session_id: Option<String>,
}

impl SessionPrincipal {
    /// Rejects an incomplete projection.
    ///
    /// A session with no tenant or no user cannot scope a device, and "assume
    /// the default" would put the device in another tenant's membership. Fail
    /// closed instead.
    pub fn validate(&self) -> Result<(), RemoteTransportError> {
        if self.tenant_id.trim().is_empty() {
            return Err(RemoteTransportError::InvalidDescriptor("tenant_id"));
        }
        if self.user_id.trim().is_empty() || self.user_id == "0" {
            return Err(RemoteTransportError::InvalidDescriptor("user_id"));
        }
        Ok(())
    }

    fn into_principal(self) -> DevicePrincipal {
        DevicePrincipal {
            tenant_id: self.tenant_id,
            organization_id: self.organization_id,
            user_id: self.user_id,
            session_id: self.session_id,
        }
    }
}

/// Issues device credentials for an authenticated IAM session.
///
/// The returned pair is what a client stores to reach a Host. Re-calling it for
/// the same device id and identity returns a new pair and retires the previous
/// one, which is how a client recovers after losing local storage.
pub fn issue_device_for_session(
    registry: &mut DeviceRegistry,
    session: &SessionPrincipal,
    descriptor: DeviceDescriptor,
) -> Result<DeviceTokenPair, RemoteTransportError> {
    session.validate()?;
    descriptor.validate()?;
    registry.register(session.clone().into_principal(), descriptor)
}
