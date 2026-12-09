//! MCP Streamable HTTP client for user-registered external MCP servers.
//!
//! `sdkwork-mcp` publishes servers whose transport is `streamable-http`
//! (MCP 2025-03-26). The previous transport here posted a bare `tools/call`
//! JSON-RPC body, which a spec-compliant server rejects: the protocol requires
//! an `initialize` handshake, a session id echoed on every later request, a
//! negotiated protocol version, and content negotiation that accepts both
//! `application/json` and `text/event-stream`. This module implements that
//! client:
//!
//! 1. `initialize` (cached per `(endpoint, credential fingerprint)`), capturing
//!    `Mcp-Session-Id` and the negotiated protocol version;
//! 2. `notifications/initialized` (best effort — a server that ignores the
//!    notification still serves the call);
//! 3. `tools/call` with the session id, protocol version, and SSE/JSON parsing;
//! 4. one re-handshake when the server reports the session as gone.
//!
//! Security obligations live beside the protocol: the endpoint passes the
//! shared SSRF guard (with an explicit operator opt-in for private-network MCP
//! servers), redirects are never followed, responses are size-capped, and the
//! caller's credential headers are attached per request rather than stored.
//!
//! The turn worker is a synchronous blocking worker, so the client is built on
//! `reqwest::blocking` and keeps no async runtime.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::network_guard::{ensure_outbound_target_is_public_blocking, OutboundUrlError};

/// Protocol version this client speaks. Servers negotiate down in the
/// `initialize` response; the negotiated value is sent on later requests.
pub(crate) const MCP_PROTOCOL_VERSION: &str = "2025-03-26";
/// Cap on one response body (JSON or SSE), mirroring the tool-result budget.
const MAX_RESPONSE_BYTES: usize = 16 * 1024 * 1024;
/// How long an initialized session stays reusable before a fresh handshake.
const SESSION_TTL: Duration = Duration::from_secs(600);
/// Hard cap on how many sessions the process keeps at once.
const MAX_CACHED_SESSIONS: usize = 64;

/// One external MCP tool call.
pub(crate) struct McpCall<'a> {
    pub endpoint_url: &'a str,
    pub credential_headers: &'a [(String, String)],
    pub timeout_ms: u64,
    pub tool_name: &'a str,
    pub arguments: &'a Value,
    pub tool_call_id: &'a str,
    pub allow_private_network: bool,
}

/// A completed tool call: either model-facing content or a tool-reported error.
pub(crate) enum McpToolOutcome {
    Content(String),
    ToolError(String),
}

/// Stable failure taxonomy for one hop.
#[derive(Debug)]
pub(crate) struct McpClientError {
    pub code: &'static str,
    pub message: String,
    session_expired: bool,
}

impl McpClientError {
    fn transport(message: impl Into<String>) -> Self {
        Self {
            code: "mcp_http_error",
            message: message.into(),
            session_expired: false,
        }
    }

    fn protocol(message: impl Into<String>) -> Self {
        Self {
            code: "mcp_invalid_response",
            message: message.into(),
            session_expired: false,
        }
    }

    fn status(status: u16, body: String) -> Self {
        let session_expired =
            status == 404 || (status == 400 && body.to_ascii_lowercase().contains("session"));
        Self {
            code: "mcp_http_status",
            message: format!("MCP server returned {status}: {body}"),
            session_expired,
        }
    }
}

impl From<OutboundUrlError> for McpClientError {
    fn from(error: OutboundUrlError) -> Self {
        Self {
            code: "mcp_endpoint_rejected",
            message: error.to_string(),
            session_expired: false,
        }
    }
}

#[derive(Clone)]
struct SessionState {
    session_id: Option<String>,
    protocol_version: String,
    created: Instant,
}

fn session_cache() -> &'static Mutex<HashMap<String, SessionState>> {
    static CACHE: OnceLock<Mutex<HashMap<String, SessionState>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Calls one external MCP tool over Streamable HTTP.
pub(crate) fn call_tool(call: McpCall<'_>) -> Result<McpToolOutcome, McpClientError> {
    let url =
        ensure_outbound_target_is_public_blocking(call.endpoint_url, call.allow_private_network)?;
    let timeout = Duration::from_millis(call.timeout_ms.max(1_000));
    let client = reqwest::blocking::Client::builder()
        .timeout(timeout)
        // A redirect is a hop this guard did not validate; never follow one.
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| McpClientError {
            code: "mcp_client_build_failed",
            message: error.to_string(),
            session_expired: false,
        })?;

    let key = session_key(&url, call.credential_headers);
    let mut session = cached_session(&key);
    if session.is_none() {
        session = Some(initialize(&client, &url, &call, &key)?);
    }
    let session_state = session.expect("session initialized above");

    let first = call_tool_with_session(&client, &url, &call, &session_state);
    match first {
        Err(error) if error.session_expired => {
            // The server dropped the session (restart or TTL): handshake once
            // more with the same request, then fail closed.
            forget_session(&key);
            let session_state = initialize(&client, &url, &call, &key)?;
            call_tool_with_session(&client, &url, &call, &session_state)
        }
        other => other,
    }
}

