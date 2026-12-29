//! Contract tests of the device authority: registration, authentication,
//! rotation and revocation, plus the IAM session bridge.

use std::sync::Arc;

use sdkwork_agents_remote_transport::{
    issue_device_for_session, DeviceDescriptor, DevicePrincipal, DeviceRegistry, DeviceRole,
    RegistryLimits, RemoteTransportError, SessionPrincipal,
};

fn fixed_clock(start: i64) -> Arc<dyn Fn() -> i64 + Send + Sync> {
    let cell = Arc::new(std::sync::Mutex::new(start));
    Arc::new(move || *cell.lock().unwrap())
}

fn session() -> SessionPrincipal {
    SessionPrincipal {
        tenant_id: "100001".to_owned(),
        organization_id: None,
        user_id: "user-1".to_owned(),
        session_id: Some("session-1".to_owned()),
    }
}

fn descriptor(id: &str) -> DeviceDescriptor {
    DeviceDescriptor {
        device_id: id.to_owned(),
        identity_key: "u7Zq3l0jXb1kKk9wYy2m8Q".to_owned(),
        role: DeviceRole::Client,
        name: "Pixel".to_owned(),
        platform: "dsh-app-android".to_owned(),
        client_version: Some("0.6.4".to_owned()),
        harness_version: None,
    }
}

fn registry(now: i64) -> DeviceRegistry {
    DeviceRegistry::with_clock(RegistryLimits::default(), fixed_clock(now))
}

#[test]
fn a_verified_session_yields_usable_device_credentials() {
    let mut registry = registry(1_000);
    let pair = issue_device_for_session(&mut registry, &session(), descriptor("dev-1")).unwrap();

    let device = registry.authenticate(&pair.access_token).unwrap();
    assert_eq!(device.descriptor.device_id, "dev-1");
    assert_eq!(device.principal.membership_id(), "tenant:100001");
}

#[test]
fn an_incomplete_session_cannot_scope_a_device() {
    let mut registry = registry(1_000);
    let no_tenant = SessionPrincipal {
        tenant_id: String::new(),
        ..session()
    };
    assert_eq!(
        issue_device_for_session(&mut registry, &no_tenant, descriptor("dev-1")),
        Err(RemoteTransportError::InvalidDescriptor("tenant_id"))
    );

    // The bootstrap sentinel user "0" is not a person.
    let bootstrap_user = SessionPrincipal {
        user_id: "0".to_owned(),
        ..session()
    };
    assert_eq!(
        issue_device_for_session(&mut registry, &bootstrap_user, descriptor("dev-1")),
        Err(RemoteTransportError::InvalidDescriptor("user_id"))
    );
    assert!(registry.list().is_empty());
}

#[test]
fn a_reused_device_id_with_another_key_fails_closed() {
    let mut registry = registry(1_000);
    issue_device_for_session(&mut registry, &session(), descriptor("dev-1")).unwrap();

    let mut other = descriptor("dev-1");
    other.identity_key = "anotherKeyAAAAAAAAAAAA".to_owned();
    assert_eq!(
        issue_device_for_session(&mut registry, &session(), other),
        Err(RemoteTransportError::IdentityMismatch)
    );
}

#[test]
fn a_device_cannot_be_moved_to_another_person() {
    let mut registry = registry(1_000);
    issue_device_for_session(&mut registry, &session(), descriptor("dev-1")).unwrap();

    let intruder = SessionPrincipal {
        user_id: "user-2".to_owned(),
        ..session()
    };
    assert_eq!(
        issue_device_for_session(&mut registry, &intruder, descriptor("dev-1")),
        Err(RemoteTransportError::IdentityMismatch)
    );
}

#[test]
fn a_new_login_session_keeps_ownership_of_the_device() {
    let mut registry = registry(1_000);
    let first = issue_device_for_session(&mut registry, &session(), descriptor("dev-1")).unwrap();
    let next_login = SessionPrincipal {
        session_id: Some("session-2".to_owned()),
        ..session()
    };
    let renewed = issue_device_for_session(&mut registry, &next_login, descriptor("dev-1")).unwrap();
    assert_ne!(first.access_token, renewed.access_token);
    let device = registry.authenticate(&renewed.access_token).unwrap();
    let third_login = DevicePrincipal {
        tenant_id: "100001".to_owned(),
        organization_id: None,
        user_id: "user-1".to_owned(),
        session_id: Some("session-3".to_owned()),
    };
    assert!(device.principal.same_owner(&third_login));
    let other_org = DevicePrincipal {
        organization_id: Some("org-2".to_owned()),
        ..third_login
    };
    assert!(!device.principal.same_owner(&other_org));
}

