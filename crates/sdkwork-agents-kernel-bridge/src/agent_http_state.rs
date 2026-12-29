//! Production and development `AgentHttpState` bootstrap for SDKWork Agents.

use anyhow::{Context, Result};
use sdkwork_agent_kernel::{
    AgentConfigurationStore, InMemoryAgentConfigurationStore, InMemorySecretProvider,
};
use sdkwork_agents_contract::{
    agents_use_dev_inline_auth_resolver, ensure_dev_auth_bypass_allowed,
};
use sdkwork_intelligence_agents_service::{
    AgentHttpState, AllowAllPolicyProvider, CloudRouterFirstTurnExecutor, ExternalMcpToolExecutor,
    GenerationsApiClient, GenerationsToolExecutor, IamGatedPolicyProvider, InMemoryAgentAuditSink,
    InMemoryAgentRepository, MediaToolExecutor, MediaToolInvocationService, MediaToolRegistry,
    PostgresAgentCategoryStore, PostgresAgentConfigurationStore, PostgresAgentGrowthStore,
    PostgresExpertCatalogStore, RoutedTurnExecutor, RuntimeFacadeTurnExecutor, SqlAgentAuditSink,
    SqlAgentRepository, SyncPostgresAdapter, TurnToolDispatcher, TurnToolkitConfig,
};
use std::sync::Arc;

/// Toolkit configuration source for chat agents: the curated chat default
/// set (see [`chat_default_toolkit`]) forms the default surface, while the
/// full built-in union stays available for explicit opt-in via enabled Tool
/// composition slots. External MCP tools expand per turn from the agent's
/// composition-slot policies (see `toolkit::McpSlotPolicy`).
struct DefaultTurnToolkitConfig {
    dispatcher: std::sync::Arc<TurnToolDispatcher>,
}

impl TurnToolkitConfig for DefaultTurnToolkitConfig {
    fn default_tools(&self) -> Vec<sdkwork_intelligence_agents_service::TurnToolDescriptor> {
        crate::chat_default_toolkit::curated_chat_tools(&self.dispatcher.default_descriptors())
    }

    fn all_builtin_tools(&self) -> Vec<sdkwork_intelligence_agents_service::TurnToolDescriptor> {
        self.dispatcher.default_descriptors()
    }
}

/// Assembles the production turn-tool dispatcher: generations MCP (through the
/// composition-root transports for the generations app-api) + the synchronous
/// media family + external MCP (catalog not yet provisioned — fail closed).
fn build_turn_tool_dispatcher() -> TurnToolDispatcher {
    let generations =
        GenerationsToolExecutor::new_http(std::sync::Arc::new(GenerationsApiClient::new()));
    TurnToolDispatcher::new()
        .with_executor(Box::new(generations))
        .with_executor(Box::new(MediaToolExecutor::new(std::sync::Arc::new(
            MediaToolRegistry::new(),
        ))))
        .with_executor(Box::new(ExternalMcpToolExecutor::new(std::sync::Arc::new(
            sdkwork_intelligence_agents_service::EnvMcpSecretResolver,
        ))))
}

/// Environment variable selecting the deployment-default conversation
/// execution route (`in_process` | `sandbox`). Per-request `executionRoute`
/// overrides always win over this default.
pub const AGENTS_TURN_EXECUTION_ROUTE_ENV: &str = "SDKWORK_AGENTS_TURN_EXECUTION_ROUTE";
/// Selects the Agents knowledge transport: `in_process` (default) or `http`.
pub const AGENTS_KNOWLEDGEBASE_MODE_ENV: &str =
    sdkwork_agents_knowledgebase_bridge::KNOWLEDGEBASE_MODE_ENV;
/// Selects the Agents memory transport: `in_process` (default) or `http`.
pub const AGENTS_MEMORY_MODE_ENV: &str = sdkwork_agents_memory_bridge::MEMORY_MODE_ENV;

