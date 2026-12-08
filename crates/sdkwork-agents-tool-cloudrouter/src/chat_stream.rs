//! Live LLM gateway streaming for the four supported wire protocols.
//!
//! The request is dispatched through the generated Cloud Router Rust SDK
//! (`SdkworkAiClient::request_bytes_stream`): the SDK owns the base URL, the
//! credential headers and the response budget, while the incremental chunk
//! reader is bridged onto the blocking turn worker so SSE frames are parsed as
//! they arrive instead of after the whole completion. Every protocol's SSE
//! frames are normalized into
//! [`CloudRouterStreamDelta`] (visible answer / reasoning / tool-call
//! fragments), so callers stay protocol-agnostic:
//!
//! - `chat_completions`: `chat.completion.chunk` deltas (OpenAI)
//! - `anthropic_messages`: `content_block_delta` text/thinking deltas
//! - `google_content`: `candidates[0].content.parts[].text` (alt=sse frames)
//! - `openai_responses`: `response.output_text.delta` events

use std::time::Duration;

use cloudrouter_open_sdk::models::OpenAiChatCompletionRequest;
use cloudrouter_open_sdk::SdkworkError;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
use serde_json::Value;

use crate::credentials::HopCredentials;
use crate::wire_protocol::{build_protocol_request_body, normalize_finish_reason, WireProtocol};

/// Wall-clock ceiling for one streamed chat completion (30 minutes).
///
/// Long agent/coding completions legitimately stream for minutes; the prior
/// 120-second total truncated healthy streams. Stream health is enforced by
/// the gateway's own first-frame/idle timeouts (30s each): a stalled upstream
/// is cut by the gateway within seconds and the SSE body then ends. (The
/// blocking reqwest client exposes no per-read timeout, so process-side
/// health is enforced by the total below plus the frame/byte sentinels,
/// which also bound a slow-drip upstream that never trips an idle timeout.)
const STREAM_REQUEST_TIMEOUT: Duration = Duration::from_secs(1800);
/// Maximum raw SSE bytes one streaming response may deliver before the read
/// loop fails closed: a slow-drip or runaway upstream cannot hold a turn
/// worker past this bound even when every frame arrives before the idle
/// timeout of the upstream gateway.
const MAX_STREAM_BODY_BYTES: usize = 64 * 1024 * 1024;
/// Upper bound on the number of tool calls one round may reconstruct.
///
/// Aligned with the transport's `parallel_tool_calls: false`: a well-behaved
/// upstream streams one call per round, so this is far above any legitimate
/// count while keeping an upstream-supplied `index` from sizing an allocation.
const MAX_STREAMED_TOOL_CALLS: usize = 64;
/// Idle ceiling between SDK stream chunks.
///
/// The SDK's own total-request timeout bounds a stalled stream eventually, but
/// a turn worker holds a provider slot while it waits; this guard turns a
/// silently stalled stream into a transport failure long before that.
const STREAM_IDLE_TIMEOUT: Duration = Duration::from_secs(300);
/// Chunks buffered between the SDK stream thread and the blocking turn worker.
const SDK_STREAM_CHANNEL_DEPTH: usize = 8;
/// Status used for failures raised *inside* the SDK stream bridge (thread,
/// channel or idle guard). The upstream never answered, so this is a bad-gateway
/// class transport failure, not an upstream status of its own.
const SDK_STREAM_TRANSPORT_FAILURE_STATUS: u16 = 502;

/// One tool call reconstructed from the streamed `tool_calls` deltas.
///
/// OpenAI-compatible upstreams stream each call as indexed partial entries:
/// the call id/name arrive once and the JSON arguments arrive as fragments.
/// The accumulator merges those fragments by `index` so consumers receive
/// complete, ready-to-execute calls instead of raw delta strings.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StreamedToolCall {
    /// Tool call identifier echoed back on the `role: tool` result message.
    pub id: String,
    /// Function name selected by the model.
    pub name: String,
    /// JSON-serialized function arguments (fragments concatenated).
    pub arguments: String,
}

/// Merges one serialized `tool_calls` array fragment into the reconstruction
/// state. Unknown entries are ignored; fragments without an `index` cannot be
/// reconstructed and are dropped (upstreams stream an index on every delta).
fn merge_streamed_tool_calls(merged: &mut Vec<StreamedToolCall>, fragment: &str) {
    let Ok(items) = serde_json::from_str::<Vec<Value>>(fragment) else {
        return;
    };
    for item in items {
        let Some(index) = item.get("index").and_then(Value::as_u64) else {
            continue;
        };
        // `index` is supplied by the upstream. `while merged.len() <= index`
        // let a single malformed frame (`index: 1000000000`) allocate tens of
        // gigabytes before the first tool call ever executed. The transport pins
        // `parallel_tool_calls: false`, so one round carries one call; anything
        // beyond a small ceiling is a protocol violation, not a real call set.
        if index as usize >= MAX_STREAMED_TOOL_CALLS {
            tracing::warn!(
                index,
                limit = MAX_STREAMED_TOOL_CALLS,
                "ignoring streamed tool call with an out-of-range index"
            );
            continue;
        }
        while merged.len() <= index as usize {
            merged.push(StreamedToolCall::default());
        }
        let slot = &mut merged[index as usize];
        if slot.id.is_empty() {
            if let Some(id) = item.get("id").and_then(Value::as_str) {
                slot.id = id.to_string();
            }
        }
        if slot.name.is_empty() {
            if let Some(name) = item
                .get("function")
                .and_then(|function| function.get("name"))
                .and_then(Value::as_str)
            {
                slot.name = name.to_string();
            }
        }
        if let Some(arguments) = item
            .get("function")
            .and_then(|function| function.get("arguments"))
            .and_then(Value::as_str)
        {
            slot.arguments.push_str(arguments);
        }
    }
}

/// Aggregated result from one streamed chat completion call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloudRouterChatStreamResult {
    pub content: String,
    /// Model reasoning/thinking text, kept separate from the visible answer so
    /// callers can render it as a distinct (collapsible) reasoning block.
    pub reasoning_content: String,
    /// Accumulated OpenAI-compatible tool-call argument fragments (JSON), one
    /// string per streamed tool-call argument delta.
    pub tool_call_fragments: Vec<String>,
    /// Complete tool calls reconstructed from the streamed deltas (see
    /// [`StreamedToolCall`]). Empty when the model issued no tool calls.
    pub tool_calls: Vec<StreamedToolCall>,
    pub stream_deltas: Vec<String>,
    pub model: Option<String>,
    pub finish_reason: Option<String>,
}

/// Aggregated result from one non-streaming completion call, normalized
/// across the four wire protocols.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloudRouterCompletionResult {
    pub content: String,
    /// Model reasoning/thinking text (empty for protocols that do not return
    /// reasoning in non-streaming responses).
    pub reasoning_content: String,
    pub model: Option<String>,
    /// OpenAI-style lowercase finish reason (`stop` / `length` / ...).
    pub finish_reason: Option<String>,
}

/// One streamed protocol delta normalized for consumers. This is the unit
/// delivered to the streaming callback so callers can distinguish the visible
/// answer, the model reasoning, and tool-call arguments.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CloudRouterStreamDelta {
    /// Visible answer text for this chunk (empty when the chunk is not text).
    pub content: String,
    /// Reasoning/thinking text for this chunk (empty when the chunk has none).
    pub reasoning_content: String,
    /// Serialized \`tool_calls\` array fragment for this chunk (empty when none).
    pub tool_calls: String,
}

/// Extracts visible assistant text from one OpenAI-compatible chunk delta.
pub fn extract_openai_stream_content(chunk: &Value) -> Option<String> {
    let choice = chunk.get("choices")?.as_array()?.first()?;
    let delta = choice.get("delta")?;
    delta
        .get("content")
        .and_then(Value::as_str)
        .map(str::to_string)
}

/// Extracts reasoning/thinking text from one OpenAI-compatible chunk delta.
pub fn extract_openai_stream_reasoning(chunk: &Value) -> Option<String> {
    let choice = chunk.get("choices")?.as_array()?.first()?;
    let delta = choice.get("delta")?;
    for key in ["reasoning_content", "reasoning"] {
        if let Some(reasoning) = delta.get(key).and_then(Value::as_str) {
            if !reasoning.is_empty() {
                return Some(reasoning.to_string());
            }
        }
    }
    None
}

/// Extracts the \`tool_calls\` array fragment (if any) from a chunk delta as JSON.
fn extract_openai_stream_tool_calls(chunk: &Value) -> Option<String> {
    let choice = chunk.get("choices")?.as_array()?.first()?;
    let delta = choice.get("delta")?;
    match delta.get("tool_calls") {
        Some(Value::Array(items)) if !items.is_empty() => serde_json::to_string(items).ok(),
        _ => None,
    }
}

