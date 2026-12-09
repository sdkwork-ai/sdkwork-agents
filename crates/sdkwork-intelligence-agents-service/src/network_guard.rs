//! Shared outbound-URL guard against server-side request forgery.
//!
//! Every server feature that fetches a tenant-supplied URL — the generated
//! media fetch path and the webhook delivery path — must never connect to
//! internal network space: loopback, private ranges, link-local addresses
//! (cloud metadata endpoints), or multicast. This module owns that policy
//! once so the delivery paths cannot drift apart.

use std::net::IpAddr;

/// Error returned when an outbound URL must not be dialed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutboundUrlError(pub String);

impl std::fmt::Display for OutboundUrlError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for OutboundUrlError {}

/// Parses an absolute `http`/`https` URL and verifies its host is reachable
/// public network space before the caller dials it.
///
/// IP literals are checked directly; hostnames are rejected for known
/// internal suffixes and, when resolvable, for internal resolved addresses.
/// The DNS rebinding window between resolution and connection is bounded by
/// the caller's fetch/delivery timeout.
pub(crate) async fn ensure_outbound_target_is_public(
    raw: &str,
) -> Result<reqwest::Url, OutboundUrlError> {
    let url = reqwest::Url::parse(raw)
        .map_err(|error| OutboundUrlError(format!("invalid outbound URL: {error}")))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(OutboundUrlError(
            "outbound URL must use http or https".to_string(),
        ));
    }
    let host = url
        .host_str()
        .ok_or_else(|| OutboundUrlError("outbound URL has no host".to_string()))?;
    if host_is_unreachable_from_server(host).await {
        return Err(OutboundUrlError(format!(
            "outbound URL host {host} is not reachable from the server"
        )));
    }
    Ok(url)
}

/// Rejects hosts that resolve to internal or link-local network space.
///
/// Resolution failure is treated as reachable-unknown; the caller's timeout
/// still bounds the attempt.
async fn host_is_unreachable_from_server(host: &str) -> bool {
    if let Ok(ip) = host_without_brackets(host).parse::<IpAddr>() {
        return is_internal_ip(ip);
    }
    let host = host.to_ascii_lowercase();
    if host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".internal")
        || host.ends_with(".localdomain")
    {
        return true;
    }
    if let Ok(addresses) = tokio::net::lookup_host((host.as_str(), 0)).await {
        return addresses.map(|address| address.ip()).any(is_internal_ip);
    }
    false
}

/// Whether an address belongs to network space the server must never dial:
/// loopback, private, link-local, unspecified, multicast or broadcast.
pub(crate) fn is_internal_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_multicast()
        }
        IpAddr::V6(v6) => {
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || v6.is_unique_local()
                || v6.is_unicast_link_local()
        }
    }
}

/// Synchronous variant of [`ensure_outbound_target_is_public`] for blocking
/// callers (the external MCP transport runs on the turn worker thread).
///
/// The same policy applies: `http`/`https` only, IP literals checked directly,
/// known internal host suffixes rejected, and resolvable hostnames rejected when
/// any resolved address is internal. `allow_private_network` is the explicit
/// operator escape hatch for a self-hosted MCP server on the cluster network
/// (`SDKWORK_AGENTS_MCP_ALLOW_PRIVATE_NETWORK`); it is never the default.
pub(crate) fn ensure_outbound_target_is_public_blocking(
    raw: &str,
    allow_private_network: bool,
) -> Result<reqwest::Url, OutboundUrlError> {
    let url = reqwest::Url::parse(raw)
        .map_err(|error| OutboundUrlError(format!("invalid outbound URL: {error}")))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(OutboundUrlError(
            "outbound URL must use http or https".to_string(),
        ));
    }
    if allow_private_network {
        return Ok(url);
    }
    let host = url
        .host_str()
        .ok_or_else(|| OutboundUrlError("outbound URL has no host".to_string()))?;
    if host_is_unreachable_from_server_blocking(host, url.port_or_known_default()) {
        return Err(OutboundUrlError(format!(
            "outbound URL host {host} is not reachable from the server"
        )));
    }
    Ok(url)
}

fn host_is_unreachable_from_server_blocking(host: &str, port: Option<u16>) -> bool {
    if let Ok(ip) = host_without_brackets(host).parse::<IpAddr>() {
        return is_internal_ip(ip);
    }
    let host = host.to_ascii_lowercase();
    if host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".internal")
        || host.ends_with(".localdomain")
    {
        return true;
    }
    use std::net::ToSocketAddrs;
    match (host.as_str(), port.unwrap_or(443)).to_socket_addrs() {
        // A host that resolves to any internal address is rejected; an
        // unresolvable host stays "reachable-unknown" and the caller's
        // timeout bounds the attempt.
        Ok(addresses) => addresses.map(|address| address.ip()).any(is_internal_ip),
        Err(_) => false,
    }
}

/// Strips the brackets the URL crate keeps around an IPv6 host literal.
fn host_without_brackets(host: &str) -> &str {
    host.strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .unwrap_or(host)
}

/// Environment switch that allows external MCP servers on the private network.
pub(crate) const MCP_ALLOW_PRIVATE_NETWORK_ENV: &str = "SDKWORK_AGENTS_MCP_ALLOW_PRIVATE_NETWORK";