/// Grounding transport selected for one optional capability module
/// (`MODULE_SPEC.md` §4.2: in-process is the default, HTTP is an explicit
/// split-deployment opt-in).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GroundingTransport {
    InProcess,
    Http,
}

/// In-process transport token, shared by both capability bridges.
const TRANSPORT_IN_PROCESS: &str = "in_process";
/// Sibling HTTP transport token, shared by both capability bridges.
const TRANSPORT_HTTP: &str = "http";

impl GroundingTransport {
    const fn as_str(self) -> &'static str {
        match self {
            Self::InProcess => TRANSPORT_IN_PROCESS,
            Self::Http => TRANSPORT_HTTP,
        }
    }
}

/// Resolves one capability's transport, failing closed on an unknown value. The
/// bootstrap functions then require the HTTP opt-in's origin.
fn resolve_transport_mode(
    env_name: &str,
    value: Option<&str>,
) -> Result<GroundingTransport, String> {
    let mode = value
        .map(str::trim)
        .map(str::to_ascii_lowercase)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| TRANSPORT_IN_PROCESS.to_string());
    match mode.as_str() {
        TRANSPORT_IN_PROCESS => Ok(GroundingTransport::InProcess),
        TRANSPORT_HTTP => Ok(GroundingTransport::Http),
        other => Err(format!(
            "{env_name} must be {TRANSPORT_IN_PROCESS} or {TRANSPORT_HTTP}; got {other}"
        )),
    }
}

/// Builds the Knowledgebase grounding resolver for this deployment.
///
/// `SDKWORK_AGENTS_KNOWLEDGEBASE_MODE` selects the transport and defaults to
/// `in_process`; the App API origin variable is read only behind the explicit
/// `http` opt-in, where a missing or invalid origin fails bootstrap instead of
/// silently disabling retrieval. The in-process resolver connects the
/// Knowledgebase runtime from the shared database environment and retrieves
/// through the App API retrieval port; when that environment is absent it
/// degrades to no grounding (with a log line) instead of failing the Agents
/// bootstrap.
fn knowledgebase_grounding_resolver(
) -> Result<Option<Arc<dyn sdkwork_intelligence_agents_service::KnowledgeGroundingResolver>>> {
    let mode = resolve_transport_mode(
        AGENTS_KNOWLEDGEBASE_MODE_ENV,
        std::env::var(AGENTS_KNOWLEDGEBASE_MODE_ENV).ok().as_deref(),
    )
    .map_err(anyhow::Error::msg)?;
    match mode {
        GroundingTransport::InProcess => {
            let resolver = sdkwork_agents_knowledgebase_bridge::InProcessKnowledgebaseGroundingResolver::from_env()
                .map_err(|message| {
                    anyhow::anyhow!(
                        "agents in-process knowledge grounding bootstrap failed: {message}"
                    )
                })?;
            match resolver {
                Some(resolver) => {
                    tracing::info!(
                        mode = mode.as_str(),
                        "Agents knowledge grounding dispatches in-process into the mounted Knowledgebase app-api surface"
                    );
                    Ok(Some(Arc::new(resolver)))
                }
                None => {
                    tracing::info!(
                        mode = mode.as_str(),
                        "Agents in-process knowledge grounding is not available; knowledge composition slots will not retrieve"
                    );
                    Ok(None)
                }
            }
        }
        GroundingTransport::Http => {
            let resolver =
                sdkwork_agents_knowledgebase_bridge::KnowledgebaseGroundingResolver::from_env()
                    .map_err(|message| {
                        anyhow::anyhow!("agents knowledge grounding bootstrap failed: {message}")
                    })?;
            tracing::info!(
                mode = mode.as_str(),
                env = sdkwork_agents_knowledgebase_bridge::KNOWLEDGEBASE_BASE_URL_ENV,
                "Agents knowledge grounding uses the sdkwork-knowledgebase App API (explicit split-deployment opt-in)"
            );
            Ok(Some(Arc::new(resolver)))
        }
    }
}

