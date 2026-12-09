//! Transport selection for the generations app-api hop
//! (`APPLICATION_GATEWAY_SPEC.md` §2.3, `APP_SDK_INTEGRATION_SPEC.md` §5.2).
//!
//! The generations MCP tools need one thing from their dependency: a way to
//! reach the generations app-api surface. This module deliberately mirrors
//! [`sdkwork_agents_tool_cloudrouter::CloudRouterTurnTransport`] — the transport
//! the chat agent already uses for the CloudRouter open-api — so both agent
//! tool families reach a mounted surface the same way:
//!
//! - **in-process** — the composition root that mounts the generations surface
//!   installs [`install_embedded_generations_surface`]. That installation IS the
//!   declared in-process port (`APPLICATION_GATEWAY_SPEC.md` §2.3) and wins over
//!   the profile string. There is no HTTP base URL, and the generation tool no
//!   longer dials this process' own published origin — the self-loop that made
//!   every image generation fail with `error sending request for url
//!   (http://<own-advertised-origin>/app/v3/api/generations/...)`.
//! - **split** (`cloud`, or a separately deployed application with no mounted
//!   surface) — the generations app-api runs in another process, so the hop
//!   dials it over HTTP. The base URL comes from the shared resolver: explicit
//!   override, then a healthy registry instance, then the authored topology
//!   value (`APP_SDK_INTEGRATION_SPEC.md` §5.2.2).
//!
//! Precedence is the chat transport's precedence, in the same order: an
//! explicit override wins, then the declared in-process surface, then the split
//! HTTP arm. An embedded profile with no installed surface fails closed instead
//! of falling back to a loopback origin.
//!
//! Caller identity is the shared rule too: a user-scoped hop presents the
//! caller's verified dual tokens through the shared typed carrier
//! ([`sdkwork_utils_rust::caller_identity::CallerCredentials`] —
//! `Authorization: Bearer` + `Access-Token`), and never mints a process
//! credential (`APP_SDK_INTEGRATION_SPEC.md` §5.2.1). The generations app-api
//! is dual-token only: unlike the open-api `api-key-or-dual-token` faces, there
//! is no deployment-key alternative, so a caller-less hop is refused by the
//! tool layer (`auth_required`) before it reaches this module.

use std::sync::OnceLock;
use std::time::Duration;

use sdkwork_agents_tool_cloudrouter::{
    dispatch_embedded_request, turn_service_mode, EmbeddedSurfaceDispatcher,
};
use sdkwork_utils_rust::caller_identity::CallerCredentials;
use sdkwork_utils_rust::service_base_url::{registry_http_target, ServiceMode};

use sdkwork_agents_tool_cloudrouter::ENV_CLOUDROUTER_BASE_URL;

const GENERATIONS_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const GENERATIONS_REQUEST_TIMEOUT: Duration = Duration::from_secs(300);

fn dispatcher_slot() -> &'static OnceLock<EmbeddedSurfaceDispatcher> {
    static SLOT: OnceLock<EmbeddedSurfaceDispatcher> = OnceLock::new();
    &SLOT
}

/// Installs the composition root's in-process generations surface dispatcher.
///
/// Called once by the process that mounts the generations assembly
/// (`APPLICATION_GATEWAY_SPEC.md` §2.3). A process has one generations surface
/// and one composition root, so the first installation wins; a second one is
/// reported as `false` instead of silently replacing the first.
#[must_use = "a `false` result means an earlier installation was kept"]
pub fn install_embedded_generations_surface(dispatcher: EmbeddedSurfaceDispatcher) -> bool {
    match dispatcher_slot().set(dispatcher) {
        Ok(()) => true,
        Err(_) => {
            tracing::error!(
                target: "sdkwork_agents.generations_transport",
                "the embedded generations surface was already installed; keeping the first \
                 installation and ignoring this one. A process has exactly one generations \
                 surface and one composition root (APPLICATION_GATEWAY_SPEC §2.3) — this \
                 second install means the wiring path is duplicated or the composition order \
                 changed."
            );
            false
        }
    }
}

/// The process-installed generations dispatcher, when the composition root
/// wired one.
pub fn embedded_generations_surface() -> Option<EmbeddedSurfaceDispatcher> {
    dispatcher_slot().get().cloned()
}

/// How one generations hop reaches the app-api surface.
#[derive(Clone)]
pub enum GenerationsTransport {
    /// The surface is composed into this process: dispatch into its router.
    InProcess {
        dispatcher: EmbeddedSurfaceDispatcher,
    },
    /// The surface runs in another process: dial this origin.
    Http { base_url: String },
}

/// Why a generations hop could not obtain a transport.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GenerationsTransportError {
    /// The embedded profile is active but the composition root never installed
    /// the generations surface dispatcher.
    EmbeddedSurfaceNotWired,
    /// The split profile is active but no base URL could be resolved.
    NoBaseUrl(String),
}

