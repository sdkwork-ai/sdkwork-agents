//! Cloud Router account-pool routing turn executor.
//!
//! Executes durable turns through the sdkwork-cloudrouter open-api chat
//! completions gateway, authenticating with the caller's auth token. The
//! cloudrouter account-pool routing pipeline (Default group → accounts →
//! upstream suppliers) selects the supplier for the requested model — no
//! local provider binding or API key configuration is required.

use std::sync::Arc;

use cloudrouter_open_sdk::models::{
    OpenAiChatCompletionRequest, OpenAiChatMessage, OpenAiFunctionCall, OpenAiToolCall,
};
use sdkwork_agent_kernel::{AgentStreamEvent, KernelError, ModelStreamChunk};
use sdkwork_agents_tool_cloudrouter::{
    CloudRouterTurnRequest, CloudRouterTurnTransport, WireProtocol,
};

use crate::domain::AgentSessionItemKind;
use crate::runtime_facade_bridge::engine_key_for_binding_id;
use crate::tool_calling::{
    cap_tool_content, TurnToolCall, TurnToolDescriptor, TurnToolDispatcher, TurnToolEvent,
    TurnToolEventKind, TurnToolExecution, TurnToolExecutionContext,
};
use crate::turn_runtime::{
    TurnExecutionInput, TurnExecutionOutput, TurnExecutionStreamSink, TurnExecutor,
};

/// Maximum completion rounds per turn when the model keeps issuing tool calls.
/// Guards against runaway loops; the final round still executes its tools and
/// the loop then terminates with the accumulated answer.
const MAX_TOOL_ROUNDS: usize = 8;

/// Maximum streamed delta chunks buffered for replay, aligned with the
/// facade engine path (`MAX_AGENT_ENGINE_STREAM_CHUNKS`).
const MAX_CLOUDROUTER_STREAM_CHUNKS: usize = 8_192;
/// Maximum aggregated streamed output buffered for replay (4 MiB), aligned
/// with the facade engine path (`MAX_AGENT_ENGINE_STREAM_OUTPUT_BYTES`).
const MAX_CLOUDROUTER_STREAM_OUTPUT_BYTES: usize = 4_194_304;

/// Maximum provider-visible function-name length accepted by the OpenAI chat
/// completions wire.
const TOOL_WIRE_NAME_MAX_LEN: usize = 64;

/// Per-turn mapping between the agent toolkit's names and the names actually
/// placed on the provider wire.
///
/// The toolkit names tools the way an operator reads them
/// (`mcp__generations__image.create`), and the model-visible name deliberately
/// equals the dispatch id so an echoed call round-trips. OpenAI-compatible
/// upstreams do not accept that vocabulary: DeepSeek rejects any
/// `tools[].function.name` that does not match `^[a-zA-Z0-9_-]+$` with
/// `400 invalid_request_error`, which failed every turn carrying such a tool.
///
/// The mapping normalizes each name to the provider alphabet, keeps it within
/// the accepted length, disambiguates collisions, and remembers the reverse
/// direction so a returned `tool_calls[].function.name` resolves back to the
/// real toolkit entry. It is built once per turn so every completion round of
/// the loop and the echoed assistant `tool_calls` reuse the same aliases.
#[derive(Debug, Default)]
struct ToolWireNames {
    wire_by_original: std::collections::BTreeMap<String, String>,
    original_by_wire: std::collections::BTreeMap<String, String>,
}

impl ToolWireNames {
    fn from_tools(tools: &[TurnToolDescriptor]) -> Self {
        let mut mapping = Self::default();
        for descriptor in tools {
            // `name` is the model-visible function name; fall back to the
            // dispatch id for descriptors assembled without one. The same helper
            // keys the lookup in `build_openai_tools_json`, so an unnamed
            // descriptor cannot slip through as an empty wire name.
            let original = toolkit_tool_name(descriptor).to_string();
            if mapping.wire_by_original.contains_key(&original) {
                continue;
            }
            let mut wire = provider_safe_tool_name(&original);
            // Two distinct toolkit names can normalize to one provider name
            // (`a.b` and `a_b`). Keep them distinct with a deterministic suffix;
            // a silent collision would dispatch the wrong tool.
            if mapping.original_by_wire.contains_key(&wire) {
                let mut suffix = 2_u32;
                loop {
                    let candidate = append_suffix(&provider_safe_tool_name(&original), suffix);
                    if !mapping.original_by_wire.contains_key(&candidate) {
                        wire = candidate;
                        break;
                    }
                    suffix += 1;
                }
            }
            mapping
                .original_by_wire
                .insert(wire.clone(), original.clone());
            mapping.wire_by_original.insert(original, wire);
        }
        mapping
    }

    /// The provider-visible name for a toolkit name (unchanged when unmapped).
    fn wire_name<'a>(&'a self, original: &'a str) -> &'a str {
        self.wire_by_original
            .get(original)
            .map(String::as_str)
            .unwrap_or(original)
    }

    /// The toolkit name behind a provider-visible name (unchanged when unaliased).
    fn original_name<'a>(&'a self, wire: &'a str) -> &'a str {
        self.original_by_wire
            .get(wire)
            .map(String::as_str)
            .unwrap_or(wire)
    }
}

/// Normalizes one toolkit name into the OpenAI function-name alphabet.
fn provider_safe_tool_name(name: &str) -> String {
    let mut sanitized = String::with_capacity(name.len());
    for character in name.chars() {
        if character.is_ascii_alphanumeric() || character == '_' || character == '-' {
            sanitized.push(character);
        } else {
            sanitized.push('_');
        }
    }
    if sanitized.is_empty() {
        return "tool".to_string();
    }
    truncate_tool_name(&sanitized, name)
}

/// The toolkit name a descriptor is published under on the wire.
fn toolkit_tool_name(descriptor: &TurnToolDescriptor) -> &str {
    let trimmed = descriptor.name.trim();
    if trimmed.is_empty() {
        descriptor.tool_id.trim()
    } else {
        trimmed
    }
}

/// Shortens an over-long provider name while keeping it deterministic and
/// distinct: the surviving prefix is trimmed to leave room for a hash of the
/// original toolkit name.
fn truncate_tool_name(sanitized: &str, original: &str) -> String {
    if sanitized.len() <= TOOL_WIRE_NAME_MAX_LEN {
        return sanitized.to_string();
    }
    // 9 characters are reserved for `_` + the 8-hex-digit FNV-1a digest.
    let keep = TOOL_WIRE_NAME_MAX_LEN - 9;
    let prefix = &sanitized[..keep];
    format!("{prefix}_{:08x}", fnv1a_32(original.as_bytes()))
}

fn append_suffix(base: &str, suffix: u32) -> String {
    let tail = format!("_{suffix}");
    let keep = TOOL_WIRE_NAME_MAX_LEN.saturating_sub(tail.len());
    let truncated = if base.len() > keep {
        &base[..keep]
    } else {
        base
    };
    format!("{truncated}{tail}")
}

fn fnv1a_32(bytes: &[u8]) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    for byte in bytes {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}

/// Drops the supplier's `(request_id: …)` parenthetical from an upstream error
/// sentence.
///
/// The id names a request on the platform's upstream supplier account. It is
/// useful in the operator log and has no business in a message rendered to the
/// end user, where it is at best noise and at worst an internal identifier leak.
fn without_provider_request_id(text: &str) -> String {
    const MARKER: &str = "(request_id";
    let mut output = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(index) = rest.find(MARKER) {
        let (head, tail) = rest.split_at(index);
        output.push_str(head);
        match tail.find(')') {
            Some(end) => rest = &tail[end + 1..],
            None => return output,
        }
    }
    output.push_str(rest);
    output.trim_end().to_string()
}

/// Runtime mode label recorded on turns executed through the cloudrouter gateway.
pub const RUNTIME_MODE_CLOUDROUTER: &str = "cloudrouter-account-pool";

/// Environment variable for the cloudrouter gateway base URL.
pub const ENV_CLOUDROUTER_BASE_URL: &str = "SDKWORK_AGENTS_CLOUDROUTER_BASE_URL";

/// Fallback model key sent when the turn carries no model id.
const DEFAULT_MODEL_KEY: &str = "default";

/// Stable detail key marking a turn failure that never reached a transport.
///
/// Sits next to [`sdkwork_agents_tool_cloudrouter::FUNDING_SHORTFALL_DETAIL_KEY`]
/// so both failure classes can ride out of `TurnExecutionOutput` on
/// `runtime_mode` — the output struct has no free-form detail channel, so a
/// class label has to be promoted into a mode name to survive the boundary.
pub(crate) const TRANSPORT_FAILURE_DETAIL_KEY: &str = "cloudrouter_transport";

/// Resolves the transport this turn must use to reach CloudRouter.
///
/// The decision belongs to the shared component (`sdkwork-agents-tool-cloudrouter`
/// `turn_transport`), which selects by deployment profile: a `standalone`
/// process that composes the CloudRouter assembly dispatches in-process, every
/// other profile dials the resolved HTTP base URL. Resolving here — once per
/// turn, before the tool loop — keeps a mid-loop transport flip impossible.
///
/// The previous implementation required an HTTP base URL unconditionally, so an
/// embedded profile (which correctly resolves to "no HTTP transport") failed
/// every turn with `provider_error: ... has no HTTP base URL` / `50301`. The
/// missing piece was the in-process arm, not a configuration value.
fn cloudrouter_transport() -> Result<CloudRouterTurnTransport, KernelError> {
    CloudRouterTurnTransport::resolve().map_err(|error| {
        KernelError::provider_error("cloudrouter_transport_unavailable", error.to_string())
            .with_detail(
                TRANSPORT_FAILURE_DETAIL_KEY,
                transport_failure_detail(&error),
            )
            .with_retryable(false)
            .with_safe_for_user(false)
    })
}