/// Builds the Memory grounding resolver when `sdkwork-memory` is mounted.
///
/// `SDKWORK_AGENTS_MEMORY_MODE` selects the transport and defaults to
/// `in_process`. In-process mode requires the memory database profile; HTTP mode
/// requires `SDKWORK_AGENTS_MEMORY_BASE_URL` and fails bootstrap without it.
fn memory_grounding_resolver(
) -> Result<Option<Arc<dyn sdkwork_intelligence_agents_service::MemoryGroundingResolver>>> {
    let mode = resolve_transport_mode(
        AGENTS_MEMORY_MODE_ENV,
        std::env::var(AGENTS_MEMORY_MODE_ENV).ok().as_deref(),
    )
    .map_err(anyhow::Error::msg)?;
    match mode {
        GroundingTransport::InProcess => {
            match sdkwork_agents_memory_bridge::InProcessMemoryGroundingResolver::from_env() {
                Ok(Some(resolver)) => {
                    tracing::info!(
                        mode = mode.as_str(),
                        "Agents memory grounding is enabled in-process through sdkwork-memory"
                    );
                    Ok(Some(Arc::new(resolver)))
                }
                Ok(None) => {
                    tracing::info!(
                        mode = mode.as_str(),
                        "Agents memory database is not configured; memory composition slots will not retrieve"
                    );
                    Ok(None)
                }
                Err(message) => Err(anyhow::anyhow!(
                    "agents in-process memory grounding bootstrap failed: {message}"
                )),
            }
        }
        GroundingTransport::Http => {
            let resolver = sdkwork_agents_memory_bridge::MemoryGroundingResolverAdapter::from_env()
                .map_err(|message| {
                    anyhow::anyhow!("agents memory grounding bootstrap failed: {message}")
                })?;
            tracing::info!(
                mode = mode.as_str(),
                env = sdkwork_agents_memory_bridge::MEMORY_BASE_URL_ENV,
                "Agents memory grounding uses the sdkwork-memory App API (explicit split-deployment opt-in)"
            );
            Ok(Some(Arc::new(resolver)))
        }
    }
}

/// Reads and validates the deployment-default execution route from the
/// environment. `None` (the built-in in-process default applies) or a
/// canonical route code; an unknown code is a deployment misconfiguration
/// and fails the bootstrap instead of silently degrading.
fn deployment_default_execution_route(
) -> Result<Option<sdkwork_agents_runtime_facade::AgentConversationExecutionRoute>, String> {
    let configured = std::env::var(AGENTS_TURN_EXECUTION_ROUTE_ENV)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let Some(code) = configured else {
        return Ok(None);
    };
    sdkwork_agents_runtime_facade::AgentConversationExecutionRoute::parse(Some(&code))
        .map(Some)
        .ok_or_else(|| {
            format!(
                "{AGENTS_TURN_EXECUTION_ROUTE_ENV} must be one of in_process, sandbox (got \"{code}\")"
            )
        })
}

/// Wraps the cloudrouter-first executor chain with the route-aware executor
/// so conversation turns can run in-process (default) or inside an SDKWork
/// Sandbox session, decided per request (`executionRoute`) with this
/// deployment default as fallback.
///
/// `sandbox_port` is the kernel [`SandboxedSessionPort`] surface: pass the
/// adapter composed over the sandbox session lifecycle service when the
/// deployment provides one; sandbox-routed turns fail closed (or degrade,
/// per `SandboxRoutePolicy`) when it is absent.
fn build_routed_turn_executor(
    sandbox_port: Option<Arc<dyn sdkwork_agent_kernel::SandboxedSessionPort>>,
    deployment_default: Option<sdkwork_agents_runtime_facade::AgentConversationExecutionRoute>,
    dispatcher: Arc<TurnToolDispatcher>,
) -> RoutedTurnExecutor<CloudRouterFirstTurnExecutor<RuntimeFacadeTurnExecutor>> {
    let cloud_router_first = CloudRouterFirstTurnExecutor::new(RuntimeFacadeTurnExecutor)
        .with_tool_dispatcher(dispatcher);
    let routed = RoutedTurnExecutor::new(cloud_router_first)
        .with_deployment_default_route(deployment_default);
    match sandbox_port {
        Some(port) => routed.with_sandbox_port(port),
        None => routed,
    }
}