impl std::fmt::Display for GenerationsTransportError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmbeddedSurfaceNotWired => write!(
                formatter,
                "generations is composed into this process but its in-process surface was never \
                 installed by the composition root; the composition root must call \
                 install_embedded_generations_surface with the generations app-api router \
                 (APPLICATION_GATEWAY_SPEC §2.3)"
            ),
            Self::NoBaseUrl(message) => write!(formatter, "{message}"),
        }
    }
}

impl std::error::Error for GenerationsTransportError {}

/// Selects the transport for one hop.
///
/// Mirrors `CloudRouterTurnTransport::resolve` exactly, so a process that can
/// serve chat turns can also serve generations tool calls:
/// 1. explicit override (`SDKWORK_AGENTS_CLOUDROUTER_BASE_URL`) — the sanctioned
///    escape hatch for a split deployment that hosts an otherwise-embedded
///    surface separately;
/// 2. a surface the composition root installed in-process;
/// 3. the embedded profile without an installed surface — fail closed;
/// 4. the split base URL: a healthy registry instance, then the authored
///    topology value.
pub fn resolve_transport() -> Result<GenerationsTransport, GenerationsTransportError> {
    if let Some(base_url) = explicit_override() {
        return Ok(GenerationsTransport::Http { base_url });
    }

    if let Some(dispatcher) = embedded_generations_surface() {
        return Ok(GenerationsTransport::InProcess { dispatcher });
    }

    if turn_service_mode() == ServiceMode::Embedded {
        return Err(GenerationsTransportError::EmbeddedSurfaceNotWired);
    }

    let configured = sdkwork_agents_tool_cloudrouter::resolve_cloudrouter_base_url()
        .into_required()
        .map_err(|error| GenerationsTransportError::NoBaseUrl(error.to_string()))?;
    let base_url = choose_http_base_url(configured, registry_http_target("cloudrouter"));
    Ok(GenerationsTransport::Http { base_url })
}

/// Reads the explicit override, normalized (trimmed; blank behaves as absent).
fn explicit_override() -> Option<String> {
    std::env::var(ENV_CLOUDROUTER_BASE_URL)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

/// Picks the HTTP origin for the split arm: a healthy registry instance first,
/// then the configured topology value (`DISCOVERY_SPEC.md` §12.1). Split out as
/// a pure function so both branches are assertable without installing a
/// process-wide registry.
fn choose_http_base_url(
    configured: String,
    registry_target: Option<sdkwork_utils_rust::service_base_url::RegistryHttpTarget>,
) -> String {
    registry_target
        .map(|target| target.base_url)
        .unwrap_or(configured)
}

/// The credential headers one hop presents.
///
/// Rendered by the shared typed carrier
/// ([`sdkwork_utils_rust::caller_identity::CallerCredentials::wire_headers`]),
/// the same component the chat hop uses, so both agent tool families present
/// the caller's dual tokens with identical normalization (trim, blank-is-absent,
/// `Bearer ` stripped) and identical wire names (`APP_SDK_INTEGRATION_SPEC.md`
/// §5.2.1).
fn credential_headers(auth_token: &str, access_token: Option<&str>) -> Vec<(&'static str, String)> {
    CallerCredentials::new(Some(auth_token.to_owned()), access_token.map(str::to_owned))
        .wire_headers()
}

/// Sends one JSON `POST` through the selected transport.
///
/// `idempotency_key` is forwarded as `Idempotency-Key` when present, matching
/// the create-command contract the generations app-api declares.
pub fn post_json(
    endpoint: &str,
    body: &serde_json::Value,
    auth_token: &str,
    access_token: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<serde_json::Value, String> {
    send_json(
        "POST",
        endpoint,
        Some(body),
        auth_token,
        access_token,
        idempotency_key,
    )
}

/// Sends one JSON `GET` through the selected transport.
pub fn get_json(
    endpoint: &str,
    auth_token: &str,
    access_token: Option<&str>,
) -> Result<serde_json::Value, String> {
    send_json("GET", endpoint, None, auth_token, access_token, None)
}

fn send_json(
    method: &str,
    endpoint: &str,
    body: Option<&serde_json::Value>,
    auth_token: &str,
    access_token: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<serde_json::Value, String> {
    let transport = resolve_transport().map_err(|error| error.to_string())?;
    let mut headers = credential_headers(auth_token, access_token);
    if let Some(idempotency_key) = idempotency_key
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        headers.push(("Idempotency-Key", idempotency_key.to_owned()));
    }
    match transport {
        GenerationsTransport::InProcess { dispatcher } => {
            let (status, payload) = dispatch_embedded_request(
                &dispatcher,
                http_method(method)?,
                endpoint,
                body,
                &headers,
            )
            .map_err(|error| format!("generations request failed: {error}"))?;
            if !(200..300).contains(&status) {
                return Err(format!(
                    "generations api returned {status}: {}",
                    String::from_utf8_lossy(&payload)
                ));
            }
            serde_json::from_slice(&payload)
                .map_err(|error| format!("generations api returned invalid JSON: {error}"))
        }
        GenerationsTransport::Http { base_url } => {
            let result = send_over_http(&base_url, method, endpoint, body, &headers);
            // APP_SDK_INTEGRATION_SPEC.md §5.4: report the outcome for the
            // exact base URL used so a failing peer is demoted and the next
            // hop can pick another healthy instance.
            sdkwork_utils_rust::service_base_url::report_registry_result(
                "cloudrouter",
                &base_url,
                result.is_ok(),
                "generations app-api hop failed",
            );
            result
        }
    }
}

fn http_method(method: &str) -> Result<axum::http::Method, String> {
    match method {
        "GET" => Ok(axum::http::Method::GET),
        "POST" => Ok(axum::http::Method::POST),
        other => Err(format!("generations has no transport method {other}")),
    }
}

/// Blocking HTTP client shared by every split-deployment hop.
///
/// A `reqwest::Client` pools connections per host and is safe to share; it is
/// never mutated with caller credentials (headers are applied per request), so
/// one process-wide instance cannot leak one caller's identity into another's
/// request (`APP_SDK_INTEGRATION_SPEC.md` §5.4).
fn http_client() -> &'static reqwest::blocking::Client {
    static CLIENT: OnceLock<reqwest::blocking::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::blocking::Client::builder()
            .connect_timeout(GENERATIONS_CONNECT_TIMEOUT)
            .timeout(GENERATIONS_REQUEST_TIMEOUT)
            .build()
            .unwrap_or_else(|_| reqwest::blocking::Client::new())
    })
}