#[test]
fn re_registration_retires_the_previous_pair() {
    let mut registry = registry(1_000);
    let first = issue_device_for_session(&mut registry, &session(), descriptor("dev-1")).unwrap();
    let second = issue_device_for_session(&mut registry, &session(), descriptor("dev-1")).unwrap();

    assert_ne!(first.access_token, second.access_token);
    assert_eq!(
        registry.authenticate(&first.access_token),
        Err(RemoteTransportError::AccessTokenInvalid)
    );
    assert!(registry.authenticate(&second.access_token).is_ok());
}

#[test]
fn a_refresh_token_is_single_use() {
    let mut registry = registry(1_000);
    let pair = issue_device_for_session(&mut registry, &session(), descriptor("dev-1")).unwrap();

    let rotated = registry.rotate("dev-1", &pair.refresh_token).unwrap();
    assert!(registry.authenticate(&rotated.access_token).is_ok());
    // Replaying the redeemed token is a refusal, not a second session.
    assert_eq!(
        registry.rotate("dev-1", &pair.refresh_token),
        Err(RemoteTransportError::RefreshTokenInvalid)
    );
}

#[test]
fn an_access_token_is_not_a_refresh_token() {
    let mut registry = registry(1_000);
    let pair = issue_device_for_session(&mut registry, &session(), descriptor("dev-1")).unwrap();
    assert_eq!(
        registry.rotate("dev-1", &pair.access_token),
        Err(RemoteTransportError::RefreshTokenInvalid)
    );
}

#[test]
fn a_refresh_token_cannot_rotate_another_device() {
    let mut registry = registry(1_000);
    let one = issue_device_for_session(&mut registry, &session(), descriptor("dev-1")).unwrap();
    issue_device_for_session(&mut registry, &session(), descriptor("dev-2")).unwrap();
    assert_eq!(
        registry.rotate("dev-2", &one.refresh_token),
        Err(RemoteTransportError::RefreshTokenInvalid)
    );
}

#[test]
fn an_expired_access_token_is_refused() {
    use std::sync::Mutex;
    let clock = Arc::new(Mutex::new(1_000i64));
    let reader = clock.clone();
    let mut registry = DeviceRegistry::with_clock(
        RegistryLimits {
            access_ttl_ms: 1_000,
            ..RegistryLimits::default()
        },
        Arc::new(move || *reader.lock().unwrap()),
    );
    let pair = issue_device_for_session(&mut registry, &session(), descriptor("dev-1")).unwrap();
    *clock.lock().unwrap() = 2_500;
    assert_eq!(
        registry.authenticate(&pair.access_token),
        Err(RemoteTransportError::AccessTokenInvalid)
    );
}

#[test]
fn revocation_retires_the_device_and_its_tokens() {
    let mut registry = registry(1_000);
    let pair = issue_device_for_session(&mut registry, &session(), descriptor("dev-1")).unwrap();

    registry.revoke("dev-1").unwrap();
    assert_eq!(
        registry.authenticate(&pair.access_token),
        Err(RemoteTransportError::DeviceRevoked)
    );
    assert_eq!(
        registry.rotate("dev-1", &pair.refresh_token),
        Err(RemoteTransportError::DeviceRevoked)
    );
    assert!(registry.list().is_empty());
    // Registering the revoked id again is refused: it must be a new identity.
    assert_eq!(
        issue_device_for_session(&mut registry, &session(), descriptor("dev-1")),
        Err(RemoteTransportError::DeviceRevoked)
    );
}

#[test]
fn the_device_limit_is_per_principal() {
    let mut registry = DeviceRegistry::with_clock(
        RegistryLimits {
            max_devices: 1,
            ..RegistryLimits::default()
        },
        fixed_clock(1_000),
    );
    issue_device_for_session(&mut registry, &session(), descriptor("dev-1")).unwrap();
    assert_eq!(
        issue_device_for_session(&mut registry, &session(), descriptor("dev-2")),
        Err(RemoteTransportError::RateLimited)
    );

    // Another person still has their own allowance.
    let other = SessionPrincipal {
        user_id: "user-2".to_owned(),
        ..session()
    };
    assert!(issue_device_for_session(&mut registry, &other, descriptor("dev-3")).is_ok());
}

#[test]
fn error_codes_are_stable() {
    assert_eq!(
        RemoteTransportError::DeviceNotFound.code(),
        "DEVICE_NOT_FOUND"
    );
    assert_eq!(RemoteTransportError::DeviceRevoked.code(), "DEVICE_REVOKED");
    assert_eq!(
        RemoteTransportError::IdentityMismatch.code(),
        "PEER_IDENTITY_MISMATCH"
    );
    assert_eq!(RemoteTransportError::RateLimited.code(), "RATE_LIMITED");
    assert_eq!(
        RemoteTransportError::AccessTokenInvalid.code(),
        "AUTH_INVALID"
    );
    assert_eq!(
        RemoteTransportError::RefreshTokenInvalid.code(),
        "REFRESH_INVALID"
    );
}