/// Build agents managed store HTTP state using postgres in production-like profiles and
/// in-memory fixtures only when dev inline auth is explicitly enabled.
///
/// **Security layers:**
/// 1. Web framework layer: `IamAuthorizationPolicy` (from `sdkwork-iam-web-adapter`)
///    performs HTTP route-level authorization based on IAM roles and organization scope.
/// 2. Application service layer: `IamGatedPolicyProvider` (from this crate) maps
///    agent business actions to IAM permission scopes (`ai.agents.read` /
///    `ai.agents.manage`) and checks the request subject's permission scope.
///
/// `AllowAllPolicyProvider` is only used for development scenarios where the
/// dev inline auth resolver is explicitly enabled.
pub fn build_agent_http_state() -> Result<AgentHttpState> {
    build_agent_http_state_with_sandbox_port(None)
}

/// Like [`build_agent_http_state`], but installs the kernel sandbox session
/// port so the `sandbox` execution route can be honored for conversation
/// turns. The port is composed by the caller over the kernel
/// `SandboxSessionLifecycleAdapter` (the sandbox lifecycle service itself is
/// owned by the deployment, not by this bootstrap).
pub fn build_agent_http_state_with_sandbox_port(
    sandbox_port: Option<Arc<dyn sdkwork_agent_kernel::SandboxedSessionPort>>,
) -> Result<AgentHttpState> {
    ensure_dev_auth_bypass_allowed()
        .map_err(|message| anyhow::anyhow!("agents security bootstrap: {message}"))?;

    if agents_use_dev_inline_auth_resolver() {
        tracing::warn!(
            env = %sdkwork_agents_contract::agents_deployment_environment_name(),
            "agents dev inline auth bypass is active; using in-memory repository and AllowAllPolicyProvider"
        );
        return dev_agent_http_state(sandbox_port);
    }

    production_postgres_agent_http_state(sandbox_port)
}

fn dev_agent_http_state(
    sandbox_port: Option<Arc<dyn sdkwork_agent_kernel::SandboxedSessionPort>>,
) -> Result<AgentHttpState> {
    let dispatcher = Arc::new(build_turn_tool_dispatcher());
    let grounding = knowledgebase_grounding_resolver()?;
    let memory_grounding = memory_grounding_resolver()?;
    Ok(AgentHttpState::with_turn_executor(
        InMemoryAgentRepository::try_new().context("build agents dev in-memory repository")?,
        InMemoryAgentAuditSink::default(),
        AllowAllPolicyProvider::try_allow("policy.agents.dev")
            .map_err(anyhow::Error::msg)
            .context("build agents dev-only policy provider")?,
        Arc::new(build_routed_turn_executor(
            sandbox_port,
            deployment_default_execution_route()
                .map_err(anyhow::Error::msg)
                .context("resolve agents turn execution route default")?,
            Arc::clone(&dispatcher),
        )),
    )
    .with_toolkit_config(Some(Arc::new(DefaultTurnToolkitConfig { dispatcher })))
    .with_context_grounding(grounding, memory_grounding))
}