fn send_over_http(
    base_url: &str,
    method: &str,
    endpoint: &str,
    body: Option<&serde_json::Value>,
    headers: &[(&'static str, String)],
) -> Result<serde_json::Value, String> {
    let url = format!("{}{}", base_url.trim_end_matches('/'), endpoint);
    let request = match method {
        "GET" => http_client().get(&url),
        _ => http_client().post(&url),
    };
    let mut request = request;
    for (name, value) in headers {
        request = request.header(*name, value);
    }
    if let Some(body) = body {
        request = request.json(body);
    }
    let response = request
        .send()
        .map_err(|error| format!("generations request failed: {error}"))?;
    let status = response.status();
    if !status.is_success() {
        let body = response.text().unwrap_or_default();
        return Err(format!("generations api returned {status}: {body}"));
    }
    response
        .json::<serde_json::Value>()
        .map_err(|error| format!("generations api returned invalid JSON: {error}"))
}

/// Exposed for tests: the split-arm origin choice.
#[cfg(test)]
pub(crate) fn choose_http_base_url_for_test(
    configured: &str,
    registry_base_url: Option<&str>,
) -> String {
    choose_http_base_url(
        configured.to_string(),
        registry_base_url.map(|base_url| {
            sdkwork_utils_rust::service_base_url::RegistryHttpTarget {
                service: "cloudrouter".to_string(),
                instance_id: "test-instance".to_string(),
                base_url: base_url.to_string(),
            }
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_target_wins_over_the_authored_value() {
        assert_eq!(
            choose_http_base_url_for_test(
                "https://authored.example.com",
                Some("https://peer.example.com")
            ),
            "https://peer.example.com"
        );
    }

    #[test]
    fn configured_value_is_the_documented_fallback() {
        assert_eq!(
            choose_http_base_url_for_test("https://authored.example.com", None),
            "https://authored.example.com"
        );
    }

    #[test]
    fn caller_pair_is_carried_verbatim() {
        let headers = credential_headers("auth-token", Some("access-token"));
        assert_eq!(
            headers,
            vec![
                ("Authorization", "Bearer auth-token".to_string()),
                ("Access-Token", "access-token".to_string()),
            ],
            "a user-scoped hop presents the caller's dual tokens"
        );
    }

    #[test]
    fn blank_tokens_never_become_headers() {
        let headers = credential_headers("", Some("  "));
        assert!(
            headers.is_empty() || headers.iter().all(|(_, value)| !value.trim().is_empty()),
            "no empty credential header is rendered: {headers:?}"
        );
    }

    #[test]
    fn embedded_error_names_the_installer() {
        let message = GenerationsTransportError::EmbeddedSurfaceNotWired.to_string();
        assert!(message.contains("install_embedded_generations_surface"));
        assert!(message.contains("in-process"));
    }
}