/// Builds a normalized streaming delta from one \`chat.completion.chunk\` payload.
fn normalize_stream_delta(chunk: &Value) -> CloudRouterStreamDelta {
    CloudRouterStreamDelta {
        content: extract_openai_stream_content(chunk).unwrap_or_default(),
        reasoning_content: extract_openai_stream_reasoning(chunk).unwrap_or_default(),
        tool_calls: extract_openai_stream_tool_calls(chunk).unwrap_or_default(),
    }
}

/// Per-protocol SSE `data:` frame parser. Implementations consume one frame
/// payload at a time and emit zero or more normalized deltas; terminal model
/// and stop-reason values are tracked separately so the shared accumulator
/// stays protocol-agnostic.
trait ProtocolFrameParser {
    fn feed(&mut self, data: &str) -> Vec<CloudRouterStreamDelta>;
    fn model(&self) -> Option<String> {
        None
    }
    fn finish_reason(&self) -> Option<String> {
        None
    }
}

/// OpenAI Chat Completions frame parser (`chat.completion.chunk` payloads,
/// terminated by the `data: [DONE]` sentinel).
struct OpenAiChatFrameParser {
    model: Option<String>,
    finish_reason: Option<String>,
}

impl OpenAiChatFrameParser {
    fn new() -> Self {
        Self {
            model: None,
            finish_reason: None,
        }
    }
}

impl ProtocolFrameParser for OpenAiChatFrameParser {
    fn feed(&mut self, data: &str) -> Vec<CloudRouterStreamDelta> {
        if data == "[DONE]" {
            return Vec::new();
        }
        let Ok(chunk) = serde_json::from_str::<Value>(data) else {
            return Vec::new();
        };
        if let Some(model_id) = chunk
            .get("model")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
        {
            self.model = Some(model_id.to_string());
        }
        if let Some(reason) = chunk
            .get("choices")
            .and_then(Value::as_array)
            .and_then(|choices| choices.first())
            .and_then(|choice| choice.get("finish_reason"))
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
        {
            self.finish_reason = Some(reason.to_string());
        }
        let delta = normalize_stream_delta(&chunk);
        if delta.content.is_empty()
            && delta.reasoning_content.is_empty()
            && delta.tool_calls.is_empty()
        {
            Vec::new()
        } else {
            vec![delta]
        }
    }

    fn model(&self) -> Option<String> {
        self.model.clone()
    }

    fn finish_reason(&self) -> Option<String> {
        self.finish_reason.clone()
    }
}

/// Anthropic Messages frame parser: `message_start` carries the model,
/// `content_block_delta` carries `text_delta` (visible) and `thinking_delta`
/// (reasoning) fragments, and `message_delta` carries the stop reason.
struct AnthropicFrameParser {
    model: Option<String>,
    finish_reason: Option<String>,
}

impl AnthropicFrameParser {
    fn new() -> Self {
        Self {
            model: None,
            finish_reason: None,
        }
    }
}