/// Stable detail label naming which transport arm failed, so an operator can
/// tell "the composition root did not wire the port" from "no base URL".
fn transport_failure_detail(
    error: &sdkwork_agents_tool_cloudrouter::CloudRouterTransportError,
) -> &'static str {
    use sdkwork_agents_tool_cloudrouter::CloudRouterTransportError;
    match error {
        CloudRouterTransportError::EmbeddedSurfaceNotWired => "embedded_surface_not_wired",
        CloudRouterTransportError::NoBaseUrl(_) => "split_no_base_url",
    }
}

/// Turn executor that routes non-rig chat turns through the cloudrouter
/// gateway using the caller's auth token (account-pool routing, no API key
/// required).
///
/// When the turn carries an effective tool set, the executor runs the
/// function-calling loop: the model may issue tool calls, the dispatcher
/// executes them, results are fed back, and the loop iterates until the model
/// answers (bounded by [`MAX_TOOL_ROUNDS`]).
///
/// Rig-bound sessions are delegated to the injected local executor: the RIG
/// agent engine's default model provider routes through the cloud router SDK
/// itself with the caller's dual tokens. Other engines (or unbound sessions)
/// carry the auth token and fall back to the injected local executor when the
/// turn carries none (e.g. worker/backend flows), keeping the durable turn
/// pipeline uniform for every path.
pub struct CloudRouterFirstTurnExecutor<T> {
    fallback: T,
    dispatcher: Arc<TurnToolDispatcher>,
}

impl<T> CloudRouterFirstTurnExecutor<T> {
    pub fn new(fallback: T) -> Self {
        Self {
            fallback,
            dispatcher: Arc::new(TurnToolDispatcher::new()),
        }
    }

    /// Registers the turn-scoped tool dispatcher (generations MCP, media
    /// tools, external MCP).
    pub fn with_tool_dispatcher(mut self, dispatcher: Arc<TurnToolDispatcher>) -> Self {
        self.dispatcher = dispatcher;
        self
    }
}

/// Returns `true` when the turn must be routed directly through the
/// cloudrouter gateway instead of the agent engine host.
///
/// Rig-bound sessions execute inside the RIG agent engine, whose default
/// model provider (`RigCloudRouterExecutor`) already routes every model call
/// through the cloud router SDK with the caller's dual tokens — intercepting
/// them here would bypass the engine. Only engines without that capability
/// (or unbound sessions) keep the direct account-pool shortcut.
fn has_cloud_router_auth_token(input: &TurnExecutionInput) -> bool {
    input
        .auth_token
        .as_deref()
        .is_some_and(|token| !token.trim().is_empty())
}

fn should_route_through_cloud_router(input: &TurnExecutionInput) -> bool {
    if !has_cloud_router_auth_token(input) {
        return false;
    }
    let binding_id = input.binding_id.as_deref().unwrap_or("");
    engine_key_for_binding_id(binding_id) != Some("rig")
}

/// Rig-bound sessions normally execute inside the RIG engine, but its
/// in-process rust runtime buffers the full provider response before
/// replaying stream frames. For live HTTP SSE turns we route through the
/// blocking Cloud Router stream client instead so deltas reach the client
/// as upstream chunks arrive.
fn should_use_cloud_router_live_stream(input: &TurnExecutionInput) -> bool {
    if !has_cloud_router_auth_token(input) {
        return false;
    }
    let binding_id = input.binding_id.as_deref().unwrap_or("");
    engine_key_for_binding_id(binding_id) == Some("rig")
}

impl<T> TurnExecutor for CloudRouterFirstTurnExecutor<T>
where
    T: TurnExecutor,
{
    fn complete(&self, input: &TurnExecutionInput) -> TurnExecutionOutput {
        if should_route_through_cloud_router(input) {
            complete_cloud_router_turn(input, &self.dispatcher)
        } else {
            self.fallback.complete(input)
        }
    }

    fn cancel(
        &self,
        input: &crate::turn_runtime::TurnCancellationInput,
    ) -> sdkwork_agent_kernel::KernelResult<crate::turn_runtime::TurnCancellationOutput> {
        self.fallback.cancel(input)
    }

    fn complete_with_stream_preference(
        &self,
        input: &TurnExecutionInput,
        prefer_stream: bool,
    ) -> TurnExecutionOutput {
        if should_route_through_cloud_router(input) {
            if prefer_stream {
                complete_cloud_router_streaming_turn(input, &self.dispatcher, None)
            } else {
                complete_cloud_router_turn(input, &self.dispatcher)
            }
        } else if prefer_stream && should_use_cloud_router_live_stream(input) {
            complete_cloud_router_streaming_turn(input, &self.dispatcher, None)
        } else {
            self.fallback
                .complete_with_stream_preference(input, prefer_stream)
        }
    }

    fn complete_with_stream_sink(
        &self,
        input: &TurnExecutionInput,
        sink: Arc<dyn TurnExecutionStreamSink>,
    ) -> TurnExecutionOutput {
        if should_route_through_cloud_router(input) || should_use_cloud_router_live_stream(input) {
            complete_cloud_router_streaming_turn(input, &self.dispatcher, Some(sink.as_ref()))
        } else {
            self.fallback.complete_with_stream_sink(input, sink)
        }
    }
}

/// Renders the operator-facing message for a failed turn.
///
/// `KernelError`'s `Display` prints only `{kind}: {message}` and drops every
/// detail, while `TurnExecutionOutput` has no detail channel. For a transport
/// failure the detail *is* the diagnosis — it names which arm of
/// [`cloudrouter_transport`] failed — so it is appended to the message here,
/// which is the one string that survives all the way to the client-visible
/// problem `detail`.
fn turn_failure_message(error: &KernelError) -> String {
    // The turn output's `content` is persisted and rendered to the caller, so it
    // must carry the sanitized sentence, never the raw upstream body (supplier
    // request ids, account-pool gate wording, internal base URLs).
    let safe_message = error.safe_message();
    match error.detail_value(TRANSPORT_FAILURE_DETAIL_KEY) {
        Some(label) => format!("cloud router turn failed: {safe_message} [{label}]"),
        None => format!("cloud router turn failed: {safe_message}"),
    }
}

fn complete_cloud_router_streaming_turn(
    input: &TurnExecutionInput,
    dispatcher: &TurnToolDispatcher,
    sink: Option<&dyn TurnExecutionStreamSink>,
) -> TurnExecutionOutput {
    match run_cloud_router_turn(input, dispatcher, sink) {
        Ok(output) => output,
        Err(error) => {
            tracing::warn!(
                session_id = %input.session.session_id,
                turn_id = %input.turn_id,
                error = %error,
                transport = error
                    .detail_value(TRANSPORT_FAILURE_DETAIL_KEY)
                    .unwrap_or("-"),
                "cloud router streaming turn execution failed"
            );
            inference_error_output(
                input,
                turn_failure_message(&error),
                turn_failure_runtime_mode(&error),
            )
        }
    }
}

fn complete_cloud_router_turn(
    input: &TurnExecutionInput,
    dispatcher: &TurnToolDispatcher,
) -> TurnExecutionOutput {
    match run_cloud_router_turn(input, dispatcher, None) {
        Ok(output) => output,
        Err(error) => {
            tracing::warn!(
                session_id = %input.session.session_id,
                turn_id = %input.turn_id,
                error = %error,
                transport = error
                    .detail_value(TRANSPORT_FAILURE_DETAIL_KEY)
                    .unwrap_or("-"),
                "cloud router turn execution failed"
            );
            inference_error_output(
                input,
                turn_failure_message(&error),
                turn_failure_runtime_mode(&error),
            )
        }
    }
}

/// Selects the runtime mode that carries a turn failure to the HTTP boundary.
///
/// The output struct only holds a message string, so the failure *class* has
/// to travel on `runtime_mode`. Two classes get their own mode so the boundary
/// stops rendering every one of them as a 50301 "service unavailable":
///
/// * a tagged funding shortfall answers 402/`40201` with a recharge action;
/// * a transport-resolution failure is a deployment/assembly defect and must
///   stay distinguishable from both an upstream fault and a wallet problem.
///
/// The transport check comes first: it is the most specific cause (the turn
/// never reached any upstream), and every other mapper in the chain preserves
/// the tag rather than overwriting it.
fn turn_failure_runtime_mode(error: &KernelError) -> &'static str {
    if error.detail_value(TRANSPORT_FAILURE_DETAIL_KEY).is_some() {
        return crate::turn_runtime::RUNTIME_MODE_TRANSPORT_ERROR;
    }
    if error.detail_value(sdkwork_agents_tool_cloudrouter::FUNDING_SHORTFALL_DETAIL_KEY)
        == Some("insufficient_balance")
    {
        return crate::turn_runtime::RUNTIME_MODE_FUNDING_ERROR;
    }
    // Throttling and provider rejection are *not* outages. Losing the class here
    // is what turned "the provider refused this request" into a 503 that clients
    // retried forever; both classes now keep their own mode so the HTTP boundary
    // can answer 429 / 400 instead.
    match error.kind() {
        sdkwork_agent_kernel::KernelErrorKind::RateLimited => {
            return crate::turn_runtime::RUNTIME_MODE_RATE_LIMITED;
        }
        sdkwork_agent_kernel::KernelErrorKind::ValidationError => {
            return crate::turn_runtime::RUNTIME_MODE_REQUEST_REJECTED;
        }
        _ => {}
    }
    crate::turn_runtime::RUNTIME_MODE_INFERENCE_ERROR
}