fn production_postgres_agent_http_state(
    sandbox_port: Option<Arc<dyn sdkwork_agent_kernel::SandboxedSessionPort>>,
) -> Result<AgentHttpState> {
    let repository_adapter = SyncPostgresAdapter::connect_from_agents_database_env()
        .context("connect canonical Agents PostgreSQL database")?;

    // Apply schema via the sdkwork-database lifecycle orchestrator instead of
    // directly executing baseline SQL. This ensures:
    // 1. Baseline is applied once and tracked in `ops_schema_migration_history`.
    // 2. Incremental migrations in `database/migrations/postgres/` are applied.
    // 3. Checksums are recorded for drift detection.
    // The `database/` directory is shipped in the production image (see
    // `deployments/docker/Dockerfile`) and `SDKWORK_AGENTS_APP_ROOT` is set.
    {
        let pool = repository_adapter.pool().clone();
        let database_pool = pool.database_pool().clone();
        pool.block_on(sdkwork_agents_database_host::bootstrap_agents_database(
            database_pool,
        ))
        .map_err(anyhow::Error::msg)
        .context("apply canonical Agents schema via lifecycle orchestrator")?;
    }

    // Repository and audit writes share one process-level leased Snowflake
    // generator. Its cloned sequence state is the collision boundary for all
    // Agents modules in this process; other pods receive distinct node leases.
    let audit_adapter = repository_adapter.clone();
    let configuration_pool = repository_adapter.pool().clone();

    let repository = SqlAgentRepository::new(repository_adapter.clone());
    let audit_sink = SqlAgentAuditSink::new_global(audit_adapter);

    let tool_dispatcher = Arc::new(build_turn_tool_dispatcher());
    let grounding = knowledgebase_grounding_resolver()?;
    let memory_grounding = memory_grounding_resolver()?;
    let state = AgentHttpState::with_turn_executor(
        repository,
        audit_sink,
        IamGatedPolicyProvider::default(),
        // Chat turns carrying a user auth token route through the cloudrouter
        // account-pool gateway; turns without one (worker/backend flows) keep
        // the local agent-engine facade execution. The route-aware wrapper
        // lets a request (or the deployment default) place the whole turn
        // execution inside an SDKWork Sandbox session instead.
        Arc::new(build_routed_turn_executor(
            sandbox_port,
            deployment_default_execution_route()
                .map_err(anyhow::Error::msg)
                .context("resolve agents turn execution route default")?,
            Arc::clone(&tool_dispatcher),
        )),
    )
    .with_toolkit_config(Some(Arc::new(DefaultTurnToolkitConfig {
        dispatcher: tool_dispatcher,
    })))
    .with_context_grounding(grounding, memory_grounding);

    // Persist applied model configuration profiles in the canonical Agents
    // PostgreSQL database (server-authoritative persistence; SQLite is
    // client-local only per DATABASE_SPEC).
    let configuration_store =
        PostgresAgentConfigurationStore::from_pool(configuration_pool.clone());
    let mut state = state.with_model_configuration_providers(
        Box::new(InMemorySecretProvider::new()),
        Box::new(configuration_store),
    );

    // Administrative agent taxonomy: the category catalog is tenant scoped
    // and lives in the same canonical Agents database.
    let agent_category_store = PostgresAgentCategoryStore::from_pool(configuration_pool.clone())
        .context("build agents category catalog store")?;
    state = state.with_agent_category_store(Arc::new(agent_category_store));

    // Per-agent growth (pet-raising) state: tenant + organization + agent
    // scoped in the canonical Agents database. AIoT and other consumers read
    // and evolve it through the Agents growth API only.
    let agent_growth_store = PostgresAgentGrowthStore::from_pool(configuration_pool.clone())
        .context("build agents growth store")?;
    state = state.with_agent_growth_store(Arc::new(agent_growth_store));

    // Expert catalog read model: the same canonical Agents database carries the
    // expert agents, divisions, teams and personas. The whole published catalog
    // is also kept in a process-wide snapshot that the unfiltered catalog page
    // reads from; the refresher is started by the async bootstrap caller once a
    // runtime is available (see `start_expert_catalog_refresher`).
    let (expert_catalog_cache, expert_catalog_refresher) =
        sdkwork_intelligence_agents_service::build_expert_catalog_cache(&configuration_pool);
    let expert_catalog_store = PostgresExpertCatalogStore::from_pool(configuration_pool.clone())
        .context("build agents expert catalog store")?
        .with_catalog_cache(expert_catalog_cache.clone());
    state = state.with_expert_catalog_snapshot(
        Arc::new(expert_catalog_store),
        expert_catalog_cache,
        expert_catalog_refresher,
    );

    // Media tool pipeline: registry + tenant configuration + server-side
    // drive persistence sharing the canonical Agents database.
    if let sdkwork_database_sqlx::DatabasePool::Postgres(pool, _) =
        repository_adapter.pool().database_pool().clone()
    {
        let drive_saver = sdkwork_intelligence_agents_service::DriveAssetSaver::new(pool);
        let invocation = MediaToolInvocationService::new(
            MediaToolRegistry::new(),
            Some(drive_saver),
            Box::new(SqlAgentRepository::new(repository_adapter)),
        );
        state = state.with_media_tool_invocation(invocation);
    } else {
        tracing::warn!("agents media tool drive persistence skipped: database is not PostgreSQL");
        let invocation = MediaToolInvocationService::new(
            MediaToolRegistry::new(),
            None,
            Box::new(SqlAgentRepository::new(repository_adapter)),
        );
        state = state.with_media_tool_invocation(invocation);
    }
    Ok(state)
}