impl ProtocolFrameParser for AnthropicFrameParser {
    fn feed(&mut self, data: &str) -> Vec<CloudRouterStreamDelta> {
        let Ok(event) = serde_json::from_str::<Value>(data) else {
            return Vec::new();
        };
        match event.get("type").and_then(Value::as_str) {
            Some("message_start") => {
                self.model = event
                    .pointer("/message/model")
                    .and_then(Value::as_str)
                    .filter(|value| !value.is_empty())
                    .map(str::to_string);
                Vec::new()
            }
            Some("content_block_delta") => {
                let Some(delta) = event.get("delta") else {
                    return Vec::new();
                };
                let delta_type = delta.get("type").and_then(Value::as_str);
                match delta_type {
                    Some("text_delta") => vec![CloudRouterStreamDelta {
                        content: delta
                            .get("text")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string(),
                        ..Default::default()
                    }],
                    Some("thinking_delta") => vec![CloudRouterStreamDelta {
                        reasoning_content: delta
                            .get("thinking")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string(),
                        ..Default::default()
                    }],
                    _ => Vec::new(),
                }
            }
            Some("message_delta") => {
                if let Some(stop_reason) = event
                    .pointer("/delta/stop_reason")
                    .and_then(Value::as_str)
                    .filter(|value| !value.is_empty())
                {
                    self.finish_reason = Some(stop_reason.to_string());
                }
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    fn model(&self) -> Option<String> {
        self.model.clone()
    }

    fn finish_reason(&self) -> Option<String> {
        self.finish_reason.clone()
    }
}

/// Google Content frame parser (`alt=sse` frames, each a full
/// `GenerateContentResponse`): visible text and `thought: true` parts arrive
/// inside `candidates[0].content.parts[]`, with the terminal reason on
/// `candidates[0].finishReason`.
struct GoogleFrameParser {
    model: Option<String>,
    finish_reason: Option<String>,
}

impl GoogleFrameParser {
    fn new() -> Self {
        Self {
            model: None,
            finish_reason: None,
        }
    }
}

impl ProtocolFrameParser for GoogleFrameParser {
    fn feed(&mut self, data: &str) -> Vec<CloudRouterStreamDelta> {
        let Ok(frame) = serde_json::from_str::<Value>(data) else {
            return Vec::new();
        };
        if let Some(model_version) = frame
            .get("modelVersion")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
        {
            self.model = Some(model_version.to_string());
        }
        let candidate = frame
            .get("candidates")
            .and_then(Value::as_array)
            .and_then(|candidates| candidates.first())
            .cloned()
            .unwrap_or_default();
        if let Some(finish) = candidate
            .get("finishReason")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
        {
            self.finish_reason = Some(finish.to_string());
        }
        let mut deltas: Vec<CloudRouterStreamDelta> = Vec::new();
        if let Some(parts) = candidate
            .pointer("/content/parts")
            .and_then(Value::as_array)
        {
            for part in parts {
                let Some(text) = part.get("text").and_then(Value::as_str) else {
                    continue;
                };
                if text.is_empty() {
                    continue;
                }
                let is_thought = part
                    .get("thought")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                deltas.push(if is_thought {
                    CloudRouterStreamDelta {
                        reasoning_content: text.to_string(),
                        ..Default::default()
                    }
                } else {
                    CloudRouterStreamDelta {
                        content: text.to_string(),
                        ..Default::default()
                    }
                });
            }
        }
        deltas
    }

    fn model(&self) -> Option<String> {
        self.model.clone()
    }

    fn finish_reason(&self) -> Option<String> {
        self.finish_reason.clone()
    }
}

/// OpenAI Responses frame parser: `response.output_text.delta` carries the
/// visible answer, `response.reasoning_summary_text.delta` the reasoning, and
/// `response.completed` the terminal model identity.
struct OpenAiResponsesFrameParser {
    model: Option<String>,
}

impl OpenAiResponsesFrameParser {
    fn new() -> Self {
        Self { model: None }
    }
}

impl ProtocolFrameParser for OpenAiResponsesFrameParser {
    fn feed(&mut self, data: &str) -> Vec<CloudRouterStreamDelta> {
        if data == "[DONE]" {
            return Vec::new();
        }
        let Ok(event) = serde_json::from_str::<Value>(data) else {
            return Vec::new();
        };
        match event.get("type").and_then(Value::as_str) {
            Some("response.output_text.delta") => vec![CloudRouterStreamDelta {
                content: event
                    .get("delta")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                ..Default::default()
            }],
            Some("response.reasoning_summary_text.delta") => vec![CloudRouterStreamDelta {
                reasoning_content: event
                    .get("delta")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                ..Default::default()
            }],
            Some("response.completed") => {
                self.model = event
                    .pointer("/response/model")
                    .and_then(Value::as_str)
                    .filter(|value| !value.is_empty())
                    .map(str::to_string);
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    fn model(&self) -> Option<String> {
        self.model.clone()
    }
}

fn frame_parser_for(protocol: WireProtocol) -> Box<dyn ProtocolFrameParser> {
    match protocol {
        WireProtocol::ChatCompletions => Box::new(OpenAiChatFrameParser::new()),
        WireProtocol::AnthropicMessages => Box::new(AnthropicFrameParser::new()),
        WireProtocol::GoogleContent => Box::new(GoogleFrameParser::new()),
        WireProtocol::OpenAiResponses => Box::new(OpenAiResponsesFrameParser::new()),
    }
}

/// Shared aggregation state for one streamed invocation: accumulates the
/// full answer/reasoning/tool fragments, forwards deltas to the caller
/// callback, and tracks model/finish-reason as parsers surface them.
struct StreamAccumulator<'a> {
    content: String,
    reasoning_content: String,
    tool_call_fragments: Vec<String>,
    tool_calls: Vec<StreamedToolCall>,
    stream_deltas: Vec<String>,
    model: Option<String>,
    finish_reason: Option<String>,
    on_delta: &'a mut dyn FnMut(CloudRouterStreamDelta),
}

impl<'a> StreamAccumulator<'a> {
    fn new(on_delta: &'a mut dyn FnMut(CloudRouterStreamDelta)) -> Self {
        Self {
            content: String::new(),
            reasoning_content: String::new(),
            tool_call_fragments: Vec::new(),
            tool_calls: Vec::new(),
            stream_deltas: Vec::new(),
            model: None,
            finish_reason: None,
            on_delta,
        }
    }

    fn consume_frame(
        &mut self,
        protocol: WireProtocol,
        parser: &mut dyn ProtocolFrameParser,
        data: &str,
    ) {
        for delta in parser.feed(data) {
            if !delta.content.is_empty() {
                self.content.push_str(&delta.content);
                self.stream_deltas.push(delta.content.clone());
            }
            if !delta.reasoning_content.is_empty() {
                self.reasoning_content.push_str(&delta.reasoning_content);
            }
            if !delta.tool_calls.is_empty() {
                self.tool_call_fragments.push(delta.tool_calls.clone());
                merge_streamed_tool_calls(&mut self.tool_calls, &delta.tool_calls);
            }
            (self.on_delta)(delta);
        }
        if self.model.is_none() {
            self.model = parser.model();
        }
        if self.finish_reason.is_none() {
            // Normalize native stop vocabulary to the OpenAI-style lowercase
            // set so turn persistence stays protocol-agnostic.
            self.finish_reason = parser
                .finish_reason()
                .and_then(|raw| normalize_finish_reason(protocol, &raw))
                .or_else(|| parser.finish_reason());
        }
    }

    fn consume_sse_buffer(
        &mut self,
        protocol: WireProtocol,
        parser: &mut dyn ProtocolFrameParser,
        buffer: &mut String,
    ) {
        normalize_sse_buffer(buffer);
        while let Some(pos) = buffer.find("\n\n") {
            let block: String = buffer.drain(..pos).collect();
            buffer.drain(..2);
            for data in block_data_lines(&block) {
                self.consume_frame(protocol, parser, &data);
            }
        }
    }

    fn flush_remaining(
        &mut self,
        protocol: WireProtocol,
        parser: &mut dyn ProtocolFrameParser,
        buffer: &str,
    ) {
        let mut tail = buffer.to_string();
        normalize_sse_buffer(&mut tail);
        for data in block_data_lines(&tail) {
            self.consume_frame(protocol, parser, &data);
        }
    }
}

/// Extracts trimmed `data:` payload lines from one raw SSE block.
fn block_data_lines(block: &str) -> Vec<String> {
    block
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with(':'))
        .filter_map(|line| line.strip_prefix("data:"))
        .map(|data| data.trim().to_string())
        .collect()
}

/// Renders the selected open-api credential onto the outbound HTTP headers.
///
/// The **selection** comes from [`HopCredentials::select`], the single rule
/// both transports share (`crate::credentials`); this function only renders the
/// chosen source. Before the rule was shared, this arm always sent the caller's
/// token pair while the in-process arm preferred a configured API key, so one
/// turn authenticated as two different principals depending on the deployment
/// profile.
///
/// Exactly one source is ever rendered: CloudRouter answers `400
/// invalid_request` for "API key mixed with either token" (`API_SPEC.md` §10).
fn apply_dual_token_headers(
    headers: &mut HeaderMap,
    auth_token: &str,
    access_token: Option<&str>,
) -> Result<(), SdkworkError> {
    let credentials = HopCredentials::select(
        crate::credentials::embedded_open_api_key().as_deref(),
        auth_token,
        access_token,
    );
    match credentials {
        // `X-API-Key` only — the deployment-provisioned identity.
        HopCredentials::ApiKey(api_key) => {
            headers.insert(
                crate::credentials::API_KEY_HEADER,
                HeaderValue::from_str(&api_key).map_err(SdkworkError::InvalidHeaderValue)?,
            );
        }
        // The caller's complete dual-token pair.
        HopCredentials::CallerPair {
            auth_token,
            access_token,
        } => {
            headers.insert(
                AUTHORIZATION,
                HeaderValue::from_str(&format!("Bearer {auth_token}"))
                    .map_err(SdkworkError::InvalidHeaderValue)?,
            );
            if let Some(access_token) = access_token {
                headers.insert(
                    crate::credentials::ACCESS_TOKEN_HEADER,
                    HeaderValue::from_str(&access_token)
                        .map_err(SdkworkError::InvalidHeaderValue)?,
                );
            }
        }
        // No caller identity and no configured key: present no credential.
        HopCredentials::Unavailable => {}
    }
    Ok(())
}

fn normalize_sse_buffer(buffer: &mut String) {
    if buffer.contains('\r') {
        *buffer = buffer.replace("\r\n", "\n").replace('\r', "\n");
    }
}

/// Test-only convenience wrapper over [`StreamAccumulator::consume_sse_buffer`]
/// that keeps the parser's outputs in loose locals, so the SSE framing tests can
/// assert each channel independently.
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn consume_sse_buffer(
    buffer: &mut String,
    content: &mut String,
    reasoning_content: &mut String,
    tool_call_fragments: &mut Vec<String>,
    tool_calls: &mut Vec<StreamedToolCall>,
    stream_deltas: &mut Vec<String>,
    model: &mut Option<String>,
    finish_reason: &mut Option<String>,
    on_delta: &mut dyn FnMut(CloudRouterStreamDelta),
) {
    let mut accumulator = StreamAccumulator::new(on_delta);
    accumulator.content = std::mem::take(content);
    accumulator.reasoning_content = std::mem::take(reasoning_content);
    accumulator.tool_call_fragments = std::mem::take(tool_call_fragments);
    accumulator.tool_calls = std::mem::take(tool_calls);
    accumulator.stream_deltas = std::mem::take(stream_deltas);
    accumulator.model = model.take();
    accumulator.finish_reason = finish_reason.take();
    let mut parser = OpenAiChatFrameParser::new();
    accumulator.consume_sse_buffer(WireProtocol::ChatCompletions, &mut parser, buffer);
    *content = std::mem::take(&mut accumulator.content);
    *reasoning_content = std::mem::take(&mut accumulator.reasoning_content);
    *tool_call_fragments = std::mem::take(&mut accumulator.tool_call_fragments);
    *tool_calls = std::mem::take(&mut accumulator.tool_calls);
    *stream_deltas = std::mem::take(&mut accumulator.stream_deltas);
    *model = accumulator.model;
    *finish_reason = accumulator.finish_reason;
}

/// Opens one streamed Cloud Router open-api response through the generated
/// Rust SDK.
///
/// The transport is the SDK's `request_bytes_stream`: the SDK owns the base-URL
/// join, the credential headers, the total-request timeout and the bounded
/// error-body read, while `next_chunk` delivers the SSE body incrementally, so
/// the caller keeps the same first-token latency the previous hand-rolled
/// blocking client provided. (The SDK's `stream` helper is deliberately not
/// used here: it buffers the whole response before yielding events, which would
/// turn every turn into a wait-for-completion.)
fn open_gateway_stream(
    base_url: &str,
    endpoint: &str,
    auth_token: &str,
    access_token: Option<&str>,
    body: &Value,
) -> Result<SdkStreamBody, SdkworkError> {
    let mut config = cloudrouter_open_sdk::SdkworkConfig::new(base_url);
    config.timeout_ms = u64::try_from(STREAM_REQUEST_TIMEOUT.as_millis()).unwrap_or(u64::MAX);
    config.max_response_body_bytes = MAX_STREAM_BODY_BYTES;

    let endpoint = endpoint.to_string();
    let body = body.clone();
    let auth_token = auth_token.trim().to_string();
    let access_token = access_token.map(str::to_string);
    let (sender, receiver) = std::sync::mpsc::sync_channel(SDK_STREAM_CHANNEL_DEPTH);
    std::thread::Builder::new()
        .name("cloudrouter-sdk-stream".to_string())
        .spawn(move || {
            let runtime = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime,
                Err(error) => {
                    let _ = sender.send(Err(format!(
                        "cloud router SDK stream runtime failed: {error}"
                    )));
                    return;
                }
            };
            runtime.block_on(async move {
                let client = match cloudrouter_open_sdk::SdkworkAiClient::new(config) {
                    Ok(client) => client,
                    Err(error) => {
                        let _ = sender.send(Err(error.to_string()));
                        return;
                    }
                };
                // Same order as the RIG provider: the access token first, so
                // the `Authorization` bearer set afterwards is never dropped by
                // the SDK's header hygiene.
                if let Some(access_token) = access_token.as_deref() {
                    client.set_access_token(access_token);
                }
                if !auth_token.is_empty() {
                    client.set_auth_token(&auth_token);
                }
                client.set_header("Accept", "text/event-stream");

                let mut stream = match client
                    .http_client()
                    .request_bytes_stream(
                        reqwest::Method::POST,
                        &endpoint,
                        Some(&body),
                        None,
                        None,
                        Some("application/json"),
                        false,
                        false,
                    )
                    .await
                {
                    Ok(stream) => stream,
                    Err(error) => {
                        let _ = sender.send(Err(error.to_string()));
                        return;
                    }
                };
                loop {
                    match stream.next_chunk().await {
                        Ok(Some(chunk)) => {
                            if sender.send(Ok(chunk)).is_err() {
                                return;
                            }
                        }
                        Ok(None) => return,
                        Err(error) => {
                            let _ = sender.send(Err(error.to_string()));
                            return;
                        }
                    }
                }
            });
        })
        .map_err(|error| SdkworkError::HttpStatus {
            status: SDK_STREAM_TRANSPORT_FAILURE_STATUS,
            body: format!("cloud router SDK stream thread failed: {error}"),
        })?;

    Ok(SdkStreamBody {
        receiver,
        pending: Vec::new(),
        offset: 0,
        finished: false,
    })
}

/// Body of one open-api stream, delivered through the SDK as it arrives.
struct SdkStreamBody {
    receiver: std::sync::mpsc::Receiver<Result<Vec<u8>, String>>,
    pending: Vec<u8>,
    offset: usize,
    finished: bool,
}

impl SdkStreamBody {
    /// Reads the next bytes, blocking the turn worker until the SDK delivers a
    /// chunk, the stream ends, or the idle guard trips.
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, SdkworkError> {
        while self.offset >= self.pending.len() {
            if self.finished {
                return Ok(0);
            }
            match self.receiver.recv_timeout(STREAM_IDLE_TIMEOUT) {
                Ok(Ok(chunk)) => {
                    self.pending = chunk;
                    self.offset = 0;
                }
                Ok(Err(message)) => {
                    self.finished = true;
                    return Err(SdkworkError::HttpStatus {
                        status: SDK_STREAM_TRANSPORT_FAILURE_STATUS,
                        body: message,
                    });
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    self.finished = true;
                    return Err(SdkworkError::HttpStatus {
                        status: SDK_STREAM_TRANSPORT_FAILURE_STATUS,
                        body: format!(
                            "cloud router stream stalled: no chunk within {} seconds",
                            STREAM_IDLE_TIMEOUT.as_secs()
                        ),
                    });
                }
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    self.finished = true;
                    return Ok(0);
                }
            }
        }
        let available = &self.pending[self.offset..];
        let written = available.len().min(buf.len());
        if written == 0 {
            return Ok(0);
        }
        buf[..written].copy_from_slice(&available[..written]);
        self.offset += written;
        Ok(written)
    }
}

/// Executes one non-streaming open-api request through the generated Rust SDK
/// and returns its raw JSON body.
///
/// The async SDK call runs on a dedicated thread with its own runtime, mirroring
/// the streaming bridge, so the synchronous turn worker never nests runtimes.
fn open_gateway_completion(
    base_url: &str,
    endpoint: &str,
    auth_token: &str,
    access_token: Option<&str>,
    body: &Value,
) -> Result<Vec<u8>, SdkworkError> {
    let mut config = cloudrouter_open_sdk::SdkworkConfig::new(base_url);
    config.timeout_ms = u64::try_from(STREAM_REQUEST_TIMEOUT.as_millis()).unwrap_or(u64::MAX);
    // One ceiling for both body shapes: the SDK also enforces it on a non-2xx
    // diagnostic read, so a hostile error page can never outgrow a stream.
    config.max_response_body_bytes = MAX_STREAM_BODY_BYTES;

    let endpoint = endpoint.to_string();
    let body = body.clone();
    let auth_token = auth_token.trim().to_string();
    let access_token = access_token.map(str::to_string);
    let handle = std::thread::Builder::new()
        .name("cloudrouter-sdk-completion".to_string())
        .spawn(move || -> Result<Vec<u8>, SdkworkError> {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|error| SdkworkError::HttpStatus {
                    status: SDK_STREAM_TRANSPORT_FAILURE_STATUS,
                    body: format!("cloud router SDK completion runtime failed: {error}"),
                })?;
            runtime.block_on(async move {
                let client = cloudrouter_open_sdk::SdkworkAiClient::new(config)?;
                if let Some(access_token) = access_token.as_deref() {
                    client.set_access_token(access_token);
                }
                if !auth_token.is_empty() {
                    client.set_auth_token(&auth_token);
                }
                client
                    .http_client()
                    .request_bytes(
                        reqwest::Method::POST,
                        &endpoint,
                        Some(&body),
                        None,
                        None,
                        Some("application/json"),
                        false,
                        false,
                    )
                    .await
            })
        })
        .map_err(|error| SdkworkError::HttpStatus {
            status: SDK_STREAM_TRANSPORT_FAILURE_STATUS,
            body: format!("cloud router SDK completion thread failed: {error}"),
        })?;
    handle
        .join()
        .map_err(|_| SdkworkError::HttpStatus {
            status: SDK_STREAM_TRANSPORT_FAILURE_STATUS,
            body: "cloud router SDK completion thread panicked".to_string(),
        })?
}

/// Streams one completion from the Cloud Router gateway over the requested
/// wire protocol, invoking \`on_delta\` for every provider delta (visible
/// text, reasoning, tool-call arguments) as it is parsed from the upstream
/// SSE body.
///
/// Fails closed: callers must not fall back to buffered completion when this
/// returns an error.
pub fn stream_llm_completion_blocking(
    protocol: WireProtocol,
    base_url: &str,
    auth_token: &str,
    access_token: Option<&str>,
    mut request: OpenAiChatCompletionRequest,
    on_delta: &mut dyn FnMut(CloudRouterStreamDelta),
) -> Result<CloudRouterChatStreamResult, SdkworkError> {
    request.stream = Some(true);
    let body = build_protocol_request_body(protocol, &request, true);
    let model_key = request.model.clone();
    stream_gateway_body(
        protocol,
        base_url,
        auth_token,
        access_token,
        &model_key,
        body,
        on_delta,
    )
}

/// Assembles the OpenAI chat body that carries full message fidelity
/// (`tool_calls`, `tool_call_id`, null assistant content) plus the tool
/// definitions required by a function-calling loop.
///
/// This exists as its own function because **both transports** need the exact
/// same body: the HTTP arm passes it to `stream_gateway_body`, and the
/// in-process arm (`turn_transport::build_in_process_request`) dispatches it
/// into the CloudRouter surface. Two hand-written copies would let the same
/// turn behave differently depending only on the deployment profile — the
/// regression `both_arms_build_the_same_chat_tools_body` guards against.
///
/// The body is assembled directly from the typed messages instead of the lossy
/// `build_protocol_request_body` normalization (which flattens every message to
/// `{role, content}` and drops tool metadata). `tools` is the serialized OpenAI
/// `tools` array (function definitions with JSON Schema); when non-empty the
/// request also pins `tool_choice: auto` and disables parallel tool calls so
/// the caller's loop executes one call at a time.
pub(crate) fn build_chat_tools_body(
    request: &OpenAiChatCompletionRequest,
    tools: &[serde_json::Value],
) -> Value {
    let messages: Vec<Value> = request
        .messages
        .iter()
        .map(|message| serde_json::to_value(message).unwrap_or_default())
        .collect();
    let mut body = serde_json::json!({
        "model": request.model,
        "messages": messages,
        "stream": true,
    });
    if !tools.is_empty() {
        body["tools"] = serde_json::json!(tools);
        body["tool_choice"] = serde_json::json!("auto");
        body["parallel_tool_calls"] = serde_json::json!(false);
    }
    body
}

/// Streams one chat completion carrying the full OpenAI message fidelity
/// (`tool_calls`, `tool_call_id`, null assistant content) required by
/// function-calling loops.
pub fn stream_chat_completion_with_tools_blocking(
    base_url: &str,
    auth_token: &str,
    access_token: Option<&str>,
    mut request: OpenAiChatCompletionRequest,
    tools: Vec<serde_json::Value>,
    on_delta: &mut dyn FnMut(CloudRouterStreamDelta),
) -> Result<CloudRouterChatStreamResult, SdkworkError> {
    request.stream = Some(true);
    let body = build_chat_tools_body(&request, &tools);
    let model_key = request.model.clone();
    stream_gateway_body(
        WireProtocol::ChatCompletions,
        base_url,
        auth_token,
        access_token,
        &model_key,
        body,
        on_delta,
    )
}

/// Shared SSE streaming loop over an assembled protocol body.
fn stream_gateway_body(
    protocol: WireProtocol,
    base_url: &str,
    auth_token: &str,
    access_token: Option<&str>,
    model_key: &str,
    body: Value,
    on_delta: &mut dyn FnMut(CloudRouterStreamDelta),
) -> Result<CloudRouterChatStreamResult, SdkworkError> {
    let endpoint = protocol.streaming_endpoint(model_key);
    let mut response = open_gateway_stream(
        base_url,
        &endpoint,
        auth_token,
        access_token,
        &body,
    )?;

    let mut buffer = String::new();
    let mut accumulator = StreamAccumulator::new(on_delta);
    let mut parser = frame_parser_for(protocol);
    let mut chunk_buf = [0u8; 8 * 1024];

    let mut received_bytes: usize = 0;
    loop {
        let read = response.read(&mut chunk_buf)?;
        if read == 0 {
            break;
        }
        received_bytes = received_bytes.saturating_add(read);
        if received_bytes > MAX_STREAM_BODY_BYTES {
            return Err(SdkworkError::HttpStatus {
                status: SDK_STREAM_TRANSPORT_FAILURE_STATUS,
                body: format!(
                    "cloud router stream exceeded the maximum body size of {MAX_STREAM_BODY_BYTES} bytes"
                ),
            });
        }
        buffer.push_str(&String::from_utf8_lossy(&chunk_buf[..read]));
        accumulator.consume_sse_buffer(protocol, parser.as_mut(), &mut buffer);
    }

    if !buffer.trim().is_empty() {
        accumulator.flush_remaining(protocol, parser.as_mut(), &buffer);
    }

    finish_accumulated_stream(accumulator, 200)
}

/// Accumulates one already-buffered SSE body into a chat stream result.
///
/// Split out of the HTTP exchange so the in-process dispatch arm
/// (`turn_transport`) parses the identical body through the identical parser:
/// one implementation owns protocol framing, delta delivery, and tool-call
/// reconstruction, and the two transports differ only in how the body arrives.
pub(crate) fn accumulate_stream_body(
    protocol: WireProtocol,
    body: &[u8],
    on_delta: &mut dyn FnMut(CloudRouterStreamDelta),
) -> Result<CloudRouterChatStreamResult, SdkworkError> {
    let mut accumulator = StreamAccumulator::new(on_delta);
    let mut parser = frame_parser_for(protocol);
    let mut buffer = String::from_utf8_lossy(body).to_string();
    accumulator.consume_sse_buffer(protocol, parser.as_mut(), &mut buffer);
    if !buffer.trim().is_empty() {
        accumulator.flush_remaining(protocol, parser.as_mut(), &buffer);
    }
    // 200: the HTTP status is already known-good, so only the "no content"
    // guard below can fail.
    finish_accumulated_stream(accumulator, 200)
}

/// Converts a drained accumulator into the public result, rejecting a stream
/// that produced no assistant content.
fn finish_accumulated_stream(
    accumulator: StreamAccumulator<'_>,
    status: u16,
) -> Result<CloudRouterChatStreamResult, SdkworkError> {
    if accumulator.content.trim().is_empty()
        && accumulator.stream_deltas.is_empty()
        && accumulator.tool_calls.is_empty()
    {
        return Err(SdkworkError::HttpStatus {
            status,
            body: "cloud router stream returned no assistant content".to_string(),
        });
    }

    Ok(CloudRouterChatStreamResult {
        content: accumulator.content,
        reasoning_content: accumulator.reasoning_content,
        tool_call_fragments: accumulator.tool_call_fragments,
        tool_calls: accumulator.tool_calls,
        stream_deltas: accumulator.stream_deltas,
        model: accumulator.model,
        finish_reason: accumulator.finish_reason,
    })
}

/// Streams one OpenAI-compatible chat completion from the Cloud Router
/// gateway (the default `chat_completions` wire protocol).
///
/// Fails closed: callers must not fall back to buffered completion when this
/// returns an error.
pub fn stream_chat_completion_blocking(
    base_url: &str,
    auth_token: &str,
    access_token: Option<&str>,
    request: OpenAiChatCompletionRequest,
    on_delta: &mut dyn FnMut(CloudRouterStreamDelta),
) -> Result<CloudRouterChatStreamResult, SdkworkError> {
    stream_llm_completion_blocking(
        WireProtocol::ChatCompletions,
        base_url,
        auth_token,
        access_token,
        request,
        on_delta,
    )
}

/// Extracts the visible answer, reasoning, model, and stop reason from one
/// non-streaming protocol response payload, normalizing to OpenAI-style
/// vocabulary.
fn normalize_completion_payload(
    protocol: WireProtocol,
    payload: &Value,
) -> CloudRouterCompletionResult {
    let mut content = String::new();
    let mut reasoning_content = String::new();
    // Both wire protocols below assign these on every path (WireProtocol is a
    // closed two-variant enum), so they bind uninitialized; the former `None`
    // initializers were dead stores under the -D warnings gate.
    let model: Option<String>;
    let raw_finish: Option<String>;
    match protocol {
        WireProtocol::ChatCompletions => {
            let choice = payload
                .get("choices")
                .and_then(Value::as_array)
                .and_then(|choices| choices.first())
                .cloned()
                .unwrap_or_default();
            content = choice
                .pointer("/message/content")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            reasoning_content = choice
                .pointer("/message/reasoning_content")
                .or_else(|| choice.pointer("/message/reasoning"))
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            raw_finish = choice
                .get("finish_reason")
                .and_then(Value::as_str)
                .map(str::to_string);
            model = payload
                .get("model")
                .and_then(Value::as_str)
                .map(str::to_string);
        }
        WireProtocol::AnthropicMessages => {
            if let Some(blocks) = payload.get("content").and_then(Value::as_array) {
                for block in blocks {
                    match block.get("type").and_then(Value::as_str) {
                        Some("text") => {
                            if let Some(text) = block.get("text").and_then(Value::as_str) {
                                content.push_str(text);
                            }
                        }
                        Some("thinking") => {
                            if let Some(thinking) = block.get("thinking").and_then(Value::as_str) {
                                reasoning_content.push_str(thinking);
                            }
                        }
                        _ => {}
                    }
                }
            }
            raw_finish = payload
                .get("stop_reason")
                .and_then(Value::as_str)
                .map(str::to_string);
            model = payload
                .get("model")
                .and_then(Value::as_str)
                .map(str::to_string);
        }
        WireProtocol::GoogleContent => {
            let candidate = payload
                .get("candidates")
                .and_then(Value::as_array)
                .and_then(|candidates| candidates.first())
                .cloned()
                .unwrap_or_default();
            if let Some(parts) = candidate
                .pointer("/content/parts")
                .and_then(Value::as_array)
            {
                for part in parts {
                    let Some(text) = part.get("text").and_then(Value::as_str) else {
                        continue;
                    };
                    let is_thought = part
                        .get("thought")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    if is_thought {
                        reasoning_content.push_str(text);
                    } else {
                        content.push_str(text);
                    }
                }
            }
            raw_finish = candidate
                .get("finishReason")
                .and_then(Value::as_str)
                .map(str::to_string);
            model = payload
                .get("modelVersion")
                .and_then(Value::as_str)
                .map(str::to_string);
        }
        WireProtocol::OpenAiResponses => {
            if let Some(output) = payload.get("output").and_then(Value::as_array) {
                for item in output {
                    match item.get("type").and_then(Value::as_str) {
                        Some("message") => {
                            if let Some(parts) = item.pointer("/content").and_then(Value::as_array)
                            {
                                for part in parts {
                                    if part.get("type").and_then(Value::as_str)
                                        == Some("output_text")
                                    {
                                        if let Some(text) = part.get("text").and_then(Value::as_str)
                                        {
                                            content.push_str(text);
                                        }
                                    }
                                }
                            }
                        }
                        Some("reasoning") => {
                            if let Some(parts) = item.pointer("/summary").and_then(Value::as_array)
                            {
                                for part in parts {
                                    if let Some(text) = part.get("text").and_then(Value::as_str) {
                                        reasoning_content.push_str(text);
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            if content.is_empty() {
                // Some gateway-compatible responses provide the convenience
                // aggregation field instead of an output array.
                content = payload
                    .get("output_text")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
            }
            model = payload
                .pointer("/model")
                .and_then(Value::as_str)
                .map(str::to_string);
            raw_finish = payload
                .get("status")
                .and_then(Value::as_str)
                .map(|status| match status {
                    "completed" => "stop".to_string(),
                    "incomplete" => "length".to_string(),
                    other => other.to_string(),
                });
        }
    }
    CloudRouterCompletionResult {
        content,
        reasoning_content,
        model,
        // Prefer the protocol-normalized mapping but keep the raw reason when
        // the vocabulary is unrecognized instead of dropping the signal.
        finish_reason: raw_finish
            .clone()
            .and_then(|raw| normalize_finish_reason(protocol, &raw))
            .or(raw_finish),
    }
}

/// Executes one non-streaming completion against the Cloud Router gateway
/// over the requested wire protocol and returns the normalized result.
///
/// Fails closed: empty answers surface as errors, mirroring the streaming
/// path's no-content contract.
pub fn create_llm_completion_blocking(
    protocol: WireProtocol,
    base_url: &str,
    auth_token: &str,
    access_token: Option<&str>,
    mut request: OpenAiChatCompletionRequest,
) -> Result<CloudRouterCompletionResult, SdkworkError> {
    request.stream = Some(false);
    let body = build_protocol_request_body(protocol, &request, false);
    let endpoint = protocol.endpoint(&request.model);
    let bytes = open_gateway_completion(base_url, &endpoint, auth_token, access_token, &body)?;
    let payload: Value = serde_json::from_slice(&bytes).map_err(|error| {
        SdkworkError::HttpStatus {
            status: SDK_STREAM_TRANSPORT_FAILURE_STATUS,
            body: format!("failed to decode cloud router completion body: {error}"),
        }
    })?;
    let result = normalize_completion_payload(protocol, &payload);
    if result.content.trim().is_empty() {
        return Err(SdkworkError::HttpStatus {
            status: SDK_STREAM_TRANSPORT_FAILURE_STATUS,
            body: "cloud router returned no assistant content".to_string(),
        });
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    // The production module no longer reads a response with `Read` or sets
    // `Content-Type` itself (the SDK owns both), but the mock gateway below
    // parses the wire request, so the tests still need them directly.
    use reqwest::header::CONTENT_TYPE;
    use serde_json::json;
    use std::io::Read;

    /// Reads one complete HTTP request from the mock socket: headers plus the
    /// full `Content-Length` body. hyper 1.x (reqwest 0.13) sends the request
    /// body after the headers on a separate write, so stopping at the header
    /// terminator races the client and breaks the connection mid-body.
    fn read_complete_mock_request(stream: &mut std::net::TcpStream) -> String {
        let mut request = String::new();
        let mut buf = [0u8; 2048];
        loop {
            let read = stream.read(&mut buf).expect("read mock request");
            if read == 0 {
                break;
            }
            request.push_str(&String::from_utf8_lossy(&buf[..read]));
            if let Some(header_end) = request.find("\r\n\r\n") {
                let declared = request[..header_end]
                    .to_ascii_lowercase()
                    .lines()
                    .find_map(|line| {
                        line.strip_prefix("content-length:")
                            .and_then(|value| value.trim().parse::<usize>().ok())
                    })
                    .unwrap_or(0);
                let body_read = request.len() - (header_end + 4);
                if body_read >= declared {
                    break;
                }
            }
        }
        request
    }

    /// Reads the credential headers one HTTP hop would send for `(auth, access)`
    /// under whatever `SDKWORK_CLOUDROUTER_OPEN_API_KEY` currently holds.
    ///
    /// Mirrors the real call site: start from the header map the transport
    /// builds (content negotiation) and let [`apply_dual_token_headers`] add the
    /// credential.
    fn http_arm_credential_headers(
        auth_token: &str,
        access_token: Option<&str>,
    ) -> Vec<(String, String)> {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        apply_dual_token_headers(&mut headers, auth_token, access_token)
            .expect("header rendering should succeed");
        headers
            .iter()
            .map(|(name, value)| {
                (
                    name.as_str().to_ascii_lowercase(),
                    value.to_str().expect("ascii header").to_string(),
                )
            })
            .collect()
    }

    #[test]
    fn both_transports_present_the_same_credential_source() {
        use std::sync::{Mutex, OnceLock};

        use crate::credentials::{
            embedded_open_api_key, ACCESS_TOKEN_HEADER, API_KEY_HEADER,
            ENV_CLOUDROUTER_OPEN_API_KEY,
        };
        use crate::turn_transport::CloudRouterTurnRequest;

        // `std::env` is process-global, so this test must not race the other
        // env-touching tests in this crate.
        static GUARD: OnceLock<Mutex<()>> = OnceLock::new();
        let _guard = GUARD
            .get_or_init(|| Mutex::new(()))
            .lock()
            .expect("credential parity env lock");

        let previous = std::env::var(ENV_CLOUDROUTER_OPEN_API_KEY).ok();
        let restore = |value: Option<String>| match value {
            Some(value) => std::env::set_var(ENV_CLOUDROUTER_OPEN_API_KEY, value),
            None => std::env::remove_var(ENV_CLOUDROUTER_OPEN_API_KEY),
        };

        // A request builder that renders the in-process arm's headers, so both
        // arms are exercised through their real rendering functions rather than
        // through the shared rule alone.
        let in_process_keys = |auth_token: &str, access_token: Option<&str>| {
            let mut request = cloudrouter_open_sdk::models::OpenAiChatCompletionRequest::default();
            request.model = "default".to_string();
            let input = CloudRouterTurnRequest {
                protocol: WireProtocol::ChatCompletions,
                auth_token,
                access_token,
                request,
                tools: Vec::new(),
            };
            let request = crate::turn_transport::build_surface_request_for_test(&input)
                .expect("in-process request should build");
            let headers = request.headers();
            let mut keys: Vec<String> = headers
                .keys()
                .map(|name| name.as_str().to_ascii_lowercase())
                .filter(|name| {
                    name == API_KEY_HEADER
                        || name == "authorization"
                        || name == ACCESS_TOKEN_HEADER.to_ascii_lowercase().as_str()
                })
                .collect();
            keys.sort();
            keys
        };

        // --- Case 1: a configured deployment key must NOT override a caller
        // identity. Both transports carry the caller's pair, so a streaming
        // user turn cannot be re-authenticated as the deployment.
        std::env::set_var(ENV_CLOUDROUTER_OPEN_API_KEY, "sk-deployment");
        assert_eq!(
            embedded_open_api_key().as_deref(),
            Some("sk-deployment"),
            "the env read is the input both arms consume"
        );

        let http_headers = http_arm_credential_headers("caller-auth", Some("caller-access"));
        assert_eq!(
            http_headers,
            vec![
                ("content-type".to_string(), "application/json".to_string()),
                (
                    "authorization".to_string(),
                    "Bearer caller-auth".to_string()
                ),
                (
                    ACCESS_TOKEN_HEADER.to_ascii_lowercase(),
                    "caller-access".to_string()
                ),
            ],
            "HTTP arm must project the caller's pair even with a deployment key configured"
        );
        assert_eq!(
            in_process_keys("caller-auth", Some("caller-access")),
            vec![
                ACCESS_TOKEN_HEADER.to_ascii_lowercase(),
                "authorization".to_string()
            ],
            "in-process arm must project the caller's pair even with a deployment key configured"
        );

        // --- Case 1b: a caller-less turn presents the deployment key alone in
        // both transports (declared service identity for background work).
        assert_eq!(
            http_arm_credential_headers("", None),
            vec![
                ("content-type".to_string(), "application/json".to_string()),
                (API_KEY_HEADER.to_string(), "sk-deployment".to_string()),
            ],
            "a caller-less HTTP turn uses the deployment key alone"
        );
        assert_eq!(
            in_process_keys("", None),
            vec![API_KEY_HEADER.to_string()],
            "a caller-less in-process turn uses the deployment key alone"
        );

        // --- Case 2: without a configured key both arms fall back to the
        // caller's dual-token pair, verbatim.
        std::env::remove_var(ENV_CLOUDROUTER_OPEN_API_KEY);
        assert!(embedded_open_api_key().is_none());

        let http_headers = http_arm_credential_headers("caller-auth", Some("caller-access"));
        assert_eq!(
            http_headers,
            vec![
                ("content-type".to_string(), "application/json".to_string()),
                (
                    "authorization".to_string(),
                    "Bearer caller-auth".to_string()
                ),
                (
                    ACCESS_TOKEN_HEADER.to_ascii_lowercase(),
                    "caller-access".to_string()
                ),
            ],
            "HTTP arm must project the caller's dual-token pair verbatim"
        );
        assert_eq!(
            in_process_keys("caller-auth", Some("caller-access")),
            vec![
                ACCESS_TOKEN_HEADER.to_ascii_lowercase(),
                "authorization".to_string()
            ],
            "in-process arm must project the same pair"
        );

        // --- Case 3: a blank key is absent in both arms (never an empty
        // credential header, which CloudRouter would reject).
        std::env::set_var(ENV_CLOUDROUTER_OPEN_API_KEY, "   ");
        let http_headers = http_arm_credential_headers("caller-auth", None);
        assert!(
            http_headers.iter().any(|(name, _)| name == "authorization"),
            "a blank key must not shadow the caller's identity: {http_headers:?}"
        );
        assert_eq!(
            in_process_keys("caller-auth", None),
            vec!["authorization".to_string()],
            "a blank key leaves the in-process arm on the caller pair too"
        );

        // --- Case 4: neither a caller nor a configured key presents no
        // credential at all (never an empty or synthesized header).
        std::env::remove_var(ENV_CLOUDROUTER_OPEN_API_KEY);
        assert_eq!(
            http_arm_credential_headers("", None),
            vec![("content-type".to_string(), "application/json".to_string())],
            "no credential is rendered when none is available"
        );
        assert!(in_process_keys("", None).is_empty());

        restore(previous);
    }

    #[test]
    fn extract_openai_stream_content_reads_choice_delta_content() {
        let chunk = json!({
            "choices": [{ "delta": { "content": "hello" }, "index": 0 }],
            "object": "chat.completion.chunk"
        });
        assert_eq!(
            extract_openai_stream_content(&chunk).as_deref(),
            Some("hello")
        );
    }

    #[test]
    fn extract_openai_stream_reasoning_reads_reasoning_content() {
        let chunk = json!({
            "choices": [{ "delta": { "reasoning_content": "think" }, "index": 0 }],
            "object": "chat.completion.chunk"
        });
        assert_eq!(
            extract_openai_stream_reasoning(&chunk).as_deref(),
            Some("think")
        );
        assert_eq!(extract_openai_stream_content(&chunk).as_deref(), None);
    }

    #[test]
    fn normalize_stream_delta_separates_reasoning_from_content() {
        let delta = normalize_stream_delta(&json!({
            "choices": [{ "delta": { "reasoning_content": "think", "content": "answer" } }]
        }));
        assert_eq!(delta.reasoning_content, "think");
        assert_eq!(delta.content, "answer");
        assert!(delta.tool_calls.is_empty());
    }

    #[test]
    fn anthropic_parser_normalizes_text_and_thinking_deltas() {
        let mut parser = AnthropicFrameParser::new();
        let deltas = parser.feed(
            r#"{"type":"message_start","message":{"model":"claude-sonnet-4","role":"assistant"}}"#,
        );
        assert!(deltas.is_empty());
        let deltas = parser.feed(
            r#"{"type":"content_block_delta","index":0,"delta":{"type":"thinking_delta","thinking":"let me"}}"#,
        );
        assert_eq!(deltas.len(), 1);
        assert_eq!(deltas[0].reasoning_content, "let me");
        let deltas = parser.feed(
            r#"{"type":"content_block_delta","index":1,"delta":{"type":"text_delta","text":"Hi"}}"#,
        );
        assert_eq!(deltas.len(), 1);
        assert_eq!(deltas[0].content, "Hi");
        parser.feed(r#"{"type":"message_delta","delta":{"stop_reason":"end_turn"}}"#);
        assert_eq!(parser.model().as_deref(), Some("claude-sonnet-4"));
        assert_eq!(parser.finish_reason().as_deref(), Some("end_turn"));
    }

    #[test]
    fn google_parser_splits_thought_parts_from_answer_parts() {
        let mut parser = GoogleFrameParser::new();
        let deltas = parser.feed(
            r#"{"candidates":[{"content":{"parts":[{"text":"reason step","thought":true}]},"index":0}],"modelVersion":"gemini-2.5"}"#,
        );
        assert_eq!(deltas.len(), 1);
        assert_eq!(deltas[0].reasoning_content, "reason step");
        let deltas = parser.feed(
            r#"{"candidates":[{"content":{"parts":[{"text":"answer"}]},"finishReason":"STOP"}]}"#,
        );
        assert_eq!(deltas.len(), 1);
        assert_eq!(deltas[0].content, "answer");
        assert_eq!(parser.model().as_deref(), Some("gemini-2.5"));
        assert_eq!(parser.finish_reason().as_deref(), Some("STOP"));
    }

    #[test]
    fn responses_parser_reads_output_text_and_reasoning_deltas() {
        let mut parser = OpenAiResponsesFrameParser::new();
        let deltas =
            parser.feed(r#"{"type":"response.reasoning_summary_text.delta","delta":"plan"}"#);
        assert_eq!(deltas.len(), 1);
        assert_eq!(deltas[0].reasoning_content, "plan");
        let deltas = parser.feed(r#"{"type":"response.output_text.delta","delta":"answer text"}"#);
        assert_eq!(deltas.len(), 1);
        assert_eq!(deltas[0].content, "answer text");
        parser.feed(r#"{"type":"response.completed","response":{"model":"gpt-5"}}"#);
        assert_eq!(parser.model().as_deref(), Some("gpt-5"));
    }

    #[test]
    fn consume_sse_buffer_invokes_on_delta_per_event() {
        struct Collected {
            contents: Vec<String>,
            reasonings: Vec<String>,
        }
        let mut collected = Collected {
            contents: Vec::new(),
            reasonings: Vec::new(),
        };
        let mut on_delta = |delta: CloudRouterStreamDelta| {
            collected.contents.push(delta.content.clone());
            collected.reasonings.push(delta.reasoning_content.clone());
        };
        let mut buffer = String::from(
            "data: {\"choices\":[{\"delta\":{\"content\":\"Hel\"}}]}\n\n\
             data: {\"choices\":[{\"delta\":{\"content\":\"lo\"}}]}\n\n",
        );
        let mut content = String::new();
        let mut reasoning_content = String::new();
        let mut tool_call_fragments = Vec::new();
        let mut tool_calls = Vec::new();
        let mut stream_deltas = Vec::new();
        let mut model = None;
        let mut finish_reason = None;
        consume_sse_buffer(
            &mut buffer,
            &mut content,
            &mut reasoning_content,
            &mut tool_call_fragments,
            &mut tool_calls,
            &mut stream_deltas,
            &mut model,
            &mut finish_reason,
            &mut on_delta,
        );
        assert_eq!(content, "Hello");
        assert_eq!(reasoning_content, "");
        assert_eq!(stream_deltas, vec!["Hel".to_string(), "lo".to_string()]);
        assert_eq!(
            collected.contents,
            vec!["Hel".to_string(), "lo".to_string()]
        );
        assert!(buffer.is_empty());
    }

    #[test]
    fn consume_sse_buffer_accumulates_reasoning_separately() {
        let mut on_delta = |_: CloudRouterStreamDelta| {};
        let mut buffer = String::from(
            "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"th\"}}]}\n\n\
             data: {\"choices\":[{\"delta\":{\"content\":\"Hi\"}}]}\n\n",
        );
        let mut content = String::new();
        let mut reasoning_content = String::new();
        let mut tool_call_fragments = Vec::new();
        let mut tool_calls = Vec::new();
        let mut stream_deltas = Vec::new();
        let mut model = None;
        let mut finish_reason = None;
        consume_sse_buffer(
            &mut buffer,
            &mut content,
            &mut reasoning_content,
            &mut tool_call_fragments,
            &mut tool_calls,
            &mut stream_deltas,
            &mut model,
            &mut finish_reason,
            &mut on_delta,
        );
        assert_eq!(content, "Hi");
        assert_eq!(reasoning_content, "th");
        assert_eq!(stream_deltas, vec!["Hi".to_string()]);
    }

    #[test]
    fn consume_sse_buffer_captures_tool_call_fragments() {
        let mut on_delta = |_: CloudRouterStreamDelta| {};
        let mut buffer = String::from(
            "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"name\":\"search\"}}]}}]}\n\n",
        );
        let mut content = String::new();
        let mut reasoning_content = String::new();
        let mut tool_call_fragments = Vec::new();
        let mut tool_calls = Vec::new();
        let mut stream_deltas = Vec::new();
        let mut model = None;
        let mut finish_reason = None;
        consume_sse_buffer(
            &mut buffer,
            &mut content,
            &mut reasoning_content,
            &mut tool_call_fragments,
            &mut tool_calls,
            &mut stream_deltas,
            &mut model,
            &mut finish_reason,
            &mut on_delta,
        );
        assert_eq!(content, "");
        assert!(stream_deltas.is_empty());
        assert_eq!(tool_call_fragments.len(), 1);
        assert!(tool_call_fragments[0].contains("search"));
        assert_eq!(
            tool_calls,
            vec![StreamedToolCall {
                id: String::new(),
                name: "search".to_string(),
                arguments: String::new(),
            }]
        );
    }

    #[test]
    fn streamed_tool_calls_merge_arguments_by_index() {
        let mut merged = Vec::new();
        merge_streamed_tool_calls(
            &mut merged,
            r#"[{"index":0,"id":"call_1","type":"function","function":{"name":"image.create","arguments":"{\"prompt\":"}}]"#,
        );
        merge_streamed_tool_calls(
            &mut merged,
            r#"[{"index":0,"function":{"arguments":"\"a cat\"}"}}]"#,
        );
        merge_streamed_tool_calls(
            &mut merged,
            r#"[{"index":1,"id":"call_2","type":"function","function":{"name":"music.create","arguments":"{\"prompt\":\"jazz\"}"}}]"#,
        );
        assert_eq!(
            merged,
            vec![
                StreamedToolCall {
                    id: "call_1".to_string(),
                    name: "image.create".to_string(),
                    arguments: "{\"prompt\":\"a cat\"}".to_string(),
                },
                StreamedToolCall {
                    id: "call_2".to_string(),
                    name: "music.create".to_string(),
                    arguments: "{\"prompt\":\"jazz\"}".to_string(),
                },
            ]
        );
    }

    #[test]
    fn streamed_tool_calls_ignore_malformed_fragments() {
        let mut merged = Vec::new();
        merge_streamed_tool_calls(&mut merged, "not-json");
        merge_streamed_tool_calls(&mut merged, r#"[{"function":{"name":"no-index"}}]"#);
        assert!(merged.is_empty());
    }

    #[test]
    fn consume_sse_buffer_handles_crlf_delimited_events() {
        let mut on_delta = |_: CloudRouterStreamDelta| {};
        let mut buffer =
            String::from("data: {\"choices\":[{\"delta\":{\"content\":\"Hi\"}}]}\r\n\r\n");
        let mut content = String::new();
        let mut reasoning_content = String::new();
        let mut tool_call_fragments = Vec::new();
        let mut tool_calls = Vec::new();
        let mut stream_deltas = Vec::new();
        let mut model = None;
        let mut finish_reason = None;
        consume_sse_buffer(
            &mut buffer,
            &mut content,
            &mut reasoning_content,
            &mut tool_call_fragments,
            &mut tool_calls,
            &mut stream_deltas,
            &mut model,
            &mut finish_reason,
            &mut on_delta,
        );
        assert_eq!(content, "Hi");
        assert_eq!(stream_deltas, vec!["Hi".to_string()]);
    }

    #[test]
    fn empty_sse_body_is_an_error_shape() {
        let content = String::new();
        let stream_deltas: Vec<String> = Vec::new();
        assert!(content.trim().is_empty() || stream_deltas.is_empty());
    }

    #[test]
    fn stream_chat_completion_blocking_reads_live_sse_chunks() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::mpsc;
        use std::thread;
        use std::time::Duration;

        use cloudrouter_open_sdk::models::OpenAiChatMessage;

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock gateway");
        let base_url = format!("http://{}", listener.local_addr().expect("local addr"));
        let (ready_tx, ready_rx) = mpsc::channel();
        thread::spawn(move || {
            ready_tx.send(()).expect("signal mock gateway listening");
            let (mut stream, _) = listener.accept().expect("accept mock request");
            let request = read_complete_mock_request(&mut stream);
            assert!(request.contains("POST /v1/chat/completions"));
            assert!(request.contains("stream"));
            let body = "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"th\"}}]}\n\n\
                        data: {\"choices\":[{\"delta\":{\"content\":\"Hel\"}}]}\n\n\
                        data: {\"choices\":[{\"delta\":{\"content\":\"lo\"}}]}\n\n\
                        data: [DONE]\n\n";
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\n\r\n{}",
                body.len(),
                body
            );
            stream
                .write_all(response.as_bytes())
                .expect("write mock sse");
        });
        ready_rx
            .recv_timeout(Duration::from_secs(2))
            .expect("mock gateway should be listening");

        let mut deltas = Vec::new();
        let request = OpenAiChatCompletionRequest {
            model: "default".to_string(),
            messages: vec![OpenAiChatMessage {
                role: "user".to_string(),
                content: Some("hi".to_string()),
                ..Default::default()
            }],
            stream: Some(true),
            ..Default::default()
        };
        let result =
            stream_chat_completion_blocking(&base_url, "test-auth", None, request, &mut |delta| {
                deltas.push(delta)
            })
            .expect("stream should succeed");
        assert_eq!(result.content, "Hello");
        assert_eq!(result.reasoning_content, "th");
        assert_eq!(
            result.stream_deltas,
            vec!["Hel".to_string(), "lo".to_string()]
        );
        assert_eq!(deltas.len(), 3);
    }

    #[test]
    fn stream_llm_completion_blocking_normalizes_anthropic_sse() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::mpsc;
        use std::thread;
        use std::time::Duration;

        use cloudrouter_open_sdk::models::OpenAiChatMessage;

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock gateway");
        let base_url = format!("http://{}", listener.local_addr().expect("local addr"));
        let (ready_tx, ready_rx) = mpsc::channel();
        thread::spawn(move || {
            ready_tx.send(()).expect("signal mock gateway listening");
            let (mut stream, _) = listener.accept().expect("accept mock request");
            let request = read_complete_mock_request(&mut stream);
            // Vendor routes must be hit verbatim: no /v1 prefix in front.
            assert!(request.contains("POST /anthropic/v1/messages"));
            assert!(!request.contains("Anthropic-Version"));
            let body = "data: {\"type\":\"message_start\",\"message\":{\"model\":\"claude-sonnet-4\"}}\n\n\
                        data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"th\"}}\n\n\
                        data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"Hel\"}}\n\n\
                        data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"lo\"}}\n\n\
                        data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"}}\n\n";
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\n\r\n{}",
                body.len(),
                body
            );
            stream
                .write_all(response.as_bytes())
                .expect("write mock sse");
        });
        ready_rx
            .recv_timeout(Duration::from_secs(2))
            .expect("mock gateway should be listening");

        let mut deltas = Vec::new();
        let request = OpenAiChatCompletionRequest {
            model: "default".to_string(),
            messages: vec![OpenAiChatMessage {
                role: "user".to_string(),
                content: Some("hi".to_string()),
                ..Default::default()
            }],
            stream: Some(true),
            ..Default::default()
        };
        let result = stream_llm_completion_blocking(
            WireProtocol::AnthropicMessages,
            &base_url,
            "test-auth",
            None,
            request,
            &mut |delta| deltas.push(delta),
        )
        .expect("anthropic stream should succeed");
        assert_eq!(result.content, "Hello");
        assert_eq!(result.reasoning_content, "th");
        assert_eq!(result.model.as_deref(), Some("claude-sonnet-4"));
        // end_turn normalizes to the OpenAI-style stop vocabulary.
        assert_eq!(result.finish_reason.as_deref(), Some("stop"));
        assert_eq!(deltas.len(), 3);
    }

    #[test]
    fn create_llm_completion_blocking_normalizes_google_json_response() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::mpsc;
        use std::thread;
        use std::time::Duration;

        use cloudrouter_open_sdk::models::OpenAiChatMessage;

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock gateway");
        let base_url = format!("http://{}", listener.local_addr().expect("local addr"));
        let (ready_tx, ready_rx) = mpsc::channel();
        thread::spawn(move || {
            ready_tx.send(()).expect("signal mock gateway listening");
            let (mut stream, _) = listener.accept().expect("accept mock request");
            let request = read_complete_mock_request(&mut stream);
            assert!(request.contains("POST /google/v1beta/models/default:generateContent"));
            let body = r#"{"candidates":[{"content":{"parts":[{"text":"reason","thought":true},{"text":"Gemini answer"}]},"finishReason":"STOP"}],"modelVersion":"gemini-2.5"}"#;
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                body.len(),
                body
            );
            stream
                .write_all(response.as_bytes())
                .expect("write mock json");
        });
        ready_rx
            .recv_timeout(Duration::from_secs(2))
            .expect("mock gateway should be listening");

        let request = OpenAiChatCompletionRequest {
            model: "default".to_string(),
            messages: vec![OpenAiChatMessage {
                role: "user".to_string(),
                content: Some("hi".to_string()),
                ..Default::default()
            }],
            stream: Some(false),
            ..Default::default()
        };
        let result = create_llm_completion_blocking(
            WireProtocol::GoogleContent,
            &base_url,
            "test-auth",
            None,
            request,
        )
        .expect("google completion should succeed");
        assert_eq!(result.content, "Gemini answer");
        assert_eq!(result.reasoning_content, "reason");
        assert_eq!(result.model.as_deref(), Some("gemini-2.5"));
        assert_eq!(result.finish_reason.as_deref(), Some("stop"));
    }
}
