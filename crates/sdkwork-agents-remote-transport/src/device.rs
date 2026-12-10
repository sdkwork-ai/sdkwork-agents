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
///
/// The two version fields are discovery metadata, not identity: they tell a
/// peer which plugin/Harness build registered the device, so a Client can pick
/// a compatible feature set before it connects. Both are optional because an
/// older plugin omits them; the authority stores whatever it was given and
/// reports it back unchanged.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceDescriptor {
    pub device_id: String,
    pub identity_key: String,
    pub role: DeviceRole,
    pub name: String,
    pub platform: String,
    /// The plugin build that registered this device (`clientVersion`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_version: Option<String>,
    /// The Harness release the Host runs (`harnessVersion`).
    ///
    /// Host-only: a Client cannot know the Harness release of a Host it has
    /// not reached yet, so presenting one is a descriptor error rather than
    /// data to ignore.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub harness_version: Option<String>,
}

/// Maximum UTF-8 byte length of a reported plugin/Harness version.
const MAX_DEVICE_VERSION_BYTES: usize = 64;

/// Whether an optional reported version is within its wire bound.
fn version_is_bounded(version: &Option<String>) -> bool {
    version
        .as_deref()
        .is_none_or(|value| !value.is_empty() && value.len() <= MAX_DEVICE_VERSION_BYTES)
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
        if !version_is_bounded(&self.client_version) {
            return Err(RemoteTransportError::InvalidDescriptor("clientVersion"));
        }
        if !version_is_bounded(&self.harness_version) {
            return Err(RemoteTransportError::InvalidDescriptor("harnessVersion"));
        }
        // A Client descriptor may not carry a Harness release: the field
        // describes the Host's runtime, and accepting it on a Client would let
        // a peer display an authoritative-looking version nobody observed.
        if self.harness_version.is_some() && self.role != DeviceRole::Host {
            return Err(RemoteTransportError::InvalidDescriptor("harnessVersion"));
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

#[cfg(test)]
mod tests {
    use super::*;

    fn host() -> DeviceDescriptor {
        DeviceDescriptor {
            device_id: "device.host.1".to_owned(),
            identity_key: "u7Zq3l0jXb1kKk9wYy2m8Q".to_owned(),
            role: DeviceRole::Host,
            name: "Studio workstation".to_owned(),
            platform: "windows".to_owned(),
            client_version: None,
            harness_version: None,
        }
    }

    #[test]
    fn versions_are_camel_case_and_absent_fields_stay_off_the_wire() {
        let descriptor = host();
        let wire = serde_json::to_value(&descriptor).expect("descriptor serializes");
        assert_eq!("device.host.1", wire["deviceId"]);
        assert!(wire.get("clientVersion").is_none());
        assert!(wire.get("harnessVersion").is_none());

        // The plugin's registration payload always carries `clientVersion` and,
        // for a Host, `harnessVersion`; both must survive deserialization.
        let parsed: DeviceDescriptor = serde_json::from_value(serde_json::json!({
            "deviceId": "device.host.1",
            "identityKey": "u7Zq3l0jXb1kKk9wYy2m8Q",
            "role": "host",
            "name": "Studio workstation",
            "platform": "windows",
            "clientVersion": "0.2.9",
            "harnessVersion": "0.1.0-rc.8",
        }))
        .expect("plugin descriptor parses");
        assert_eq!(Some("0.2.9".to_owned()), parsed.client_version);
        assert_eq!(Some("0.1.0-rc.8".to_owned()), parsed.harness_version);
        parsed.validate().expect("bounded versions are valid");

        // The same descriptor keeps both fields on the way out.
        let wire = serde_json::to_value(&parsed).expect("descriptor serializes");
        assert_eq!("0.2.9", wire["clientVersion"]);
        assert_eq!("0.1.0-rc.8", wire["harnessVersion"]);
    }

    #[test]
    fn a_client_descriptor_parses_without_a_harness_version() {
        let parsed: DeviceDescriptor = serde_json::from_value(serde_json::json!({
            "deviceId": "device.client.1",
            "identityKey": "u7Zq3l0jXb1kKk9wYy2m8Q",
            "role": "client",
            "name": "Pixel",
            "platform": "dsh-app-android",
            "clientVersion": "0.6.4",
        }))
        .expect("client descriptor parses");
        assert_eq!(DeviceRole::Client, parsed.role);
        assert_eq!(None, parsed.harness_version);
        parsed.validate().expect("a client version is allowed");
    }

    #[test]
    fn versions_must_be_one_to_sixty_four_bytes_when_present() {
        for invalid in ["".to_owned(), "v".repeat(65)] {
            let mut descriptor = host();
            descriptor.client_version = Some(invalid);
            assert_eq!(
                Err(RemoteTransportError::InvalidDescriptor("clientVersion")),
                descriptor.validate()
            );
        }

        let mut descriptor = host();
        descriptor.client_version = Some("v".repeat(64));
        descriptor
            .validate()
            .expect("64 bytes is the inclusive limit");

        for invalid in ["".to_owned(), "v".repeat(65)] {
            let mut descriptor = host();
            descriptor.harness_version = Some(invalid);
            assert_eq!(
                Err(RemoteTransportError::InvalidDescriptor("harnessVersion")),
                descriptor.validate()
            );
        }
    }

    #[test]
    fn a_client_must_not_report_a_harness_version() {
        let mut descriptor = host();
        descriptor.role = DeviceRole::Client;
        descriptor.harness_version = Some("0.1.0-rc.8".to_owned());
        assert_eq!(
            Err(RemoteTransportError::InvalidDescriptor("harnessVersion")),
            descriptor.validate()
        );
    }

    #[test]
    fn descriptor_validation_codes_are_stable() {
        assert_eq!(
            RemoteTransportError::InvalidDescriptor("clientVersion").code(),
            "INVALID_DESCRIPTOR"
        );
        assert_eq!(
            RemoteTransportError::InvalidDescriptor("harnessVersion").code(),
            "INVALID_DESCRIPTOR"
        );
    }
}