/// Executes one turn through the cloudrouter gateway, running the
/// function-calling loop when the input carries an effective tool set.
///
/// Tool calls are executed serially (the transport pins
/// `parallel_tool_calls: false`); each result is fed back as a `role: tool`
/// message and the loop iterates until the model answers or
/// [`MAX_TOOL_ROUNDS`] rounds elapse. `requires_approval` tools are never
/// executed inline — the loop reports `approval_required` back to the model so
/// it can ask the user to confirm in conversation.
fn run_cloud_router_turn(
    input: &TurnExecutionInput,
    dispatcher: &TurnToolDispatcher,
    sink: Option<&dyn TurnExecutionStreamSink>,
) -> Result<TurnExecutionOutput, KernelError> {
    let auth_token = input
        .auth_token
        .as_deref()
        .filter(|token| !token.trim().is_empty())
        .ok_or_else(|| KernelError::validation("cloud router execution requires an auth token"))?;
    let access_token = input
        .access_token
        .as_deref()
        .filter(|token| !token.trim().is_empty());
    let protocol = resolve_wire_protocol(input)?;
    let tool_loop_enabled = tool_loop_enabled(input, protocol);
    // An agent configured with tools but running a non-chat wire loses them
    // silently: the model simply never calls anything, and the operator has no
    // signal to explain why. Say so once per turn, naming the fix.
    if tools_dropped_by_protocol(input, protocol) {
        tracing::warn!(
            protocol = %protocol.as_str(),
            tools = input.effective_tools.len(),
            turn_id = %input.turn_id,
            "this agent has tools configured but the session's wire protocol carries no \
             function calling; the tools will NOT be offered to the model. Switch the \
             session to `chat_completions` to use them."
        );
    }
    // Resolved once per turn: the transport is a property of this process, and
    // settling it before the loop keeps a mid-loop flip impossible.
    let transport = cloudrouter_transport()?;

    let mut messages = build_chat_messages(input);
    let mut tool_events: Vec<TurnToolEvent> = Vec::new();
    let mut reasoning_events: Vec<sdkwork_agent_kernel::KernelEvent> = Vec::new();
    let mut content_rounds: Vec<String> = Vec::new();
    let mut stream_deltas: Vec<String> = Vec::new();
    let mut replay_bytes: usize = 0;
    let mut model_id: Option<String> = None;
    let mut finish_reason: Option<String> = None;
    // Resolved once: every completion round of this turn must offer the same
    // provider-visible names, or a mid-loop alias change would make the model's
    // echoed `tool_calls` unresolvable.
    let wire_names = ToolWireNames::from_tools(&input.effective_tools);

    for _round in 0..MAX_TOOL_ROUNDS {
        let mut request = build_chat_completion_request(input, true);
        request.messages = std::mem::take(&mut messages);
        let tools_json = if tool_loop_enabled {
            build_openai_tools_json(&input.effective_tools, &wire_names)
        } else {
            Vec::new()
        };
        // Reasoning/thinking deltas follow the industry-standard separate
        // channel (`agent.stream.message.delta` rich events with
        // `kind: "reasoning"`); the visible answer keeps flowing through the
        // plain `delta` frames. All four wire protocols normalize reasoning
        // into the same delta channel.
        let mut reasoning_sequence = reasoning_events.len() as u64;
        let mut on_delta = |delta: sdkwork_agents_tool_cloudrouter::CloudRouterStreamDelta| {
            if !delta.reasoning_content.is_empty() {
                let chunk = ModelStreamChunk::reasoning(
                    input.model_request_id.clone(),
                    reasoning_sequence,
                    delta.reasoning_content.clone(),
                );
                reasoning_sequence += 1;
                let event = AgentStreamEvent::from(&chunk).to_kernel_event();
                if let Some(sink) = sink {
                    let _ = sink.push_event(&event);
                }
                // The replay buffer is bounded like the facade engine path:
                // live subscribers already received the event above, so an
                // over-limit replay buffer drops the oldest events instead of
                // growing with the turn output.
                reasoning_events.push(event);
                if reasoning_events.len() > MAX_CLOUDROUTER_STREAM_CHUNKS {
                    let excess = reasoning_events.len() - MAX_CLOUDROUTER_STREAM_CHUNKS;
                    reasoning_events.drain(..excess);
                }
            }
            if !delta.content.is_empty() {
                if let Some(sink) = sink {
                    sink.push_delta(&delta.content);
                }
            }
        };
        let mut streamed = transport
            .stream_chat_completion(
                CloudRouterTurnRequest {
                    protocol,
                    auth_token,
                    access_token,
                    request,
                    tools: tools_json,
                },
                &mut on_delta,
            )
            .map_err(cloud_router_error)?;

        model_id = streamed.model.clone().or(model_id);
        finish_reason = streamed.finish_reason.clone().or(finish_reason);
        // The replay buffers are bounded like the facade engine path: an
        // over-limit buffer sheds its oldest chunks (live subscribers already
        // received them; the durable reply keeps its own size cap downstream).
        for chunk in streamed.stream_deltas {
            replay_bytes = replay_bytes.saturating_add(chunk.len());
            stream_deltas.push(chunk);
        }
        if !streamed.content.is_empty() {
            replay_bytes = replay_bytes.saturating_add(streamed.content.len());
            content_rounds.push(streamed.content.clone());
        }
        while replay_bytes > MAX_CLOUDROUTER_STREAM_OUTPUT_BYTES
            && (stream_deltas.len() + content_rounds.len()) > 1
        {
            let dropped = if stream_deltas.is_empty() {
                content_rounds.remove(0)
            } else {
                stream_deltas.remove(0)
            };
            replay_bytes = replay_bytes.saturating_sub(dropped.len());
        }

        let tool_round = !streamed.tool_calls.is_empty()
            || streamed.finish_reason.as_deref() == Some("tool_calls");
        if !tool_round {
            break;
        }
        // `finish_reason: tool_calls` without any reconstructed call means the
        // upstream streamed a shape we cannot execute — terminate instead of
        // looping forever on an unparsable completion.
        if streamed.tool_calls.is_empty() {
            break;
        }
        // Upstreams that omit the tool-call id on the wire still need a
        // stable identifier echoed on the assistant message and the matching
        // `role: tool` result — synthesize one and use it everywhere.
        for (index, streamed_call) in streamed.tool_calls.iter_mut().enumerate() {
            if streamed_call.id.trim().is_empty() {
                streamed_call.id = format!("call_{}_{}", input.model_request_id, index);
            }
        }
        let assistant_tool_calls: Vec<OpenAiToolCall> = streamed
            .tool_calls
            .iter()
            .map(|call| OpenAiToolCall {
                id: call.id.clone(),
                r#type: "function".to_string(),
                function: Some(OpenAiFunctionCall {
                    name: call.name.clone(),
                    arguments: call.arguments.clone(),
                }),
            })
            .collect();
        messages.push(OpenAiChatMessage {
            content: None,
            role: "assistant".to_string(),
            tool_calls: Some(assistant_tool_calls),
            ..Default::default()
        });
        for streamed_call in &streamed.tool_calls {
            // The provider echoes the normalized name it was given; resolve it
            // back to the toolkit entry before dispatch.
            let resolved_name = wire_names.original_name(streamed_call.name.trim());
            let descriptor = input.effective_tools.iter().find(|descriptor| {
                descriptor.name == resolved_name
                    || descriptor.tool_id == resolved_name
                    // Providers that pass tool names through untouched still
                    // arrive here with the toolkit name itself.
                    || descriptor.name == streamed_call.name
                    || descriptor.tool_id == streamed_call.name
            });
            let (status, result_content) = match descriptor {
                None => {
                    let message =
                        format!("unknown tool `{}` in this agent's toolkit", resolved_name);
                    tool_events.push(TurnToolEvent {
                        tool_call_id: streamed_call.id.clone(),
                        // Record the resolved toolkit name so a single session
                        // never mixes wire aliases and toolkit ids in the same
                        // audit/analytics column.
                        tool_id: resolved_name.to_string(),
                        kind: TurnToolEventKind::ToolUse,
                        status: "failed".to_string(),
                        arguments_json: Some(cap_tool_content(&streamed_call.arguments)),
                        content: None,
                    });
                    ("failed".to_string(), message)
                }
                Some(descriptor) => execute_turn_tool(
                    input,
                    dispatcher,
                    sink,
                    streamed_call,
                    descriptor,
                    auth_token,
                    access_token,
                    &mut tool_events,
                )?,
            };
            let capped = cap_tool_content(&result_content);
            let tool_id = descriptor
                .map(|descriptor| descriptor.tool_id.clone())
                .unwrap_or_else(|| resolved_name.to_string());
            tool_events.push(TurnToolEvent {
                tool_call_id: streamed_call.id.clone(),
                tool_id: tool_id.clone(),
                kind: TurnToolEventKind::ToolResult,
                status: status.clone(),
                arguments_json: None,
                content: Some(capped.clone()),
            });
            emit_tool_call_result(sink, streamed_call, &tool_id, &status, &capped);
            messages.push(OpenAiChatMessage {
                content: Some(capped),
                role: "tool".to_string(),
                tool_call_id: Some(streamed_call.id.clone()),
                ..Default::default()
            });
        }
    }

    let content = content_rounds.join("\n");
    let content = if content.trim().is_empty() {
        "本次任务已执行工具调用，但模型未生成最终回答，请补充要求后重试。".to_string()
    } else {
        content
    };
    let output_tokens = estimate_tokens(&content);
    Ok(TurnExecutionOutput {
        tool_events,
        model_request_id: Some(input.model_request_id.clone()),
        finish_reason: finish_reason.or_else(|| Some("stop".to_string())),
        content,
        model_id,
        provider_id: None,
        provider_session_id: None,
        input_tokens: estimate_tokens(&input.user_content),
        output_tokens,
        runtime_mode: RUNTIME_MODE_CLOUDROUTER,
        stream_deltas,
        stream_events: reasoning_events,
    })
}

