//! In-process Knowledgebase grounding (MODULE_SPEC.md §4.2, default mode).
//!
//! The Knowledgebase App API surface is composed into the same process as the
//! Agents turn loop (all-in-one gateway / standalone application). The default
//! transport therefore dispatches the exact App API retrieval request
//! (`POST /app/v3/api/knowledge/retrievals`) into the surface the composition
//! root installed — same method, same JSON body, same caller dual tokens — so
//! tenant/actor scope, per-binding space access, the tenant retrieval rate
//! limit, and the persisted retrieval trace all run exactly as they do for an
//! external HTTP caller. There is no loopback HTTP hop
//! (`APPLICATION_GATEWAY_SPEC.md` §2.3, `APP_SDK_INTEGRATION_SPEC.md` §5.2).
//!
//! The composition root installs the surface with
//! [`install_embedded_knowledgebase_surface`]; the resolver reads it on every
//! call, so installation order relative to the Agents bootstrap does not
//! matter. When no surface is installed the resolver fails closed with a typed
//! provider error naming the required installation — the turn degrades to an
//! ungrounded answer and the operator log names the missing wiring instead of a
//! silent capability loss. The HTTP transport remains the explicit
//! split-deployment opt-in (`SDKWORK_AGENTS_KNOWLEDGEBASE_MODE=http` + origin).

use sdkwork_agent_kernel::{KernelError, KernelResult};
use sdkwork_agents_tool_cloudrouter::{dispatch_embedded_request, EmbeddedSurfaceDispatcher};
use sdkwork_intelligence_agents_service::{
    GroundingRequest, KnowledgeGroundingResolver, KnowledgeGroundingSnippet,
};
use sdkwork_knowledgebase_app_sdk_generated_rust::models::KnowledgeRetrievalResult;

use crate::provider_error;

/// App API retrieval path the in-process dispatch targets.
pub const RETRIEVAL_PATH: &str = "/app/v3/api/knowledge/retrievals";

fn dispatcher_slot() -> &'static std::sync::OnceLock<EmbeddedSurfaceDispatcher> {
    static SLOT: std::sync::OnceLock<EmbeddedSurfaceDispatcher> = std::sync::OnceLock::new();
    &SLOT
}

/// Installs the composition root's in-process Knowledgebase surface dispatcher.
///
/// Called once by the process that mounts the Knowledgebase app-api
/// (`APPLICATION_GATEWAY_SPEC.md` §2.3). The first installation wins; a second
/// one is reported as `false` instead of silently replacing the serving surface.
#[must_use = "a `false` result means an earlier installation was kept"]
pub fn install_embedded_knowledgebase_surface(dispatcher: EmbeddedSurfaceDispatcher) -> bool {
    match dispatcher_slot().set(dispatcher) {
        Ok(()) => true,
        Err(_) => {
            tracing::error!(
                target: "sdkwork_agents.knowledgebase_bridge",
                "the embedded knowledgebase surface was already installed; keeping the first \
                 installation and ignoring this one — check for a duplicated wiring path or a \
                 changed composition order"
            );
            false
        }
    }
}

/// The process-installed Knowledgebase dispatcher, when the composition root
/// wired one.
#[must_use]
pub fn embedded_knowledgebase_surface() -> Option<EmbeddedSurfaceDispatcher> {
    dispatcher_slot().get().cloned()
}

/// In-process Knowledgebase grounding resolver.
#[derive(Debug, Default, Clone, Copy)]
pub struct InProcessKnowledgebaseGroundingResolver;

impl InProcessKnowledgebaseGroundingResolver {
    /// Builds the resolver. The surface is resolved per call.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Builds the resolver for the default in-process mode.
    ///
    /// The resolver itself needs no configuration: the composition root owns
    /// the surface installation. It is always mounted so a missing installation
    /// surfaces as an actionable, typed error on the first grounded turn.
    pub fn from_env() -> Result<Option<Self>, String> {
        Ok(Some(Self::new()))
    }
}