fn initialize(
    client: &reqwest::blocking::Client,
    url: &reqwest::Url,
    call: &McpCall<'_>,
    key: &str,
) -> Result<SessionState, McpClientError> {
    let params = json!({
        "protocolVersion": MCP_PROTOCOL_VERSION,
        "capabilities": {},
        "clientInfo": {
            "name": "sdkwork-agents",
            "version": env!("CARGO_PKG_VERSION"),
        },
    });
    let (payload, session_id) = post_jsonrpc(
        client,
        url,
        call,
        None,
        "initialize-request",
        "initialize",
        Some(params),
    )?;
    let negotiated = payload
        .pointer("/result/protocolVersion")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| MCP_PROTOCOL_VERSION.to_string());
    let session = SessionState {
        session_id,
        protocol_version: negotiated,
        created: Instant::now(),
    };
    // `notifications/initialized` has no id and no response body. A server that
    // rejects it still gets the tool call below, so failure is not fatal.
    let _ = post_jsonrpc(
        client,
        url,
        call,
        Some(&session),
        "",
        "notifications/initialized",
        None,
    );
    remember_session(key.to_string(), session.clone());
    Ok(session)
}

fn call_tool_with_session(
    client: &reqwest::blocking::Client,
    url: &reqwest::Url,
    call: &McpCall<'_>,
    session: &SessionState,
) -> Result<McpToolOutcome, McpClientError> {
    let params = json!({
        "name": call.tool_name,
        "arguments": call.arguments,
    });
    let (payload, _) = post_jsonrpc(
        client,
        url,
        call,
        Some(session),
        call.tool_call_id,
        "tools/call",
        Some(params),
    )?;
    if let Some(error) = payload.get("error") {
        return Err(McpClientError {
            code: "mcp_tool_error",
            message: serde_json::to_string(error).unwrap_or_else(|_| "mcp tool error".to_string()),
            session_expired: false,
        });
    }
    Ok(result_outcome(&payload))
}

/// Sends one JSON-RPC message and returns the matching response payload plus
/// any `Mcp-Session-Id` the server assigned.
fn post_jsonrpc(
    client: &reqwest::blocking::Client,
    url: &reqwest::Url,
    call: &McpCall<'_>,
    session: Option<&SessionState>,
    request_id: &str,
    method: &str,
    params: Option<Value>,
) -> Result<(Value, Option<String>), McpClientError> {
    let mut body = json!({ "jsonrpc": "2.0", "method": method });
    if !request_id.is_empty() {
        body["id"] = json!(request_id);
    }
    if let Some(params) = params {
        body["params"] = params;
    }
    let protocol_version = session
        .map(|session| session.protocol_version.as_str())
        .unwrap_or(MCP_PROTOCOL_VERSION);
    let mut request = client
        .post(url.clone())
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        // MCP Streamable HTTP servers pick JSON or SSE per response; a client
        // that only advertises JSON is refused by spec-compliant servers.
        .header(
            reqwest::header::ACCEPT,
            "application/json, text/event-stream",
        )
        .header("MCP-Protocol-Version", protocol_version)
        .json(&body);
    for (name, value) in call.credential_headers {
        request = request.header(name, value);
    }
    if let Some(session_id) = session.and_then(|session| session.session_id.as_deref()) {
        request = request.header("Mcp-Session-Id", session_id);
    }
    let response = request
        .send()
        .map_err(|error| McpClientError::transport(format!("MCP server call failed: {error}")))?;
    let status = response.status();
    let assigned_session = response
        .headers()
        .get("Mcp-Session-Id")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let is_event_stream = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(|value| value.to_ascii_lowercase().starts_with("text/event-stream"))
        .unwrap_or(false);
    if !status.is_success() {
        let body = read_capped_body(response).unwrap_or_default();
        return Err(McpClientError::status(status.as_u16(), body));
    }
    // Notifications answer 202 without a body.
    if request_id.is_empty() {
        return Ok((Value::Null, assigned_session));
    }
    let payload = if is_event_stream {
        read_sse_response(response, request_id)?
    } else {
        let body = read_capped_body(response)?;
        serde_json::from_str::<Value>(&body).map_err(|error| {
            McpClientError::protocol(format!("MCP server returned invalid JSON: {error}"))
        })?
    };
    Ok((payload, assigned_session))
}