/// Executes one model-selected tool call and returns the `(status, content)`
/// pair fed back to the model. Invalid-JSON arguments surface as an explicit
/// tool failure (so the model can re-issue the call) instead of silently
/// executing with null arguments; `requires_approval` tools are never
/// executed inline.
#[allow(clippy::too_many_arguments)]
fn execute_turn_tool(
    input: &TurnExecutionInput,
    dispatcher: &TurnToolDispatcher,
    sink: Option<&dyn TurnExecutionStreamSink>,
    streamed_call: &sdkwork_agents_tool_cloudrouter::StreamedToolCall,
    descriptor: &TurnToolDescriptor,
    auth_token: &str,
    access_token: Option<&str>,
    tool_events: &mut Vec<TurnToolEvent>,
) -> Result<(String, String), KernelError> {
    let arguments = match serde_json::from_str::<serde_json::Value>(&streamed_call.arguments) {
        Ok(value) if value.is_object() => value,
        _ => {
            let message = format!(
                "tool `{}` arguments are not a valid JSON object; re-issue the call with valid JSON arguments",
                descriptor.tool_id
            );
            tool_events.push(TurnToolEvent {
                tool_call_id: streamed_call.id.clone(),
                tool_id: descriptor.tool_id.clone(),
                kind: TurnToolEventKind::ToolUse,
                status: "failed".to_string(),
                arguments_json: Some(cap_tool_content(&streamed_call.arguments)),
                content: None,
            });
            return Ok(("failed".to_string(), message));
        }
    };
    let call = TurnToolCall {
        tool_call_id: streamed_call.id.clone(),
        tool_id: descriptor.tool_id.clone(),
        arguments: arguments.clone(),
        session_id: Some(input.session.session_id.clone()),
        trace_id: Some(input.turn_id.clone()),
        tenant_id: Some(input.session.tenant_id),
    };
    tool_events.push(TurnToolEvent {
        tool_call_id: call.tool_call_id.clone(),
        tool_id: descriptor.tool_id.clone(),
        kind: TurnToolEventKind::ToolUse,
        status: "running".to_string(),
        arguments_json: Some(cap_tool_content(
            &serde_json::to_string(&arguments).unwrap_or_default(),
        )),
        content: None,
    });
    emit_tool_call_start(sink, &call, descriptor);
    let execution = if descriptor.requires_approval {
        TurnToolExecution::ApprovalRequired {
            detail: format!(
                "tool `{}` requires user approval before execution; ask the user to confirm",
                descriptor.tool_id
            ),
        }
    } else {
        let context = TurnToolExecutionContext {
            auth_token: Some(auth_token),
            access_token,
            mcp_connections: &input.mcp_connections,
        };
        match dispatcher.execute(&call, &context) {
            Ok(execution) => execution,
            Err(message) => TurnToolExecution::Failed {
                code: "tool_dispatch_failed".to_string(),
                message,
            },
        }
    };
    match execution {
        TurnToolExecution::Completed { content } => Ok(("succeeded".to_string(), content)),
        TurnToolExecution::ApprovalRequired { detail } => {
            Ok(("approval_required".to_string(), detail))
        }
        TurnToolExecution::Failed { code, message } => {
            if code == crate::tool_calling::TOOL_FUNDING_FAILURE_CODE {
                // A wallet shortfall is not model-fixable content: record the
                // failed tool call for the UI, then abort the turn with the
                // funding-tagged kernel error so the HTTP boundary answers
                // 402/`40201` with the recharge affordance.
                let tool_id = descriptor.tool_id.clone();
                let content = format!("tool {tool_id} failed ({code}): {message}");
                tool_events.push(TurnToolEvent {
                    tool_call_id: call.tool_call_id.clone(),
                    tool_id,
                    kind: TurnToolEventKind::ToolResult,
                    status: "failed".to_string(),
                    arguments_json: None,
                    content: Some(crate::tool_calling::cap_tool_content(&content)),
                });
                emit_tool_call_result(sink, streamed_call, &descriptor.tool_id, "failed", &content);
                return Err(KernelError::resource_exhausted(
                    "media generation rejected: insufficient account balance",
                )
                .with_detail(
                    sdkwork_agents_tool_cloudrouter::FUNDING_SHORTFALL_DETAIL_KEY,
                    "insufficient_balance",
                )
                .with_retryable(false)
                .with_safe_for_user(true));
            }
            Ok((
                "failed".to_string(),
                format!("tool {} failed ({code}): {message}", descriptor.tool_id),
            ))
        }
    }
}

/// Emits the kernel `agent.stream.tool.call.start` rich event for live clients.
fn emit_tool_call_start(
    sink: Option<&dyn TurnExecutionStreamSink>,
    call: &TurnToolCall,
    descriptor: &TurnToolDescriptor,
) {
    let Some(sink) = sink else {
        return;
    };
    let event = sdkwork_agent_kernel::AgentStreamEvent::ToolCallStart(
        sdkwork_agent_kernel::ToolCallStartEvent::new(
            &call.tool_call_id,
            &call.tool_call_id,
            descriptor.name.clone(),
        ),
    )
    .to_kernel_event();
    let _ = sink.push_event(&event);
}

/// Emits the kernel `agent.stream.tool.result` rich event for live clients.
///
/// The event is built directly (instead of through
/// `AgentStreamEvent::ToolResult`) because the kernel's compact envelope omits
/// the result content — the chat UI needs the payload (media URLs, error
/// text) to replace the running placeholder with the generated asset.
fn emit_tool_call_result(
    sink: Option<&dyn TurnExecutionStreamSink>,
    call: &sdkwork_agents_tool_cloudrouter::StreamedToolCall,
    tool_id: &str,
    status: &str,
    content: &str,
) {
    let Some(sink) = sink else {
        return;
    };
    let payload = serde_json::json!({
        "event_type": "agent.stream.tool.result",
        "tool_call_id": call.id,
        "tool_name": tool_id,
        "content": content,
        "is_error": status == "failed",
        "status": status,
    })
    .to_string();
    let event = sdkwork_agent_kernel::KernelEvent::new(
        &call.id,
        "agent.stream.tool.result",
        sdkwork_agent_kernel::KernelEventSeverity::Info,
        payload,
    )
    .from_source(sdkwork_agent_kernel::KernelEventSource::Tool)
    .with_redaction(sdkwork_agent_kernel::KernelEventRedaction::Public);
    let _ = sink.push_event(&event);
}

/// Maps the effective tool set onto the OpenAI `tools` array (JSON Schema
/// documents passed through verbatim for full fidelity).
///
/// Only the function name is rewritten: OpenAI-compatible upstreams reject any
/// name outside `^[a-zA-Z0-9_-]+$`, and the toolkit vocabulary is dotted. The
/// alias comes from the per-turn [`ToolWireNames`] mapping so a returned call
/// resolves back to its toolkit entry.
fn build_openai_tools_json(
    tools: &[TurnToolDescriptor],
    wire_names: &ToolWireNames,
) -> Vec<serde_json::Value> {
    tools
        .iter()
        .map(|descriptor| {
            serde_json::json!({
                "type": "function",
                "function": {
                    "name": wire_names.wire_name(toolkit_tool_name(descriptor)),
                    "description": descriptor.description,
                    "parameters": descriptor.input_schema,
                }
            })
        })
        .collect()
}

/// Resolves the requested wire protocol for one turn. Blank/absent values
/// fall back to the default chat completions protocol; unknown identifiers
/// fail closed with a validation error instead of silently switching APIs.
fn resolve_wire_protocol(input: &TurnExecutionInput) -> Result<WireProtocol, KernelError> {
    let requested = input
        .wire_protocol
        .as_deref()
        .map(str::trim)
        .unwrap_or_default();
    WireProtocol::parse(requested).ok_or_else(|| {
        KernelError::validation(format!(
            "unknown wire protocol: {requested} (expected chat_completions, \
             anthropic_messages, google_content, or openai_responses)"
        ))
    })
}