impl KnowledgeGroundingResolver for InProcessKnowledgebaseGroundingResolver {
    fn resolve_knowledge(
        &self,
        request: &GroundingRequest<'_>,
    ) -> KernelResult<Vec<KnowledgeGroundingSnippet>> {
        if request.knowledge.is_empty() {
            return Ok(Vec::new());
        }
        let Some(dispatcher) = embedded_knowledgebase_surface() else {
            return Err(provider_error(
                "knowledgebase.in_process_surface_not_installed",
                "knowledgebase app-api is composed in-process but its surface dispatcher was never \
                 installed; the composition root must call \
                 install_embedded_knowledgebase_surface with the served knowledgebase router",
            ));
        };
        let Some(auth_token) = request.auth_token.filter(|value| !value.trim().is_empty()) else {
            return Err(KernelError::validation(
                "knowledge grounding requires the caller auth token; refusing to retrieve without an authenticated actor",
            ));
        };
        let body = crate::build_retrieval_request(request);
        let payload = serde_json::to_value(&body).map_err(|error| {
            provider_error(
                "knowledgebase.request_build_failed",
                format!("serialize retrieval request: {error}"),
            )
        })?;
        let mut headers: Vec<(&'static str, String)> =
            vec![("authorization", format!("Bearer {}", auth_token.trim()))];
        if let Some(access_token) = request
            .access_token
            .filter(|value| !value.trim().is_empty())
        {
            headers.push(("access-token", access_token.to_string()));
        }
        let (status, bytes) = dispatch_embedded_request(
            &dispatcher,
            axum::http::Method::POST,
            RETRIEVAL_PATH,
            Some(&payload),
            &headers,
        )
        .map_err(|error| provider_error("knowledgebase.retrieval_failed", error))?;
        if !(200..300).contains(&status) {
            return Err(provider_error(
                "knowledgebase.retrieval_failed",
                format!(
                    "knowledgebase app-api returned {status}: {}",
                    String::from_utf8_lossy(&bytes)
                ),
            ));
        }
        let result = parse_retrieval_response(&bytes)?;
        Ok(crate::map_retrieval_result(result))
    }
}

/// Unwraps the `{code, data: {item}}` envelope the App API returns.
#[must_use = "the parsed retrieval result is the grounding payload"]
pub fn parse_retrieval_response(bytes: &[u8]) -> KernelResult<KnowledgeRetrievalResult> {
    let payload: serde_json::Value = serde_json::from_slice(bytes).map_err(|error| {
        provider_error(
            "knowledgebase.retrieval_failed",
            format!("knowledgebase app-api returned invalid JSON: {error}"),
        )
    })?;
    if let Some(code) = payload.get("code").and_then(serde_json::Value::as_i64) {
        if code != 0 {
            return Err(provider_error(
                "knowledgebase.retrieval_failed",
                format!("knowledgebase app-api returned code {code}: {payload}"),
            ));
        }
    }
    let item = payload
        .pointer("/data/item")
        .cloned()
        .ok_or_else(|| {
            provider_error(
                "knowledgebase.retrieval_failed",
                format!("knowledgebase app-api response missing data.item: {payload}"),
            )
        })?;
    serde_json::from_value(item).map_err(|error| {
        provider_error(
            "knowledgebase.retrieval_failed",
            format!("knowledgebase retrieval payload is invalid: {error}"),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retrieval_envelope_unwraps_data_item() {
        let bytes = br#"{
            "code": 0,
            "data": {
                "item": {
                    "retrievalId": "7001",
                    "hits": [{
                        "chunkId": "chunk-1",
                        "documentId": "doc-1",
                        "spaceId": "4242",
                        "title": "Refund policy",
                        "content": "Refunds are accepted within 30 days.",
                        "score": 0.93,
                        "rank": 1,
                        "retrievalMethod": "hybrid",
                        "citation": {
                            "documentId": "doc-1",
                            "title": "Refund policy",
                            "sourceUri": "drive://kb/doc-1"
                        }
                    }]
                }
            },
            "traceId": "00000000-0000-4000-8000-000000000000"
        }"#;
        let result = parse_retrieval_response(bytes).expect("retrieval result");
        assert_eq!(result.hits.len(), 1);
        assert_eq!(result.hits[0].document_id, "doc-1");
        assert_eq!(
            result.hits[0]
                .citation
                .as_ref()
                .and_then(|citation| citation.source_uri.as_deref()),
            Some("drive://kb/doc-1")
        );
    }

    #[test]
    fn error_envelope_and_missing_item_fail_closed() {
        let error = parse_retrieval_response(br#"{"code":40301,"message":"forbidden"}"#)
            .expect_err("non-zero code fails");
        assert!(error.to_string().contains("40301"));

        let missing = parse_retrieval_response(br#"{"code":0,"data":{}}"#)
            .expect_err("missing item fails");
        assert!(missing.to_string().contains("data.item"));
    }
}