/// Reads a response body with a hard size cap.
fn read_capped_body(response: reqwest::blocking::Response) -> Result<String, McpClientError> {
    let mut reader = response.take(MAX_RESPONSE_BYTES as u64 + 1);
    let mut bytes = Vec::new();
    reader
        .read_to_end(&mut bytes)
        .map_err(|error| McpClientError::transport(format!("MCP response read failed: {error}")))?;
    if bytes.len() > MAX_RESPONSE_BYTES {
        return Err(McpClientError::protocol(
            "MCP response exceeded the 16 MiB budget",
        ));
    }
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// Reads an SSE stream until the JSON-RPC response matching `expected_id`.
fn read_sse_response(
    response: reqwest::blocking::Response,
    expected_id: &str,
) -> Result<Value, McpClientError> {
    read_sse_stream(BufReader::new(response), expected_id)
}

fn read_sse_stream(reader: impl BufRead, expected_id: &str) -> Result<Value, McpClientError> {
    let mut reader = reader;
    let mut data = String::new();
    let mut read_bytes = 0usize;
    let mut line = String::new();
    loop {
        line.clear();
        let read = reader
            .read_line(&mut line)
            .map_err(|error| McpClientError::transport(format!("MCP SSE read failed: {error}")))?;
        if read == 0 {
            if let Some(value) = take_sse_json(&mut data, expected_id) {
                return Ok(value);
            }
            return Err(McpClientError::protocol(
                "MCP SSE stream closed before the JSON-RPC response arrived",
            ));
        }
        read_bytes += read;
        if read_bytes > MAX_RESPONSE_BYTES {
            return Err(McpClientError::protocol(
                "MCP SSE stream exceeded the 16 MiB budget",
            ));
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            if let Some(value) = take_sse_json(&mut data, expected_id) {
                return Ok(value);
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("data:") {
            if !data.is_empty() {
                data.push('\n');
            }
            data.push_str(rest.trim_start());
        }
        // `event:`, `id:` and `retry:` frames carry no JSON-RPC payload.
    }
}

fn take_sse_json(data: &mut String, expected_id: &str) -> Option<Value> {
    if data.trim().is_empty() {
        data.clear();
        return None;
    }
    let candidate = std::mem::take(data);
    let Ok(value) = serde_json::from_str::<Value>(candidate.trim()) else {
        return None;
    };
    if jsonrpc_id_matches(value.get("id"), expected_id) {
        Some(value)
    } else {
        // A notification or another request's response: keep reading.
        None
    }
}

fn jsonrpc_id_matches(id: Option<&Value>, expected: &str) -> bool {
    match id {
        Some(Value::String(value)) => value == expected,
        Some(Value::Number(value)) => value.to_string() == expected,
        _ => false,
    }
}

/// Maps a JSON-RPC result payload into model-facing content.
fn result_outcome(payload: &Value) -> McpToolOutcome {
    let result = payload.get("result");
    let is_error = result
        .and_then(|result| result.get("isError"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let content = extract_content(result);
    let content = if content.trim().is_empty() {
        serde_json::to_string(payload).unwrap_or_else(|_| "{}".to_string())
    } else {
        content
    };
    if is_error {
        McpToolOutcome::ToolError(content)
    } else {
        McpToolOutcome::Content(content)
    }
}

/// Flattens MCP content blocks into text.
///
/// `text` blocks are concatenated; `resource_link` / `resource` blocks keep
/// their URI (and embedded resource text); binary `image` / `audio` blocks are
/// summarized by MIME type instead of injecting megabytes of base64 into the
/// model context.
fn extract_content(result: Option<&Value>) -> String {
    let Some(blocks) = result
        .and_then(|result| result.get("content"))
        .and_then(Value::as_array)
    else {
        return String::new();
    };
    let mut parts = Vec::new();
    for block in blocks {
        let block_type = block
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or_default();
        match block_type {
            "text" => {
                if let Some(text) = block.get("text").and_then(Value::as_str) {
                    parts.push(text.to_string());
                }
            }
            "resource_link" => {
                if let Some(uri) = block.get("uri").and_then(Value::as_str) {
                    parts.push(uri.to_string());
                }
            }
            "resource" => {
                let resource = block.get("resource").unwrap_or(block);
                if let Some(text) = resource.get("text").and_then(Value::as_str) {
                    parts.push(text.to_string());
                } else if let Some(uri) = resource.get("uri").and_then(Value::as_str) {
                    parts.push(uri.to_string());
                }
            }
            "image" | "audio" => {
                let mime = block
                    .get("mimeType")
                    .and_then(Value::as_str)
                    .unwrap_or("application/octet-stream");
                parts.push(format!("[{block_type}: {mime}]"));
            }
            _ => {
                if let Ok(compact) = serde_json::to_string(block) {
                    parts.push(compact);
                }
            }
        }
    }
    parts.join("\n")
}

fn session_key(url: &reqwest::Url, headers: &[(String, String)]) -> String {
    let mut hash = 0xcbf29ce484222325u64;
    let mut feed = |text: &str| {
        for byte in text.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    };
    feed(url.as_str());
    for (name, value) in headers {
        feed("\u{1f}");
        feed(name);
        feed("\u{1f}");
        feed(value);
    }
    format!("{url}#{hash:016x}")
}

fn cached_session(key: &str) -> Option<SessionState> {
    let cache = session_cache().lock().ok()?;
    let session = cache.get(key)?;
    (session.created.elapsed() < SESSION_TTL).then(|| session.clone())
}

fn remember_session(key: String, session: SessionState) {
    let Ok(mut cache) = session_cache().lock() else {
        return;
    };
    if cache.len() >= MAX_CACHED_SESSIONS && !cache.contains_key(&key) {
        // Insertion-order eviction: drop the oldest entry.
        if let Some(oldest) = cache
            .iter()
            .min_by_key(|(_, state)| state.created)
            .map(|(key, _)| key.clone())
        {
            cache.remove(&oldest);
        }
    }
    cache.insert(key, session);
}

fn forget_session(key: &str) {
    if let Ok(mut cache) = session_cache().lock() {
        cache.remove(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn sse_skips_notifications_and_matches_the_response_id() {
        let stream = concat!(
            "event: message\n",
            "data: {\"jsonrpc\":\"2.0\",\"method\":\"notifications/progress\"}\n",
            "\n",
            "event: message\n",
            "data: {\"jsonrpc\":\"2.0\",\"id\":\"call-1\",\"result\":{\"content\":[{\"type\":\"text\",\"text\":\"ok\"}],\"isError\":false}}\n",
            "\n",
        );
        let payload = read_sse_stream(Cursor::new(stream.as_bytes()), "call-1").expect("payload");
        assert_eq!(
            payload
                .pointer("/result/content/0/text")
                .and_then(Value::as_str),
            Some("ok")
        );
    }

    #[test]
    fn sse_errors_when_the_stream_ends_without_the_response() {
        let stream = "data: {\"jsonrpc\":\"2.0\",\"method\":\"notifications/progress\"}\n\n";
        let error = read_sse_stream(Cursor::new(stream.as_bytes()), "call-1")
            .expect_err("missing response");
        assert_eq!(error.code, "mcp_invalid_response");
    }

    #[test]
    fn content_keeps_text_links_and_summarizes_binary_blocks() {
        let payload = json!({
            "jsonrpc": "2.0",
            "id": "call-1",
            "result": {
                "content": [
                    {"type": "text", "text": "navigated"},
                    {"type": "resource_link", "uri": "https://example.com/a"},
                    {"type": "resource", "resource": {"uri": "https://example.com/b"}},
                    {"type": "image", "mimeType": "image/png", "data": "AAAA"},
                ],
                "isError": false
            }
        });
        match result_outcome(&payload) {
            McpToolOutcome::Content(content) => {
                assert!(content.contains("navigated"));
                assert!(content.contains("https://example.com/a"));
                assert!(content.contains("https://example.com/b"));
                assert!(content.contains("[image: image/png]"));
                assert!(!content.contains("AAAA"), "base64 must not reach the model");
            }
            McpToolOutcome::ToolError(error) => panic!("unexpected tool error: {error}"),
        }
    }

    #[test]
    fn tool_reported_error_maps_to_a_tool_error() {
        let payload = json!({
            "jsonrpc": "2.0",
            "id": "call-2",
            "result": {
                "content": [{"type": "text", "text": "permission denied"}],
                "isError": true
            }
        });
        match result_outcome(&payload) {
            McpToolOutcome::ToolError(content) => assert_eq!(content, "permission denied"),
            McpToolOutcome::Content(_) => panic!("isError must fail the tool"),
        }
    }

    #[test]
    fn session_key_separates_credentials_and_endpoints() {
        let headers_a = vec![("Authorization".to_string(), "Bearer a".to_string())];
        let headers_b = vec![("Authorization".to_string(), "Bearer b".to_string())];
        let url = reqwest::Url::parse("https://mcp.example.test/rpc").expect("url");
        assert_ne!(session_key(&url, &headers_a), session_key(&url, &headers_b));
        let other = reqwest::Url::parse("https://mcp.example.test/other").expect("url");
        assert_ne!(
            session_key(&url, &headers_a),
            session_key(&other, &headers_a)
        );
    }
}