/// Whether this turn runs the function-calling loop.
///
/// Function calling is carried on the `chat_completions` wire for P1; the other
/// protocols stream text-only until their tool mapping lands. Kept as a named
/// function (rather than an inline expression) so the rule is asserted by
/// `tool_loop_requires_both_tools_and_the_chat_wire`.
fn tool_loop_enabled(input: &TurnExecutionInput, protocol: WireProtocol) -> bool {
    !input.effective_tools.is_empty() && protocol == WireProtocol::ChatCompletions
}

/// Whether this turn has tools that the selected protocol will silently drop.
///
/// `true` is the operator-visible anomaly: the agent is configured with tools
/// but the session's wire cannot carry them, so the model will never call
/// anything. The caller logs it once per turn.
fn tools_dropped_by_protocol(input: &TurnExecutionInput, protocol: WireProtocol) -> bool {
    !input.effective_tools.is_empty() && !tool_loop_enabled(input, protocol)
}

/// Maps the durable turn history into OpenAI chat messages: the agent system
/// prompt (request-level override wins; otherwise the slot-assembled prompt)
/// and welcome message lead as `system` messages (mirroring
/// `build_model_items` on the agent-engine path so both turn paths honor the
/// same agent personality), followed by the `user`/`assistant` history and the
/// current user content.
fn build_chat_messages(input: &TurnExecutionInput) -> Vec<OpenAiChatMessage> {
    let mut messages: Vec<OpenAiChatMessage> = Vec::with_capacity(input.history.len() + 3);
    for (label, content) in [
        (
            "system",
            input
                .system_prompt
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .or(input.assembled_system_prompt.as_deref()),
        ),
        ("system", input.welcome_message.as_deref()),
    ] {
        let Some(content) = content.map(str::trim).filter(|value| !value.is_empty()) else {
            continue;
        };
        messages.push(OpenAiChatMessage {
            content: Some(content.to_string()),
            role: label.to_string(),
            ..Default::default()
        });
    }
    if let Some(grounding) = crate::context_grounding::build_grounding_prompt(
        &input.knowledge_context,
        &input.memory_context,
    ) {
        messages.push(OpenAiChatMessage {
            content: Some(grounding.text),
            role: "system".to_string(),
            ..Default::default()
        });
    }
    for (kind, content) in &input.history {
        let role = match kind {
            AgentSessionItemKind::UserInput => "user",
            AgentSessionItemKind::AssistantOutput => "assistant",
            _ => continue,
        };
        let content = content.trim();
        if content.is_empty() {
            continue;
        }
        messages.push(OpenAiChatMessage {
            content: Some(content.to_string()),
            role: role.to_string(),
            ..Default::default()
        });
    }
    messages.push(OpenAiChatMessage {
        content: Some(input.user_content.trim().to_string()),
        role: "user".to_string(),
        ..Default::default()
    });
    messages
}

fn build_chat_completion_request(
    input: &TurnExecutionInput,
    stream: bool,
) -> OpenAiChatCompletionRequest {
    OpenAiChatCompletionRequest {
        model: input
            .model_id
            .clone()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_MODEL_KEY.to_string()),
        messages: build_chat_messages(input),
        stream: Some(stream),
        ..Default::default()
    }
}

/// Maps a cloudrouter SDK failure to a kernel provider error with an
/// actionable hint for the common account-pool routing failures.
///
/// A wallet shortfall is classified before every operator-facing branch: the
/// user can resolve it themselves by recharging, so it is tagged with a
/// `funding_shortfall` detail that the HTTP boundary turns into a 402
/// (`40201 INSUFFICIENT_BALANCE`) instead of the 50301
/// "service unavailable" that reads as an infrastructure outage. The trailing
/// account-pool diagnostic hint is deliberately *not* appended in that case —
/// it tells the end user to check server-side pricing configuration, which
/// they cannot act on.
fn cloud_router_error(error: cloudrouter_open_sdk::SdkworkError) -> KernelError {
    use cloudrouter_open_sdk::SdkworkError;
    if let SdkworkError::HttpStatus { status, body } = &error {
        if sdkwork_agents_tool_cloudrouter::is_cloudrouter_insufficient_balance(*status, body) {
            return KernelError::resource_exhausted(format!(
                "cloud router turn rejected: insufficient account balance"
            ))
            .with_detail(
                sdkwork_agents_tool_cloudrouter::FUNDING_SHORTFALL_DETAIL_KEY,
                "insufficient_balance",
            )
            .with_retryable(false)
            .with_safe_for_user(true);
        }
        // A throttled upstream is a *retry later* answer, not a service outage.
        // Reporting it as 503 changed its meaning and invited the client to
        // retry immediately, which made the throttling worse.
        if *status == 429 {
            return KernelError::rate_limited(format!(
                "cloud router throttled this turn: {error}; 请求过于频繁，请稍后重试"
            ))
            .with_safe_message(
                "模型服务请求过于频繁，已触发限流；请稍后重试（rate limited by the model service, retry later）",
            )
            .with_retryable(true)
            .with_safe_for_user(true);
        }
        // The upstream refused the request we composed (`400/422`): retrying the
        // identical request can never succeed, so it must not be reported as an
        // unavailable service. 503 taught clients to retry a permanent failure,
        // and the retries are what drove the invocation plane into throttling.
        if matches!(*status, 400 | 422) {
            let detail = format!("cloud router rejected the turn request: {error}");
            return KernelError::validation(detail.clone())
                // The supplier's own request id belongs to the platform's
                // upstream account, not to this caller; strip it from the text
                // the end user sees while the operator log keeps the original.
                .with_safe_message(format!(
                    "模型服务拒绝了本次请求（http status {status}）；请调整后重试\
                     （the model provider rejected the composed request）"
                ))
                .with_detail("provider_error", without_provider_request_id(&detail))
                .with_retryable(false)
                .with_safe_for_user(true);
        }
    }
    let hint = match &error {
        SdkworkError::HttpStatus { status, body } if *status == 404 && body.contains("model_not_found") => {
            "; 所选模型在账号池路由中不可用：请在 Cloud Router 中为该供应商配置模型映射规则（ai_model_mapping_rule）或供应商支持模型"
        }
        SdkworkError::HttpStatus { status, body }
            if *status == 401 && body.contains("invalid_auth_token") =>
        {
            "; 登录 auth token 无效或已过期，请重新登录后重试"
        }
        SdkworkError::HttpStatus { status, body }
            if *status == 401 && body.contains("missing api key credential") =>
        {
            "; Cloud Router 未收到调用凭据：请检查 Agents 部署的 cloudrouter base URL 与 SDK 版本（请求必须同时携带 Authorization 与 Access-Token）"
        }
        SdkworkError::HttpStatus { status, body }
            if *status == 401 && body.contains("account_group_unavailable") =>
        {
            "; 当前租户在账号池中未配置默认分组（Default）或分组下无可用账号"
        }
        SdkworkError::HttpStatus { status, body } if *status >= 500 => {
            sdkwork_agents_tool_cloudrouter::cloudrouter_http_error_hint(*status, body)
        }
        _ => "",
    };
    // The raw sentence (vendor body, supplier request id, account-pool gate
    // wording) stays in `message` for the operator log; the caller only ever
    // sees a fixed, class-specific sentence that says whether retrying helps.
    let failure = format!("cloud router chat completion failed: {error}{hint}");
    let safe_message = match &error {
        SdkworkError::HttpStatus { status, .. } if matches!(*status, 401 | 403) => {
            "模型服务拒绝了平台调用凭据；这是部署配置问题，请联系平台运维\
             （the model service rejected the platform credentials: a deployment configuration issue）"
                .to_string()
        }
        SdkworkError::HttpStatus { status, .. } if *status == 404 => {
            "所选模型在账号池中无可用路由；请联系平台运维检查模型映射配置\
             （no routable upstream account for the requested model）"
                .to_string()
        }
        SdkworkError::HttpStatus { status, .. } if *status >= 500 => {
            format!("模型服务暂时不可用（http status {status}）；请稍后重试")
        }
        SdkworkError::HttpStatus { status, .. } => {
            format!("模型调用失败（http status {status}）；请稍后重试")
        }
        _ => "模型调用失败；请稍后重试".to_string(),
    };
    KernelError::provider_error("cloudrouter_chat_completion_failed", failure)
        .with_safe_message(safe_message)
        .with_retryable(true)
        .with_safe_for_user(true)
}

fn estimate_tokens(text: &str) -> u64 {
    (text.chars().count() / 4) as u64
}

