//! Wire shapes of a remote-transport device identity and its tokens.
//!
//! These mirror the published `ds-harness-remote` device contract: the Host and
//! the Client each hold an independent device identity, and both authenticate
//! with their own access token. Nothing here carries a user session.

use serde::{Deserialize, Serialize};

/// Which side of a tunnel this device is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceRole {
    /// The computer running DSH that a tunnel connects to.
    Host,
    /// The application that connects to a Host.
    Client,
}

/// A device's public identity, as registered with the authority.
///
/// `identity_key` is the public half of the device's X25519 key, base64url. The
/// authority never sees, stores or forwards the private half.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceDescriptor {
    pub device_id: String,
    pub identity_key: String,
    pub role: DeviceRole,
    pub name: String,
    pub platform: String,
}

impl DeviceDescriptor {
    /// Rejects a descriptor that cannot be a real device identity.
    ///
    /// Ids and keys are constrained so a caller cannot register a device whose
    /// identity would later be ambiguous or unrepresentable on the wire.
    pub fn validate(&self) -> Result<(), RemoteTransportError> {
        if self.device_id.trim().is_empty() || self.device_id.len() > 128 {
            return Err(RemoteTransportError::InvalidDescriptor("deviceId"));
        }
        if self.identity_key.trim().is_empty() || self.identity_key.len() > 128 {
            return Err(RemoteTransportError::InvalidDescriptor("identityKey"));
        }
        if self.name.len() > 200 || self.platform.len() > 64 {
            return Err(RemoteTransportError::InvalidDescriptor("name/platform"));
        }
        Ok(())
    }
}

/// A freshly issued access/refresh pair.
///
/// Times are epoch milliseconds. The refresh token rotates on every use; the
/// access token is short-lived and refreshed with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceTokenPair {
    pub access_token: String,
    pub access_token_expires_at: i64,
    pub refresh_token: String,
    pub refresh_token_expires_at: i64,
}

/// Why a device request was refused.
///
/// The codes are stable: a client maps them to its own presentation and must not
/// have to parse prose.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RemoteTransportError {
    /// The descriptor cannot be registered (see [`DeviceDescriptor::validate`]).
    #[error("invalid device descriptor: {0}")]
    InvalidDescriptor(&'static str),
    /// No device with that id was ever registered.
    #[error("device not found")]
    DeviceNotFound,
    /// The device exists but was revoked; it must register again.
    #[error("device revoked")]
    DeviceRevoked,
    /// The id is registered to a different identity key or role.
    #[error("device identity mismatch")]
    IdentityMismatch,
    /// The account already holds as many devices as it may.
    #[error("device limit reached")]
    RateLimited,
    /// The presented access token is unknown or expired.
    #[error("access token invalid")]
    AccessTokenInvalid,
    /// The refresh token is unknown, expired, or already used.
    #[error("refresh token invalid")]
    RefreshTokenInvalid,
}

impl RemoteTransportError {
    /// The stable wire code for this failure.
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidDescriptor(_) => "INVALID_DESCRIPTOR",
            Self::DeviceNotFound => "DEVICE_NOT_FOUND",
            Self::DeviceRevoked => "DEVICE_REVOKED",
            Self::IdentityMismatch => "PEER_IDENTITY_MISMATCH",
            Self::RateLimited => "RATE_LIMITED",
            Self::AccessTokenInvalid => "AUTH_INVALID",
            Self::RefreshTokenInvalid => "REFRESH_INVALID",
        }
    }
}