/// Reads [`MCP_ALLOW_PRIVATE_NETWORK_ENV`]; absent/blank means "no".
pub(crate) fn mcp_private_network_allowed_from_env() -> bool {
    std::env::var(MCP_ALLOW_PRIVATE_NETWORK_ENV)
        .ok()
        .map(|value| value.trim().to_ascii_lowercase())
        .map(|value| matches!(value.as_str(), "1" | "true" | "yes" | "on"))
        .unwrap_or(false)
}

/// Write-time validation of an authored MCP endpoint.
///
/// No DNS: validation runs inside a request handler, so only the URL shape and
/// literal/suffix internal hosts are checked here. The execution-time guard
/// ([`ensure_outbound_target_is_public_blocking`]) performs the resolving check.
pub(crate) fn validate_mcp_endpoint_shape(
    raw: &str,
    allow_private_network: bool,
) -> Result<(), String> {
    let url = reqwest::Url::parse(raw)
        .map_err(|error| format!("endpointUrl must be an absolute URL: {error}"))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err("endpointUrl must use http or https".to_string());
    }
    let host = url
        .host_str()
        .ok_or_else(|| "endpointUrl must name a host".to_string())?;
    if allow_private_network {
        return Ok(());
    }
    let literal_internal = host_without_brackets(host)
        .parse::<IpAddr>()
        .map(|ip| is_internal_ip(ip))
        .unwrap_or(false);
    let host = host.to_ascii_lowercase();
    let suffix_internal = host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".internal")
        || host.ends_with(".localdomain");
    if literal_internal || suffix_internal {
        return Err(format!(
            "endpointUrl host {host} is not reachable from the server; a self-hosted private MCP \
             server requires SDKWORK_AGENTS_MCP_ALLOW_PRIVATE_NETWORK=true"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn rejects_internal_network_targets() {
        for url in [
            "http://127.0.0.1:8080/secret",
            "http://10.0.0.5/metadata",
            "http://192.168.1.1/internal",
            "http://169.254.169.254/latest/meta-data",
            "http://[::1]/loopback",
            "http://localhost:9000/admin",
            "ftp://cdn.example.com/file.png",
            "file:///etc/passwd",
            "http://metadata.internal/",
            "http://169.254.169.254",
        ] {
            let error = ensure_outbound_target_is_public(url)
                .await
                .expect_err("internal outbound URL must be rejected");
            assert!(
                !error.0.is_empty(),
                "{url} must fail with an actionable error"
            );
        }
    }

    #[tokio::test]
    async fn accepts_public_https_targets_for_validation() {
        // The validation stage accepts public URLs; the actual network fetch
        // is never attempted here, so any send failure is the caller's
        // concern rather than a validation rejection.
        let url = "https://cdn.example.com/generated/image.png";
        match ensure_outbound_target_is_public(url).await {
            Ok(parsed) => assert_eq!(parsed.as_str(), url),
            Err(error) => panic!("public URL must pass validation, got: {error}"),
        }
    }

    #[test]
    fn internal_ip_detection_covers_ipv4_and_ipv6() {
        assert!(is_internal_ip("127.0.0.1".parse().expect("ip")));
        assert!(is_internal_ip("10.1.2.3".parse().expect("ip")));
        assert!(is_internal_ip("172.16.0.1".parse().expect("ip")));
        assert!(is_internal_ip("192.168.1.1".parse().expect("ip")));
        assert!(is_internal_ip("169.254.1.1".parse().expect("ip")));
        assert!(is_internal_ip("::1".parse().expect("ip")));
        assert!(is_internal_ip("fd00::1".parse().expect("ip")));
        assert!(is_internal_ip("fe80::1".parse().expect("ip")));
        assert!(!is_internal_ip("8.8.8.8".parse().expect("ip")));
        assert!(!is_internal_ip("93.184.216.34".parse().expect("ip")));
        assert!(!is_internal_ip("2606:2800:220:1::1".parse().expect("ip")));
    }

    #[test]
    fn blocking_guard_rejects_internal_targets_and_honours_the_opt_in() {
        for url in [
            "http://127.0.0.1:8080/rpc",
            "http://10.0.0.5/rpc",
            "http://169.254.169.254/latest/meta-data",
            "http://[::1]/rpc",
            "http://metadata.internal/rpc",
            "ftp://mcp.example.com/rpc",
        ] {
            assert!(
                ensure_outbound_target_is_public_blocking(url, false).is_err(),
                "{url} must be rejected by the blocking guard"
            );
        }
        // The explicit operator opt-in is the only way to reach a private MCP
        // server (self-hosted on the cluster network).
        assert!(ensure_outbound_target_is_public_blocking("http://10.0.0.5/rpc", true).is_ok());
        assert!(ensure_outbound_target_is_public_blocking("https://8.8.8.8/rpc", false).is_ok());
    }

    #[test]
    fn write_time_endpoint_validation_checks_shape_and_literals() {
        for url in [
            "http://127.0.0.1:8080/rpc",
            "http://10.0.0.5/rpc",
            "http://[::1]/rpc",
            "http://mcp.internal/rpc",
            "ftp://mcp.example.com/rpc",
            "not-a-url",
        ] {
            assert!(
                validate_mcp_endpoint_shape(url, false).is_err(),
                "{url} must fail write-time validation"
            );
        }
        assert!(validate_mcp_endpoint_shape("https://mcp.example.com/rpc", false).is_ok());
        assert!(validate_mcp_endpoint_shape("http://10.0.0.5/rpc", true).is_ok());
    }
}