fn inference_error_output(
    input: &TurnExecutionInput,
    message: String,
    runtime_mode: &'static str,
) -> TurnExecutionOutput {
    TurnExecutionOutput {
        tool_events: Vec::new(),
        model_request_id: Some(input.model_request_id.clone()),
        finish_reason: None,
        content: message,
        model_id: None,
        provider_id: None,
        provider_session_id: None,
        input_tokens: 0,
        output_tokens: 0,
        runtime_mode,
        stream_deltas: Vec::new(),
        stream_events: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        AgentSessionEntrySurface, AgentSessionKind, AgentSessionRecord, AgentSessionStatus,
    };

    fn sample_session() -> AgentSessionRecord {
        AgentSessionRecord {
            id: 1,
            session_id: "session.test".to_string(),
            tenant_id: 100001,
            organization_id: 0,
            agent_id: "agent.test".to_string(),
            owner_user_id: 42,
            project_id: None,
            session_kind: AgentSessionKind::Assistant,
            entry_surface: AgentSessionEntrySurface::Api,
            source_module: None,
            source_context_kind: None,
            source_context_id: None,
            parent_session_id: None,
            forked_from_turn_id: None,
            title: Some("Test".to_string()),
            title_source: crate::domain::AgentSessionTitleSource::System,
            status: AgentSessionStatus::Active,
            item_count: 0,
            last_item_sequence: 0,
            total_input_tokens: 0,
            total_output_tokens: 0,
            idempotency_key: None,
            payload_hash: None,
            created_by: 42,
            updated_by: 42,
            version: 0,
            created_at: "2026-06-28T00:00:00Z".to_string(),
            updated_at: "2026-06-28T00:00:00Z".to_string(),
            last_item_at: None,
            closed_at: None,
            archived_at: None,
            archived_by: None,
            deleted_at: None,
            deleted_by: None,
            retention_until: None,
        }
    }

    #[test]
    fn chat_messages_include_knowledge_grounding_before_history() {
        let mut input = sample_input(None, None);
        input.knowledge_context = vec![crate::context_grounding::KnowledgeGroundingSnippet {
            document_id: "doc-1".to_string(),
            title: "Refund policy".to_string(),
            snippet: "Refunds are accepted within 30 days.".to_string(),
            score: Some(0.91),
            source_uri: None,
            retrieval_method: Some("hybrid".to_string()),
        }];

        let messages = build_chat_messages(&input);
        let grounding_index = messages
            .iter()
            .position(|message| {
                message.role == "system"
                    && message
                        .content
                        .as_deref()
                        .is_some_and(|content| content.contains("<knowledge_sources>"))
            })
            .expect("grounding system message");
        let history_index = messages
            .iter()
            .position(|message| {
                message.role == "user" && message.content.as_deref() == Some("hello")
            })
            .expect("history message");
        assert!(
            grounding_index < history_index,
            "grounding must precede conversation history"
        );
    }

    fn sample_input(auth_token: Option<&str>, access_token: Option<&str>) -> TurnExecutionInput {
        TurnExecutionInput {
            effective_tools: Vec::new(),
            assembled_system_prompt: None,
            knowledge_context: Vec::new(),
            memory_context: Vec::new(),
            mcp_connections: Vec::new(),
            turn_id: "turn.test".to_string(),
            model_request_id: "model-request.test".to_string(),
            agent_display_name: "Test Agent".to_string(),
            welcome_message: None,
            session: sample_session(),
            history: vec![
                (AgentSessionItemKind::UserInput, "hello".to_string()),
                (
                    AgentSessionItemKind::AssistantOutput,
                    "hi there".to_string(),
                ),
                (AgentSessionItemKind::StatusNotice, "ignored".to_string()),
            ],
            user_content: "latest question".to_string(),
            model_id: Some("rig.default-chat".to_string()),
            provider_id: None,
            provider_session_id: None,
            access_mode_id: None,
            binding_id: None,
            provider_has_model_chat: true,
            system_prompt: None,
            auth_token: auth_token.map(str::to_string),
            access_token: access_token.map(str::to_string),
            wire_protocol: None,
            execution_route: None,
            session_inherited_route: None,
            agent_default_route: None,
        }
    }

    #[test]
    fn resolve_wire_protocol_defaults_and_fails_closed() {
        let mut input = sample_input(Some("token"), None);
        assert_eq!(
            resolve_wire_protocol(&input).unwrap(),
            WireProtocol::ChatCompletions
        );
        input.wire_protocol = Some("anthropic_messages".to_string());
        assert_eq!(
            resolve_wire_protocol(&input).unwrap(),
            WireProtocol::AnthropicMessages
        );
        input.wire_protocol = Some("google_content".to_string());
        assert_eq!(
            resolve_wire_protocol(&input).unwrap(),
            WireProtocol::GoogleContent
        );
        input.wire_protocol = Some("openai_responses".to_string());
        assert_eq!(
            resolve_wire_protocol(&input).unwrap(),
            WireProtocol::OpenAiResponses
        );
        input.wire_protocol = Some("bogus".to_string());
        assert!(resolve_wire_protocol(&input).is_err());
    }

    #[test]
    fn builds_openai_messages_from_turn_history() {
        let input = sample_input(Some("token"), Some("access"));
        let request = build_chat_completion_request(&input, false);
        assert_eq!(request.model, "rig.default-chat");
        assert_eq!(request.stream, Some(false));
        let roles: Vec<&str> = request.messages.iter().map(|m| m.role.as_str()).collect();
        assert_eq!(roles, vec!["user", "assistant", "user"]);
        assert_eq!(
            request.messages.last().and_then(|m| m.content.as_deref()),
            Some("latest question")
        );
    }

    #[test]
    fn builds_openai_messages_prepend_system_prompt_and_welcome() {
        let mut input = sample_input(Some("token"), Some("access"));
        input.system_prompt = Some("You are a helpful agent".to_string());
        input.welcome_message = Some("Hi! How can I help?".to_string());
        let request = build_chat_completion_request(&input, false);
        let roles: Vec<&str> = request.messages.iter().map(|m| m.role.as_str()).collect();
        assert_eq!(roles, vec!["system", "system", "user", "assistant", "user"]);
        assert_eq!(
            request.messages[0].content.as_deref(),
            Some("You are a helpful agent")
        );
        assert_eq!(
            request.messages[1].content.as_deref(),
            Some("Hi! How can I help?")
        );
    }

    #[test]
    fn defaults_model_key_when_unset() {
        let mut input = sample_input(None, None);
        input.model_id = None;
        let request = build_chat_completion_request(&input, false);
        assert_eq!(request.model, "default");
    }

    #[test]
    fn executor_without_auth_token_delegates_to_fallback() {
        struct RecordingFallback(std::sync::Mutex<Vec<String>>);
        impl TurnExecutor for RecordingFallback {
            fn complete(&self, input: &TurnExecutionInput) -> TurnExecutionOutput {
                self.0.lock().unwrap().push(input.user_content.clone());
                inference_error_output(
                    input,
                    "fallback".to_string(),
                    crate::turn_runtime::RUNTIME_MODE_INFERENCE_ERROR,
                )
            }
        }
        let fallback = RecordingFallback(std::sync::Mutex::new(Vec::new()));
        let executor = CloudRouterFirstTurnExecutor::new(fallback);

        // No auth token -> fallback path.
        let output = executor.complete(&sample_input(None, None));
        assert!(output.content.contains("fallback"));
        assert_eq!(executor.fallback.0.lock().unwrap().len(), 1);
    }

    #[test]
    fn streaming_request_sets_stream_flag() {
        let input = sample_input(Some("token"), Some("access"));
        let request = build_chat_completion_request(&input, true);
        assert_eq!(request.stream, Some(true));
    }

    #[test]
    fn rig_bound_session_uses_live_stream_shortcut_when_auth_present() {
        let mut input = sample_input(Some("token"), Some("access"));
        input.binding_id = Some("binding.rig".to_string());
        assert!(!should_route_through_cloud_router(&input));
        assert!(should_use_cloud_router_live_stream(&input));
    }

    #[test]
    fn rig_bound_session_without_auth_does_not_use_live_stream_shortcut() {
        let mut input = sample_input(None, None);
        input.binding_id = Some("binding.rig".to_string());
        assert!(!should_use_cloud_router_live_stream(&input));
    }

    #[test]
    fn cloud_router_error_adds_actionable_hints() {
        use cloudrouter_open_sdk::SdkworkError;

        let not_found = cloud_router_error(SdkworkError::HttpStatus {
            status: 404,
            body: r#"{"error":{"code":"model_not_found","message":"model is not available: rig.default-chat"}}"#.to_string(),
        });
        assert!(not_found.to_string().contains("模型映射规则"));

        let unauthorized = cloud_router_error(SdkworkError::HttpStatus {
            status: 401,
            body: r#"{"error":{"code":"invalid_auth_token","message":"invalid or expired auth token"}}"#.to_string(),
        });
        assert!(unauthorized.to_string().contains("auth token 无效或已过期"));

        let upstream = cloud_router_error(SdkworkError::HttpStatus {
            status: 502,
            body: "bad gateway".to_string(),
        });
        assert!(upstream.to_string().contains("暂不可用"));

        let serialization = cloud_router_error(SdkworkError::Serialization(
            serde_json::from_str::<serde_json::Value>("not-json").unwrap_err(),
        ));
        assert!(!serialization.to_string().contains("模型映射规则"));
    }

    #[test]
    fn tool_result_event_carries_result_content_for_media_rendering() {
        // The chat UI replaces the running placeholder with the generated
        // media by reading `payload.content` off the tool.result event, so
        // the payload must carry the full result text (the kernel's compact
        // ToolResult envelope omits it).
        struct RecordingSink(std::sync::Mutex<Vec<sdkwork_agent_kernel::KernelEvent>>);
        impl TurnExecutionStreamSink for RecordingSink {
            fn push_delta(&self, _delta: &str) {}
            fn push_event(
                &self,
                event: &sdkwork_agent_kernel::KernelEvent,
            ) -> sdkwork_agent_kernel::KernelResult<()> {
                self.0.lock().unwrap().push(event.clone());
                Ok(())
            }
        }
        let sink = RecordingSink(std::sync::Mutex::new(Vec::new()));
        let call = sdkwork_agents_tool_cloudrouter::StreamedToolCall {
            id: "call_1".to_string(),
            name: "mcp__generations__image.create".to_string(),
            arguments: "{}".to_string(),
        };
        let content = r#"{"generation":{"id":"gen-1"},"mediaUrls":["https://cdn/img.png"]}"#;
        emit_tool_call_result(
            Some(&sink),
            &call,
            "mcp__generations__image.create",
            "succeeded",
            content,
        );
        // Each guard is scoped to its own block. `RecordingSink::push_event`
        // takes the same non-reentrant `Mutex`, so holding a guard across the
        // next `emit_tool_call_result` call would deadlock this test forever
        // (it did: the suite hung with no output for 40+ minutes).
        {
            let events = sink.0.lock().unwrap();
            assert_eq!(events.len(), 1);
            let payload: serde_json::Value = serde_json::from_str(&events[0].payload).unwrap();
            assert_eq!(events[0].event_type, "agent.stream.tool.result");
            assert_eq!(payload["tool_call_id"], "call_1");
            assert_eq!(payload["tool_name"], "mcp__generations__image.create");
            assert_eq!(payload["is_error"], false);
            assert!(
                payload["content"]
                    .as_str()
                    .unwrap()
                    .contains("https://cdn/img.png"),
                "payload content must carry the media URL"
            );
        }

        // Failure results mark is_error so the UI renders the error state.
        emit_tool_call_result(
            Some(&sink),
            &call,
            "mcp__generations__image.create",
            "failed",
            "boom",
        );
        let events = sink.0.lock().unwrap();
        let payload: serde_json::Value = serde_json::from_str(&events[1].payload).unwrap();
        assert_eq!(payload["is_error"], true);
    }

    #[test]
    fn streamed_tool_call_ids_are_synthesized_when_upstream_omits_them() {
        // Mirrors the loop's id-synthesis rule: stable ids are required so
        // the assistant message and the tool result stay paired.
        let mut calls = vec![
            sdkwork_agents_tool_cloudrouter::StreamedToolCall::default(),
            sdkwork_agents_tool_cloudrouter::StreamedToolCall {
                id: "call_upstream".to_string(),
                name: "mcp__generations__music.create".to_string(),
                arguments: "{}".to_string(),
            },
        ];
        for (index, call) in calls.iter_mut().enumerate() {
            if call.id.trim().is_empty() {
                call.id = format!("call_{}_{}", "model-request.test", index);
            }
        }
        assert_eq!(calls[0].id, "call_model-request.test_0");
        assert_eq!(calls[1].id, "call_upstream");
    }

    /// One descriptor with every field populated, so a future field addition
    /// cannot make the tool-loop tests vacuously pass on a half-built value.
    fn sample_tool() -> TurnToolDescriptor {
        TurnToolDescriptor {
            tool_id: "mcp__generations__image.create".to_string(),
            name: "mcp__generations__image.create".to_string(),
            description: "Create an image from a prompt.".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": { "prompt": { "type": "string" } },
                "required": ["prompt"],
            }),
            requires_approval: false,
            policy_category: Some("media".to_string()),
            timeout_ms: crate::tool_calling::DEFAULT_TOOL_TIMEOUT_MS,
            origin: crate::tool_calling::TurnToolOrigin::BuiltinGenerations,
        }
    }

    /// The toolkit vocabulary (`mcp__generations__image.create`) is rejected by
    /// OpenAI-compatible upstreams, which accept only `[A-Za-z0-9_-]`. The wire
    /// name must be normalized and the returned call must resolve back.
    #[test]
    fn tool_wire_names_normalize_dotted_ids_and_round_trip() {
        let tool = sample_tool();
        let mapping = ToolWireNames::from_tools(std::slice::from_ref(&tool));
        let wire = mapping.wire_name(&tool.name);

        assert!(
            wire.chars()
                .all(|character| character.is_ascii_alphanumeric()
                    || character == '_'
                    || character == '-'),
            "wire name must stay inside the provider alphabet: {wire}"
        );
        assert!(wire.len() <= TOOL_WIRE_NAME_MAX_LEN);
        assert_eq!("mcp__generations__image_create", wire);
        assert_eq!(tool.name, mapping.original_name(wire));

        // The serialized tool definition carries the normalized name, never the
        // dotted toolkit name.
        let tools_json = build_openai_tools_json(std::slice::from_ref(&tool), &mapping);
        let name = tools_json[0]["function"]["name"]
            .as_str()
            .unwrap_or_default();
        assert_eq!("mcp__generations__image_create", name);
    }

    /// Two toolkit names that normalize to the same wire name must stay distinct;
    /// a silent collision would dispatch the wrong tool.
    #[test]
    fn colliding_normalized_tool_names_stay_distinct() {
        let mut dotted = sample_tool();
        dotted.tool_id = "sdkwork.fs.read".to_string();
        dotted.name = "sdkwork.fs.read".to_string();
        let mut underscore = sample_tool();
        underscore.tool_id = "sdkwork_fs_read".to_string();
        underscore.name = "sdkwork_fs_read".to_string();

        let mapping = ToolWireNames::from_tools(&[dotted.clone(), underscore.clone()]);
        let first = mapping.wire_name(&dotted.name);
        let second = mapping.wire_name(&underscore.name);

        assert_ne!(first, second, "aliases must be unique per toolkit tool");
        assert_eq!(dotted.name, mapping.original_name(first));
        assert_eq!(underscore.name, mapping.original_name(second));
    }

    /// An over-long toolkit name is shortened deterministically and still inside
    /// the accepted length and alphabet.
    #[test]
    fn overlong_tool_names_are_shortened_deterministically() {
        let mut tool = sample_tool();
        let long = format!("mcp__sdkwork-cloudrouter__{}", "a".repeat(80));
        tool.tool_id = long.clone();
        tool.name = long.clone();

        let mapping = ToolWireNames::from_tools(std::slice::from_ref(&tool));
        let wire = mapping.wire_name(&tool.name);
        assert!(wire.len() <= TOOL_WIRE_NAME_MAX_LEN, "{wire} is too long");
        assert!(wire
            .chars()
            .all(|character| character.is_ascii_alphanumeric()
                || character == '_'
                || character == '-'));
        assert_eq!(long, mapping.original_name(wire));
        // Stable across builds: the same input maps to the same alias.
        let again = ToolWireNames::from_tools(std::slice::from_ref(&tool));
        assert_eq!(wire, again.wire_name(&tool.name));
    }

    /// A provider rejection of the composed request is a client-visible 400, not
    /// a 503: 503 teaches clients to retry a failure that cannot succeed.
    #[test]
    fn provider_bad_request_maps_to_a_non_retryable_client_error() {
        use cloudrouter_open_sdk::SdkworkError;

        let rejected = cloud_router_error(SdkworkError::HttpStatus {
            status: 400,
            body: r#"{"error":{"message":"Invalid 'tools[0].function.name': string does not match pattern. (request_id: 18035142-8bf1-4c19-a7b9-168bdb249cce)","type":"invalid_request_error","code":"invalid_request_error"}}"#.to_string(),
        });
        assert_eq!(
            sdkwork_agent_kernel::KernelErrorKind::ValidationError,
            rejected.kind()
        );
        assert!(!rejected.retryable());
        // The supplier's internal request id never reaches the caller.
        assert!(!rejected.safe_message().contains("request_id"));
        // Retry-later answers stay retryable and distinct from outage answers.
        let throttled = cloud_router_error(SdkworkError::HttpStatus {
            status: 429,
            body: r#"{"error":{"message":"gateway invocation rate limit exceeded","type":"rate_limit_error","code":"rate_limit_exceeded"}}"#.to_string(),
        });
        assert_eq!(
            sdkwork_agent_kernel::KernelErrorKind::RateLimited,
            throttled.kind()
        );
        assert!(throttled.retryable());
    }

    /// The function-calling loop is a property of **two** inputs: the turn must
    /// carry tools *and* the wire must be `chat_completions`. Pinning only one
    /// of them would let a regression reintroduce "tools silently vanish on
    /// anthropic/google/responses sessions", which is exactly the anomaly the
    /// `tracing::warn!` in `execute_turn` reports.
    ///
    /// `tool_loop_enabled` / `tools_dropped_by_protocol` are the two named
    /// predicates that decide this; they must stay exact complements whenever
    /// tools are present, and both must be inert when no tools exist (so a
    /// tool-free non-chat turn logs nothing).
    #[test]
    fn tool_loop_requires_both_tools_and_the_chat_wire() {
        let mut input = sample_input(Some("token"), Some("access"));

        // No tools -> never a loop, never a drop warning, on any protocol.
        for protocol in [
            WireProtocol::ChatCompletions,
            WireProtocol::AnthropicMessages,
            WireProtocol::GoogleContent,
            WireProtocol::OpenAiResponses,
        ] {
            assert!(
                !tool_loop_enabled(&input, protocol),
                "{protocol:?}: a tool-free turn must not enter the tool loop"
            );
            assert!(
                !tools_dropped_by_protocol(&input, protocol),
                "{protocol:?}: a tool-free turn must not warn about dropped tools"
            );
        }

        // With tools: chat runs the loop, every other wire drops them.
        input.effective_tools = vec![sample_tool()];
        assert!(
            tool_loop_enabled(&input, WireProtocol::ChatCompletions),
            "chat_completions is the P1 carrier for function calling"
        );
        assert!(
            !tools_dropped_by_protocol(&input, WireProtocol::ChatCompletions),
            "chat_completions must not report dropped tools"
        );
        for protocol in [
            WireProtocol::AnthropicMessages,
            WireProtocol::GoogleContent,
            WireProtocol::OpenAiResponses,
        ] {
            assert!(
                !tool_loop_enabled(&input, protocol),
                "{protocol:?}: only chat_completions carries function calling for P1"
            );
            assert!(
                tools_dropped_by_protocol(&input, protocol),
                "{protocol:?}: tools configured on a text-only wire are silently dropped \
                 and must be reported"
            );
            // Complement invariant: exactly one of the two can hold when tools
            // are present, so the warning cannot drift away from the loop gate.
            assert_ne!(
                tool_loop_enabled(&input, protocol),
                tools_dropped_by_protocol(&input, protocol),
                "{protocol:?}: the loop gate and the drop warning must be exact complements"
            );
        }
    }

    /// A transport-resolution failure must leave this module carrying the
    /// transport tag, because `TurnExecutionOutput` has no detail channel and
    /// the tag is the *only* way the failure class survives to the HTTP
    /// boundary. Without it, an unassembled composition root reaches the client
    /// as a plain 50301 "service unavailable" — indistinguishable from a
    /// transient provider outage, and unactionable for the operator who is the
    /// only one able to fix it.
    #[test]
    fn transport_failures_are_tagged_and_selected_over_other_classes() {
        // Both arms of the resolver failure the real `cloudrouter_transport()`
        // can produce, exercised through the same classifier the caller uses.
        for label in ["embedded_surface_not_wired", "split_no_base_url"] {
            let error = KernelError::provider_error("cloudrouter_transport_unavailable", "boom")
                .with_detail(TRANSPORT_FAILURE_DETAIL_KEY, label);
            assert_eq!(
                turn_failure_runtime_mode(&error),
                crate::turn_runtime::RUNTIME_MODE_TRANSPORT_ERROR,
                "{label}: a tagged transport failure must select the transport mode"
            );
        }

        // A funding shortfall keeps its own, more actionable classification.
        let funding = KernelError::resource_exhausted("no balance").with_detail(
            sdkwork_agents_tool_cloudrouter::FUNDING_SHORTFALL_DETAIL_KEY,
            "insufficient_balance",
        );
        assert_eq!(
            turn_failure_runtime_mode(&funding),
            crate::turn_runtime::RUNTIME_MODE_FUNDING_ERROR
        );

        // An untagged failure — the overwhelmingly common case — must NOT be
        // promoted to either specialised mode, or every upstream hiccup would
        // start claiming a deployment defect.
        let plain = KernelError::provider_error("turn_inference_failed", "upstream said no");
        assert_eq!(
            turn_failure_runtime_mode(&plain),
            crate::turn_runtime::RUNTIME_MODE_INFERENCE_ERROR
        );

        // Precedence: a failure carrying *both* tags is resolved as a transport
        // failure. The transport is the more specific cause (the turn never
        // reached an upstream), and a transport failure cannot legitimately be
        // funded, so this ordering can only be produced by a mapper bug — and
        // the deployment-defect reading is the safer one to surface.
        let both = KernelError::provider_error("cloudrouter_transport_unavailable", "boom")
            .with_detail(TRANSPORT_FAILURE_DETAIL_KEY, "embedded_surface_not_wired")
            .with_detail(
                sdkwork_agents_tool_cloudrouter::FUNDING_SHORTFALL_DETAIL_KEY,
                "insufficient_balance",
            );
        assert_eq!(
            turn_failure_runtime_mode(&both),
            crate::turn_runtime::RUNTIME_MODE_TRANSPORT_ERROR,
            "the transport classification must win over the funding one"
        );
    }

    /// The transport label is the only diagnosis an operator gets. It must
    /// survive into the message string, because that string is the sole field
    /// that reaches the client-visible problem `detail` — `Display` on
    /// `KernelError` prints `{kind}: {message}` and silently drops details.
    ///
    /// Losing it is exactly what made the original incident undiagnosable: an
    /// unassembled composition root and a transient upstream fault produced an
    /// identical error string.
    #[test]
    fn transport_label_survives_into_the_operator_facing_message() {
        for label in ["embedded_surface_not_wired", "split_no_base_url"] {
            let error = KernelError::provider_error("cloudrouter_transport_unavailable", "boom")
                .with_detail(TRANSPORT_FAILURE_DETAIL_KEY, label);
            let message = turn_failure_message(&error);
            assert!(
                message.contains(label),
                "{label}: the transport label must remain readable in the message, got: {message}"
            );
            // The label must not leak into a plain failure: an untagged error
            // gets the unadorned form, so the bracket marker stays meaningful.
            assert!(message.starts_with("cloud router turn failed: "));
        }

        let plain = KernelError::provider_error("turn_inference_failed", "upstream said no");
        let message = turn_failure_message(&plain);
        // The caller-visible sentence is built from the *sanitized* message: the
        // raw upstream body (supplier request id, account-pool gate wording) is
        // logged by the executor and must not travel into the persisted turn
        // output that the client renders.
        assert_eq!(message, "cloud router turn failed: upstream said no");
        assert!(
            !message.contains('['),
            "an untagged failure must not carry a transport marker: {message}"
        );
    }

    /// The three failure modes must stay mutually exclusive, so the HTTP
    /// boundary's `if / else if` chain cannot silently start treating a
    /// transport defect as a wallet problem (the reverse mistake is equally
    /// harmful: telling a user to recharge when the deployment is broken).
    #[test]
    fn failure_mode_predicates_are_mutually_exclusive() {
        use crate::turn_runtime::{
            is_capacity_error, is_funding_error, is_inference_error, is_transport_error,
        };
        let modes = [
            crate::turn_runtime::RUNTIME_MODE_TRANSPORT_ERROR,
            crate::turn_runtime::RUNTIME_MODE_FUNDING_ERROR,
            crate::turn_runtime::RUNTIME_MODE_INFERENCE_ERROR,
            crate::turn_runtime::RUNTIME_MODE_CAPACITY_ERROR,
        ];
        for mode in modes {
            let hits = [
                is_transport_error(mode),
                is_funding_error(mode),
                is_inference_error(mode),
                is_capacity_error(mode),
            ]
            .into_iter()
            .filter(|hit| *hit)
            .count();
            assert_eq!(
                hits, 1,
                "{mode}: exactly one predicate may accept a mode name"
            );
        }
    }

    /// A dispatcher stub whose single tool fails with the stable funding code,
    /// standing in for a generations/media tool that hit a wallet shortfall.
    struct FundingFailureExecutor;

    impl crate::tool_calling::TurnToolExecutor for FundingFailureExecutor {
        fn owns(&self, tool_id: &str) -> bool {
            tool_id == "mcp__generations__video.create"
        }

        fn execute(
            &self,
            _call: &crate::tool_calling::TurnToolCall,
            _context: &crate::tool_calling::TurnToolExecutionContext<'_>,
        ) -> crate::tool_calling::TurnToolExecution {
            crate::tool_calling::TurnToolExecution::Failed {
                code: crate::tool_calling::TOOL_FUNDING_FAILURE_CODE.to_string(),
                message: "generations api returned 402: insufficient balance".to_string(),
            }
        }

        fn descriptors(&self) -> Vec<crate::tool_calling::TurnToolDescriptor> {
            vec![crate::tool_calling::TurnToolDescriptor {
                tool_id: "mcp__generations__video.create".to_string(),
                name: "mcp__generations__video.create".to_string(),
                description: "stub".to_string(),
                input_schema: serde_json::json!({ "type": "object" }),
                requires_approval: false,
                policy_category: None,
                timeout_ms: 30_000,
                origin: crate::tool_calling::TurnToolOrigin::BuiltinGenerations,
            }]
        }
    }

    #[test]
    fn tool_funding_failure_aborts_the_turn_with_the_funding_tag() {
        use crate::tool_calling::{TurnToolDescriptor, TurnToolDispatcher, TurnToolOrigin};

        let dispatcher = TurnToolDispatcher::new().with_executor(Box::new(FundingFailureExecutor));
        let input = sample_input(Some("token"), Some("access"));
        let streamed_call = sdkwork_agents_tool_cloudrouter::StreamedToolCall {
            id: "call.funding".to_string(),
            name: "mcp__generations__video.create".to_string(),
            arguments: "{}".to_string(),
        };
        let descriptor = TurnToolDescriptor {
            tool_id: "mcp__generations__video.create".to_string(),
            name: "mcp__generations__video.create".to_string(),
            description: "stub".to_string(),
            input_schema: serde_json::json!({ "type": "object" }),
            requires_approval: false,
            policy_category: None,
            timeout_ms: 30_000,
            origin: TurnToolOrigin::BuiltinGenerations,
        };
        let mut tool_events = Vec::new();
        let result = execute_turn_tool(
            &input,
            &dispatcher,
            None,
            &streamed_call,
            &descriptor,
            "token",
            Some("access"),
            &mut tool_events,
        );
        let error = result.expect_err("funding failure must abort the turn");
        assert_eq!(
            error.detail_value(sdkwork_agents_tool_cloudrouter::FUNDING_SHORTFALL_DETAIL_KEY),
            Some("insufficient_balance")
        );
        assert!(!error.retryable());
        // The failed tool call is still recorded for the chat UI.
        assert_eq!(tool_events.len(), 2);
        assert_eq!(tool_events[1].status, "failed");
    }
}
