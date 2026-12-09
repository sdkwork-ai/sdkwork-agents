//! Browser-origin admission for the realtime WebSocket surfaces.
//!
//! A WebSocket handshake is a simple request: the browser attaches cookies for
//! the target origin and does not run a CORS preflight. A cross-site page can
//! therefore open a socket with the victim's cookies unless the server checks
//! `Origin` itself, which is why the device surface re-checks it before the
//! upgrade rather than only classifying the route.
//!
//! Native clients (the DSH Host/Client) send no `Origin` at all; an absent
//! header is admitted because it cannot be a browser. Whether a *browser*
//! origin is admitted is decided by the deployment's CORS policy, installed by
//! the composition root. The default policy refuses every browser origin, so a
//! deployment that forgets to install one fails closed.

/// Why a browser origin was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginRejection {
    pub code: &'static str,
    pub message: String,
}

impl OriginRejection {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            code: "ORIGIN_REJECTED",
            message: message.into(),
        }
    }
}

/// Decides whether a browser `Origin` may open a realtime socket.
pub trait RealtimeOriginPolicy: Send + Sync {
    fn validate_origin(&self, origin: Option<&str>) -> Result<(), OriginRejection>;
}

fn browser_origin(origin: Option<&str>) -> Option<&str> {
    origin.map(str::trim).filter(|value| !value.is_empty())
}

/// Refuses every browser origin and admits clients that send none.
///
/// This is the default: a deployment must opt into browser access by installing
/// the CORS-backed policy, so no browser page can open a socket by accident.
#[derive(Debug, Clone, Copy, Default)]
pub struct DenyBrowserOrigins;

impl RealtimeOriginPolicy for DenyBrowserOrigins {
    fn validate_origin(&self, origin: Option<&str>) -> Result<(), OriginRejection> {
        match browser_origin(origin) {
            None => Ok(()),
            Some(origin) => Err(OriginRejection::new(format!(
                "browser origin {origin} is not admitted by the realtime surface; \
                 install the CORS-backed origin policy to allow it"
            ))),
        }
    }
}

/// Admits the browser origins the deployment's CORS allowlist contains.
///
/// The same [`sdkwork_web_core::SecurityPolicy`] that gates the HTTP pipeline is
/// reused, so a browser origin that cannot call the app-api over HTTP cannot
/// open a realtime socket either.
pub struct CorsOriginPolicy {
    policy: sdkwork_web_core::SecurityPolicy,
}

impl std::fmt::Debug for CorsOriginPolicy {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CorsOriginPolicy")
            .field("allow_all_origins", &self.policy.cors.allow_all_origins)
            .field("allowed_origins", &self.policy.cors.allowed_origins.len())
            .finish()
    }
}

impl CorsOriginPolicy {
    pub fn new(policy: sdkwork_web_core::SecurityPolicy) -> Self {
        Self { policy }
    }

    pub fn security_policy(&self) -> &sdkwork_web_core::SecurityPolicy {
        &self.policy
    }
}

impl RealtimeOriginPolicy for CorsOriginPolicy {
    fn validate_origin(&self, origin: Option<&str>) -> Result<(), OriginRejection> {
        let Some(origin) = browser_origin(origin) else {
            return Ok(());
        };
        self.policy
            .cors
            .validate_origin_value(origin)
            .map_err(|_| OriginRejection::new(format!("browser origin {origin} is not allowed")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_policy_admits_native_clients_and_refuses_browsers() {
        let policy = DenyBrowserOrigins;
        assert!(policy.validate_origin(None).is_ok());
        assert!(policy.validate_origin(Some("  ")).is_ok());
        let rejection = policy
            .validate_origin(Some("https://evil.example"))
            .expect_err("a browser origin must be refused");
        assert_eq!("ORIGIN_REJECTED", rejection.code);
    }

    #[test]
    fn the_cors_policy_admits_only_allowlisted_browser_origins() {
        let mut security = sdkwork_web_core::SecurityPolicy::default();
        security
            .cors
            .allowed_origins
            .push("https://agents.sdkwork.com".to_owned());
        let policy = CorsOriginPolicy::new(security);
        assert!(policy.validate_origin(None).is_ok());
        assert!(policy
            .validate_origin(Some("https://agents.sdkwork.com"))
            .is_ok());
        assert!(policy
            .validate_origin(Some("https://evil.example"))
            .is_err());
    }

    #[test]
    fn an_allow_all_development_policy_admits_a_loopback_browser_origin() {
        let mut security = sdkwork_web_core::SecurityPolicy::default();
        security.cors.allow_all_origins = true;
        let policy = CorsOriginPolicy::new(security);
        assert!(policy
            .validate_origin(Some("http://127.0.0.1:5173"))
            .is_ok());
    }
}