#[cfg(test)]
mod grounding_transport_mode_tests {
    use super::{
        resolve_transport_mode, GroundingTransport, AGENTS_KNOWLEDGEBASE_MODE_ENV,
        AGENTS_MEMORY_MODE_ENV, TRANSPORT_HTTP, TRANSPORT_IN_PROCESS,
    };

    #[test]
    fn transport_tokens_agree_with_both_capability_bridges() {
        assert_eq!(
            TRANSPORT_IN_PROCESS,
            sdkwork_agents_knowledgebase_bridge::MODE_IN_PROCESS
        );
        assert_eq!(
            TRANSPORT_IN_PROCESS,
            sdkwork_agents_memory_bridge::MODE_IN_PROCESS
        );
        assert_eq!(
            TRANSPORT_HTTP,
            sdkwork_agents_knowledgebase_bridge::MODE_HTTP
        );
        assert_eq!(TRANSPORT_HTTP, sdkwork_agents_memory_bridge::MODE_HTTP);
    }

    #[test]
    fn absent_and_blank_values_default_to_in_process() {
        assert_eq!(
            resolve_transport_mode(AGENTS_MEMORY_MODE_ENV, None).expect("default"),
            GroundingTransport::InProcess
        );
        assert_eq!(
            resolve_transport_mode(AGENTS_MEMORY_MODE_ENV, Some("  ")).expect("blank default"),
            GroundingTransport::InProcess
        );
        assert_eq!(
            resolve_transport_mode(AGENTS_KNOWLEDGEBASE_MODE_ENV, None).expect("default"),
            GroundingTransport::InProcess
        );
    }

    #[test]
    fn mode_values_are_case_insensitive_and_trimmed() {
        assert_eq!(
            resolve_transport_mode(AGENTS_MEMORY_MODE_ENV, Some(" HTTP ")).expect("http"),
            GroundingTransport::Http
        );
        assert_eq!(
            resolve_transport_mode(AGENTS_KNOWLEDGEBASE_MODE_ENV, Some("In_Process"))
                .expect("in process"),
            GroundingTransport::InProcess
        );
    }

    #[test]
    fn unknown_mode_fails_closed_and_names_its_own_variable() {
        let error =
            resolve_transport_mode(AGENTS_MEMORY_MODE_ENV, Some("grpc")).expect_err("unknown mode");
        assert!(error.contains("SDKWORK_AGENTS_MEMORY_MODE"));

        let error = resolve_transport_mode(AGENTS_KNOWLEDGEBASE_MODE_ENV, Some("rpc"))
            .expect_err("unknown knowledge mode");
        assert!(error.contains("SDKWORK_AGENTS_KNOWLEDGEBASE_MODE"));
    }
}
