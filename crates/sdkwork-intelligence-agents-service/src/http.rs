mod admin;
mod agent_categories;
mod agent_growth;
mod context;
mod expert_catalog;
mod expert_data_templates;
mod media_tools;
mod middleware;
pub mod testing;

pub use context::AgentRequestContext;
use context::RequestScope;
pub(crate) use media_tools::{
    app_invoke_media_tool, app_list_media_tools, app_list_tool_assets, backend_list_media_tools,
    backend_update_media_tool_configuration,
};

use crate::realtime::RealtimeTurnPublisher;
use crate::realtime::{ClientInstanceStore, RealtimeHub, RealtimeOriginPolicy, RealtimeRuntime};
use crate::response::ProblemAction;
use crate::toolkit::TurnToolkitConfig;

use crate::agent_turn_input_queue::{
    AgentTurnInputQueueDriveRef, AgentTurnInputQueueEntry, TurnInputQueueFailureRequest,
    TurnInputQueueListQuery, TurnInputQueueReorderEntry,
};
use crate::application::{
    AgentCompositionSlotCreateCommand, AgentCompositionSlotDeleteCommand,
    AgentCompositionSlotGetCommand, AgentCompositionSlotListCommand,
    AgentCompositionSlotUpdateCommand, AgentItemDriveRefInput, AgentToolkitDescribeCommand,
    AgentsService, ArchiveSessionCommand, CancelTurnCommand, ClaimNextTurnInputQueueEntryCommand,
    ClearTurnInputQueueEntriesCommand, CloseSessionCommand, CreateProjectCommand,
    CreateProjectCompositionSlotCommand, CreateSessionCommand, CreateTurnCommand,
    CreateTurnInputQueueEntryCommand, CreateWorkspaceCommand, DeleteProjectCompositionSlotCommand,
    DeleteSessionCommand, EnsureDefaultWorkspaceCommand, FailTurnInputQueueEntryCommand,
    GetInteractionCommand, GetProjectCommand, GetProjectCompositionSlotCommand,
    GetProjectSessionCommand, GetSessionCheckpointCommand, GetSessionCommand,
    GetSessionItemCommand, GetSessionRuntimeBindingCommand, GetSessionUserStateCommand,
    GetTaskCommand, GetTaskRunCommand, GetTurnByIdempotencyCommand, GetTurnCommand,
    GetWorkspaceCommand, ImportProjectCommand, ListAgentAuditEventsCommand, ListAgentsCommand,
    ListItemFeedbackCommand, ListMcpMarketplaceCommand, ListProjectCompositionSlotsCommand,
    ListProjectsCommand, ListSessionActivitySummariesCommand, ListSessionCheckpointsCommand,
    ListSessionRuntimeBindingsCommand, ListSessionUserStatesCommand,
    ListTurnInputQueueEntriesCommand, ListTurnsCommand, ListWorkspacesCommand,
    PersistProviderInteractionEventCommand, ProjectMutationCommand, ProviderBindingListCommand,
    RemoveTurnInputQueueEntryCommand, ReorderTurnInputQueueEntriesCommand,
    RetryTurnInputQueueEntryCommand, UpdateItemFeedbackCommand, UpdateProjectCommand,
    UpdateProjectCompositionSlotCommand, UpdateSessionCommand, UpdateSessionUserStateCommand,
    UpdateTurnInputQueueEntryCommand, UpdateWorkspaceCommand, WorkspaceMutationCommand,
};
use crate::domain::{
    AgentCompositionSlotKind, AgentCompositionSlotRecord, AgentCompositionTargetModule,
    AgentItemFeedbackRating, AgentItemResourceRole, AgentProviderBindingRecord,
    AgentRuntimeExecutionRecord, AgentSessionEntrySurface, AgentSessionKind,
    AgentSessionRuntimeBindingRecord, AgentSessionRuntimeBindingStatus,
};
use crate::dto::{
    ActivateAgentProviderBindingRequestDto, AgentCallOutputSpecDto, AgentCallPolicyDto,
    AgentCallRecordDto, AgentCompositionSlotCreateRequestDto, AgentCompositionSlotRecordDto,
    AgentCompositionSlotUpdateRequestDto, AgentInteractionRecordDto, AgentItemFeedbackRecordDto,
    AgentManagementProfileDto, AgentPreviewResponseRequestDto, AgentPromptOptimizationRequestDto,
    AgentProviderBindingRecordDto, AgentProviderBindingRequestDto, AgentRecordDto,
    AgentResourceUserStateRecordDto, AgentRuntimeExecutionRecordDto,
    AgentSessionCheckpointRecordDto, AgentSessionItemRecordDto, AgentSessionRecordDto,
    AgentSessionRuntimeBindingRecordDto, AgentTaskRecordDto, AgentTaskRunAttemptRecordDto,
    AgentTaskRunRecordDto, AgentTurnExecutionDto, AgentTurnRecordDto, AnswerInteractionRequestDto,
    ApproveInteractionRequestDto, ArchiveSessionRequestDto, CancelTaskRequestDto,
    CancelTaskRunRequestDto, ChangeSessionCheckpointStatusRequestDto,
    ChangeSessionRuntimeBindingStatusRequestDto, ClaimInteractionRequestDto,
    CloseSessionRequestDto, CreateAgentCallRequestDto, CreateAgentRequestDto,
    CreateInteractionRequestDto, CreateSessionCheckpointRequestDto, CreateSessionRequestDto,
    CreateSessionRuntimeBindingRequestDto, CreateTaskRequestDto, DeleteAgentRequestDto,
    ExecuteTaskRequestDto, GetAgentRequestDto, InteractionClaimResultDto, ListAgentsRequestDto,
    ListInteractionsRequestDto, ListSessionItemsRequestDto, ListSessionsRequestDto,
    ListTaskRunAttemptsRequestDto, ListTaskRunsRequestDto, ListTasksRequestDto,
    ReconcileTaskRunRequestDto, ReplaceTaskRequestDto, ResolveInteractionRequestDto,
    RestoreAgentRequestDto, RetryTaskRunRequestDto, SessionActivitySummaryDto,
    TaskStateChangeRequestDto, UpdateAgentRequestDto, UpdateAgentStatusRequestDto,
    UpdateSessionRuntimeBindingRequestDto,
};
use crate::list_cursors::{
    decode_audit_event_list_cursor, decode_created_at_cursor, decode_session_list_cursor,
};
use crate::mcp_marketplace::McpServerMarketplaceRecord;
use crate::ports::{
    AgentAuditSink, AgentRepository, AuditEventListQuery, CompositionSlotListQuery,
    ExecutionHostListQuery, ExecutionPlacementListQuery, ItemFeedbackListQuery,
    McpMarketplaceListQuery, PaginationParams, ProjectCompositionSlotListQuery, ProjectListQuery,
    ProviderBindingListQuery, ResourceUserStateListQuery, SessionActivitySummaryListQuery,
    SessionCheckpointListQuery, SessionRuntimeBindingListQuery, TurnListQuery, WorkspaceListQuery,
};
use crate::postgres_model_configuration_store::{
    ProfileScope, ScopedAgentConfigurationStore, ScopedInMemoryAgentConfigurationStore,
};
use crate::project::{
    AgentProjectCompositionSlotRecord, AgentProjectDriveAccessMode, AgentProjectRecord,
    AgentProjectStatus, AgentProjectVisibility,
};
use crate::response::{
    accepted_json, created_json, finish_api_json, finish_created_api_json, no_content,
    success_json, ApiProblem, ApiResult, PageData, PageInfo, PageMode, ResourceData,
};
use crate::runtime_facade_bridge::{engine_key_for_provider_identity, shared_agent_engine_host};
use crate::session_activity::{
    decode_session_activity_cursor, SessionActivitySummaryRecord,
    SessionProviderActivityObservation,
};
use crate::session_item_cursor::decode_session_item_cursor;
use crate::task_execution_cursor::{
    decode_task_cursor, decode_task_run_attempt_cursor, decode_task_run_cursor,
};
use crate::task_scheduler::{
    ClaimTaskRunsRequest, FailTaskRunRequest, MaterializeDueTasksRequest, ReconcileTaskRunRequest,
    TaskRunAttemptListQuery, TaskRunClaim, TaskRunLease, TaskRunListQuery, TaskSchedulerRepository,
    TaskTransitionResult,
};
use crate::turn_runtime::{ContractTurnExecutor, TurnExecutionStreamSink, TurnExecutor};
use crate::validation::{
    is_trimmed_blank, parse_expected_version, parse_optional_rfc3339_datetime,
    parse_organization_id, parse_tenant_id, validate_requested_at, validate_standard_id,
    ID_PREFIX_AGENT, ID_PREFIX_MODEL, ID_PREFIX_PROFILE, ID_PREFIX_REQUEST,
};
use crate::workspace::{AgentWorkspaceRecord, AgentWorkspaceStatus};
use axum::body::{Body, Bytes};
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Extension, Path, Query, State};
use axum::http::header::{HeaderName, CONTENT_TYPE};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
#[cfg(test)]
use sdkwork_agent_kernel::ProviderManifest;
use sdkwork_agent_kernel::{
    AgentConfigValue, AgentConfigurationProfile, AgentConfigurationUpgradeRequest, AgentManifest,
    AgentModelConfigurationFieldMapping, InMemorySecretProvider, KernelError, KernelErrorKind,
    KernelResult, PolicyDecision, PolicyProvider, PolicyRequest, PolicySubject, ProviderHealth,
    SecretAccessRequest, SecretCreateRequest, SecretProvider, SecretRotateRequest, SecretType,
};
use sdkwork_agents_remote_transport::{
    issue_device_for_session, DeviceDescriptor, DevicePrincipal, DeviceRegistry, RegistryLimits,
    RemoteTransportError, SessionPrincipal,
};
use sdkwork_agents_runtime_facade::AgentEngineCatalog;
use sdkwork_code_kernel::CodeTaskIntent;
use sdkwork_utils_rust::SdkWorkResultCode;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex, OnceLock};
use time::OffsetDateTime;
use tokio::sync::{mpsc, Semaphore};
use tokio_stream::StreamExt;

const MAX_PAGE_SIZE: usize = 200;
const DEFAULT_SERVICE_WORKER_LIMIT: usize = 128;
const TURN_STREAM_CHANNEL_CAPACITY: usize = 128;
/// Wall-clock bound for the synchronous turn-cancellation service call. The
/// provider cancel can block when a provider process is hung; the HTTP client
/// must never wait indefinitely for it (the worker keeps running and its
/// result is dropped).
const TURN_CANCEL_SERVICE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);
pub const ENV_TURN_RECONCILIATION_INTERVAL_SECONDS: &str =
    "SDKWORK_AGENTS_TURN_RECONCILIATION_INTERVAL_SECONDS";
pub const ENV_TURN_STALE_AFTER_SECONDS: &str = "SDKWORK_AGENTS_TURN_STALE_AFTER_SECONDS";
pub const ENV_TURN_RECONCILIATION_BATCH_SIZE: &str =
    "SDKWORK_AGENTS_TURN_RECONCILIATION_BATCH_SIZE";

/// Bounds synchronous repository work before it enters Tokio's blocking pool.
/// A bounded rejection is preferable to an unbounded blocking queue, which can
/// retain request payloads and tenant context until memory is exhausted.
static SERVICE_WORKER_LIMIT: LazyLock<Arc<Semaphore>> = LazyLock::new(|| {
    let configured = std::env::var("SDKWORK_AGENTS_SERVICE_WORKER_LIMIT")
        .ok()
        .and_then(|value| value.trim().parse::<usize>().ok())
        .filter(|value| (1..=4096).contains(value))
        .unwrap_or(DEFAULT_SERVICE_WORKER_LIMIT);
    Arc::new(Semaphore::new(configured))
});
const ALLOWED_AUDIT_ACTIONS: &[&str] = &[
    "created",
    "updated",
    "deleted",
    "restored",
    "status_changed",
    "started",
    "completed",
    "failed",
    "cancelled",
    "runtime_executed",
    "provider_binding_changed",
    "composition_slot_created",
    "composition_slot_updated",
    "composition_slot_deleted",
    "session_created",
    "session_closed",
    "session_archived",
    "session_item_created",
    "session_item_failed",
    "interaction_created",
    "interaction_resolved",
    "interaction_rejected",
    "interaction_expired",
    "interaction_cancelled",
];

trait AgentHttpRepository: AgentRepository + TaskSchedulerRepository {}

impl<T> AgentHttpRepository for T where T: AgentRepository + TaskSchedulerRepository {}

pub(crate) struct DynAgentRepository(Box<dyn AgentHttpRepository + Send + Sync>);
pub(crate) struct DynAgentAuditSink(Box<dyn AgentAuditSink + Send + Sync>);
pub(crate) struct DynPolicyProvider(Box<dyn PolicyProvider + Send + Sync>);

impl DynAgentRepository {
    fn new<R>(repository: R) -> Self
    where
        R: AgentRepository + TaskSchedulerRepository + Send + Sync + 'static,
    {
        Self(Box::new(repository))
    }
}

impl DynAgentAuditSink {
    fn new<A>(audit_sink: A) -> Self
    where
        A: AgentAuditSink + Send + Sync + 'static,
    {
        Self(Box::new(audit_sink))
    }
}

impl DynPolicyProvider {
    fn new<P>(policy_provider: P) -> Self
    where
        P: PolicyProvider + Send + Sync + 'static,
    {
        Self(Box::new(policy_provider))
    }
}

impl AgentRepository for DynAgentRepository {
    fn check_readiness(&self) -> KernelResult<()> {
        self.0.check_readiness()
    }

    fn next_id(&self) -> KernelResult<u64> {
        self.0.next_id()
    }

    fn insert(&self, record: crate::domain::AgentBusinessRecord) -> KernelResult<()> {
        self.0.insert(record)
    }

    fn update(&self, record: crate::domain::AgentBusinessRecord) -> KernelResult<()> {
        self.0.update(record)
    }

    fn get(
        &self,
        tenant_id: u64,
        agent_id: &str,
    ) -> KernelResult<Option<crate::domain::AgentBusinessRecord>> {
        self.0.get(tenant_id, agent_id)
    }

    fn list(
        &self,
        query: &crate::ports::AgentListQuery,
    ) -> KernelResult<Vec<crate::domain::AgentBusinessRecord>> {
        self.0.list(query)
    }

    fn count_agents(&self, query: &crate::ports::AgentListQuery) -> KernelResult<u64> {
        self.0.count_agents(query)
    }

    fn summarize_agents(
        &self,
        query: &crate::ports::AgentListQuery,
    ) -> KernelResult<crate::ports::AgentSummaryRecord> {
        self.0.summarize_agents(query)
    }

    fn get_visibility_policy(
        &self,
        tenant_id: u64,
        organization_id: u64,
    ) -> KernelResult<crate::ports::AgentVisibilityPolicyRecord> {
        self.0.get_visibility_policy(tenant_id, organization_id)
    }

    fn update_visibility_policy(
        &self,
        tenant_id: u64,
        organization_id: u64,
        role_restriction_enabled: bool,
        expected_version: u64,
        updated_by: u64,
    ) -> KernelResult<crate::ports::AgentVisibilityPolicyRecord> {
        self.0.update_visibility_policy(
            tenant_id,
            organization_id,
            role_restriction_enabled,
            expected_version,
            updated_by,
        )
    }

    fn insert_workspace(&self, record: crate::workspace::AgentWorkspaceRecord) -> KernelResult<()> {
        self.0.insert_workspace(record)
    }

    fn update_workspace(&self, record: crate::workspace::AgentWorkspaceRecord) -> KernelResult<()> {
        self.0.update_workspace(record)
    }

    fn get_workspace(
        &self,
        tenant_id: u64,
        organization_id: u64,
        workspace_id: &str,
    ) -> KernelResult<Option<crate::workspace::AgentWorkspaceRecord>> {
        self.0
            .get_workspace(tenant_id, organization_id, workspace_id)
    }

    fn get_default_workspace(
        &self,
        tenant_id: u64,
        organization_id: u64,
        owner_user_id: u64,
    ) -> KernelResult<Option<crate::workspace::AgentWorkspaceRecord>> {
        self.0
            .get_default_workspace(tenant_id, organization_id, owner_user_id)
    }

    fn list_workspaces(
        &self,
        query: &crate::ports::WorkspaceListQuery,
    ) -> KernelResult<Vec<crate::workspace::AgentWorkspaceRecord>> {
        self.0.list_workspaces(query)
    }

    fn count_workspaces(&self, query: &crate::ports::WorkspaceListQuery) -> KernelResult<u64> {
        self.0.count_workspaces(query)
    }

    fn insert_project(&self, record: crate::project::AgentProjectRecord) -> KernelResult<()> {
        self.0.insert_project(record)
    }

    fn update_project(&self, record: crate::project::AgentProjectRecord) -> KernelResult<()> {
        self.0.update_project(record)
    }

    fn get_project(
        &self,
        tenant_id: u64,
        organization_id: u64,
        project_id: &str,
    ) -> KernelResult<Option<crate::project::AgentProjectRecord>> {
        self.0.get_project(tenant_id, organization_id, project_id)
    }

    fn get_project_by_workspace_name(
        &self,
        tenant_id: u64,
        organization_id: u64,
        workspace_id: &str,
        name: &str,
    ) -> KernelResult<Option<crate::project::AgentProjectRecord>> {
        self.0
            .get_project_by_workspace_name(tenant_id, organization_id, workspace_id, name)
    }

    fn get_project_by_import_source(
        &self,
        tenant_id: u64,
        organization_id: u64,
        owner_user_id: u64,
        source_kind: &str,
        source_ref: &str,
    ) -> KernelResult<Option<crate::project::AgentProjectRecord>> {
        self.0.get_project_by_import_source(
            tenant_id,
            organization_id,
            owner_user_id,
            source_kind,
            source_ref,
        )
    }

    fn list_projects(
        &self,
        query: &crate::ports::ProjectListQuery,
    ) -> KernelResult<Vec<crate::project::AgentProjectRecord>> {
        self.0.list_projects(query)
    }

    fn count_projects(&self, query: &crate::ports::ProjectListQuery) -> KernelResult<u64> {
        self.0.count_projects(query)
    }

    fn insert_project_composition_slot(
        &self,
        record: crate::project::AgentProjectCompositionSlotRecord,
    ) -> KernelResult<()> {
        self.0.insert_project_composition_slot(record)
    }

    fn update_project_composition_slot(
        &self,
        record: crate::project::AgentProjectCompositionSlotRecord,
    ) -> KernelResult<()> {
        self.0.update_project_composition_slot(record)
    }

    fn get_project_composition_slot(
        &self,
        tenant_id: u64,
        organization_id: u64,
        project_id: &str,
        slot_id: &str,
    ) -> KernelResult<Option<crate::project::AgentProjectCompositionSlotRecord>> {
        self.0
            .get_project_composition_slot(tenant_id, organization_id, project_id, slot_id)
    }

    fn list_project_composition_slots(
        &self,
        query: &crate::ports::ProjectCompositionSlotListQuery,
    ) -> KernelResult<Vec<crate::project::AgentProjectCompositionSlotRecord>> {
        self.0.list_project_composition_slots(query)
    }

    fn count_project_composition_slots(
        &self,
        query: &crate::ports::ProjectCompositionSlotListQuery,
    ) -> KernelResult<u64> {
        self.0.count_project_composition_slots(query)
    }

    fn insert_provider_binding(&self, record: AgentProviderBindingRecord) -> KernelResult<()> {
        self.0.insert_provider_binding(record)
    }

    fn update_provider_binding(&self, record: AgentProviderBindingRecord) -> KernelResult<()> {
        self.0.update_provider_binding(record)
    }

    fn get_provider_binding(
        &self,
        tenant_id: u64,
        agent_id: &str,
        binding_id: &str,
    ) -> KernelResult<Option<AgentProviderBindingRecord>> {
        self.0.get_provider_binding(tenant_id, agent_id, binding_id)
    }

    fn get_active_provider_binding(
        &self,
        tenant_id: u64,
        agent_id: &str,
    ) -> KernelResult<Option<AgentProviderBindingRecord>> {
        self.0.get_active_provider_binding(tenant_id, agent_id)
    }

    fn list_provider_bindings(
        &self,
        query: &crate::ports::ProviderBindingListQuery,
    ) -> KernelResult<Vec<AgentProviderBindingRecord>> {
        self.0.list_provider_bindings(query)
    }

    fn count_provider_bindings(
        &self,
        query: &crate::ports::ProviderBindingListQuery,
    ) -> KernelResult<u64> {
        self.0.count_provider_bindings(query)
    }

    fn insert_agent_version(
        &self,
        record: crate::domain::AgentVersionRecord,
    ) -> KernelResult<crate::domain::AgentVersionRecord> {
        self.0.insert_agent_version(record)
    }

    fn get_agent_version(
        &self,
        tenant_id: u64,
        organization_id: u64,
        agent_id: &str,
        version_id: &str,
    ) -> KernelResult<Option<crate::domain::AgentVersionRecord>> {
        self.0
            .get_agent_version(tenant_id, organization_id, agent_id, version_id)
    }

    fn list_agent_versions(
        &self,
        query: &crate::ports::AgentVersionListQuery,
    ) -> KernelResult<Vec<crate::domain::AgentVersionRecord>> {
        self.0.list_agent_versions(query)
    }

    fn activate_agent_version(
        &self,
        tenant_id: u64,
        organization_id: u64,
        agent_id: &str,
        version_id: &str,
        activated_at: &str,
    ) -> KernelResult<Option<crate::domain::AgentVersionRecord>> {
        self.0.activate_agent_version(
            tenant_id,
            organization_id,
            agent_id,
            version_id,
            activated_at,
        )
    }

    fn insert_composition_slot(&self, record: AgentCompositionSlotRecord) -> KernelResult<()> {
        self.0.insert_composition_slot(record)
    }

    fn update_composition_slot(&self, record: AgentCompositionSlotRecord) -> KernelResult<()> {
        self.0.update_composition_slot(record)
    }

    fn get_composition_slot(
        &self,
        tenant_id: u64,
        agent_id: &str,
        slot_id: &str,
    ) -> KernelResult<Option<AgentCompositionSlotRecord>> {
        self.0.get_composition_slot(tenant_id, agent_id, slot_id)
    }

    fn list_composition_slots(
        &self,
        query: &crate::ports::CompositionSlotListQuery,
    ) -> KernelResult<Vec<AgentCompositionSlotRecord>> {
        self.0.list_composition_slots(query)
    }

    fn count_composition_slots(
        &self,
        query: &crate::ports::CompositionSlotListQuery,
    ) -> KernelResult<u64> {
        self.0.count_composition_slots(query)
    }

    fn list_mcp_marketplace_slots(
        &self,
        query: &crate::ports::McpMarketplaceListQuery,
    ) -> KernelResult<Vec<AgentCompositionSlotRecord>> {
        self.0.list_mcp_marketplace_slots(query)
    }

    fn count_mcp_marketplace_slots(
        &self,
        query: &crate::ports::McpMarketplaceListQuery,
    ) -> KernelResult<u64> {
        self.0.count_mcp_marketplace_slots(query)
    }

    fn insert_session(&self, record: crate::domain::AgentSessionRecord) -> KernelResult<()> {
        self.0.insert_session(record)
    }

    fn update_session(&self, record: crate::domain::AgentSessionRecord) -> KernelResult<()> {
        self.0.update_session(record)
    }

    fn delete_session_and_purge_queue(
        &self,
        deleted_session: crate::domain::AgentSessionRecord,
        tenant_id: u64,
        organization_id: u64,
        session_id: &str,
        owner_user_id: u64,
    ) -> KernelResult<()> {
        self.0.delete_session_and_purge_queue(
            deleted_session,
            tenant_id,
            organization_id,
            session_id,
            owner_user_id,
        )
    }

    fn get_session(
        &self,
        tenant_id: u64,
        organization_id: u64,
        session_id: &str,
    ) -> KernelResult<Option<crate::domain::AgentSessionRecord>> {
        self.0.get_session(tenant_id, organization_id, session_id)
    }

    fn get_session_by_creation_idempotency(
        &self,
        tenant_id: u64,
        organization_id: u64,
        owner_user_id: u64,
        idempotency_key: &str,
    ) -> KernelResult<Option<crate::domain::AgentSessionRecord>> {
        self.0.get_session_by_creation_idempotency(
            tenant_id,
            organization_id,
            owner_user_id,
            idempotency_key,
        )
    }

    fn list_sessions(
        &self,
        query: &crate::ports::SessionListQuery,
    ) -> KernelResult<Vec<crate::domain::AgentSessionRecord>> {
        self.0.list_sessions(query)
    }

    fn list_session_activity_summaries(
        &self,
        query: &crate::ports::SessionActivitySummaryListQuery,
    ) -> KernelResult<crate::ports::PaginatedResult<crate::SessionActivitySummaryRecord>> {
        self.0.list_session_activity_summaries(query)
    }

    fn count_sessions(&self, query: &crate::ports::SessionListQuery) -> KernelResult<u64> {
        self.0.count_sessions(query)
    }

    fn insert_session_runtime_binding(
        &self,
        record: crate::domain::AgentSessionRuntimeBindingRecord,
    ) -> KernelResult<()> {
        self.0.insert_session_runtime_binding(record)
    }

    fn update_session_runtime_binding(
        &self,
        record: crate::domain::AgentSessionRuntimeBindingRecord,
    ) -> KernelResult<()> {
        self.0.update_session_runtime_binding(record)
    }

    fn get_session_runtime_binding(
        &self,
        tenant_id: u64,
        organization_id: u64,
        session_id: &str,
        runtime_binding_id: &str,
    ) -> KernelResult<Option<crate::domain::AgentSessionRuntimeBindingRecord>> {
        self.0.get_session_runtime_binding(
            tenant_id,
            organization_id,
            session_id,
            runtime_binding_id,
        )
    }

    fn get_session_runtime_binding_by_provider_session(
        &self,
        tenant_id: u64,
        organization_id: u64,
        owner_user_id: u64,
        provider_binding_id: &str,
        provider_session_id: &str,
    ) -> KernelResult<Option<crate::domain::AgentSessionRuntimeBindingRecord>> {
        self.0.get_session_runtime_binding_by_provider_session(
            tenant_id,
            organization_id,
            owner_user_id,
            provider_binding_id,
            provider_session_id,
        )
    }

    fn get_current_session_runtime_binding(
        &self,
        tenant_id: u64,
        organization_id: u64,
        session_id: &str,
    ) -> KernelResult<Option<crate::domain::AgentSessionRuntimeBindingRecord>> {
        self.0
            .get_current_session_runtime_binding(tenant_id, organization_id, session_id)
    }

    fn list_session_runtime_bindings(
        &self,
        query: &crate::ports::SessionRuntimeBindingListQuery,
    ) -> KernelResult<Vec<crate::domain::AgentSessionRuntimeBindingRecord>> {
        self.0.list_session_runtime_bindings(query)
    }

    fn count_session_runtime_bindings(
        &self,
        query: &crate::ports::SessionRuntimeBindingListQuery,
    ) -> KernelResult<u64> {
        self.0.count_session_runtime_bindings(query)
    }

    fn activate_session_runtime_binding_atomic(
        &self,
        tenant_id: u64,
        organization_id: u64,
        session_id: &str,
        runtime_binding_id: &str,
        expected_version: u64,
        updated_at: String,
    ) -> KernelResult<crate::domain::AgentSessionRuntimeBindingRecord> {
        self.0.activate_session_runtime_binding_atomic(
            tenant_id,
            organization_id,
            session_id,
            runtime_binding_id,
            expected_version,
            updated_at,
        )
    }

    fn insert_execution_placement(
        &self,
        record: crate::domain::AgentExecutionPlacementRecord,
    ) -> KernelResult<()> {
        self.0.insert_execution_placement(record)
    }

    fn update_execution_placement(
        &self,
        record: crate::domain::AgentExecutionPlacementRecord,
        expected_version: u64,
    ) -> KernelResult<()> {
        self.0.update_execution_placement(record, expected_version)
    }

    fn get_execution_placement(
        &self,
        tenant_id: u64,
        organization_id: u64,
        session_id: &str,
        placement_id: &str,
    ) -> KernelResult<Option<crate::domain::AgentExecutionPlacementRecord>> {
        self.0
            .get_execution_placement(tenant_id, organization_id, session_id, placement_id)
    }

    fn get_current_execution_placement(
        &self,
        tenant_id: u64,
        organization_id: u64,
        session_id: &str,
    ) -> KernelResult<Option<crate::domain::AgentExecutionPlacementRecord>> {
        self.0
            .get_current_execution_placement(tenant_id, organization_id, session_id)
    }

    fn list_execution_placements(
        &self,
        query: &ExecutionPlacementListQuery,
    ) -> KernelResult<Vec<crate::domain::AgentExecutionPlacementRecord>> {
        self.0.list_execution_placements(query)
    }

    fn switch_current_execution_placement_atomic(
        &self,
        tenant_id: u64,
        organization_id: u64,
        session_id: &str,
        placement_id: &str,
        expected_version: u64,
        updated_at: String,
    ) -> KernelResult<crate::domain::AgentExecutionPlacementRecord> {
        self.0.switch_current_execution_placement_atomic(
            tenant_id,
            organization_id,
            session_id,
            placement_id,
            expected_version,
            updated_at,
        )
    }

    fn list_expired_execution_placements(
        &self,
        tenant_id: u64,
        as_of: &str,
        limit: usize,
    ) -> KernelResult<Vec<crate::domain::AgentExecutionPlacementRecord>> {
        self.0
            .list_expired_execution_placements(tenant_id, as_of, limit)
    }

    fn list_expired_execution_placements_across_tenants(
        &self,
        as_of: &str,
        limit: usize,
    ) -> KernelResult<Vec<crate::domain::AgentExecutionPlacementRecord>> {
        self.0
            .list_expired_execution_placements_across_tenants(as_of, limit)
    }

    fn upsert_execution_host(
        &self,
        record: crate::domain::AgentExecutionHostRecord,
        expected_version: u64,
    ) -> KernelResult<crate::domain::AgentExecutionHostRecord> {
        self.0.upsert_execution_host(record, expected_version)
    }

    fn get_execution_host(
        &self,
        tenant_id: u64,
        organization_id: u64,
        host_id: &str,
    ) -> KernelResult<Option<crate::domain::AgentExecutionHostRecord>> {
        self.0
            .get_execution_host(tenant_id, organization_id, host_id)
    }

    fn list_eligible_execution_hosts(
        &self,
        tenant_id: u64,
        organization_id: u64,
        host_kind: crate::domain::AgentExecutionHostKind,
    ) -> KernelResult<Vec<crate::domain::AgentExecutionHostRecord>> {
        self.0
            .list_eligible_execution_hosts(tenant_id, organization_id, host_kind)
    }

    fn list_execution_hosts(
        &self,
        query: &ExecutionHostListQuery,
    ) -> KernelResult<Vec<crate::domain::AgentExecutionHostRecord>> {
        self.0.list_execution_hosts(query)
    }

    fn count_execution_hosts(&self, query: &ExecutionHostListQuery) -> KernelResult<u64> {
        self.0.count_execution_hosts(query)
    }

    fn insert_session_checkpoint(
        &self,
        record: crate::domain::AgentSessionCheckpointRecord,
    ) -> KernelResult<()> {
        self.0.insert_session_checkpoint(record)
    }

    fn update_session_checkpoint(
        &self,
        record: crate::domain::AgentSessionCheckpointRecord,
    ) -> KernelResult<()> {
        self.0.update_session_checkpoint(record)
    }

    fn get_session_checkpoint(
        &self,
        tenant_id: u64,
        organization_id: u64,
        session_id: &str,
        checkpoint_id: &str,
    ) -> KernelResult<Option<crate::domain::AgentSessionCheckpointRecord>> {
        self.0
            .get_session_checkpoint(tenant_id, organization_id, session_id, checkpoint_id)
    }

    fn list_session_checkpoints(
        &self,
        query: &crate::ports::SessionCheckpointListQuery,
    ) -> KernelResult<Vec<crate::domain::AgentSessionCheckpointRecord>> {
        self.0.list_session_checkpoints(query)
    }

    fn count_session_checkpoints(
        &self,
        query: &crate::ports::SessionCheckpointListQuery,
    ) -> KernelResult<u64> {
        self.0.count_session_checkpoints(query)
    }

    fn upsert_resource_user_state(
        &self,
        record: crate::domain::AgentResourceUserStateRecord,
        expected_version: Option<u64>,
    ) -> KernelResult<crate::domain::AgentResourceUserStateRecord> {
        self.0.upsert_resource_user_state(record, expected_version)
    }

    fn get_resource_user_state(
        &self,
        tenant_id: u64,
        organization_id: u64,
        user_id: u64,
        resource_type: crate::domain::AgentResourceType,
        resource_id: &str,
    ) -> KernelResult<Option<crate::domain::AgentResourceUserStateRecord>> {
        self.0.get_resource_user_state(
            tenant_id,
            organization_id,
            user_id,
            resource_type,
            resource_id,
        )
    }

    fn list_resource_user_states(
        &self,
        query: &crate::ports::ResourceUserStateListQuery,
    ) -> KernelResult<Vec<crate::domain::AgentResourceUserStateRecord>> {
        self.0.list_resource_user_states(query)
    }

    fn count_resource_user_states(
        &self,
        query: &crate::ports::ResourceUserStateListQuery,
    ) -> KernelResult<u64> {
        self.0.count_resource_user_states(query)
    }

    fn upsert_tool_configuration(
        &self,
        record: crate::domain::AgentToolConfigurationRecord,
        expected_version: Option<u64>,
    ) -> KernelResult<crate::domain::AgentToolConfigurationRecord> {
        self.0.upsert_tool_configuration(record, expected_version)
    }

    fn get_tool_configuration(
        &self,
        tenant_id: u64,
        organization_id: u64,
        tool_id: &str,
    ) -> KernelResult<Option<crate::domain::AgentToolConfigurationRecord>> {
        self.0
            .get_tool_configuration(tenant_id, organization_id, tool_id)
    }

    fn list_tool_configurations(
        &self,
        tenant_id: u64,
        organization_id: u64,
    ) -> KernelResult<Vec<crate::domain::AgentToolConfigurationRecord>> {
        self.0.list_tool_configurations(tenant_id, organization_id)
    }

    fn insert_tool_asset(&self, record: crate::domain::AgentToolAssetRecord) -> KernelResult<()> {
        self.0.insert_tool_asset(record)
    }

    fn list_tool_assets(
        &self,
        tenant_id: u64,
        organization_id: u64,
        user_id: u64,
        limit: u64,
    ) -> KernelResult<Vec<crate::domain::AgentToolAssetRecord>> {
        self.0
            .list_tool_assets(tenant_id, organization_id, user_id, limit)
    }

    fn append_session_item(
        &self,
        record: crate::domain::AgentSessionItemRecord,
    ) -> KernelResult<(
        crate::domain::AgentSessionRecord,
        crate::domain::AgentSessionItemRecord,
    )> {
        self.0.append_session_item(record)
    }

    fn update_session_item(
        &self,
        record: crate::domain::AgentSessionItemRecord,
    ) -> KernelResult<()> {
        self.0.update_session_item(record)
    }

    fn get_session_item(
        &self,
        tenant_id: u64,
        organization_id: u64,
        session_id: &str,
        item_id: &str,
    ) -> KernelResult<Option<crate::domain::AgentSessionItemRecord>> {
        self.0
            .get_session_item(tenant_id, organization_id, session_id, item_id)
    }

    fn list_session_items(
        &self,
        query: &crate::ports::SessionItemListQuery,
    ) -> KernelResult<Vec<crate::domain::AgentSessionItemRecord>> {
        self.0.list_session_items(query)
    }

    fn count_session_items(&self, query: &crate::ports::SessionItemListQuery) -> KernelResult<u64> {
        self.0.count_session_items(query)
    }

    fn list_session_items_by_turn(
        &self,
        tenant_id: u64,
        organization_id: u64,
        session_id: &str,
        turn_id: &str,
        limit: usize,
    ) -> KernelResult<Vec<crate::domain::AgentSessionItemRecord>> {
        self.0
            .list_session_items_by_turn(tenant_id, organization_id, session_id, turn_id, limit)
    }

    fn upsert_item_feedback(
        &self,
        record: crate::domain::AgentItemFeedbackRecord,
        expected_version: Option<u64>,
    ) -> KernelResult<crate::domain::AgentItemFeedbackRecord> {
        self.0.upsert_item_feedback(record, expected_version)
    }

    fn get_item_feedback(
        &self,
        tenant_id: u64,
        organization_id: u64,
        item_id: &str,
        user_id: u64,
        include_deleted: bool,
    ) -> KernelResult<Option<crate::domain::AgentItemFeedbackRecord>> {
        self.0.get_item_feedback(
            tenant_id,
            organization_id,
            item_id,
            user_id,
            include_deleted,
        )
    }

    fn list_item_feedback(
        &self,
        query: &crate::ports::ItemFeedbackListQuery,
    ) -> KernelResult<Vec<crate::domain::AgentItemFeedbackRecord>> {
        self.0.list_item_feedback(query)
    }

    fn count_item_feedback(
        &self,
        query: &crate::ports::ItemFeedbackListQuery,
    ) -> KernelResult<u64> {
        self.0.count_item_feedback(query)
    }

    fn get_turn_by_idempotency(
        &self,
        tenant_id: u64,
        organization_id: u64,
        owner_user_id: u64,
        idempotency_key: &str,
    ) -> KernelResult<Option<crate::agent_turn::AgentTurnRecord>> {
        self.0
            .get_turn_by_idempotency(tenant_id, organization_id, owner_user_id, idempotency_key)
    }

    fn get_turn(
        &self,
        tenant_id: u64,
        organization_id: u64,
        turn_id: &str,
    ) -> KernelResult<Option<crate::agent_turn::AgentTurnRecord>> {
        self.0.get_turn(tenant_id, organization_id, turn_id)
    }

    fn list_turns(
        &self,
        query: &crate::ports::TurnListQuery,
    ) -> KernelResult<Vec<crate::agent_turn::AgentTurnRecord>> {
        self.0.list_turns(query)
    }

    fn count_turns(&self, query: &crate::ports::TurnListQuery) -> KernelResult<u64> {
        self.0.count_turns(query)
    }

    fn get_turn_input_queue_entry(
        &self,
        tenant_id: u64,
        organization_id: u64,
        session_id: &str,
        owner_user_id: u64,
        queue_entry_id: &str,
    ) -> KernelResult<Option<crate::agent_turn_input_queue::AgentTurnInputQueueEntry>> {
        self.0.get_turn_input_queue_entry(
            tenant_id,
            organization_id,
            session_id,
            owner_user_id,
            queue_entry_id,
        )
    }

    fn list_turn_input_queue_entries(
        &self,
        query: &crate::agent_turn_input_queue::TurnInputQueueListQuery,
        owner_user_id: u64,
    ) -> KernelResult<Vec<crate::agent_turn_input_queue::AgentTurnInputQueueEntry>> {
        self.0.list_turn_input_queue_entries(query, owner_user_id)
    }

    fn count_turn_input_queue_entries(
        &self,
        query: &crate::agent_turn_input_queue::TurnInputQueueListQuery,
        owner_user_id: u64,
    ) -> KernelResult<u64> {
        self.0.count_turn_input_queue_entries(query, owner_user_id)
    }

    fn insert_turn_input_queue_entry(
        &self,
        entry: crate::agent_turn_input_queue::AgentTurnInputQueueEntry,
    ) -> KernelResult<crate::agent_turn_input_queue::AgentTurnInputQueueEntry> {
        self.0.insert_turn_input_queue_entry(entry)
    }

    fn update_turn_input_queue_entry(
        &self,
        entry: crate::agent_turn_input_queue::AgentTurnInputQueueEntry,
        expected_version: u64,
    ) -> KernelResult<crate::agent_turn_input_queue::AgentTurnInputQueueEntry> {
        self.0
            .update_turn_input_queue_entry(entry, expected_version)
    }

    fn remove_turn_input_queue_entry(
        &self,
        tenant_id: u64,
        organization_id: u64,
        session_id: &str,
        owner_user_id: u64,
        queue_entry_id: &str,
        expected_version: u64,
    ) -> KernelResult<crate::agent_turn_input_queue::AgentTurnInputQueueEntry> {
        self.0.remove_turn_input_queue_entry(
            tenant_id,
            organization_id,
            session_id,
            owner_user_id,
            queue_entry_id,
            expected_version,
        )
    }

    fn clear_turn_input_queue_entries(
        &self,
        tenant_id: u64,
        organization_id: u64,
        session_id: &str,
        owner_user_id: u64,
    ) -> KernelResult<u64> {
        self.0
            .clear_turn_input_queue_entries(tenant_id, organization_id, session_id, owner_user_id)
    }

    fn purge_turn_input_queue_entries(
        &self,
        tenant_id: u64,
        organization_id: u64,
        session_id: &str,
        owner_user_id: u64,
    ) -> KernelResult<u64> {
        self.0
            .purge_turn_input_queue_entries(tenant_id, organization_id, session_id, owner_user_id)
    }

    fn reorder_turn_input_queue_entries(
        &self,
        tenant_id: u64,
        organization_id: u64,
        session_id: &str,
        owner_user_id: u64,
        entries: &[crate::agent_turn_input_queue::TurnInputQueueReorderEntry],
        requested_at: &str,
    ) -> KernelResult<Vec<crate::agent_turn_input_queue::AgentTurnInputQueueEntry>> {
        self.0.reorder_turn_input_queue_entries(
            tenant_id,
            organization_id,
            session_id,
            owner_user_id,
            entries,
            requested_at,
        )
    }

    fn claim_next_turn_input_queue_entry(
        &self,
        request: &crate::agent_turn_input_queue::TurnInputQueueClaimRequest,
    ) -> KernelResult<crate::agent_turn_input_queue::TurnInputQueueClaimOutcome> {
        self.0.claim_next_turn_input_queue_entry(request)
    }

    fn fail_turn_input_queue_entry(
        &self,
        request: &TurnInputQueueFailureRequest,
    ) -> KernelResult<crate::agent_turn_input_queue::AgentTurnInputQueueEntry> {
        self.0.fail_turn_input_queue_entry(request)
    }

    fn list_reconcilable_turns(
        &self,
        stale_before: &str,
        limit: usize,
    ) -> KernelResult<Vec<crate::agent_turn::AgentTurnRecord>> {
        self.0.list_reconcilable_turns(stale_before, limit)
    }

    fn append_turn_streaming_content(
        &self,
        tenant_id: u64,
        organization_id: u64,
        turn_id: &str,
        content: &str,
        updated_at: &str,
    ) -> KernelResult<()> {
        self.0.append_turn_streaming_content(
            tenant_id,
            organization_id,
            turn_id,
            content,
            updated_at,
        )
    }

    fn extend_agent_turn_lease(
        &self,
        tenant_id: u64,
        organization_id: u64,
        turn_id: &str,
        lease_token: &str,
        lease_expires_at: &str,
        occurred_at: &str,
    ) -> KernelResult<bool> {
        self.0.extend_agent_turn_lease(
            tenant_id,
            organization_id,
            turn_id,
            lease_token,
            lease_expires_at,
            occurred_at,
        )
    }

    fn claim_pending_outbox_events(
        &self,
        worker_id: &str,
        lease_token: &str,
        now: &str,
        limit: usize,
    ) -> KernelResult<Vec<crate::persistence::AgentOutboxEventRow>> {
        self.0
            .claim_pending_outbox_events(worker_id, lease_token, now, limit)
    }

    fn complete_outbox_event(
        &self,
        id: u64,
        tenant_id: u64,
        organization_id: u64,
        lease_token: &str,
        published_at: &str,
    ) -> KernelResult<u64> {
        self.0
            .complete_outbox_event(id, tenant_id, organization_id, lease_token, published_at)
    }

    fn fail_outbox_event(
        &self,
        id: u64,
        tenant_id: u64,
        organization_id: u64,
        lease_token: &str,
        next_available_at: &str,
        error_code: &str,
        error_detail: &str,
        now: &str,
    ) -> KernelResult<u64> {
        self.0.fail_outbox_event(
            id,
            tenant_id,
            organization_id,
            lease_token,
            next_available_at,
            error_code,
            error_detail,
            now,
        )
    }

    fn append_outbox_event(
        &self,
        event: crate::persistence::AgentOutboxEventRow,
    ) -> KernelResult<()> {
        self.0.append_outbox_event(event)
    }

    fn update_runtime_execution_with_outbox(
        &self,
        record: crate::domain::AgentRuntimeExecutionRecord,
        event: crate::persistence::AgentOutboxEventRow,
    ) -> KernelResult<()> {
        self.0.update_runtime_execution_with_outbox(record, event)
    }

    fn count_webhook_subscriptions(
        &self,
        tenant_id: u64,
        organization_id: u64,
    ) -> KernelResult<u64> {
        self.0
            .count_webhook_subscriptions(tenant_id, organization_id)
    }

    fn clear_turn_streaming_content(
        &self,
        tenant_id: u64,
        organization_id: u64,
        turn_id: &str,
    ) -> KernelResult<()> {
        self.0
            .clear_turn_streaming_content(tenant_id, organization_id, turn_id)
    }

    fn read_turn_streaming_content(
        &self,
        tenant_id: u64,
        organization_id: u64,
        turn_id: &str,
    ) -> KernelResult<Option<String>> {
        self.0
            .read_turn_streaming_content(tenant_id, organization_id, turn_id)
    }

    fn append_interrupted_turn_output(
        &self,
        record: crate::domain::AgentSessionItemRecord,
    ) -> KernelResult<Option<crate::domain::AgentSessionItemRecord>> {
        self.0.append_interrupted_turn_output(record)
    }

    fn insert_turn_request(
        &self,
        turn: crate::agent_turn::AgentTurnRecord,
        request_item: crate::domain::AgentSessionItemRecord,
        drive_refs: Vec<crate::domain::AgentItemDriveRefRecord>,
    ) -> KernelResult<crate::ports::TurnRequestWriteOutcome> {
        self.0.insert_turn_request(turn, request_item, drive_refs)
    }

    fn update_turn_state(
        &self,
        turn: crate::agent_turn::AgentTurnRecord,
        expected_version: u64,
    ) -> KernelResult<crate::agent_turn::AgentTurnRecord> {
        self.0.update_turn_state(turn, expected_version)
    }

    fn complete_turn(
        &self,
        turn: crate::agent_turn::AgentTurnRecord,
        expected_turn_version: u64,
        expected_fencing_token: u64,
        expected_lease_token: Option<String>,
        completed_items: Vec<crate::domain::AgentSessionItemRecord>,
    ) -> KernelResult<(
        crate::domain::AgentSessionRecord,
        Vec<crate::domain::AgentSessionItemRecord>,
    )> {
        self.0.complete_turn(
            turn,
            expected_turn_version,
            expected_fencing_token,
            expected_lease_token,
            completed_items,
        )
    }

    fn list_item_drive_refs(
        &self,
        tenant_id: u64,
        organization_id: u64,
        item_id: &str,
    ) -> KernelResult<Vec<crate::domain::AgentItemDriveRefRecord>> {
        self.0
            .list_item_drive_refs(tenant_id, organization_id, item_id)
    }

    fn list_item_drive_refs_batch(
        &self,
        tenant_id: u64,
        organization_id: u64,
        item_ids: &[String],
    ) -> KernelResult<Vec<crate::domain::AgentItemDriveRefRecord>> {
        self.0
            .list_item_drive_refs_batch(tenant_id, organization_id, item_ids)
    }

    fn insert_task(&self, record: crate::domain::AgentTaskRecord) -> KernelResult<()> {
        self.0.insert_task(record)
    }

    fn update_task(&self, record: crate::domain::AgentTaskRecord) -> KernelResult<()> {
        self.0.update_task(record)
    }

    fn get_task(
        &self,
        tenant_id: u64,
        organization_id: u64,
        task_id: &str,
    ) -> KernelResult<Option<crate::domain::AgentTaskRecord>> {
        self.0.get_task(tenant_id, organization_id, task_id)
    }

    fn list_tasks(
        &self,
        query: &crate::ports::TaskListQuery,
    ) -> KernelResult<Vec<crate::domain::AgentTaskRecord>> {
        self.0.list_tasks(query)
    }

    fn insert_interaction(
        &self,
        record: crate::domain::AgentInteractionRecord,
    ) -> KernelResult<()> {
        self.0.insert_interaction(record)
    }

    fn update_interaction(
        &self,
        record: crate::domain::AgentInteractionRecord,
    ) -> KernelResult<()> {
        self.0.update_interaction(record)
    }

    fn get_interaction(
        &self,
        tenant_id: u64,
        organization_id: u64,
        session_id: &str,
        interaction_id: &str,
    ) -> KernelResult<Option<crate::domain::AgentInteractionRecord>> {
        self.0
            .get_interaction(tenant_id, organization_id, session_id, interaction_id)
    }

    fn list_interactions(
        &self,
        query: &crate::ports::InteractionListQuery,
    ) -> KernelResult<Vec<crate::domain::AgentInteractionRecord>> {
        self.0.list_interactions(query)
    }

    fn count_interactions(&self, query: &crate::ports::InteractionListQuery) -> KernelResult<u64> {
        self.0.count_interactions(query)
    }

    fn insert_runtime_execution(
        &self,
        record: crate::domain::AgentRuntimeExecutionRecord,
    ) -> KernelResult<()> {
        self.0.insert_runtime_execution(record)
    }

    fn update_runtime_execution(
        &self,
        record: crate::domain::AgentRuntimeExecutionRecord,
    ) -> KernelResult<()> {
        self.0.update_runtime_execution(record)
    }

    fn get_runtime_execution(
        &self,
        tenant_id: u64,
        organization_id: u64,
        agent_id: &str,
        execution_id: &str,
    ) -> KernelResult<Option<crate::domain::AgentRuntimeExecutionRecord>> {
        self.0
            .get_runtime_execution(tenant_id, organization_id, agent_id, execution_id)
    }

    fn list_runtime_executions(
        &self,
        query: &crate::ports::RuntimeExecutionListQuery,
    ) -> KernelResult<Vec<crate::domain::AgentRuntimeExecutionRecord>> {
        self.0.list_runtime_executions(query)
    }

    fn list_stale_runtime_executions(
        &self,
        tenant_id: u64,
        updated_before: &str,
        limit: usize,
    ) -> KernelResult<Vec<crate::domain::AgentRuntimeExecutionRecord>> {
        self.0
            .list_stale_runtime_executions(tenant_id, updated_before, limit)
    }

    fn summarize_usage(
        &self,
        query: &crate::usage::UsageSummaryQuery,
    ) -> KernelResult<crate::usage::AgentUsageSummary> {
        self.0.summarize_usage(query)
    }

    fn list_usage_records(
        &self,
        query: &crate::usage::UsageRecordListQuery,
    ) -> KernelResult<Vec<crate::usage::AgentUsageRecord>> {
        self.0.list_usage_records(query)
    }

    fn activate_provider_binding_atomic(
        &self,
        tenant_id: u64,
        agent_id: &str,
        binding_id: &str,
        updated_at: String,
    ) -> KernelResult<AgentProviderBindingRecord> {
        self.0
            .activate_provider_binding_atomic(tenant_id, agent_id, binding_id, updated_at)
    }
}

impl TaskSchedulerRepository for DynAgentRepository {
    fn transition_task(
        &self,
        task: crate::AgentTaskRecord,
        cancellation_reason: &str,
    ) -> KernelResult<TaskTransitionResult> {
        self.0.transition_task(task, cancellation_reason)
    }

    fn create_manual_task_run(
        &self,
        task: &crate::AgentTaskRecord,
        idempotency_key: &str,
        requested_at: &str,
    ) -> KernelResult<crate::AgentTaskRunRecord> {
        self.0
            .create_manual_task_run(task, idempotency_key, requested_at)
    }

    fn create_business_retry_task_run(
        &self,
        task: &crate::AgentTaskRecord,
        retry_of: &crate::AgentTaskRunRecord,
        idempotency_key: &str,
        requested_at: &str,
    ) -> KernelResult<crate::AgentTaskRunRecord> {
        self.0
            .create_business_retry_task_run(task, retry_of, idempotency_key, requested_at)
    }

    fn materialize_due_tasks(
        &self,
        request: &MaterializeDueTasksRequest,
    ) -> KernelResult<Vec<crate::AgentTaskRunRecord>> {
        self.0.materialize_due_tasks(request)
    }

    fn claim_task_runs(&self, request: &ClaimTaskRunsRequest) -> KernelResult<Vec<TaskRunClaim>> {
        self.0.claim_task_runs(request)
    }

    fn mark_task_run_running(
        &self,
        lease: &TaskRunLease,
        started_at: &str,
    ) -> KernelResult<crate::AgentTaskRunRecord> {
        self.0.mark_task_run_running(lease, started_at)
    }

    fn heartbeat_task_run(
        &self,
        lease: &TaskRunLease,
        heartbeat_at: &str,
        lease_seconds: u32,
    ) -> KernelResult<crate::AgentTaskRunRecord> {
        self.0
            .heartbeat_task_run(lease, heartbeat_at, lease_seconds)
    }

    fn complete_task_run(
        &self,
        lease: &TaskRunLease,
        turn_id: &str,
        completed_at: &str,
    ) -> KernelResult<crate::AgentTaskRunRecord> {
        self.0.complete_task_run(lease, turn_id, completed_at)
    }

    fn fail_task_run(
        &self,
        request: &FailTaskRunRequest,
    ) -> KernelResult<crate::AgentTaskRunRecord> {
        self.0.fail_task_run(request)
    }

    fn recover_expired_task_run_leases(&self, now: &str, limit: usize) -> KernelResult<u64> {
        self.0.recover_expired_task_run_leases(now, limit)
    }

    fn recover_timed_out_task_runs(&self, now: &str, limit: usize) -> KernelResult<u64> {
        self.0.recover_timed_out_task_runs(now, limit)
    }

    fn request_task_run_cancellation(
        &self,
        tenant_id: u64,
        organization_id: u64,
        run_id: &str,
        expected_version: Option<u64>,
        requested_at: &str,
    ) -> KernelResult<crate::AgentTaskRunRecord> {
        self.0.request_task_run_cancellation(
            tenant_id,
            organization_id,
            run_id,
            expected_version,
            requested_at,
        )
    }

    fn reconcile_task_run(
        &self,
        request: &ReconcileTaskRunRequest,
    ) -> KernelResult<crate::AgentTaskRunRecord> {
        self.0.reconcile_task_run(request)
    }

    fn list_reconciling_task_runs(
        &self,
        updated_before: &str,
        limit: usize,
    ) -> KernelResult<Vec<crate::AgentTaskRunRecord>> {
        self.0.list_reconciling_task_runs(updated_before, limit)
    }

    fn list_task_runs(
        &self,
        query: &TaskRunListQuery,
    ) -> KernelResult<Vec<crate::AgentTaskRunRecord>> {
        self.0.list_task_runs(query)
    }

    fn list_task_run_attempts(
        &self,
        query: &TaskRunAttemptListQuery,
    ) -> KernelResult<Vec<crate::AgentTaskRunAttemptRecord>> {
        self.0.list_task_run_attempts(query)
    }

    fn get_task_run(
        &self,
        tenant_id: u64,
        organization_id: u64,
        run_id: &str,
    ) -> KernelResult<Option<crate::AgentTaskRunRecord>> {
        self.0.get_task_run(tenant_id, organization_id, run_id)
    }
}

impl AgentAuditSink for DynAgentAuditSink {
    fn record(&self, event: sdkwork_agent_kernel::KernelEvent) -> KernelResult<()> {
        self.0.record(event)
    }

    fn list_events(
        &self,
        query: &crate::ports::AuditEventListQuery,
    ) -> KernelResult<crate::ports::PaginatedResult<sdkwork_agent_kernel::KernelEvent>> {
        self.0.list_events(query)
    }
}

impl PolicyProvider for DynPolicyProvider {
    fn evaluate(&self, request: PolicyRequest) -> KernelResult<PolicyDecision> {
        self.0.evaluate(request)
    }

    fn health(&self) -> ProviderHealth {
        self.0.health()
    }
}

pub(crate) type HttpService =
    AgentsService<DynAgentRepository, DynAgentAuditSink, DynPolicyProvider>;

pub(crate) struct AgentModelConfigurationRuntime {
    secrets: Mutex<Box<dyn SecretProvider>>,
    configurations: Mutex<Box<dyn ScopedAgentConfigurationStore>>,
}

impl AgentModelConfigurationRuntime {
    fn new() -> Self {
        Self::with_providers(
            Box::new(InMemorySecretProvider::new()),
            Box::new(ScopedInMemoryAgentConfigurationStore::new()),
        )
    }

    pub(crate) fn with_providers(
        secret_provider: Box<dyn SecretProvider>,
        configuration_store: Box<dyn ScopedAgentConfigurationStore>,
    ) -> Self {
        Self {
            secrets: Mutex::new(secret_provider),
            configurations: Mutex::new(configuration_store),
        }
    }

    /// Resolves a stored model-configuration credential by secret reference.
    ///
    /// Backs the kernel host secret surface so agent engines (e.g. the Rig
    /// simple agent) can resolve their configured API key at inference time
    /// through `HostProvider::resolve_secret`.
    pub(crate) fn resolve_secret_value(
        &self,
        secret_ref_id: &str,
        requester: &str,
    ) -> KernelResult<sdkwork_agent_kernel::ProviderSecretValue> {
        let guard = self.secrets.lock().map_err(|_| {
            KernelError::provider_error(
                "secret_store_unavailable",
                "model configuration secret store is unavailable",
            )
        })?;
        let result = guard
            .access_secret(SecretAccessRequest::new(secret_ref_id, requester))
            .map_err(|error| {
                KernelError::provider_error("secret_resolution_failed", error.to_string())
            })?;
        let value = result.value.ok_or_else(|| {
            KernelError::provider_error(
                "secret_not_configured",
                format!("model credential {secret_ref_id} is not configured"),
            )
        })?;
        Ok(sdkwork_agent_kernel::ProviderSecretValue::new(
            secret_ref_id,
            value,
        ))
    }
}

#[derive(Clone)]
pub struct AgentHttpState {
    pub(crate) service: Arc<HttpService>,
    model_configuration_runtime: Arc<AgentModelConfigurationRuntime>,
    provider_session_cwd_resolver:
        Option<Arc<dyn sdkwork_agents_runtime_facade::ProviderSessionProjectCwdResolver>>,
    media_tool_invocation: Option<Arc<crate::tool_invocation::MediaToolInvocationService>>,
    /// Managed agent category catalog. The in-memory store keeps local
    /// development and contract tests self-contained; the PostgreSQL-backed
    /// store is installed by the kernel bridge for server-authoritative
    /// deployments.
    pub(crate) agent_category_store: Arc<dyn crate::agent_category::AgentCategoryStore>,
    /// Per-agent growth (pet-raising) store owned by Agents. Local development
    /// and contract tests use the bounded in-memory fallback; server
    /// deployments install the authoritative store through this state.
    pub(crate) agent_growth_store: Arc<dyn crate::AgentGrowthStore>,
    /// Expert catalog read model (expert agents, divisions, teams, personas).
    /// The in-memory store keeps local development and contract tests
    /// self-contained; the PostgreSQL-backed store is installed by the kernel
    /// bridge for server-authoritative deployments.
    pub(crate) expert_catalog_store: Arc<dyn crate::expert_catalog::ExpertCatalogStore>,
    /// Proactively refreshed whole-catalog snapshot the PostgreSQL store serves
    /// its unfiltered pages from. Installed by the kernel bridge; absent in
    /// local development, where the in-memory store is already authoritative.
    #[cfg(feature = "postgres-sync")]
    expert_catalog_refresher: Option<Arc<crate::expert_catalog::ExpertCatalogRefresher>>,
    /// Remote-transport device authority (DSH Host/Client device credentials).
    ///
    /// Devices are registered, listed, refreshed and revoked here, bound to the
    /// verified SDKWork IAM session that owns them. The authority keeps only
    /// token digests, but it lives in this process: every replica has its own
    /// view, so a device registered on one replica is unknown to the others
    /// until a shared store replaces the in-memory registry.
    pub(crate) remote_devices: Arc<Mutex<DeviceRegistry>>,
    /// Realtime WebSocket hub, presence registry and origin policy.
    ///
    /// Process-local by default; see [`crate::realtime`] for the multi-replica
    /// limitation this pass documents rather than solves.
    pub(crate) realtime: RealtimeRuntime,
}

#[derive(Clone)]
pub struct AgentTaskWorkerHandle {
    service: Arc<HttpService>,
}

impl AgentHttpState {
    pub fn new<R, A, P>(repository: R, audit_sink: A, policy_provider: P) -> Self
    where
        R: AgentRepository + TaskSchedulerRepository + Send + Sync + 'static,
        A: AgentAuditSink + Send + Sync + 'static,
        P: PolicyProvider + Send + Sync + 'static,
    {
        Self::with_turn_executor(
            repository,
            audit_sink,
            policy_provider,
            Arc::new(ContractTurnExecutor),
        )
    }

    pub fn with_turn_executor<R, A, P>(
        repository: R,
        audit_sink: A,
        policy_provider: P,
        turn_executor: Arc<dyn TurnExecutor>,
    ) -> Self
    where
        R: AgentRepository + TaskSchedulerRepository + Send + Sync + 'static,
        A: AgentAuditSink + Send + Sync + 'static,
        P: PolicyProvider + Send + Sync + 'static,
    {
        let service = AgentsService::new(
            DynAgentRepository::new(repository),
            DynAgentAuditSink::new(audit_sink),
            DynPolicyProvider::new(policy_provider),
        )
        .with_turn_executor(turn_executor);
        Self {
            service: Arc::new(service),
            model_configuration_runtime: Arc::new(AgentModelConfigurationRuntime::new()),
            provider_session_cwd_resolver: None,
            media_tool_invocation: None,
            agent_category_store: Arc::new(crate::agent_category::InMemoryAgentCategoryStore::new()),
            agent_growth_store: Arc::new(crate::InMemoryAgentGrowthStore::new()),
            expert_catalog_store: Arc::new(crate::expert_catalog::InMemoryExpertCatalogStore::new()),
            #[cfg(feature = "postgres-sync")]
            expert_catalog_refresher: None,
            remote_devices: Arc::new(Mutex::new(DeviceRegistry::new(RegistryLimits::default()))),
            realtime: RealtimeRuntime::default(),
        }
    }

    /// Installs the expert catalog read model.
    ///
    /// Called by the kernel bridge with the PostgreSQL-backed catalog; an
    /// unconfigured state keeps the in-memory catalog so local development and
    /// contract tests remain self-contained.
    pub fn with_expert_catalog_store(
        mut self,
        store: Arc<dyn crate::expert_catalog::ExpertCatalogStore>,
    ) -> Self {
        self.expert_catalog_store = store;
        self
    }

    /// Installs the snapshotted expert catalog read model.
    ///
    /// `store` answers unfiltered pages from `cache`, and `refresher` keeps that
    /// cache published. The cache is also published process-wide so the write
    /// paths that do not own the store (the tenant visibility policy) can mark
    /// it stale.
    #[cfg(feature = "postgres-sync")]
    pub fn with_expert_catalog_snapshot(
        mut self,
        store: Arc<dyn crate::expert_catalog::ExpertCatalogStore>,
        cache: crate::expert_catalog::ExpertCatalogCache,
        refresher: Arc<crate::expert_catalog::ExpertCatalogRefresher>,
    ) -> Self {
        crate::expert_catalog::install_expert_catalog_cache(cache);
        self.expert_catalog_store = store;
        self.expert_catalog_refresher = Some(refresher);
        self
    }

    /// Warm the expert catalog snapshot and start its refresh timer.
    ///
    /// Call once per process after the state is built: the warm fill publishes
    /// the whole catalog before the first request, and the timer keeps it fresh
    /// (`SDKWORK_AGENTS_EXPERT_CATALOG_REFRESH_SECONDS`, `0` disables it). Until
    /// the first fill lands the catalog reads keep using the page statement.
    ///
    /// Returns whether a snapshot was installed at all.
    #[cfg(feature = "postgres-sync")]
    pub async fn start_expert_catalog_refresher(&self) -> bool {
        match &self.expert_catalog_refresher {
            Some(refresher) => {
                refresher.start().await;
                true
            }
            None => false,
        }
    }

    /// Installs the managed agent category catalog store.
    ///
    /// Called by the kernel bridge with the PostgreSQL-backed catalog; an
    /// unconfigured state keeps the in-memory catalog so local development and
    /// contract tests remain self-contained.
    pub fn with_agent_category_store(
        mut self,
        store: Arc<dyn crate::agent_category::AgentCategoryStore>,
    ) -> Self {
        self.agent_category_store = store;
        self
    }

    /// Installs the per-agent growth store.
    pub fn with_agent_growth_store(
        mut self,
        store: Arc<dyn crate::AgentGrowthStore>,
    ) -> Self {
        self.agent_growth_store = store;
        self
    }

    /// Installs the remote-transport device authority.
    ///
    /// A deployment that must agree across replicas supplies a registry backed
    /// by shared storage; the default registry is process-local.
    pub fn with_remote_device_registry(mut self, registry: Arc<Mutex<DeviceRegistry>>) -> Self {
        self.remote_devices = registry;
        self
    }

    /// Installs the complete realtime runtime (hub, presence, origin policy).
    ///
    /// The default runtime is entirely in-memory and refuses every browser
    /// origin; a served deployment replaces it with its CORS-backed origin
    /// policy so browser clients can open the device socket.
    pub fn with_realtime_runtime(mut self, runtime: RealtimeRuntime) -> Self {
        self.realtime = runtime;
        self
    }

    /// Installs the realtime hub.
    pub fn with_realtime_hub(mut self, hub: RealtimeHub) -> Self {
        self.realtime = self.realtime.with_hub(hub);
        self
    }

    /// Installs the client-instance presence store.
    pub fn with_realtime_instance_store(mut self, store: Arc<dyn ClientInstanceStore>) -> Self {
        self.realtime = self.realtime.with_instance_store(store);
        self
    }

    /// Installs the browser-origin admission policy for the device surface.
    pub fn with_realtime_origin_policy(mut self, policy: Arc<dyn RealtimeOriginPolicy>) -> Self {
        self.realtime = self.realtime.with_origin_policy(policy);
        self
    }

    /// The realtime runtime served by this state.
    pub fn realtime_runtime(&self) -> &RealtimeRuntime {
        &self.realtime
    }

    /// The realtime hub served by this state.
    ///
    /// Composition roots and in-process producers publish through this handle;
    /// a turn opened over HTTP is mirrored automatically.
    pub fn realtime_hub(&self) -> &RealtimeHub {
        self.realtime.hub()
    }

    pub fn with_provider_session_cwd_resolver(
        mut self,
        resolver: Arc<dyn sdkwork_agents_runtime_facade::ProviderSessionProjectCwdResolver>,
    ) -> Self {
        self.provider_session_cwd_resolver = Some(resolver);
        self
    }

    /// Installs the turn department snapshot resolver on the shared service.
    /// Composition roots wire an IAM-backed resolver here; without it, new
    /// turns stay department-unattributed (the honest default).
    pub fn set_turn_department_resolver(
        &self,
        resolver: Option<Arc<dyn crate::ports::TurnDepartmentResolver>>,
    ) {
        self.service.set_turn_department_resolver(resolver);
    }

    pub fn with_model_configuration_providers(
        mut self,
        secret_provider: Box<dyn SecretProvider>,
        configuration_store: Box<dyn ScopedAgentConfigurationStore>,
    ) -> Self {
        self.model_configuration_runtime = Arc::new(
            AgentModelConfigurationRuntime::with_providers(secret_provider, configuration_store),
        );
        self
    }

    /// Attaches the media tool invocation pipeline (registry + tenant
    /// configuration + optional drive persistence).
    pub fn with_media_tool_invocation(
        mut self,
        invocation: crate::tool_invocation::MediaToolInvocationService,
    ) -> Self {
        self.media_tool_invocation = Some(Arc::new(invocation));
        self
    }

    /// Registers the per-turn toolkit configuration source (default MCP tools
    /// plus external MCP listing). Wired by the gateway bootstrap so chat
    /// agents get the built-in image/video/audio/music tool set by default.
    pub fn with_toolkit_config(self, toolkit_config: Option<Arc<dyn TurnToolkitConfig>>) -> Self {
        self.service.set_toolkit_config(toolkit_config);
        self
    }

    /// Registers the per-turn knowledge and memory grounding resolvers.
    /// Wired by the gateway bootstrap over the capability modules' generated
    /// SDKs; without them, slot-bound grounding is skipped with a warning.
    pub fn with_context_grounding(
        self,
        knowledge: Option<Arc<dyn crate::context_grounding::KnowledgeGroundingResolver>>,
        memory: Option<Arc<dyn crate::context_grounding::MemoryGroundingResolver>>,
    ) -> Self {
        self.service.set_context_grounding(knowledge, memory);
        self
    }

    pub fn session_facade(&self) -> Arc<dyn sdkwork_agents_runtime_facade::AgentsSessionFacade> {
        Arc::new(HttpAgentsSessionFacade::new(self.service.clone()))
    }

    pub fn task_worker_handle(&self) -> AgentTaskWorkerHandle {
        AgentTaskWorkerHandle {
            service: self.service.clone(),
        }
    }

    /// Verify the repository dependency used by the same HTTP service state.
    pub fn check_readiness(&self) -> KernelResult<()> {
        self.service.check_readiness()
    }

    pub fn spawn_turn_reconciliation_worker(&self) -> Option<tokio::task::JoinHandle<()>> {
        let interval_seconds = env_usize(ENV_TURN_RECONCILIATION_INTERVAL_SECONDS, 30, 0, 3600);
        if interval_seconds == 0 {
            return None;
        }
        let stale_after_seconds = env_usize(ENV_TURN_STALE_AFTER_SECONDS, 300, 30, 86_400);
        let batch_size = env_usize(ENV_TURN_RECONCILIATION_BATCH_SIZE, 100, 1, 200);
        let service = self.service.clone();
        let mut shutdown = turn_reconciliation_shutdown_sender().subscribe();
        Some(tokio::spawn(async move {
            let mut ticker =
                tokio::time::interval(std::time::Duration::from_secs(interval_seconds as u64));
            ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                tokio::select! {
                    biased;
                    _ = shutdown.changed() => {
                        if *shutdown.borrow() {
                            tracing::info!(
                                target: "sdkwork.agents.turn.reconciliation",
                                "turn reconciliation worker stopping on shutdown signal"
                            );
                            return;
                        }
                    }
                    _ = ticker.tick() => {}
                }
                let now = OffsetDateTime::now_utc();
                let stale_before = now - time::Duration::seconds(stale_after_seconds as i64);
                let occurred_at = format_utc_seconds(now);
                let stale_before = format_utc_seconds(stale_before);
                let turn_service = service.clone();
                let occurred_at_for_turns = occurred_at.clone();
                let result = tokio::task::spawn_blocking(move || {
                    turn_service.reconcile_stale_turns(
                        &stale_before,
                        &occurred_at_for_turns,
                        batch_size,
                    )
                })
                .await;
                match result {
                    Ok(Ok(summary))
                        if !summary.failed.is_empty() || summary.skipped_conflicts > 0 =>
                    {
                        tracing::info!(
                            target: "sdkwork.agents.turn.reconciliation",
                            examined = summary.examined,
                            failed = summary.failed.len(),
                            skipped_conflicts = summary.skipped_conflicts,
                            "turn reconciliation completed"
                        );
                    }
                    Ok(Ok(_)) => {}
                    Ok(Err(error)) => tracing::error!(
                        target: "sdkwork.agents.turn.reconciliation",
                        error = %error,
                        "turn reconciliation failed"
                    ),
                    Err(error) => tracing::error!(
                        target: "sdkwork.agents.turn.reconciliation",
                        error = %error,
                        "turn reconciliation worker join failed"
                    ),
                }
                // Execution-placement lifecycle sweep rides the same tick:
                // expire placements whose lease evidence lapsed (contract:
                // failed/expired placements require release or
                // reconciliation; kernel release arrives with the placement
                // port).
                let placement_service = service.clone();
                let placement_result = tokio::task::spawn_blocking(move || {
                    placement_service.reconcile_expired_execution_placements_across_tenants(
                        &occurred_at,
                        batch_size,
                    )
                })
                .await;
                match placement_result {
                    Ok(Ok(0)) => {}
                    Ok(Ok(reconciled)) => tracing::info!(
                        target: "sdkwork.agents.execution.placement",
                        reconciled,
                        "execution placement reconciliation completed"
                    ),
                    Ok(Err(error)) => tracing::error!(
                        target: "sdkwork.agents.execution.placement",
                        error = %error,
                        "execution placement reconciliation failed"
                    ),
                    Err(error) => tracing::error!(
                        target: "sdkwork.agents.execution.placement",
                        error = %error,
                        "execution placement reconciliation worker join failed"
                    ),
                }
            }
        }))
    }
}

/// Process-level stop signal for the detached turn reconciliation worker.
///
/// The worker is spawned by composition roots that do not thread a shutdown
/// channel down to this module, so the signal is process-scoped: the HTTP
/// entrypoint calls [`signal_turn_reconciliation_shutdown`] when graceful
/// draining begins, and the worker stops scheduling reconciliation rounds
/// instead of competing with in-flight turns for blocking threads.
static TURN_RECONCILIATION_SHUTDOWN: OnceLock<tokio::sync::watch::Sender<bool>> = OnceLock::new();

fn turn_reconciliation_shutdown_sender() -> tokio::sync::watch::Sender<bool> {
    TURN_RECONCILIATION_SHUTDOWN
        .get_or_init(|| tokio::sync::watch::channel(false).0)
        .clone()
}

/// Signals the turn reconciliation worker to stop after its current round.
pub fn signal_turn_reconciliation_shutdown() {
    let _ = turn_reconciliation_shutdown_sender().send(true);
}

impl AgentTaskWorkerHandle {
    pub fn check_readiness(&self) -> KernelResult<()> {
        self.service.check_readiness()
    }

    pub async fn materialize_due_tasks(
        &self,
        request: MaterializeDueTasksRequest,
    ) -> KernelResult<Vec<crate::AgentTaskRunRecord>> {
        self.run(move |service| service.materialize_scheduled_task_runs(&request))
            .await
    }

    pub async fn claim_task_runs(
        &self,
        request: ClaimTaskRunsRequest,
    ) -> KernelResult<Vec<TaskRunClaim>> {
        self.run(move |service| service.claim_scheduled_task_runs(&request))
            .await
    }

    pub async fn heartbeat_task_run(
        &self,
        lease: TaskRunLease,
        heartbeat_at: String,
        lease_seconds: u32,
    ) -> KernelResult<crate::AgentTaskRunRecord> {
        self.run(move |service| {
            service.heartbeat_scheduled_task_run(&lease, &heartbeat_at, lease_seconds)
        })
        .await
    }

    pub async fn recover_expired_task_run_leases(
        &self,
        now: String,
        limit: usize,
    ) -> KernelResult<u64> {
        self.run(move |service| service.recover_expired_scheduled_task_run_leases(&now, limit))
            .await
    }

    pub async fn recover_timed_out_task_runs(
        &self,
        now: String,
        limit: usize,
    ) -> KernelResult<u64> {
        self.run(move |service| service.recover_timed_out_scheduled_task_runs(&now, limit))
            .await
    }

    /// Runs one transactional-outbox dispatch round (webhook delivery with
    /// bounded retries plus agent-call recovery). Called periodically by the
    /// task worker; safe to run on several replicas concurrently because
    /// claiming is `FOR UPDATE SKIP LOCKED` + lease based.
    pub async fn dispatch_outbox_events(
        &self,
        worker_id: String,
    ) -> KernelResult<crate::OutboxDispatchSummary> {
        self.run(move |service| crate::dispatch_pending_outbox_events(service, &worker_id))
            .await
    }

    pub async fn scheduler_metrics_snapshot(
        &self,
        now: String,
    ) -> KernelResult<crate::TaskSchedulerMetricsSnapshot> {
        self.run(move |service| service.scheduled_task_metrics_snapshot(&now))
            .await
    }

    pub async fn reconcile_task_runs(
        &self,
        updated_before: String,
        occurred_at: String,
        limit: usize,
    ) -> KernelResult<crate::TaskRunReconciliationResult> {
        self.run(move |service| {
            service.reconcile_scheduled_task_runs(&updated_before, &occurred_at, limit)
        })
        .await
    }

    pub async fn reconcile_expired_execution_placements(
        &self,
        now: String,
        limit: usize,
    ) -> KernelResult<usize> {
        self.run(move |service| {
            service.reconcile_expired_execution_placements_across_tenants(&now, limit)
        })
        .await
    }

    pub async fn execute_task_run_claim(
        &self,
        claim: TaskRunClaim,
        requested_by: PolicySubject,
        requested_at: String,
    ) -> KernelResult<crate::AgentTaskRunRecord> {
        self.run(move |service| {
            service.execute_scheduled_task_run_claim(&claim, requested_by, requested_at)
        })
        .await
    }

    async fn run<T>(
        &self,
        action: impl FnOnce(&HttpService) -> KernelResult<T> + Send + 'static,
    ) -> KernelResult<T>
    where
        T: Send + 'static,
    {
        let service = self.service.clone();
        tokio::task::spawn_blocking(move || action(service.as_ref()))
            .await
            .map_err(|error| KernelError::Internal {
                message: format!("task worker operation join failed: {error}"),
            })?
    }
}

pub(crate) struct HttpAgentsSessionFacade {
    pub(crate) service: Arc<HttpService>,
    provider_session_history_reconciliation: bool,
}

struct EnsureRuntimeBindingRequest<'a> {
    tenant_id: u64,
    organization_id: u64,
    owner_user_id: u64,
    agent_id: &'a str,
    session_id: &'a str,
    descriptor: Option<&'a sdkwork_agents_runtime_facade::AgentsSessionRuntimeBindingDescriptor>,
    subject: sdkwork_agent_kernel::PolicySubject,
    requested_at: &'a str,
}

impl HttpAgentsSessionFacade {
    pub(crate) fn new(service: Arc<HttpService>) -> Self {
        Self {
            service,
            provider_session_history_reconciliation: false,
        }
    }

    pub(crate) fn for_provider_session_history_reconciliation(service: Arc<HttpService>) -> Self {
        Self {
            service,
            provider_session_history_reconciliation: true,
        }
    }

    /// Ensures the RIG simple-agent runtime binding for a session that the
    /// client did not explicitly bind: creates the agent's RIG provider
    /// binding on demand, then binds the session to the RIG engine
    /// (`binding.rig` / `provider.rig-rust`, model `rig.default-chat`).
    fn ensure_default_rig_runtime_binding(
        &self,
        request: EnsureRuntimeBindingRequest<'_>,
    ) -> sdkwork_agents_runtime_facade::RuntimeFacadeResult<()> {
        const RIG_BINDING_ID: &str = "binding.rig";
        const RIG_PROVIDER_ID: &str = "provider.rig-rust";
        const RIG_MODEL_ID: &str = "rig.default-chat";

        let binding_missing = match self.service.get_provider_binding(
            request.tenant_id,
            request.agent_id,
            RIG_BINDING_ID,
            request.subject.clone(),
        ) {
            Ok(_) => false,
            Err(error)
                if error.detail_value("sdkwork.not_found") == Some("true")
                    && error.message() == "provider binding not found" =>
            {
                true
            }
            Err(error) => {
                return Err(sdkwork_agents_runtime_facade::RuntimeFacadeError::Handler(
                    error.to_string(),
                ));
            }
        };
        if binding_missing {
            self.service
                .add_provider_binding(crate::application::AgentProviderBindingCommand {
                    tenant_id: request.tenant_id,
                    agent_id: request.agent_id.to_string(),
                    binding_id: RIG_BINDING_ID.to_string(),
                    provider_id: RIG_PROVIDER_ID.to_string(),
                    implementation_kind: crate::domain::AgentImplementationKind::TypedLocalProvider,
                    configuration_profile_id: "profile.rig.local".to_string(),
                    capabilities: vec!["model.chat".to_string()],
                    make_default: true,
                    requested_by: request.subject.clone(),
                    requested_at: request.requested_at.to_string(),
                })
                .map_err(|error| {
                    sdkwork_agents_runtime_facade::RuntimeFacadeError::Handler(error.to_string())
                })?;
        }
        let default_descriptor =
            sdkwork_agents_runtime_facade::AgentsSessionRuntimeBindingDescriptor {
                runtime_binding_id: format!("runtime_binding.rig.{}", request.session_id),
                runtime_location_id: None,
                host_mode: "local".to_string(),
                transport_kind: "rig".to_string(),
                provider_binding_id: RIG_BINDING_ID.to_string(),
                model_id: RIG_MODEL_ID.to_string(),
                provider_id: RIG_PROVIDER_ID.to_string(),
                provider_session_id: None,
                provider_session_tree_id: None,
                provider_parent_session_id: None,
                provider_forked_from_session_id: None,
                provider_directory: None,
            };
        self.ensure_runtime_binding(EnsureRuntimeBindingRequest {
            tenant_id: request.tenant_id,
            organization_id: request.organization_id,
            owner_user_id: request.owner_user_id,
            agent_id: request.agent_id,
            session_id: request.session_id,
            descriptor: Some(&default_descriptor),
            subject: request.subject,
            requested_at: request.requested_at,
        })
    }

    fn ensure_runtime_binding(
        &self,
        request: EnsureRuntimeBindingRequest<'_>,
    ) -> sdkwork_agents_runtime_facade::RuntimeFacadeResult<()> {
        let EnsureRuntimeBindingRequest {
            tenant_id,
            organization_id,
            owner_user_id,
            agent_id,
            session_id,
            descriptor,
            subject,
            requested_at,
        } = request;
        let Some(descriptor) = descriptor else {
            // Default to the RIG simple-agent engine: the default chat agent
            // binds the kernel `ModelProvider` SPI (`binding.rig` /
            // `provider.rig-rust`) so turns execute through the RIG (rig-core)
            // simple agent instead of the cloudrouter account pool.
            return self.ensure_default_rig_runtime_binding(EnsureRuntimeBindingRequest {
                tenant_id,
                organization_id,
                owner_user_id,
                agent_id,
                session_id,
                descriptor: None,
                subject,
                requested_at,
            });
        };
        let existing = self
            .service
            .get_session_runtime_binding(GetSessionRuntimeBindingCommand {
                tenant_id,
                organization_id,
                path_agent_id: agent_id.to_string(),
                session_id: session_id.to_string(),
                runtime_binding_id: descriptor.runtime_binding_id.clone(),
                owner_scope: Some(owner_user_id),
                requested_by: subject.clone(),
            });
        match existing {
            Ok(existing) => {
                if !runtime_binding_identity_matches_descriptor(&existing, descriptor) {
                    return Err(
                        sdkwork_agents_runtime_facade::RuntimeFacadeError::InvalidInput(
                            "runtime binding descriptor conflicts with the current session binding"
                                .into(),
                        ),
                    );
                }
                self.reconcile_runtime_binding_provider_directory(
                    existing,
                    descriptor,
                    owner_user_id,
                    agent_id,
                    subject,
                    requested_at,
                )?;
                return Ok(());
            }
            Err(error)
                if error.detail_value("sdkwork.not_found") == Some("true")
                    && error.message() == "session runtime binding not found" =>
            {
                // No runtime binding yet: fall through to create it.
            }
            Err(error) => {
                return Err(sdkwork_agents_runtime_facade::RuntimeFacadeError::Handler(
                    error.to_string(),
                ));
            }
        }

        let command = crate::application::CreateSessionRuntimeBindingCommand {
            tenant_id,
            organization_id,
            path_agent_id: agent_id.to_string(),
            session_id: session_id.to_string(),
            runtime_binding_id: Some(descriptor.runtime_binding_id.clone()),
            runtime_location_id: descriptor.runtime_location_id.clone(),
            host_mode: descriptor.host_mode.clone(),
            transport_kind: descriptor.transport_kind.clone(),
            provider_binding_id: descriptor.provider_binding_id.clone(),
            model_id: descriptor.model_id.clone(),
            provider_id: descriptor.provider_id.clone(),
            provider_session_id: descriptor.provider_session_id.clone(),
            provider_session_tree_id: descriptor.provider_session_tree_id.clone(),
            provider_parent_session_id: descriptor.provider_parent_session_id.clone(),
            provider_forked_from_session_id: descriptor.provider_forked_from_session_id.clone(),
            provider_directory: descriptor.provider_directory.clone(),
            owner_scope: Some(owner_user_id),
            requested_by: subject.clone(),
            requested_at: requested_at.to_string(),
        };
        let creation_result = if self.provider_session_history_reconciliation {
            self.service
                .reconcile_provider_session_history_runtime_binding(command)
        } else {
            self.service.create_session_runtime_binding(command)
        };
        match creation_result {
            Ok(_) => {}
            Err(error)
                if self.provider_session_history_reconciliation
                    && error.kind() == sdkwork_agent_kernel::KernelErrorKind::Conflict =>
            {
                let existing = self
                    .service
                    .get_session_runtime_binding(GetSessionRuntimeBindingCommand {
                        tenant_id,
                        organization_id,
                        path_agent_id: agent_id.to_string(),
                        session_id: session_id.to_string(),
                        runtime_binding_id: descriptor.runtime_binding_id.clone(),
                        owner_scope: Some(owner_user_id),
                        requested_by: subject.clone(),
                    })
                    .map_err(|read_error| {
                        sdkwork_agents_runtime_facade::RuntimeFacadeError::Handler(
                            read_error.to_string(),
                        )
                    })?;
                if !runtime_binding_identity_matches_descriptor(&existing, descriptor) {
                    return Err(
                        sdkwork_agents_runtime_facade::RuntimeFacadeError::InvalidInput(
                            "concurrent provider Session runtime binding conflicts with the requested descriptor"
                                .into(),
                        ),
                    );
                }
                self.reconcile_runtime_binding_provider_directory(
                    existing,
                    descriptor,
                    owner_user_id,
                    agent_id,
                    subject,
                    requested_at,
                )?;
            }
            Err(error) => {
                return Err(sdkwork_agents_runtime_facade::RuntimeFacadeError::Handler(
                    error.to_string(),
                ));
            }
        }
        Ok(())
    }

    fn reconcile_runtime_binding_provider_directory(
        &self,
        existing: AgentSessionRuntimeBindingRecord,
        descriptor: &sdkwork_agents_runtime_facade::AgentsSessionRuntimeBindingDescriptor,
        owner_user_id: u64,
        agent_id: &str,
        subject: sdkwork_agent_kernel::PolicySubject,
        requested_at: &str,
    ) -> sdkwork_agents_runtime_facade::RuntimeFacadeResult<()> {
        let Some(provider_directory) = descriptor.provider_directory.clone() else {
            return Ok(());
        };
        if !self.provider_session_history_reconciliation {
            if !runtime_binding_directory_matches_descriptor(&existing, descriptor) {
                return Err(
                    sdkwork_agents_runtime_facade::RuntimeFacadeError::InvalidInput(
                        "runtime binding provider directory conflicts with the current session binding"
                            .into(),
                    ),
                );
            }
            return Ok(());
        }
        let mut current = existing;
        for attempt in 0..2 {
            match self
                .service
                .reconcile_provider_session_history_runtime_binding_directory(
                    crate::application::ReconcileProviderSessionRuntimeBindingDirectoryCommand {
                        tenant_id: current.tenant_id,
                        organization_id: current.organization_id,
                        path_agent_id: agent_id.to_string(),
                        session_id: current.session_id.clone(),
                        runtime_binding_id: current.runtime_binding_id.clone(),
                        expected_version: current.version,
                        provider_directory: provider_directory.clone(),
                        owner_scope: Some(owner_user_id),
                        requested_by: subject.clone(),
                        requested_at: requested_at.to_string(),
                    },
                ) {
                Ok(_) => return Ok(()),
                Err(error)
                    if attempt == 0
                        && error.kind() == sdkwork_agent_kernel::KernelErrorKind::Conflict =>
                {
                    current = self
                        .service
                        .get_session_runtime_binding(GetSessionRuntimeBindingCommand {
                            tenant_id: current.tenant_id,
                            organization_id: current.organization_id,
                            path_agent_id: agent_id.to_string(),
                            session_id: current.session_id.clone(),
                            runtime_binding_id: current.runtime_binding_id.clone(),
                            owner_scope: Some(owner_user_id),
                            requested_by: subject.clone(),
                        })
                        .map_err(|read_error| {
                            sdkwork_agents_runtime_facade::RuntimeFacadeError::Handler(
                                read_error.to_string(),
                            )
                        })?;
                    if !runtime_binding_identity_matches_descriptor(&current, descriptor) {
                        return Err(
                            sdkwork_agents_runtime_facade::RuntimeFacadeError::InvalidInput(
                                "concurrent provider Session runtime binding conflicts with the requested descriptor"
                                    .into(),
                            ),
                        );
                    }
                    if runtime_binding_directory_matches_descriptor(&current, descriptor) {
                        return Ok(());
                    }
                }
                Err(error) => {
                    return Err(sdkwork_agents_runtime_facade::RuntimeFacadeError::Handler(
                        error.to_string(),
                    ));
                }
            }
        }
        Err(sdkwork_agents_runtime_facade::RuntimeFacadeError::Handler(
            "provider Session runtime binding directory reconciliation exhausted its retry"
                .to_string(),
        ))
    }
}

fn runtime_binding_identity_matches_descriptor(
    record: &AgentSessionRuntimeBindingRecord,
    descriptor: &sdkwork_agents_runtime_facade::AgentsSessionRuntimeBindingDescriptor,
) -> bool {
    record.status == AgentSessionRuntimeBindingStatus::Active
        && record.is_current
        && record.runtime_binding_id == descriptor.runtime_binding_id
        && record.runtime_location_id == descriptor.runtime_location_id
        && record.host_mode == descriptor.host_mode
        && record.transport_kind == descriptor.transport_kind
        && record.provider_binding_id == descriptor.provider_binding_id
        && record.model_id == descriptor.model_id
        && record.provider_id == descriptor.provider_id
        && record.provider_session_id == descriptor.provider_session_id
        && record.provider_session_tree_id == descriptor.provider_session_tree_id
        && record.provider_parent_session_id == descriptor.provider_parent_session_id
        && record.provider_forked_from_session_id == descriptor.provider_forked_from_session_id
}

fn runtime_binding_directory_matches_descriptor(
    record: &AgentSessionRuntimeBindingRecord,
    descriptor: &sdkwork_agents_runtime_facade::AgentsSessionRuntimeBindingDescriptor,
) -> bool {
    descriptor
        .provider_directory
        .as_ref()
        .is_none_or(|directory| {
            record.provider_title == directory.title
                && record.provider_title_source == directory.title_source
                && record.provider_preview == directory.preview
                && record.provider_created_at == directory.created_at
                && record.provider_updated_at == directory.updated_at
                && record.provider_recency_at == directory.recency_at
                && record.provider_pinned == directory.pinned
                && record.provider_archived == directory.archived
                && record.provider_visible == directory.visible
                && record.provider_sort_key
                    == (!directory.sort_key.trim().is_empty()).then(|| directory.sort_key.clone())
                && record.provider_source == directory.source
        })
}

#[cfg(test)]
fn runtime_binding_matches_descriptor(
    record: &AgentSessionRuntimeBindingRecord,
    descriptor: &sdkwork_agents_runtime_facade::AgentsSessionRuntimeBindingDescriptor,
) -> bool {
    runtime_binding_identity_matches_descriptor(record, descriptor)
        && runtime_binding_directory_matches_descriptor(record, descriptor)
}

fn map_facade_session_kind(
    kind: sdkwork_agents_runtime_facade::AgentsSessionKind,
) -> AgentSessionKind {
    match kind {
        sdkwork_agents_runtime_facade::AgentsSessionKind::Assistant => AgentSessionKind::Assistant,
        sdkwork_agents_runtime_facade::AgentsSessionKind::Coding => AgentSessionKind::Coding,
        sdkwork_agents_runtime_facade::AgentsSessionKind::Automation => {
            AgentSessionKind::Automation
        }
        sdkwork_agents_runtime_facade::AgentsSessionKind::ImDispatch => {
            AgentSessionKind::ImDispatch
        }
    }
}

fn map_facade_entry_surface(
    surface: sdkwork_agents_runtime_facade::AgentsSessionEntrySurface,
) -> AgentSessionEntrySurface {
    match surface {
        sdkwork_agents_runtime_facade::AgentsSessionEntrySurface::Pc => {
            AgentSessionEntrySurface::Pc
        }
        sdkwork_agents_runtime_facade::AgentsSessionEntrySurface::H5 => {
            AgentSessionEntrySurface::H5
        }
        sdkwork_agents_runtime_facade::AgentsSessionEntrySurface::Flutter => {
            AgentSessionEntrySurface::Flutter
        }
        sdkwork_agents_runtime_facade::AgentsSessionEntrySurface::MiniProgram => {
            AgentSessionEntrySurface::MiniProgram
        }
        sdkwork_agents_runtime_facade::AgentsSessionEntrySurface::Api => {
            AgentSessionEntrySurface::Api
        }
        sdkwork_agents_runtime_facade::AgentsSessionEntrySurface::ImDispatch => {
            AgentSessionEntrySurface::ImDispatch
        }
        sdkwork_agents_runtime_facade::AgentsSessionEntrySurface::Automation => {
            AgentSessionEntrySurface::Automation
        }
    }
}

impl sdkwork_agents_runtime_facade::AgentsSessionFacade for HttpAgentsSessionFacade {
    fn resolve_or_create_session(
        &self,
        request: sdkwork_agents_runtime_facade::ResolveAgentsSessionRequest,
    ) -> sdkwork_agents_runtime_facade::RuntimeFacadeResult<
        sdkwork_agents_runtime_facade::ResolvedAgentsSession,
    > {
        sdkwork_agents_runtime_facade::validate_resolve_agents_session_request(&request)?;
        let subject = facade_policy_subject(
            request.tenant_id,
            &request.actor.subject_id,
            &request.actor.roles,
        );
        match self.service.get_session(GetSessionCommand {
            tenant_id: request.tenant_id,
            organization_id: request.organization_id,
            path_agent_id: request.agent_id.clone(),
            session_id: request.session_id.clone(),
            owner_scope: Some(request.owner_user_id),
            requested_by: subject.clone(),
        }) {
            Ok(mut existing) => {
                if existing.organization_id != request.organization_id {
                    return Err(
                        sdkwork_agents_runtime_facade::RuntimeFacadeError::InvalidInput(
                            "session organization mismatch".into(),
                        ),
                    );
                }
                if existing
                    .idempotency_key
                    .as_deref()
                    .is_some_and(|value| value != request.idempotency_key)
                    || existing
                        .payload_hash
                        .as_deref()
                        .is_some_and(|value| value != request.payload_hash)
                {
                    return Err(
                        sdkwork_agents_runtime_facade::RuntimeFacadeError::InvalidInput(
                            "session resolution idempotency payload conflicts with the existing session"
                                .into(),
                        ),
                    );
                }
                if self.provider_session_history_reconciliation
                    && existing.title.as_deref() != Some(request.title.as_str())
                {
                    existing = match self
                        .service
                        .reconcile_provider_session_history_session_title(UpdateSessionCommand {
                            tenant_id: request.tenant_id,
                            organization_id: request.organization_id,
                            path_agent_id: request.agent_id.clone(),
                            session_id: request.session_id.clone(),
                            title: Some(request.title.clone()),
                            project_id: None,
                            expected_version: Some(existing.version),
                            owner_scope: Some(request.owner_user_id),
                            requested_by: subject.clone(),
                            requested_at: request.requested_at.clone(),
                        }) {
                        Ok(updated) => updated,
                        Err(error)
                            if error.kind() == sdkwork_agent_kernel::KernelErrorKind::Conflict =>
                        {
                            return self.resolve_or_create_session(request);
                        }
                        Err(error) => {
                            return Err(
                                sdkwork_agents_runtime_facade::RuntimeFacadeError::Handler(
                                    error.to_string(),
                                ),
                            );
                        }
                    };
                }
                self.ensure_runtime_binding(EnsureRuntimeBindingRequest {
                    tenant_id: request.tenant_id,
                    organization_id: request.organization_id,
                    owner_user_id: request.owner_user_id,
                    agent_id: &request.agent_id,
                    session_id: &request.session_id,
                    descriptor: request.runtime_binding.as_ref(),
                    subject,
                    requested_at: &request.requested_at,
                })?;
                return Ok(sdkwork_agents_runtime_facade::ResolvedAgentsSession {
                    session_id: existing.session_id,
                    created: false,
                    version: existing.version,
                });
            }
            Err(error)
                if error.detail_value("sdkwork.not_found") == Some("true")
                    && error.message() == "session not found" =>
            {
                // Session does not exist yet: fall through to create it.
            }
            Err(error) => {
                return Err(sdkwork_agents_runtime_facade::RuntimeFacadeError::Handler(
                    error.to_string(),
                ));
            }
        }
        let command = CreateSessionCommand {
            tenant_id: request.tenant_id,
            organization_id: request.organization_id,
            agent_id: request.agent_id.clone(),
            owner_user_id: request.owner_user_id,
            session_id: request.session_id.clone(),
            project_id: request.project_id.clone(),
            session_kind: map_facade_session_kind(request.session_kind),
            entry_surface: map_facade_entry_surface(request.entry_surface),
            source_module: request.source_module.clone(),
            source_context_kind: request.source_context_kind.clone(),
            source_context_id: request.source_context_id.clone(),
            parent_session_id: request.parent_session_id.clone(),
            forked_from_turn_id: request.forked_from_turn_id.clone(),
            title: Some(request.title.clone()),
            idempotency_key: Some(request.idempotency_key.clone()),
            payload_hash: Some(request.payload_hash.clone()),
            requested_by: subject.clone(),
            requested_at: request.requested_at.clone(),
        };
        let creation_result = if self.provider_session_history_reconciliation {
            self.service
                .reconcile_provider_session_history_session(command)
        } else {
            self.service.create_session(command)
        };
        let created = match creation_result {
            Ok(created) => created,
            Err(error)
                if self.provider_session_history_reconciliation
                    && error.kind() == sdkwork_agent_kernel::KernelErrorKind::Conflict =>
            {
                return self.resolve_or_create_session(request);
            }
            Err(error) => {
                return Err(sdkwork_agents_runtime_facade::RuntimeFacadeError::Handler(
                    error.to_string(),
                ));
            }
        };
        if let Err(binding_error) = self.ensure_runtime_binding(EnsureRuntimeBindingRequest {
            tenant_id: request.tenant_id,
            organization_id: request.organization_id,
            owner_user_id: request.owner_user_id,
            agent_id: &request.agent_id,
            session_id: &created.session_id,
            descriptor: request.runtime_binding.as_ref(),
            subject: subject.clone(),
            requested_at: &request.requested_at,
        }) {
            // A Session created without its canonical runtime binding can
            // never be synchronized or read meaningfully; it would linger as
            // a permanently empty conversation. Best-effort close and archive
            // the just-created Session, then surface the binding failure.
            let close_result = self.service.close_session(CloseSessionCommand {
                tenant_id: request.tenant_id,
                organization_id: request.organization_id,
                path_agent_id: request.agent_id.clone(),
                session_id: created.session_id.clone(),
                expected_version: Some(created.version),
                owner_scope: Some(request.owner_user_id),
                requested_by: subject.clone(),
                requested_at: request.requested_at.clone(),
            });
            if let Ok(closed) = close_result {
                let _ = self.service.archive_session(ArchiveSessionCommand {
                    tenant_id: request.tenant_id,
                    organization_id: request.organization_id,
                    path_agent_id: request.agent_id.clone(),
                    session_id: created.session_id.clone(),
                    expected_version: Some(closed.version),
                    owner_scope: Some(request.owner_user_id),
                    requested_by: subject.clone(),
                    requested_at: request.requested_at.clone(),
                });
            }
            return Err(binding_error);
        }
        Ok(sdkwork_agents_runtime_facade::ResolvedAgentsSession {
            session_id: created.session_id,
            created: true,
            version: created.version,
        })
    }

    fn complete_turn(
        &self,
        request: sdkwork_agents_runtime_facade::CompleteAgentsTurnRequest,
    ) -> sdkwork_agents_runtime_facade::RuntimeFacadeResult<
        sdkwork_agents_runtime_facade::CompletedAgentsTurn,
    > {
        sdkwork_agents_runtime_facade::validate_session_actor(&request.actor)?;
        let subject = facade_policy_subject(
            request.tenant_id,
            &request.actor.subject_id,
            &request.actor.roles,
        );
        let payload_hash = sdkwork_utils_rust::sha256_hash(request.content.as_bytes());
        let result = self
            .service
            .execute_turn(CreateTurnCommand {
                tenant_id: request.tenant_id,
                organization_id: request.organization_id,
                agent_id: request.agent_id,
                session_id: request.session_id,
                turn_id: None,
                content: request.content,
                content_type: request.content_type,
                turn_mode: crate::agent_turn::AgentTurnMode::Interactive,
                runtime_binding_id: None,
                requested_model_id: None,
                access_mode_id: None,
                idempotency_key: request.idempotency_key.clone(),
                payload_hash,
                client_request_id: Some(request.client_request_id),
                drive_refs: Vec::new(),
                owner_scope: Some(request.owner_user_id),
                requested_by: subject,
                requested_at: request.requested_at,
                prefer_stream: false,
                system_prompt: None,
                auth_token: None,
                access_token: None,
                wire_protocol: None,
                execution_route: None,
            })
            .map_err(|error| {
                sdkwork_agents_runtime_facade::RuntimeFacadeError::Handler(error.to_string())
            })?;
        let turn_id = result
            .user_input_item
            .turn_id
            .clone()
            .or(result.assistant_output_item.turn_id.clone())
            .ok_or_else(|| {
                sdkwork_agents_runtime_facade::RuntimeFacadeError::Handler(
                    "completed Agents turn did not return turnId".into(),
                )
            })?;
        let response_content = result.assistant_output_item.content.ok_or_else(|| {
            sdkwork_agents_runtime_facade::RuntimeFacadeError::Handler(
                "completed Agents turn returned no assistant content".into(),
            )
        })?;
        Ok(sdkwork_agents_runtime_facade::CompletedAgentsTurn {
            session_id: result.session.session_id,
            turn_id,
            request_item_id: result.user_input_item.item_id,
            response_item_id: result.assistant_output_item.item_id,
            response_content,
        })
    }

    fn get_turn_by_idempotency(
        &self,
        request: sdkwork_agents_runtime_facade::GetAgentsTurnByIdempotencyRequest,
    ) -> sdkwork_agents_runtime_facade::RuntimeFacadeResult<
        Option<sdkwork_agents_runtime_facade::AgentsTurnSnapshot>,
    > {
        sdkwork_agents_runtime_facade::validate_session_actor(&request.actor)?;
        let subject = facade_policy_subject(
            request.tenant_id,
            &request.actor.subject_id,
            &request.actor.roles,
        );
        let Some(turn) = self
            .service
            .get_turn_by_idempotency(GetTurnByIdempotencyCommand {
                tenant_id: request.tenant_id,
                organization_id: request.organization_id,
                path_agent_id: request.agent_id.clone(),
                session_id: request.session_id.clone(),
                owner_user_id: request.owner_user_id,
                idempotency_key: request.idempotency_key,
                requested_by: subject.clone(),
            })
            .map_err(|error| {
                sdkwork_agents_runtime_facade::RuntimeFacadeError::Handler(error.to_string())
            })?
        else {
            return Ok(None);
        };
        let response_content = match turn.response_item_id.as_deref() {
            Some(item_id) if turn.status == crate::AgentTurnStatus::Completed => {
                self.service
                    .get_session_item(GetSessionItemCommand {
                        tenant_id: request.tenant_id,
                        organization_id: request.organization_id,
                        path_agent_id: request.agent_id,
                        session_id: request.session_id,
                        item_id: item_id.to_owned(),
                        owner_scope: Some(request.owner_user_id),
                        requested_by: subject,
                    })
                    .map_err(|error| {
                        sdkwork_agents_runtime_facade::RuntimeFacadeError::Handler(
                            error.to_string(),
                        )
                    })?
                    .content
            }
            _ => None,
        };
        let status = match turn.status {
            crate::AgentTurnStatus::Requested => {
                sdkwork_agents_runtime_facade::AgentsTurnStatus::Requested
            }
            crate::AgentTurnStatus::Running => {
                sdkwork_agents_runtime_facade::AgentsTurnStatus::Running
            }
            crate::AgentTurnStatus::Completed => {
                sdkwork_agents_runtime_facade::AgentsTurnStatus::Completed
            }
            crate::AgentTurnStatus::Failed => {
                sdkwork_agents_runtime_facade::AgentsTurnStatus::Failed
            }
            crate::AgentTurnStatus::Cancelled => {
                sdkwork_agents_runtime_facade::AgentsTurnStatus::Cancelled
            }
        };
        Ok(Some(sdkwork_agents_runtime_facade::AgentsTurnSnapshot {
            session_id: turn.session_id,
            turn_id: turn.turn_id,
            status,
            request_item_id: turn.request_item_id,
            response_item_id: turn.response_item_id,
            response_content,
            error_code: turn.error_code,
        }))
    }
}

fn facade_policy_subject(
    tenant_id: u64,
    subject_id: &str,
    roles: &[String],
) -> sdkwork_agent_kernel::PolicySubject {
    roles.iter().fold(
        sdkwork_agent_kernel::PolicySubject::new(subject_id, tenant_id.to_string()),
        |subject, role| subject.with_role(role.clone()),
    )
}

// ---------------------------------------------------------------------------
// Remote-transport device authority (DSH Host/Client device credentials)
// ---------------------------------------------------------------------------
//
// A DSH tunnel authenticates with a device identity and its access/refresh
// token pair, not with a user session. `ds-harness-remote` therefore registers
// the device once through the embedding application's verified SDKWork IAM
// dual-token session, and rotates the device pair afterwards without IAM.
//
// These are the plugin's root paths, not the `/app/v3/api` surface, so their
// bodies use the plugin's DSH envelope — a bare token pair on success and
// `{ "error": { code, message, retryable } }` on failure — never the SDKWork
// `SdkWorkApiResponse` envelope. The authority never receives a tenant or user
// from the request: the principal comes from the verified session alone.

/// Body of `POST /app/v3/api/ai/devices/register`.
#[derive(Deserialize)]
struct RemoteRegisterDeviceRequest {
    /// Descriptor format version; only version 1 exists today.
    #[serde(default)]
    v: Option<u32>,
    device: DeviceDescriptor,
}

/// Body of `POST /app/v3/api/ai/devices/refresh`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RemoteRefreshDeviceRequest {
    device_id: String,
    refresh_token: String,
}

/// One device as `GET /app/v3/api/ai/devices` reports it.
///
/// The identity key is deliberately absent: listing devices must not publish
/// the end-to-end handshake key of every device on the account.
///
/// `online` is derived at read time from the realtime client-instance TTL; it is
/// not a stored flag, so it cannot claim liveness no heartbeat proved. The
/// version fields are the descriptor's optional discovery metadata and stay
/// absent when the plugin never reported them.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RemoteDeviceSummary {
    device_id: String,
    role: sdkwork_agents_remote_transport::DeviceRole,
    name: String,
    platform: String,
    membership_id: String,
    online: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    last_seen_at: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    client_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    harness_version: Option<String>,
}

/// One device as `GET /app/v3/api/ai/devices/{deviceId}` reports it.
///
/// Same shape as [`RemoteDeviceSummary`] plus `identityKey`: the detail read is
/// what a DSH Client uses to pin the Host identity before opening a tunnel, so
/// it is caller-scoped and never lists another principal's device.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RemoteDeviceDetail {
    device_id: String,
    role: sdkwork_agents_remote_transport::DeviceRole,
    name: String,
    platform: String,
    membership_id: String,
    identity_key: String,
    online: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    last_seen_at: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    client_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    harness_version: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RemoteDeviceListResponse {
    items: Vec<RemoteDeviceSummary>,
    next_cursor: Option<String>,
}

#[derive(Serialize)]
struct RemoteDeviceRevokedResponse {
    status: &'static str,
}

/// The DSH error envelope (`{ error: { code, message, retryable } }`).
pub(crate) fn dsh_error_response(
    status: StatusCode,
    code: &'static str,
    message: impl Into<String>,
    retryable: bool,
) -> Response {
    (
        status,
        Json(json!({
            "error": {
                "code": code,
                "message": message.into(),
                "retryable": retryable,
            }
        })),
    )
        .into_response()
}

fn remote_invalid_message(message: impl Into<String>) -> Response {
    dsh_error_response(StatusCode::BAD_REQUEST, "INVALID_MESSAGE", message, false)
}

fn remote_auth_invalid() -> Response {
    dsh_error_response(
        StatusCode::UNAUTHORIZED,
        "AUTH_INVALID",
        "a verified SDKWork IAM dual-token session is required",
        false,
    )
}

/// The caller-scoped "absent" answer: an unknown id, another principal's
/// device, and a revoked device all read the same, so a caller cannot use the
/// endpoint to probe which ids exist on the account.
fn remote_device_absent() -> Response {
    dsh_error_response(
        StatusCode::NOT_FOUND,
        "DEVICE_NOT_FOUND",
        "device not found",
        false,
    )
}

/// Maps an authority refusal onto the plugin's stable error contract.
fn remote_transport_error_response(error: RemoteTransportError) -> Response {
    let message = error.to_string();
    match error {
        RemoteTransportError::InvalidDescriptor(_) => remote_invalid_message(message),
        RemoteTransportError::AccessTokenInvalid | RemoteTransportError::RefreshTokenInvalid => {
            dsh_error_response(StatusCode::UNAUTHORIZED, "AUTH_INVALID", message, false)
        }
        RemoteTransportError::DeviceNotFound => {
            dsh_error_response(StatusCode::NOT_FOUND, "DEVICE_NOT_FOUND", message, false)
        }
        RemoteTransportError::DeviceRevoked => {
            dsh_error_response(StatusCode::FORBIDDEN, "DEVICE_REVOKED", message, false)
        }
        RemoteTransportError::IdentityMismatch => dsh_error_response(
            StatusCode::CONFLICT,
            "PEER_IDENTITY_MISMATCH",
            message,
            false,
        ),
        RemoteTransportError::RateLimited => {
            dsh_error_response(StatusCode::TOO_MANY_REQUESTS, "RATE_LIMITED", message, true)
        }
    }
}

/// Resolves the verified IAM session a device is registered for.
///
/// The web framework rejects the request before any handler runs when the
/// pipeline cannot authenticate it; this fallback covers a handler mounted
/// without the pipeline (tests and direct service composition) and answers with
/// the same DSH envelope the plugin expects rather than the framework's
/// RFC 9457 problem document.
fn remote_session_principal(
    principal: Result<sdkwork_web_core::RequireDualToken, sdkwork_web_core::WebFrameworkRejection>,
) -> Result<(SessionPrincipal, DevicePrincipal), Response> {
    let Ok(sdkwork_web_core::RequireDualToken(context)) = principal else {
        return Err(remote_auth_invalid());
    };
    let Some(principal) = context.principal.as_ref() else {
        return Err(remote_auth_invalid());
    };
    let session = SessionPrincipal {
        tenant_id: principal.tenant_id().to_owned(),
        organization_id: principal.organization_id().map(str::to_owned),
        user_id: principal.user_id().to_owned(),
        session_id: principal.subject.session_id.clone(),
    };
    // A verified session that carries no tenant or no person cannot scope a
    // device; it is an unusable credential, not a malformed request.
    if session.validate().is_err() {
        return Err(remote_auth_invalid());
    }
    let device_principal = DevicePrincipal {
        tenant_id: session.tenant_id.clone(),
        organization_id: session.organization_id.clone(),
        user_id: session.user_id.clone(),
        session_id: session.session_id.clone(),
    };
    Ok((session, device_principal))
}

fn remote_devices(state: &AgentHttpState) -> std::sync::MutexGuard<'_, DeviceRegistry> {
    state
        .remote_devices
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The caller's device ids that an online realtime instance proves live.
///
/// Presence is derived from the client-instance store's heartbeat TTL, exactly
/// like every other presence view: a device is online while any instance that
/// carries its id is inside the TTL. A registry record that never connected is
/// therefore offline, not "unknown", and no mutable flag is stored anywhere.
fn remote_online_device_ids(
    state: &AgentHttpState,
    tenant_id: &str,
    user_id: &str,
) -> std::collections::BTreeSet<String> {
    let runtime = state.realtime_runtime();
    let now_ms = runtime.hub().now_ms();
    let ttl_ms = runtime.instances().ttl_ms();
    runtime
        .instances()
        .list_for_user(tenant_id, user_id)
        .into_iter()
        .filter(|record| !record.key.device_id.is_empty())
        .filter(|record| record.is_online(now_ms, ttl_ms))
        .map(|record| record.key.device_id)
        .collect()
}

/// `POST /app/v3/api/ai/devices/register` — registers (or renews) the caller's device.
async fn remote_register_device(
    State(state): State<AgentHttpState>,
    principal: Result<sdkwork_web_core::RequireDualToken, sdkwork_web_core::WebFrameworkRejection>,
    body: Result<Json<RemoteRegisterDeviceRequest>, JsonRejection>,
) -> Response {
    let (session, _) = match remote_session_principal(principal) {
        Ok(session) => session,
        Err(response) => return response,
    };
    let Ok(Json(body)) = body else {
        return remote_invalid_message("the request body is not a valid device registration");
    };
    if body.v.unwrap_or(1) != 1 {
        return remote_invalid_message("unsupported device registration version");
    }
    let mut registry = remote_devices(&state);
    match issue_device_for_session(&mut registry, &session, body.device) {
        Ok(tokens) => Json(tokens).into_response(),
        Err(error) => remote_transport_error_response(error),
    }
}

/// `POST /app/v3/api/ai/devices/refresh` — rotates a device refresh token.
///
/// No IAM session is involved: the refresh token is the proof, it is
/// single-use, and it is bound to the device id in the body.
async fn remote_refresh_device_token(
    State(state): State<AgentHttpState>,
    body: Result<Json<RemoteRefreshDeviceRequest>, JsonRejection>,
) -> Response {
    let Ok(Json(body)) = body else {
        return remote_invalid_message("the request body is not a valid token refresh");
    };
    let mut registry = remote_devices(&state);
    match registry.rotate(&body.device_id, &body.refresh_token) {
        Ok(tokens) => Json(tokens).into_response(),
        Err(error) => remote_transport_error_response(error),
    }
}

/// `GET /app/v3/api/ai/devices` — the account's Host devices.
///
/// Only Host devices are reported: the DSH Client resolves the Host it may
/// connect to from this list, and a Client device is not a connectable Host.
/// The identity key stays out of the list; the detail read is the one place
/// that publishes it, to the owning caller only.
async fn remote_list_devices(
    State(state): State<AgentHttpState>,
    principal: Result<sdkwork_web_core::RequireDualToken, sdkwork_web_core::WebFrameworkRejection>,
) -> Response {
    let (_, caller) = match remote_session_principal(principal) {
        Ok(caller) => caller,
        Err(response) => return response,
    };
    let online_device_ids = remote_online_device_ids(&state, &caller.tenant_id, &caller.user_id);
    let registry = remote_devices(&state);
    let items = registry
        .list()
        .into_iter()
        .filter(|device| {
            device.principal.same_owner(&caller)
                && device.descriptor.role == sdkwork_agents_remote_transport::DeviceRole::Host
        })
        .map(|device| {
            let online = online_device_ids.contains(&device.descriptor.device_id);
            RemoteDeviceSummary {
                device_id: device.descriptor.device_id,
                role: device.descriptor.role,
                name: device.descriptor.name,
                platform: device.descriptor.platform,
                membership_id: device.principal.membership_id(),
                online,
                last_seen_at: (device.last_seen_at > 0).then_some(device.last_seen_at),
                client_version: device.descriptor.client_version,
                harness_version: device.descriptor.harness_version,
            }
        })
        .collect();
    Json(RemoteDeviceListResponse {
        items,
        next_cursor: None,
    })
    .into_response()
}

/// `GET /app/v3/api/ai/devices/{deviceId}` — one device the caller owns.
///
/// This is the read the `ds-harness-remote` Client performs to pin the Host's
/// Noise identity key before it opens a tunnel. It returns the list shape plus
/// `identityKey`, and only for the caller's own device: an unknown id, another
/// principal's device and a revoked device all answer 404 `DEVICE_NOT_FOUND`.
async fn remote_get_device(
    State(state): State<AgentHttpState>,
    principal: Result<sdkwork_web_core::RequireDualToken, sdkwork_web_core::WebFrameworkRejection>,
    device_id: Result<Path<String>, PathRejection>,
) -> Response {
    let (_, caller) = match remote_session_principal(principal) {
        Ok(caller) => caller,
        Err(response) => return response,
    };
    let Ok(Path(device_id)) = device_id else {
        return remote_invalid_message("the request path does not name a device");
    };
    let online_device_ids = remote_online_device_ids(&state, &caller.tenant_id, &caller.user_id);
    // `get` hides revoked devices, and the principal check hides foreign ones;
    // both collapse into the same absent answer on purpose.
    let device = {
        let registry = remote_devices(&state);
        registry
            .get(&device_id)
            .ok()
            .filter(|device| device.principal.same_owner(&caller))
    };
    let Some(device) = device else {
        return remote_device_absent();
    };
    let online = online_device_ids.contains(&device.descriptor.device_id);
    Json(RemoteDeviceDetail {
        device_id: device.descriptor.device_id,
        role: device.descriptor.role,
        name: device.descriptor.name,
        platform: device.descriptor.platform,
        membership_id: device.principal.membership_id(),
        identity_key: device.descriptor.identity_key,
        online,
        last_seen_at: (device.last_seen_at > 0).then_some(device.last_seen_at),
        client_version: device.descriptor.client_version,
        harness_version: device.descriptor.harness_version,
    })
    .into_response()
}

/// `DELETE /app/v3/api/ai/devices/{deviceId}` — revokes a device the caller owns.
async fn remote_delete_device(
    State(state): State<AgentHttpState>,
    principal: Result<sdkwork_web_core::RequireDualToken, sdkwork_web_core::WebFrameworkRejection>,
    device_id: Result<Path<String>, PathRejection>,
) -> Response {
    let (_, caller) = match remote_session_principal(principal) {
        Ok(caller) => caller,
        Err(response) => return response,
    };
    let Ok(Path(device_id)) = device_id else {
        return remote_invalid_message("the request path does not name a device");
    };
    let mut registry = remote_devices(&state);
    // A device registered to another principal is reported as absent so the
    // endpoint cannot be used to probe for foreign device ids.
    match registry.get(&device_id) {
        Ok(device) if device.principal.same_owner(&caller) => {}
        Ok(_) => return remote_device_absent(),
        Err(error) => return remote_transport_error_response(error),
    }
    match registry.revoke(&device_id) {
        Ok(()) => Json(RemoteDeviceRevokedResponse { status: "revoked" }).into_response(),
        Err(error) => remote_transport_error_response(error),
    }
}

/// Raw app-api route tree without gateway or web-framework middleware.
pub fn build_app_routes() -> Router<AgentHttpState> {
    Router::new()
        // Realtime WebSocket upgrades. They live in the app-api tree so the one
        // Web Framework pipeline also authenticates realtime handshakes; the
        // upgrade state itself survives the pipeline's `from_fn` layer.
        .merge(crate::realtime::build_realtime_ws_routes())
        // Remote-transport device authority (ds-harness-remote). These app-api
        // paths carry the plugin's DSH envelope, not the app-api envelope; the
        // app-api surface is what gives them the framework's dual-token
        // credential profile.
        .route(
            "/app/v3/api/ai/devices/register",
            post(remote_register_device),
        )
        .route(
            "/app/v3/api/ai/devices/refresh",
            post(remote_refresh_device_token),
        )
        .route("/app/v3/api/ai/devices", get(remote_list_devices))
        .route(
            "/app/v3/api/ai/devices/{deviceId}",
            get(remote_get_device).delete(remote_delete_device),
        )
        .route(
            "/app/v3/api/ai/workspaces",
            get(app_list_workspaces).post(app_create_workspace),
        )
        .route(
            "/app/v3/api/ai/workspaces/default",
            post(app_ensure_default_workspace),
        )
        .route(
            "/app/v3/api/ai/workspaces/{workspaceId}",
            get(app_get_workspace)
                .patch(app_update_workspace)
                .delete(app_delete_workspace),
        )
        .route(
            "/app/v3/api/ai/workspaces/{workspaceId}/archive",
            post(app_archive_workspace),
        )
        .route(
            "/app/v3/api/ai/workspaces/{workspaceId}/sessions",
            get(app_list_workspace_sessions),
        )
        .route("/app/v3/api/ai/projects/import", post(app_import_project))
        .route(
            "/app/v3/api/ai/projects",
            get(app_list_projects).post(app_create_project),
        )
        .route(
            "/app/v3/api/ai/projects/{projectId}",
            get(app_get_project)
                .patch(app_update_project)
                .delete(app_delete_project),
        )
        .route(
            "/app/v3/api/ai/projects/{projectId}/archive",
            post(app_archive_project),
        )
        .route(
            "/app/v3/api/ai/projects/{projectId}/composition_slots",
            get(app_list_project_composition_slots).post(app_create_project_composition_slot),
        )
        .route(
            "/app/v3/api/ai/projects/{projectId}/composition_slots/{slotId}",
            get(app_get_project_composition_slot)
                .patch(app_update_project_composition_slot)
                .delete(app_delete_project_composition_slot),
        )
        .route(
            "/app/v3/api/ai/projects/{projectId}/sessions",
            get(app_list_project_sessions).post(app_create_project_session),
        )
        .route(
            "/app/v3/api/ai/projects/{projectId}/sessions/synchronize",
            post(app_synchronize_project_sessions),
        )
        .route(
            "/app/v3/api/ai/projects/{projectId}/sessions/{sessionId}",
            get(app_get_project_session),
        )
        .route(
            "/app/v3/api/ai/session_activity_summaries",
            get(app_list_session_activity_summaries),
        )
        .route(
            "/app/v3/api/ai/agents",
            get(app_list_agents).post(app_create_agent),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}",
            get(app_get_agent)
                .patch(app_update_agent)
                .delete(app_delete_agent),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/restore",
            post(app_restore_agent),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/toolkit",
            get(app_get_agent_toolkit),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/provider_bindings",
            get(app_list_provider_bindings).post(app_add_provider_binding),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/provider_bindings/{bindingId}/activate",
            post(app_activate_provider_binding),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/preview_responses",
            post(app_create_preview_response),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/prompt_optimizations",
            post(app_create_prompt_optimization),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/calls",
            get(app_list_agent_calls).post(app_create_agent_call),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/calls/{executionId}",
            get(app_get_agent_call),
        )
        .route(
            "/app/v3/api/ai/usage/summary",
            get(app_get_usage_summary),
        )
        .route(
            "/app/v3/api/ai/usage/records",
            get(app_list_usage_records),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/versions",
            get(app_list_agent_versions).post(app_create_agent_version),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/versions/{versionId}",
            get(app_get_agent_version),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/versions/{versionId}/activate",
            post(app_activate_agent_version),
        )
        .route(
            "/app/v3/api/ai/webhooks",
            get(app_list_webhooks).post(app_create_webhook),
        )
        .route(
            "/app/v3/api/ai/webhooks/{webhookId}",
            get(app_get_webhook).delete(app_delete_webhook),
        )
        .route(
            "/app/v3/api/ai/webhooks/{webhookId}/test",
            post(app_test_webhook),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/composition_slots",
            get(app_list_composition_slots).post(app_create_composition_slot),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/composition_slots/{slotId}",
            get(app_get_composition_slot)
                .patch(app_update_composition_slot)
                .delete(app_delete_composition_slot),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions",
            get(app_list_sessions).post(app_create_session),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/user_states",
            get(app_list_session_user_states),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}",
            get(app_get_session)
                .patch(app_update_session)
                .delete(app_delete_session),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/close",
            post(app_close_session),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/user_state",
            get(app_get_session_user_state).patch(app_update_session_user_state),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/item_feedback",
            get(app_list_item_feedback),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/items",
            get(app_list_session_items),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/items/synchronize",
            post(app_synchronize_session_items),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/items/{itemId}",
            get(app_get_session_item),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/items/{itemId}/feedback",
            axum::routing::patch(app_update_item_feedback),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns",
            get(app_list_turns).post(app_create_turn),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns/{turnId}",
            get(app_get_turn),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns/{turnId}/cancel",
            post(app_cancel_turn),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turn_input_queue",
            get(app_list_turn_input_queue_entries).post(app_create_turn_input_queue_entry),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turn_input_queue/clear",
            post(app_clear_turn_input_queue_entries),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turn_input_queue/reorder",
            post(app_reorder_turn_input_queue_entries),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turn_input_queue/claim_next",
            post(app_claim_next_turn_input_queue_entry),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turn_input_queue/{queueEntryId}",
            axum::routing::patch(app_update_turn_input_queue_entry)
                .delete(app_remove_turn_input_queue_entry),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turn_input_queue/{queueEntryId}/fail",
            post(app_fail_turn_input_queue_entry),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turn_input_queue/{queueEntryId}/retry",
            post(app_retry_turn_input_queue_entry),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions",
            get(app_list_interactions).post(app_create_interaction),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}",
            get(app_get_interaction),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/claim",
            post(app_claim_interaction),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/approve",
            post(app_approve_interaction),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/answer",
            post(app_answer_interaction),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/resolve",
            post(app_resolve_interaction),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints",
            get(app_list_session_checkpoints).post(app_create_session_checkpoint),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints/{checkpointId}",
            get(app_get_session_checkpoint),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints/{checkpointId}/restore",
            post(app_restore_session_checkpoint),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints/{checkpointId}/invalidate",
            post(app_invalidate_session_checkpoint),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings",
            get(app_list_session_runtime_bindings).post(app_create_session_runtime_binding),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings/{runtimeBindingId}",
            get(app_get_session_runtime_binding).patch(app_update_session_runtime_binding),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings/{runtimeBindingId}/activate",
            post(app_activate_session_runtime_binding),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings/{runtimeBindingId}/deactivate",
            post(app_deactivate_session_runtime_binding),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/tasks",
            get(app_list_tasks).post(app_create_task),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/tasks/{taskId}",
            get(app_get_task).put(replace_task),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/tasks/{taskId}/pause",
            post(pause_task),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/tasks/{taskId}/resume",
            post(resume_task),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/tasks/{taskId}/cancel",
            post(app_cancel_task),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/tasks/{taskId}/execute",
            post(app_execute_task),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs",
            get(app_list_task_runs),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}",
            get(app_get_task_run),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}/retry",
            post(retry_task_run),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}/cancel",
            post(cancel_task_run),
        )
        .route(
            "/app/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}/attempts",
            get(app_list_task_run_attempts),
        )
        .route(
            "/app/v3/api/ai/agent_engines",
            get(app_list_agent_engines),
        )
        // NOTE: `GET /app/v3/api/ai/models` is intentionally NOT registered here.
        // The sdkwork-models catalog app router (merged by cloudrouter
        // routes.rs) is the single authoritative provider for this path;
        // registering the snapshot projection below as well triggers an axum
        // "Overlapping method route" panic at gateway composition time.
        .route(
            "/app/v3/api/ai/model_configurations/apply",
            post(app_apply_model_configuration),
        )
        .route(
            "/app/v3/api/ai/model_configurations",
            get(app_list_model_configurations),
        )
        .route(
            "/app/v3/api/ai/model_configurations/{engineId}/{profileId}",
            get(app_get_model_configuration),
        )
        .route(
            "/app/v3/api/ai/model_configurations/{engineId}/{profileId}/status",
            get(app_get_model_configuration_status),
        )
        .route(
            "/app/v3/api/ai/model_configurations/{engineId}/config_file",
            get(app_get_agent_engine_config_file),
        )
        .route(
            "/app/v3/api/ai/model_configurations/{engineId}/{profileId}/archive",
            post(app_archive_model_configuration),
        )
        .route(
            "/app/v3/api/ai/model_configurations/migrate",
            post(app_migrate_model_configuration),
        )
        .route(
            "/app/v3/api/ai/model_selections/apply",
            post(app_apply_model_selection),
        )
        .route(
            "/app/v3/api/ai/mcp_servers",
            get(app_list_mcp_servers),
        )
        .route(
            "/app/v3/api/ai/tools",
            get(app_list_media_tools),
        )
        .route(
            "/app/v3/api/ai/tools/{toolId}/invoke",
            post(app_invoke_media_tool),
        )
        .route(
            "/app/v3/api/ai/assets",
            get(app_list_tool_assets),
        )
        .merge(expert_catalog::routes())
        .merge(agent_growth::app_routes())
        .layer(axum::middleware::from_fn(
            middleware::reject_client_scope_selectors,
        ))
}

/// Raw open-api route tree without gateway or web-framework middleware.
pub fn build_open_routes() -> Router<AgentHttpState> {
    Router::new()
        .route(
            "/agent/v3/api/ai/agents",
            get(backend_list_agents).post(backend_create_agent),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}",
            get(backend_get_agent)
                .patch(backend_update_agent)
                .delete(open_delete_agent),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/provider_bindings",
            get(backend_list_provider_bindings).post(backend_add_provider_binding),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/provider_bindings/{bindingId}/activate",
            post(backend_activate_provider_binding),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/preview_responses",
            post(open_create_preview_response),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/prompt_optimizations",
            post(open_create_prompt_optimization),
        )
        .merge(agent_growth::open_routes())
        .route(
            "/agent/v3/api/ai/agents/{agentId}/composition_slots",
            get(backend_list_composition_slots).post(backend_create_composition_slot),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/composition_slots/{slotId}",
            get(backend_get_composition_slot)
                .patch(backend_update_composition_slot)
                .delete(backend_delete_composition_slot),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions",
            get(backend_list_sessions).post(backend_create_session),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}",
            get(backend_get_session),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/close",
            post(backend_close_session),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/items",
            get(backend_list_session_items),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/items/{itemId}",
            get(backend_get_session_item),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns",
            get(backend_list_turns).post(backend_create_turn),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns/{turnId}",
            get(backend_get_turn),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns/{turnId}/cancel",
            post(backend_cancel_turn),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions",
            get(backend_list_interactions).post(backend_create_interaction),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}",
            get(backend_get_interaction),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/claim",
            post(backend_claim_interaction),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/approve",
            post(backend_approve_interaction),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/answer",
            post(backend_answer_interaction),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/resolve",
            post(backend_resolve_interaction),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints",
            get(backend_list_session_checkpoints).post(backend_create_session_checkpoint),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints/{checkpointId}",
            get(backend_get_session_checkpoint),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints/{checkpointId}/restore",
            post(backend_restore_session_checkpoint),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints/{checkpointId}/invalidate",
            post(backend_invalidate_session_checkpoint),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings",
            get(backend_list_session_runtime_bindings).post(backend_create_session_runtime_binding),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings/{runtimeBindingId}",
            get(backend_get_session_runtime_binding).patch(backend_update_session_runtime_binding),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings/{runtimeBindingId}/activate",
            post(backend_activate_session_runtime_binding),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings/{runtimeBindingId}/deactivate",
            post(backend_deactivate_session_runtime_binding),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/tasks",
            get(backend_list_tasks).post(backend_create_task),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/tasks/{taskId}",
            get(backend_get_task).put(replace_task),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/tasks/{taskId}/pause",
            post(pause_task),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/tasks/{taskId}/resume",
            post(resume_task),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/tasks/{taskId}/cancel",
            post(backend_cancel_task),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/tasks/{taskId}/execute",
            post(backend_execute_task),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs",
            get(list_task_runs),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}",
            get(get_task_run),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}/retry",
            post(retry_task_run),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}/cancel",
            post(cancel_task_run),
        )
        .route(
            "/agent/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}/attempts",
            get(list_task_run_attempts),
        )
        .layer(axum::middleware::from_fn(
            middleware::reject_client_scope_selectors,
        ))
}

/// Raw backend-api route tree without gateway or web-framework middleware.
pub fn build_backend_routes() -> Router<AgentHttpState> {
    Router::new()
        .route(
            "/backend/v3/api/ai/agents",
            get(backend_list_agents).post(backend_create_agent),
        )
        .route(
            "/backend/v3/api/ai/agents/summary",
            get(backend_get_agent_summary),
        )
        .route(
            "/backend/v3/api/ai/agents/visibility_policy",
            get(backend_get_agent_visibility_policy)
                .put(backend_update_agent_visibility_policy),
        )
        // Bulk command before the dynamic agent route so the static segment is
        // unambiguous to readers (and to the router's matchit priority).
        .route(
            "/backend/v3/api/ai/agents/bulk_status",
            post(backend_bulk_update_agent_status),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}",
            get(backend_get_agent)
                .patch(backend_update_agent)
                .delete(backend_delete_agent),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/status",
            post(backend_update_agent_status),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/restore",
            post(backend_restore_agent),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/audit_events",
            get(backend_list_agent_audit_events),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/provider_bindings",
            get(backend_list_provider_bindings).post(backend_add_provider_binding),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/provider_bindings/{bindingId}/activate",
            post(backend_activate_provider_binding),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/composition_slots",
            get(backend_list_composition_slots).post(backend_create_composition_slot),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/composition_slots/{slotId}",
            get(backend_get_composition_slot)
                .patch(backend_update_composition_slot)
                .delete(backend_delete_composition_slot),
        )
        .route(
            "/backend/v3/api/ai/sessions",
            get(backend_list_organization_sessions),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions",
            get(backend_list_sessions).post(backend_create_session),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}",
            get(backend_get_session),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/close",
            post(backend_close_session),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/archive",
            post(backend_archive_session),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/items",
            get(backend_list_session_items),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/items/{itemId}",
            get(backend_get_session_item),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns",
            get(backend_list_turns).post(backend_create_turn),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns/{turnId}",
            get(backend_get_turn),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns/{turnId}/cancel",
            post(backend_cancel_turn),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions",
            get(backend_list_interactions).post(backend_create_interaction),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}",
            get(backend_get_interaction),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/claim",
            post(backend_claim_interaction),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/approve",
            post(backend_approve_interaction),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/answer",
            post(backend_answer_interaction),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/resolve",
            post(backend_resolve_interaction),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints",
            get(backend_list_session_checkpoints).post(backend_create_session_checkpoint),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints/{checkpointId}",
            get(backend_get_session_checkpoint),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints/{checkpointId}/restore",
            post(backend_restore_session_checkpoint),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints/{checkpointId}/invalidate",
            post(backend_invalidate_session_checkpoint),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings",
            get(backend_list_session_runtime_bindings).post(backend_create_session_runtime_binding),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings/{runtimeBindingId}",
            get(backend_get_session_runtime_binding).patch(backend_update_session_runtime_binding),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings/{runtimeBindingId}/activate",
            post(backend_activate_session_runtime_binding),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings/{runtimeBindingId}/deactivate",
            post(backend_deactivate_session_runtime_binding),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/tasks",
            get(backend_list_tasks).post(backend_create_task),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/tasks/{taskId}",
            get(backend_get_task).put(replace_task),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/tasks/{taskId}/pause",
            post(pause_task),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/tasks/{taskId}/resume",
            post(resume_task),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/tasks/{taskId}/cancel",
            post(backend_cancel_task),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/tasks/{taskId}/execute",
            post(backend_execute_task),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs",
            get(list_task_runs),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}",
            get(get_task_run),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}/retry",
            post(retry_task_run),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}/cancel",
            post(cancel_task_run),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}/attempts",
            get(list_task_run_attempts),
        )
        .route(
            "/backend/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}/reconcile",
            post(reconcile_task_run),
        )
        .route(
            "/backend/v3/api/ai/usage/summary",
            get(backend_get_usage_summary),
        )
        .route(
            "/backend/v3/api/ai/usage/records",
            get(backend_list_usage_records),
        )
        .route(
            "/backend/v3/api/ai/usage/exports",
            post(backend_create_usage_export),
        )
        .route(
            "/backend/v3/api/ai/tools",
            get(backend_list_media_tools),
        )
        .route(
            "/backend/v3/api/ai/tools/{toolId}/configuration",
            put(backend_update_media_tool_configuration),
        )
        .route(
            "/backend/v3/api/ai/execution_hosts",
            get(backend_list_execution_hosts),
        )
        .route(
            "/backend/v3/api/ai/execution_hosts/{hostId}",
            get(backend_get_execution_host).put(backend_update_execution_host),
        )
        .merge(agent_categories::routes())
        .merge(expert_data_templates::routes())
        .merge(expert_catalog::backend_routes())
        // The administration device/instance routes accept an explicit
        // `tenantId` as the target selector of an administration operation.
        // That selector is resolved and verified against the authenticated
        // tenant inside the handlers, so they are merged after the layer that
        // rejects current-tenant selectors; every other backend route keeps
        // that guard.
        .layer(axum::middleware::from_fn(
            middleware::reject_client_scope_selectors,
        ))
        .merge(admin::routes())
}

/// Prometheus metrics endpoint handler (O-01).
/// Exposes service-level metrics in Prometheus text exposition format.
pub async fn serve_agents_metrics() -> impl IntoResponse {
    let metrics = crate::infrastructure::AgentMetricsRegistry::global().snapshot();
    let prometheus_text = metrics.to_prometheus_text();

    let mut response = prometheus_text.into_response();
    response.headers_mut().insert(
        CONTENT_TYPE,
        HeaderValue::from_static("text/plain; version=0.0.4; charset=utf-8"),
    );
    response
}

/// Raw combined route tree for served production mounts.
pub fn build_combined_routes() -> Router<AgentHttpState> {
    build_open_routes()
        .merge(build_app_routes())
        .merge(build_backend_routes())
        .route("/metrics/agents", get(serve_agents_metrics))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ApplyAgentModelConfigurationRequest {
    configuration_id: String,
    engine_id: String,
    /// Optional configuration subject. Defaults to the canonical engine
    /// agent; a user-created agent (e.g. `agent.chat.default`) becomes the
    /// owner of the custom LLM provider configuration.
    agent_id: Option<String>,
    vendor_code: String,
    base_url: String,
    api_key: Option<String>,
    default_model_id: String,
    supported_model_ids: Vec<String>,
    #[serde(default)]
    supported_provider_ids: Vec<String>,
    #[serde(with = "sdkwork_utils_rust::serde_int64::option", default)]
    input_context_tokens: Option<i64>,
    #[serde(with = "sdkwork_utils_rust::serde_int64::option", default)]
    output_context_tokens: Option<i64>,
    #[serde(with = "sdkwork_utils_rust::serde_int64::option", default)]
    tool_call_rounds: Option<i64>,
    #[serde(default)]
    supports_multimodal: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AppliedAgentModelConfigurationResponse {
    configuration_id: String,
    profile_id: String,
    engine_id: String,
    agent_id: String,
    provider_scope: String,
    vendor_code: String,
    base_url: String,
    default_model_id: String,
    supported_model_ids: Vec<String>,
    supported_provider_ids: Vec<String>,
    input_context_tokens: Option<i64>,
    output_context_tokens: Option<i64>,
    tool_call_rounds: Option<i64>,
    supports_multimodal: bool,
    api_key_configured: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ApplyAgentModelSelectionRequest {
    configuration_id: Option<String>,
    engine_id: String,
    /// Optional configuration subject; defaults to the canonical engine agent.
    agent_id: Option<String>,
    model_id: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AppliedAgentModelSelectionResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    configuration_id: Option<String>,
    profile_id: String,
    engine_id: String,
    agent_id: String,
    provider_scope: String,
    model_id: String,
}

async fn app_apply_model_configuration(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    body: Result<Json<ApplyAgentModelConfigurationRequest>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AppliedAgentModelConfigurationResponse>> = async {
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let request_id = web_ctx.request_id.0.clone();
        // The apply path performs synchronous credential-store IO and joins a
        // dedicated refresh thread; it must run on the blocking pool, never
        // inline on an async runtime worker.
        let applied = tokio::task::spawn_blocking(move || {
            apply_agent_model_configuration(state, scope, request_id.as_str(), body)
        })
        .await
        .map_err(|error| {
            ApiProblem::internal(format!("model configuration apply failed: {error}"))
        })??;
        Ok(ResourceData { item: applied })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

fn apply_agent_model_configuration(
    state: AgentHttpState,
    scope: RequestScope,
    request_id: &str,
    body: ApplyAgentModelConfigurationRequest,
) -> ApiResult<AppliedAgentModelConfigurationResponse> {
    validate_model_configuration_identifier("configurationId", &body.configuration_id, 160)?;
    let engine_id = body.engine_id.trim();
    let agent_id = resolve_model_configuration_agent_id(body.agent_id.as_deref(), engine_id)?;

    let supported_provider_ids =
        normalize_supported_model_provider_ids(body.supported_provider_ids, engine_id)?;
    let profile_id =
        model_configuration_profile_id(&scope, &agent_id, engine_id, body.configuration_id.trim());
    let profile_scope = profile_scope_from_request(&scope)?;
    let existing_profile = state
        .model_configuration_runtime
        .configurations
        .lock()
        .map_err(|_| ApiProblem::internal("model configuration store is unavailable"))?
        .find_profile_in_scope(agent_id.as_str(), &profile_id, &profile_scope)
        .map_err(|_| ApiProblem::internal("model configuration could not be loaded"))?;
    let existing_secret_ref = existing_profile.as_ref().and_then(|profile| {
        profile
            .secret_bindings
            .iter()
            .find(|binding| {
                matches!(
                    binding.binding_kind,
                    sdkwork_agent_kernel::AgentSecretBindingKind::LlmApiKey
                )
            })
            .map(|binding| binding.secret_ref.clone())
    });
    if existing_profile.is_some() && existing_secret_ref.is_none() {
        return Err(ApiProblem::internal(
            "stored model configuration is missing its credential binding",
        ));
    }
    let supplied_api_key = body.api_key.filter(|value| !value.trim().is_empty());
    if supplied_api_key
        .as_ref()
        .is_some_and(|value| value.len() > 16_384)
    {
        return Err(ApiProblem::validation("apiKey exceeds the maximum length"));
    }

    let mut created_secret_ref = None;
    let api_key_secret_ref = if let Some(secret_ref) = &existing_secret_ref {
        secret_ref.clone()
    } else {
        let api_key = supplied_api_key.as_ref().ok_or_else(|| {
            ApiProblem::validation("apiKey is required for a new model configuration")
        })?;
        let metadata = state
            .model_configuration_runtime
            .secrets
            .lock()
            .map_err(|_| ApiProblem::internal("model credential store is unavailable"))?
            .create_secret(
                SecretCreateRequest::new(
                    format!("Model credential for {}", body.configuration_id),
                    SecretType::ApiKey,
                    api_key,
                )
                .with_description("Agent model configuration credential")
                .with_tag("tenant_id", &scope.tenant_id)
                .with_tag("owner_user_id", &scope.owner_user_id),
            )
            .map_err(|_| ApiProblem::internal("model credential could not be stored"))?;
        created_secret_ref = Some(metadata.secret_id.clone());
        metadata.secret_id
    };

    // Resolve the plaintext credential for provider config-file materialization:
    // prefer the freshly supplied key, then read the stored secret back so a
    // re-apply refreshes the external CLI config with the same credential.
    // The value is transient on the kernel request (never persisted into
    // profiles) and is redacted from its Debug output.
    let materialization_api_key = supplied_api_key.clone().or_else(|| {
        state
            .model_configuration_runtime
            .secrets
            .lock()
            .ok()
            .and_then(|secrets| {
                secrets
                    .access_secret(SecretAccessRequest::new(
                        &api_key_secret_ref,
                        agent_id.clone(),
                    ))
                    .ok()
                    .and_then(|result| result.value)
            })
    });
    let mut kernel_request = sdkwork_agents_runtime_facade::AgentModelConfigurationRequest::new(
        request_id,
        agent_id.as_str(),
        &profile_id,
        body.vendor_code.trim(),
        body.base_url.trim(),
        &api_key_secret_ref,
        body.default_model_id.trim(),
    )
    .with_supported_models(body.supported_model_ids)
    .with_multimodal_support(body.supports_multimodal);
    if let Some(api_key) = materialization_api_key {
        kernel_request = kernel_request.with_api_key_materialization(api_key);
    }
    if let Some(value) = body.input_context_tokens {
        kernel_request = kernel_request.with_input_context_tokens(value);
    }
    if let Some(value) = body.output_context_tokens {
        kernel_request = kernel_request.with_output_context_tokens(value);
    }
    if let Some(value) = body.tool_call_rounds {
        kernel_request = kernel_request.with_tool_call_rounds(value);
    }

    let application = match sdkwork_agents_runtime_facade::apply_agent_engine_model_configuration(
        engine_id,
        &kernel_request,
    ) {
        Ok(application) => application,
        Err(error) => {
            if let Some(secret_ref) = created_secret_ref {
                if let Ok(mut secrets) = state.model_configuration_runtime.secrets.lock() {
                    let _ = secrets.delete_secret(&secret_ref);
                }
            }
            return Err(ApiProblem::validation(error.to_string()));
        }
    };

    if let Err(_error) = state
        .model_configuration_runtime
        .configurations
        .lock()
        .map_err(|_| ApiProblem::internal("model configuration store is unavailable"))?
        .save_profile_in_scope(application.profile.clone(), &profile_scope)
    {
        if let Some(secret_ref) = created_secret_ref {
            if let Ok(mut secrets) = state.model_configuration_runtime.secrets.lock() {
                let _ = secrets.delete_secret(&secret_ref);
            }
        }
        return Err(ApiProblem::internal(
            "provider model configuration could not be stored",
        ));
    }

    // Apply a freshly materialized rig (simple agent) configuration to the
    // agent-scoped engine host so the live backend takes effect immediately
    // without affecting other agents' scopes.
    if engine_id == "rig" {
        let refresh_result = crate::runtime_facade_bridge::refresh_rig_agent_engine_for(
            parse_scope_tenant_id(&scope),
            &agent_id,
            &application.profile.configuration,
            std::sync::Arc::new(
                crate::runtime_facade_bridge::ModelConfigurationRuntimeHostProvider::new(
                    state.model_configuration_runtime.clone(),
                ),
            ),
        );
        if let Err(error) = refresh_result {
            tracing::warn!(
                engine_id,
                error = %error,
                "rig agent engine refresh after model configuration failed"
            );
        }
    }

    if let (Some(api_key), Some(secret_ref)) = (supplied_api_key, existing_secret_ref.as_ref()) {
        state
            .model_configuration_runtime
            .secrets
            .lock()
            .map_err(|_| ApiProblem::internal("model credential store is unavailable"))?
            .rotate_secret(
                SecretRotateRequest::new(secret_ref, api_key, scope.owner_user_id.clone())
                    .with_reason("Agent model configuration updated"),
            )
            .map_err(|_| ApiProblem::internal("model credential could not be updated"))?;
    }

    let response = AppliedAgentModelConfigurationResponse {
        configuration_id: body.configuration_id.trim().to_string(),
        profile_id: application.profile.profile_id,
        engine_id: engine_id.to_string(),
        agent_id: agent_id.to_string(),
        provider_scope: application.provider_scope,
        vendor_code: kernel_request.vendor_code,
        base_url: kernel_request.base_url,
        default_model_id: kernel_request.default_model_id,
        supported_model_ids: kernel_request.supported_model_ids,
        supported_provider_ids,
        input_context_tokens: kernel_request.input_context_tokens,
        output_context_tokens: kernel_request.output_context_tokens,
        tool_call_rounds: kernel_request.tool_call_rounds,
        supports_multimodal: kernel_request.supports_multimodal,
        api_key_configured: true,
    };
    Ok(response)
}

async fn app_apply_model_selection(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    body: Result<Json<ApplyAgentModelSelectionRequest>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AppliedAgentModelSelectionResponse>> = async {
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        // Built-in model selection without a saved configuration switches the
        // model directly on the provider-default credential binding. Platform
        // catalog models are validated by the client model selector and are not
        // part of the agent-engine catalog, so no catalog membership check is
        // applied here; malformed identifiers are rejected below.
        let item = apply_agent_model_selection(state, scope, web_ctx.request_id.0.as_str(), body)?;
        Ok(ResourceData { item })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

fn apply_agent_model_selection(
    state: AgentHttpState,
    scope: RequestScope,
    request_id: &str,
    body: ApplyAgentModelSelectionRequest,
) -> ApiResult<AppliedAgentModelSelectionResponse> {
    let engine_id = body.engine_id.trim();
    let agent_id = resolve_model_configuration_agent_id(body.agent_id.as_deref(), engine_id)?;
    validate_model_configuration_identifier("modelId", &body.model_id, 256)?;
    let configuration_id = body
        .configuration_id
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    if let Some(configuration_id) = &configuration_id {
        validate_model_configuration_identifier("configurationId", configuration_id, 160)?;
    }

    let profile_id = configuration_id
        .as_deref()
        .map(|configuration_id| {
            model_configuration_profile_id(&scope, &agent_id, engine_id, configuration_id)
        })
        .unwrap_or_else(|| {
            model_configuration_profile_id(&scope, &agent_id, engine_id, "model.selection.builtin")
        });
    let profile_scope = profile_scope_from_request(&scope)?;
    let current_profile = if configuration_id.is_some() {
        let profile = state
            .model_configuration_runtime
            .configurations
            .lock()
            .map_err(|_| ApiProblem::internal("model configuration store is unavailable"))?
            .find_profile_in_scope(agent_id.as_str(), &profile_id, &profile_scope)
            .map_err(|_| ApiProblem::internal("model configuration could not be loaded"))?
            .ok_or_else(|| {
                ApiProblem::validation(
                    "configurationId does not identify a saved model configuration",
                )
            })?;
        Some(profile)
    } else {
        None
    };

    let mut kernel_request = sdkwork_agents_runtime_facade::AgentModelSelectionRequest::new(
        request_id,
        agent_id.as_str(),
        &profile_id,
        body.model_id.trim(),
    );
    if let Some(profile) = current_profile {
        kernel_request = kernel_request
            .with_current_profile(profile)
            .with_supported_model_enforcement();
    }
    let application = sdkwork_agents_runtime_facade::apply_agent_engine_model_selection(
        engine_id,
        &kernel_request,
    )
    .map_err(|error| ApiProblem::validation(error.to_string()))?;
    state
        .model_configuration_runtime
        .configurations
        .lock()
        .map_err(|_| ApiProblem::internal("model configuration store is unavailable"))?
        .save_profile_in_scope(application.profile.clone(), &profile_scope)
        .map_err(|_| ApiProblem::internal("provider model selection could not be stored"))?;

    // A rig model selection rewrites the default model inside the profile;
    // refresh the agent-scoped host so the custom provider picks it up.
    if engine_id == "rig" {
        let refresh_result = crate::runtime_facade_bridge::refresh_rig_agent_engine_for(
            parse_scope_tenant_id(&scope),
            &agent_id,
            &application.profile.configuration,
            std::sync::Arc::new(
                crate::runtime_facade_bridge::ModelConfigurationRuntimeHostProvider::new(
                    state.model_configuration_runtime.clone(),
                ),
            ),
        );
        if let Err(error) = refresh_result {
            tracing::warn!(
                engine_id,
                error = %error,
                "rig agent engine refresh after model selection failed"
            );
        }
    }

    Ok(AppliedAgentModelSelectionResponse {
        configuration_id,
        profile_id: application.profile.profile_id,
        engine_id: engine_id.to_string(),
        agent_id: agent_id.to_string(),
        provider_scope: application.provider_scope,
        model_id: kernel_request.model_id,
    })
}

/// Resolves the configuration subject: the optional client `agentId` or the
/// canonical engine agent id. The engine id must always name a supported
/// Agent provider.
fn resolve_model_configuration_agent_id(
    agent_id: Option<&str>,
    engine_id: &str,
) -> ApiResult<String> {
    let canonical = sdkwork_agents_runtime_facade::agent_engine_agent_id(engine_id)
        .ok_or_else(|| ApiProblem::validation("engineId is not a supported Agent provider"))?;
    match agent_id.map(str::trim).filter(|value| !value.is_empty()) {
        Some(agent_id) => {
            if agent_id.len() > 128 {
                return Err(ApiProblem::validation("agentId exceeds the maximum length"));
            }
            Ok(agent_id.to_string())
        }
        None => Ok(canonical.to_string()),
    }
}

/// Numeric tenant id from the request scope (string form); a malformed value
/// falls back to `0` so host scoping degrades to the shared default host.
fn parse_scope_tenant_id(scope: &RequestScope) -> u64 {
    scope.tenant_id.parse::<u64>().unwrap_or(0)
}

fn model_configuration_profile_id(
    scope: &RequestScope,
    agent_id: &str,
    engine_id: &str,
    configuration_id: &str,
) -> String {
    let mut hash = 0xcbf29ce484222325_u64;
    for value in [
        scope.tenant_id.as_str(),
        scope.organization_id.as_str(),
        scope.owner_user_id.as_str(),
        agent_id,
        engine_id,
        configuration_id,
    ] {
        for byte in value
            .as_bytes()
            .iter()
            .copied()
            .chain(std::iter::once(0xff))
        {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    format!("{ID_PREFIX_PROFILE}model_configuration.{hash:016x}")
}

// ---------------------------------------------------------------------------
// Model configuration read-back and lifecycle endpoints.

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ListModelConfigurationsQuery {
    engine_id: Option<String>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ModelConfigurationSummaryView {
    profile_id: String,
    engine_id: String,
    agent_id: String,
    provider_scope: String,
    configuration_version: String,
    status: String,
    base_url: String,
    default_model_id: String,
    supported_model_ids: Vec<String>,
    api_key_configured: bool,
}

impl ModelConfigurationSummaryView {
    fn from_profile(profile: &AgentConfigurationProfile, engine_id: &str) -> ApiResult<Self> {
        let provider_scope = sdkwork_agents_runtime_facade::agent_engine_provider_scope(engine_id)
            .ok_or_else(|| ApiProblem::validation("engineId is not a supported Agent provider"))?;
        let mapping = AgentModelConfigurationFieldMapping::namespaced(provider_scope);
        let config = &profile.configuration;
        Ok(Self {
            profile_id: profile.profile_id.clone(),
            engine_id: engine_id.to_string(),
            agent_id: profile.agent_id.clone(),
            provider_scope: provider_scope.to_string(),
            configuration_version: profile.configuration_version.clone(),
            status: profile.status.as_str().to_string(),
            base_url: config_string(config, &mapping.base_url_key).unwrap_or_default(),
            default_model_id: config_string(config, &mapping.default_model_key).unwrap_or_default(),
            supported_model_ids: config_string_list(config, &mapping.supported_models_key),
            api_key_configured: profile.requires_secret(&mapping.api_key_key),
        })
    }
}

fn config_string(config: &sdkwork_agent_kernel::AgentConfiguration, key: &str) -> Option<String> {
    match config.value(key) {
        Some(AgentConfigValue::String(value)) => Some(value.clone()),
        _ => None,
    }
}

fn config_string_list(config: &sdkwork_agent_kernel::AgentConfiguration, key: &str) -> Vec<String> {
    match config.value(key) {
        Some(AgentConfigValue::StringList(values)) => values.clone(),
        _ => Vec::new(),
    }
}

async fn app_list_model_configurations(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    query: Result<Query<ListModelConfigurationsQuery>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<ModelConfigurationSummaryView>> = async {
        let query = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let profile_scope = profile_scope_from_request(&scope)?;
        let engine_ids = match &query.engine_id {
            Some(engine_id) => vec![engine_id.clone()],
            None => sdkwork_agents_runtime_facade::bootstrappable_engine_keys()
                .iter()
                .map(|value| (*value).to_string())
                .collect(),
        };
        let mut items = Vec::new();
        let configurations = state
            .model_configuration_runtime
            .configurations
            .lock()
            .map_err(|_| ApiProblem::internal("model configuration store is unavailable"))?;
        for engine_id in engine_ids {
            let Some(agent_id) = sdkwork_agents_runtime_facade::agent_engine_agent_id(&engine_id)
            else {
                return Err(ApiProblem::validation(
                    "engineId is not a supported Agent provider",
                ));
            };
            let profiles = configurations
                .list_profiles_in_scope(agent_id, &profile_scope)
                .map_err(|_| ApiProblem::internal("model configuration could not be loaded"))?;
            for profile in profiles {
                items.push(ModelConfigurationSummaryView::from_profile(
                    &profile, &engine_id,
                )?);
            }
        }
        let total_items = items.len();
        let page_info = PageInfo {
            mode: PageMode::Offset,
            page: Some(1),
            page_size: Some(total_items as i32),
            total_items: Some(total_items.to_string()),
            total_pages: Some(if total_items == 0 { 0 } else { 1 }),
            next_cursor: None,
            has_more: Some(false),
        };
        Ok(PageData { items, page_info })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_get_model_configuration(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    Path(path): Path<ModelConfigurationPath>,
) -> Response {
    let result: ApiResult<ResourceData<ModelConfigurationSummaryView>> = async {
        let scope = RequestScope::from_context(context);
        let profile =
            load_model_configuration_profile(&state, &scope, &path.engine_id, &path.profile_id)?;
        Ok(ResourceData {
            item: ModelConfigurationSummaryView::from_profile(&profile, &path.engine_id)?,
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModelConfigurationPath {
    engine_id: String,
    profile_id: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ModelConfigurationStatusView {
    profile_id: String,
    engine_id: String,
    agent_id: String,
    provider_scope: String,
    status: String,
    /// Provider-level read-back state of the native config surface.
    materialization: String,
    /// Derived state after comparing the native config surface with the
    /// stored profile: `materialized`, `diverged`, `not_materialized`,
    /// `unsupported`.
    derived_state: String,
    expected_base_url: Option<String>,
    expected_default_model: Option<String>,
    effective_base_url: Option<String>,
    effective_default_model: Option<String>,
    credential_configured: bool,
    issues: Vec<String>,
}

async fn app_get_model_configuration_status(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    Path(path): Path<ModelConfigurationPath>,
) -> Response {
    let result: ApiResult<ResourceData<ModelConfigurationStatusView>> = async {
        let scope = RequestScope::from_context(context);
        let profile =
            load_model_configuration_profile(&state, &scope, &path.engine_id, &path.profile_id)?;
        let provider_scope =
            sdkwork_agents_runtime_facade::agent_engine_provider_scope(&path.engine_id)
                .ok_or_else(|| {
                    ApiProblem::validation("engineId is not a supported Agent provider")
                })?;
        let mapping = AgentModelConfigurationFieldMapping::namespaced(provider_scope);
        let expected_base_url = config_string(&profile.configuration, &mapping.base_url_key);
        let expected_default_model =
            config_string(&profile.configuration, &mapping.default_model_key);
        let read_back = sdkwork_agents_runtime_facade::read_agent_engine_model_configuration(
            &path.engine_id,
            &profile.agent_id,
            &path.profile_id,
        )
        .map_err(|error| ApiProblem::validation(error.to_string()))?;

        // The provider reports its native surface; the divergence is derived
        // here against the stored profile. The default model is only compared
        // when the provider surfaces one (providers passing the model per
        // turn report none, which is not a divergence).
        let derived_state = match read_back.materialization {
            sdkwork_agent_kernel::ProviderModelMaterializationState::Unsupported => "unsupported",
            sdkwork_agent_kernel::ProviderModelMaterializationState::NotMaterialized => {
                "not_materialized"
            }
            sdkwork_agent_kernel::ProviderModelMaterializationState::Materialized
            | sdkwork_agent_kernel::ProviderModelMaterializationState::Diverged => {
                let base_url_matches = read_back
                    .effective_base_url
                    .as_deref()
                    .is_some_and(|effective| Some(effective) == expected_base_url.as_deref());
                let model_matches =
                    match (&read_back.effective_default_model, &expected_default_model) {
                        (Some(effective), Some(expected)) => effective == expected,
                        // Per-turn model providers cannot be verified on read-back.
                        (None, _) => true,
                        (Some(_), None) => false,
                    };
                if base_url_matches && model_matches {
                    "materialized"
                } else {
                    "diverged"
                }
            }
        };

        Ok(ResourceData {
            item: ModelConfigurationStatusView {
                profile_id: profile.profile_id.clone(),
                engine_id: path.engine_id.clone(),
                agent_id: profile.agent_id.clone(),
                provider_scope: provider_scope.to_string(),
                status: profile.status.as_str().to_string(),
                materialization: read_back.materialization.as_str().to_string(),
                derived_state: derived_state.to_string(),
                expected_base_url,
                expected_default_model,
                effective_base_url: read_back.effective_base_url,
                effective_default_model: read_back.effective_default_model,
                credential_configured: read_back.credential_configured,
                issues: read_back.issues,
            },
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

#[derive(Deserialize)]
struct AgentEngineConfigFilePath {
    engine_id: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentEngineConfigFileView {
    engine_id: String,
    config_file_path: String,
    format: String,
    content: String,
    exists: bool,
}

async fn app_get_agent_engine_config_file(
    State(_state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    Path(path): Path<AgentEngineConfigFilePath>,
) -> Response {
    let result: ApiResult<ResourceData<AgentEngineConfigFileView>> = async {
        let _scope = RequestScope::from_context(context);
        let file = sdkwork_agents_runtime_facade::read_agent_engine_config_file(&path.engine_id)
            .map_err(|error| ApiProblem::validation(error.to_string()))?;
        Ok(ResourceData {
            item: AgentEngineConfigFileView {
                engine_id: file.engine_key,
                config_file_path: file.config_file_path,
                format: file.format,
                content: file.content,
                exists: file.exists,
            },
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_archive_model_configuration(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    Path(path): Path<ModelConfigurationPath>,
) -> Response {
    let result: ApiResult<ResourceData<ModelConfigurationSummaryView>> = async {
        let scope = RequestScope::from_context(context);
        let profile_scope = profile_scope_from_request(&scope)?;
        let profile =
            load_model_configuration_profile(&state, &scope, &path.engine_id, &path.profile_id)?;

        // Only revert the CLI-native config when it actually carries the
        // SDKWork-managed materialization; never touch a user-owned surface.
        let read_back = sdkwork_agents_runtime_facade::read_agent_engine_model_configuration(
            &path.engine_id,
            &profile.agent_id,
            &path.profile_id,
        )
        .map_err(|error| ApiProblem::validation(error.to_string()))?;
        if read_back.materialization
            == sdkwork_agent_kernel::ProviderModelMaterializationState::Materialized
            || read_back.materialization
                == sdkwork_agent_kernel::ProviderModelMaterializationState::Diverged
        {
            sdkwork_agents_runtime_facade::dematerialize_agent_engine_model_configuration(
                &path.engine_id,
                &profile.agent_id,
                &path.profile_id,
            )
            .map_err(|error| ApiProblem::validation(error.to_string()))?;
        }

        let request_id = format!("{ID_PREFIX_REQUEST}{}", sdkwork_utils_rust::uuid());
        validate_standard_id(&request_id, "requestId", Some(ID_PREFIX_REQUEST))
            .map_err(ApiProblem::from_kernel_error)?;
        let archived = state
            .model_configuration_runtime
            .configurations
            .lock()
            .map_err(|_| ApiProblem::internal("model configuration store is unavailable"))?
            .archive_profile_in_scope(
                &sdkwork_agent_kernel::AgentProfileArchiveRequest::new(
                    &request_id,
                    &profile.agent_id,
                    &path.profile_id,
                ),
                &profile_scope,
            )
            .map_err(|_| ApiProblem::internal("model configuration could not be archived"))?;
        Ok(ResourceData {
            item: ModelConfigurationSummaryView::from_profile(&archived.profile, &path.engine_id)?,
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct MigrateModelConfigurationRequest {
    engine_id: String,
    profile_id: String,
    from_configuration_version: String,
    to_configuration_version: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct MigratedModelConfigurationResponse {
    profile_id: String,
    engine_id: String,
    agent_id: String,
    configuration_version: String,
    status: String,
    migration_plan_id: String,
}

async fn app_migrate_model_configuration(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    body: Result<Json<MigrateModelConfigurationRequest>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<MigratedModelConfigurationResponse>> = async {
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let profile_scope = profile_scope_from_request(&scope)?;
        let profile =
            load_model_configuration_profile(&state, &scope, &body.engine_id, &body.profile_id)?;
        if profile.configuration_version != body.from_configuration_version {
            return Err(ApiProblem::validation(
                "fromConfigurationVersion does not match the stored profile version",
            ));
        }
        let request_id = format!("{ID_PREFIX_REQUEST}{}", sdkwork_utils_rust::uuid());
        validate_standard_id(&request_id, "requestId", Some(ID_PREFIX_REQUEST))
            .map_err(ApiProblem::from_kernel_error)?;
        let plan_request = AgentConfigurationUpgradeRequest::new(
            &request_id,
            &profile.agent_id,
            &body.profile_id,
            &body.from_configuration_version,
            &body.to_configuration_version,
        )
        .with_current_profile(profile.clone());
        let plan = sdkwork_agents_runtime_facade::plan_agent_engine_configuration_upgrade(
            &body.engine_id,
            &plan_request,
        )
        .map_err(|error| ApiProblem::validation(error.to_string()))?;
        let record = state
            .model_configuration_runtime
            .configurations
            .lock()
            .map_err(|_| ApiProblem::internal("model configuration store is unavailable"))?
            .migrate_profile_in_scope(&plan, profile, &profile_scope)
            .map_err(|_| ApiProblem::internal("model configuration could not be migrated"))?;
        Ok(ResourceData {
            item: MigratedModelConfigurationResponse {
                profile_id: record.profile.profile_id.clone(),
                engine_id: body.engine_id,
                agent_id: record.profile.agent_id.clone(),
                configuration_version: record.profile.configuration_version.clone(),
                status: record.profile.status.as_str().to_string(),
                migration_plan_id: record
                    .migration_plan_id
                    .clone()
                    .unwrap_or_else(|| plan.plan_id.clone()),
            },
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

fn load_model_configuration_profile(
    state: &AgentHttpState,
    scope: &RequestScope,
    engine_id: &str,
    profile_id: &str,
) -> ApiResult<AgentConfigurationProfile> {
    let agent_id = sdkwork_agents_runtime_facade::agent_engine_agent_id(engine_id)
        .ok_or_else(|| ApiProblem::validation("engineId is not a supported Agent provider"))?;
    let profile_scope = profile_scope_from_request(scope)?;
    let profile = state
        .model_configuration_runtime
        .configurations
        .lock()
        .map_err(|_| ApiProblem::internal("model configuration store is unavailable"))?
        .find_profile_in_scope(agent_id, profile_id, &profile_scope)
        .map_err(|_| ApiProblem::internal("model configuration could not be loaded"))?
        .ok_or_else(|| ApiProblem::not_found("model configuration profile not found"))?;
    Ok(profile)
}

/// Derives the owner scope for model configuration store access from the
/// trusted request context. Fails closed when the scoped identifiers cannot
/// be parsed, so no request can ever address another tenant's rows.
fn profile_scope_from_request(scope: &RequestScope) -> ApiResult<ProfileScope> {
    ProfileScope::try_parse(
        &scope.tenant_id,
        &scope.organization_id,
        &scope.owner_user_id,
    )
    .map_err(ApiProblem::from_kernel_error)
}

fn normalize_supported_model_provider_ids(
    provider_ids: Vec<String>,
    selected_engine_id: &str,
) -> ApiResult<Vec<String>> {
    let supported = sdkwork_agents_runtime_facade::bootstrappable_engine_keys();
    let requested = if provider_ids.is_empty() {
        supported.iter().map(|value| (*value).to_string()).collect()
    } else {
        provider_ids
    };
    let mut normalized = Vec::new();
    for provider_id in requested {
        let provider_id = provider_id.trim();
        if !supported.contains(&provider_id) {
            return Err(ApiProblem::validation(
                "supportedProviderIds contains an unsupported Agent provider",
            ));
        }
        if !normalized.iter().any(|value| value == provider_id) {
            normalized.push(provider_id.to_string());
        }
    }
    if !normalized.iter().any(|value| value == selected_engine_id) {
        return Err(ApiProblem::validation(
            "engineId must be included in supportedProviderIds",
        ));
    }
    Ok(normalized)
}

fn validate_model_configuration_identifier(
    field: &str,
    value: &str,
    max_length: usize,
) -> ApiResult<()> {
    let value = value.trim();
    if value.is_empty() || value.len() > max_length {
        return Err(ApiProblem::validation(format!(
            "{field} must contain between 1 and {max_length} characters"
        )));
    }
    if !value.chars().all(|character| {
        character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-' | '/')
    }) {
        return Err(ApiProblem::validation(format!(
            "{field} contains unsupported characters"
        )));
    }
    Ok(())
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct ListCompositionSlotsQueryParams {
    page: Option<usize>,
    page_size: Option<usize>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct ListMcpServersQueryParams {
    q: Option<String>,
    page: Option<usize>,
    page_size: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct ListAgentsQueryParams {
    scope: Option<String>,
    include_deleted: Option<bool>,
    /// Backend-admin lifecycle narrowing. The app query struct deliberately
    /// has no such field (and rejects unknown fields), so the storefront
    /// active-only gate cannot be widened from the app surface.
    status: Option<String>,
    q: Option<String>,
    /// Category selector: blank or `all` keeps every category.
    ///
    /// The HTTP wire name is `category_code` (API_SPEC section 14.1.1); the
    /// camelCase alias matches the SDK-level DTO property name.
    #[serde(alias = "categoryCode")]
    category_code: Option<String>,
    /// Comma-separated IAM role scope: blank keeps the all-data view.
    #[serde(alias = "roleCodes")]
    role_codes: Option<String>,
    page: Option<usize>,
    page_size: Option<usize>,
}

/// `agents.summary.retrieve` accepts the list filters but not pagination: the
/// counters always describe every matching row.
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct AgentSummaryQueryParams {
    scope: Option<String>,
    include_deleted: Option<bool>,
    status: Option<String>,
    q: Option<String>,
    #[serde(alias = "categoryCode")]
    category_code: Option<String>,
    #[serde(alias = "roleCodes")]
    role_codes: Option<String>,
}

impl AgentSummaryQueryParams {
    /// Project the summary filters into the list query shape (with default
    /// pagination, which the aggregate must ignore).
    fn as_list_query(&self) -> ListAgentsQueryParams {
        ListAgentsQueryParams {
            scope: self.scope.clone(),
            include_deleted: self.include_deleted,
            status: self.status.clone(),
            q: self.q.clone(),
            category_code: self.category_code.clone(),
            role_codes: self.role_codes.clone(),
            page: None,
            page_size: None,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct AppListAgentsQueryParams {
    scope: Option<String>,
    include_deleted: Option<bool>,
    q: Option<String>,
    #[serde(alias = "categoryCode")]
    category_code: Option<String>,
    page: Option<usize>,
    page_size: Option<usize>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct AppListProjectsQueryParams {
    workspace_id: Option<String>,
    q: Option<String>,
    name_exact: Option<String>,
    status: Option<String>,
    include_deleted: Option<bool>,
    page: Option<usize>,
    page_size: Option<usize>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct AppListWorkspacesQueryParams {
    status: Option<String>,
    include_deleted: Option<bool>,
    page: Option<usize>,
    page_size: Option<usize>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppEnsureDefaultWorkspaceBody {
    name: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppCreateWorkspaceBody {
    name: String,
    description: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppUpdateWorkspaceBody {
    expected_version: Option<String>,
    name: Option<String>,
    description: Option<Option<String>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppWorkspaceMutationBody {
    expected_version: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppDeleteWorkspaceQuery {
    expected_version: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AppCreateProjectBody {
    project_id: Option<String>,
    workspace_id: Option<String>,
    name: String,
    description: Option<String>,
    visibility: Option<String>,
    drive_access_mode: Option<String>,
    default_agent_id: Option<String>,
    default_model_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppImportProjectBody {
    workspace_id: String,
    project_id: Option<String>,
    name: String,
    description: Option<String>,
    source_kind: String,
    source_ref: String,
    drive_space_id: String,
    drive_root_entry_id: String,
    drive_logical_path: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AppUpdateProjectBody {
    expected_version: Option<String>,
    name: Option<String>,
    description: Option<Option<String>>,
    visibility: Option<String>,
    drive_access_mode: Option<String>,
    default_agent_id: Option<Option<String>>,
    default_model_id: Option<Option<String>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct AppProjectMutationBody {
    expected_version: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct AppListProjectCompositionSlotsQuery {
    slot_kind: Option<String>,
    enabled: Option<bool>,
    page: Option<usize>,
    page_size: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppCreateProjectCompositionSlotBody {
    slot_id: String,
    slot_kind: String,
    target_module: String,
    target_ref: String,
    target_version_ref: Option<String>,
    priority: Option<i32>,
    enabled: Option<bool>,
    policy_json: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppUpdateProjectCompositionSlotBody {
    expected_version: Option<String>,
    slot_kind: Option<String>,
    target_module: Option<String>,
    target_ref: Option<String>,
    target_version_ref: Option<String>,
    clear_target_version_ref: Option<bool>,
    priority: Option<i32>,
    enabled: Option<bool>,
    policy_json: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct AppDeleteProjectCompositionSlotQuery {
    expected_version: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppUpdateSessionBody {
    expected_version: Option<String>,
    title: Option<String>,
    project_id: Option<String>,
    clear_project: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppUpdateSessionUserStateBody {
    expected_version: Option<String>,
    pinned: Option<bool>,
    hidden: Option<bool>,
    mark_opened: Option<bool>,
    last_read_item_sequence: Option<String>,
    custom_title: Option<String>,
    clear_custom_title: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppUpdateItemFeedbackBody {
    expected_version: Option<String>,
    rating: Option<String>,
    clear_feedback: Option<bool>,
    reason_code: Option<String>,
    comment: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppCancelTurnBody {
    expected_version: String,
    requested_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentProjectRecordResponse {
    id: String,
    project_id: String,
    workspace_id: String,
    tenant_id: String,
    organization_id: String,
    owner_user_id: String,
    name: String,
    description: Option<String>,
    visibility: String,
    status: String,
    drive_access_mode: String,
    default_agent_id: Option<String>,
    default_model_id: Option<String>,
    import_source_kind: Option<String>,
    import_source_ref: Option<String>,
    drive_space_id: Option<String>,
    drive_root_entry_id: Option<String>,
    drive_logical_path: Option<String>,
    version: String,
    created_at: String,
    updated_at: String,
    archived_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentWorkspaceRecordResponse {
    id: String,
    workspace_id: String,
    tenant_id: String,
    organization_id: String,
    owner_user_id: String,
    name: String,
    description: Option<String>,
    is_default: bool,
    status: String,
    version: String,
    created_at: String,
    updated_at: String,
    archived_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentProjectCompositionSlotRecordResponse {
    id: String,
    tenant_id: String,
    organization_id: String,
    project_id: String,
    slot_id: String,
    slot_kind: String,
    target_module: String,
    target_ref: String,
    target_version_ref: Option<String>,
    priority: i32,
    enabled: bool,
    policy_json: String,
    created_by: String,
    updated_by: String,
    version: String,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct AppCreateTurnQueryParams {
    #[serde(default)]
    stream: Option<bool>,
    #[serde(default)]
    event_protocol: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(crate) struct BackendCreateTurnQueryParams {
    #[serde(default)]
    pub(crate) stream: Option<bool>,
    #[serde(default)]
    pub(crate) event_protocol: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct AppListQueryParams {
    page: Option<usize>,
    page_size: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct AppTurnsQueryParams {
    cursor: Option<String>,
    page_size: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct TenantAgentPathParams {
    #[serde(rename = "agentId")]
    pub(crate) agent_id: String,
}

#[derive(Debug, Clone, Deserialize)]
struct TenantAgentBindingPathParams {
    #[serde(rename = "agentId")]
    agent_id: String,
    #[serde(rename = "bindingId")]
    binding_id: String,
}
#[derive(Debug, Clone, Deserialize)]
struct TenantAgentSlotPathParams {
    #[serde(rename = "agentId")]
    agent_id: String,
    #[serde(rename = "slotId")]
    slot_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ListSessionsQueryParams {
    pub(crate) status: Option<String>,
    pub(crate) include_archived: Option<bool>,
    pub(crate) cursor: Option<String>,
    pub(crate) page_size: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OrganizationSessionsQueryParams {
    pub(crate) owner_user_id: Option<String>,
    pub(crate) agent_id: Option<String>,
    pub(crate) q: Option<String>,
    pub(crate) status: Option<String>,
    pub(crate) include_archived: Option<bool>,
    pub(crate) cursor: Option<String>,
    pub(crate) page_size: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct ListProjectSessionsQueryParams {
    status: Option<String>,
    include_archived: Option<bool>,
    cursor: Option<String>,
    page_size: Option<usize>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectSessionSynchronizationResultDto {
    /// `completed` (result served from the refresh cache), `accepted`
    /// (synchronization enqueued on a background worker), or `pending`
    /// (a synchronization is already running for this project).
    status: String,
    failed_session_count: String,
    issues: Vec<ProjectSessionSynchronizationIssueDto>,
    project_id: String,
    skipped_session_count: String,
    synchronized_session_count: String,
}

impl ProjectSessionSynchronizationResultDto {
    fn from_result(
        result: &crate::provider_session_sync::ProviderSessionSynchronizationResult,
        project_id: String,
        status: &str,
    ) -> Self {
        Self {
            status: status.to_string(),
            failed_session_count: result.failed_session_count.to_string(),
            issues: result
                .issues
                .iter()
                .map(|issue| ProjectSessionSynchronizationIssueDto {
                    code: issue.code.to_string(),
                    count: issue.count.to_string(),
                    disposition: issue.disposition.as_str().to_string(),
                })
                .collect(),
            project_id,
            skipped_session_count: result.skipped_session_count.to_string(),
            synchronized_session_count: result.synchronized_session_count.to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectSessionSynchronizationIssueDto {
    code: String,
    count: String,
    disposition: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AppListSessionsQueryParams {
    pub(crate) project_id: Option<String>,
    pub(crate) status: Option<String>,
    pub(crate) include_archived: Option<bool>,
    pub(crate) cursor: Option<String>,
    pub(crate) page_size: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct AppListSessionActivitySummariesQueryParams {
    cursor: Option<String>,
    page_size: Option<usize>,
    workspace_id: Option<String>,
    project_id: Option<String>,
    agent_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct AppListSessionUserStatesQueryParams {
    pinned_only: Option<bool>,
    include_hidden: Option<bool>,
    session_ids: Option<String>,
    page: Option<usize>,
    page_size: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct AppListItemFeedbackQueryParams {
    page: Option<usize>,
    page_size: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ListTasksQueryParams {
    pub(crate) status: Option<String>,
    pub(crate) cursor: Option<String>,
    pub(crate) page_size: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AppListTasksQueryParams {
    pub(crate) status: Option<String>,
    pub(crate) cursor: Option<String>,
    pub(crate) page_size: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct AppListAgentCallsQueryParams {
    pub(crate) status: Option<String>,
    pub(crate) cursor: Option<String>,
    pub(crate) page_size: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct ListTaskRunsQueryParams {
    status: Option<String>,
    trigger_kind: Option<String>,
    cursor: Option<String>,
    page_size: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct ListTaskRunAttemptsQueryParams {
    cursor: Option<String>,
    page_size: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ListItemsQueryParams {
    pub(crate) kind: Option<String>,
    pub(crate) status: Option<String>,
    pub(crate) sort: Option<String>,
    pub(crate) cursor: Option<String>,
    pub(crate) page_size: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AppListItemsQueryParams {
    pub(crate) kind: Option<String>,
    pub(crate) status: Option<String>,
    pub(crate) sort: Option<String>,
    pub(crate) cursor: Option<String>,
    pub(crate) page_size: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AppListInteractionsQueryParams {
    pub(crate) kind: Option<String>,
    pub(crate) status: Option<String>,
    pub(crate) cursor: Option<String>,
    pub(crate) page_size: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ListInteractionsQueryParams {
    pub(crate) kind: Option<String>,
    pub(crate) status: Option<String>,
    pub(crate) cursor: Option<String>,
    pub(crate) page_size: Option<usize>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentCompositionSlotRecordResponse {
    id: String,
    tenant_id: String,
    organization_id: String,
    agent_id: String,
    slot_id: String,
    slot_kind: String,
    target_module: String,
    target_ref: String,
    target_version_ref: Option<String>,
    priority: i32,
    enabled: bool,
    policy_json: String,
    status: String,
    version: String,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct AuditEventsQueryParams {
    cursor: Option<String>,
    page_size: Option<usize>,
    action: Option<String>,
    from: Option<String>,
    to: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CreateAgentBody {
    agent_id: String,
    code: String,
    display_name: String,
    description: Option<String>,
    manifest: Value,
    default_code_task_intent: Option<CodeTaskIntentBody>,
    management_profile: Option<AgentManagementProfileBody>,
    implementation_provider_id: Option<String>,
    implementation_kind: Option<String>,
    implementation_type: Option<String>,
    visibility: String,
    tags: Option<Vec<String>>,
    allowed_role_codes: Option<Vec<String>>,
    requested_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AgentProviderBindingBody {
    binding_id: String,
    provider_id: String,
    implementation_kind: String,
    configuration_profile_id: String,
    capabilities: Option<Vec<String>>,
    make_default: Option<bool>,
    requested_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ActivateProviderBindingBody {
    requested_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AgentPreviewResponseBody {
    execution_id: String,
    content: String,
    debug_mode: Option<bool>,
    model: Option<String>,
    temperature: Option<f32>,
    input_payload: Option<Value>,
    requested_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AgentPromptOptimizationBody {
    execution_id: String,
    prompt: String,
    input_payload: Option<Value>,
    requested_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AgentCallOutputBody {
    format: Option<String>,
    schema: Option<Value>,
    root_element: Option<String>,
    strict: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AgentCallPolicyBody {
    #[serde(default, with = "sdkwork_utils_rust::serde_uint64::option")]
    timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AgentCallBody {
    execution_id: String,
    mode: String,
    prompt: Option<String>,
    params: Option<Value>,
    param_schema: Option<Value>,
    output: Option<AgentCallOutputBody>,
    policy: Option<AgentCallPolicyBody>,
    execution_mode: Option<String>,
    requested_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateAgentBody {
    display_name: Option<String>,
    description: Option<String>,
    manifest: Option<Value>,
    visibility: Option<String>,
    tags: Option<Vec<String>>,
    allowed_role_codes: Option<Vec<String>>,
    default_code_task_intent: Option<CodeTaskIntentBody>,
    management_profile: Option<AgentManagementProfileBody>,
    implementation_provider_id: Option<Option<String>>,
    implementation_kind: Option<Option<String>>,
    implementation_type: Option<String>,
    expected_version: Option<String>,
    requested_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateAgentStatusBody {
    target_status: String,
    expected_version: Option<String>,
    requested_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RestoreAgentBody {
    expected_version: Option<String>,
    requested_at: String,
}

/// Query parameters of `DELETE /backend/v3/api/ai/agents/{agentId}`.
///
/// A delete carries no representation, so the optimistic-concurrency token and
/// the requested-at stamp travel as query parameters instead of a JSON body.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DeleteAgentQueryParams {
    #[serde(default, alias = "expected_version")]
    expected_version: Option<String>,
    #[serde(default, alias = "requested_at")]
    requested_at: Option<String>,
}

/// Body of `POST /backend/v3/api/ai/agents/bulk_status`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct BulkAgentStatusBody {
    /// Explicit id list (bounded by [`MAX_BULK_AGENT_STATUS_IDS`]). Omitted
    /// or empty selects the tenant-wide mode: every agent at the source
    /// status paired with `target_status`, optionally narrowed by
    /// `categoryCode`.
    #[serde(default)]
    agent_ids: Option<Vec<String>>,
    /// Optional category narrowing for the tenant-wide mode.
    #[serde(default)]
    category_code: Option<String>,
    target_status: String,
    /// Per-agent optimistic-concurrency tokens, keyed by agent id.
    #[serde(default)]
    expected_versions: Option<std::collections::BTreeMap<String, String>>,
    #[serde(default)]
    requested_at: Option<String>,
}

/// Per-agent outcome of a bulk status command.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BulkAgentStatusItem {
    agent_id: String,
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<BulkAgentStatusFailure>,
}

/// A refused agent in a bulk status command.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BulkAgentStatusFailure {
    /// The HTTP status a single-agent call would have answered.
    http_status: u16,
    message: String,
}

/// Result of a bulk status command: one row per requested agent.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BulkAgentStatusResponse {
    items: Vec<BulkAgentStatusItem>,
    total: usize,
    succeeded: usize,
    failed: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentProviderBindingRecordResponse {
    tenant_id: String,
    agent_id: String,
    binding_id: String,
    provider_id: String,
    implementation_kind: String,
    configuration_profile_id: String,
    capabilities: Vec<String>,
    active: bool,
    version: String,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentRuntimeExecutionRecordResponse {
    tenant_id: String,
    agent_id: String,
    execution_id: String,
    operation: String,
    status: String,
    input_payload: Value,
    output_payload: Value,
    requested_at: String,
    completed_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentCallValidationResponse {
    valid: bool,
    errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentCallUsageResponse {
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    duration_ms: u64,
    attempts: usize,
    runtime_mode: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentCallCorrelationResponse {
    execution_id: String,
    agent_id: String,
    tenant_id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentCallRecordResponse {
    execution_id: String,
    agent_id: String,
    tenant_id: String,
    status: String,
    output: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    raw_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    agent_error: Option<String>,
    validation: AgentCallValidationResponse,
    usage: AgentCallUsageResponse,
    correlation: AgentCallCorrelationResponse,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentVersionResponse {
    version_id: String,
    agent_id: String,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    version_number: i64,
    manifest: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    default_code_task_intent: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    implementation_provider_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    implementation_kind: Option<String>,
    implementation_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    created_by: i64,
    created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    activated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentWebhookSubscriptionResponse {
    webhook_id: String,
    url: String,
    event_types: Vec<String>,
    status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    created_by: i64,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentWebhookSubscriptionCreatedResponse {
    webhook_id: String,
    url: String,
    event_types: Vec<String>,
    status: String,
    /// One-time echo of the signing secret; never returned again.
    secret: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    created_by: i64,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentWebhookDeliveryResponse {
    delivery_id: String,
    webhook_id: String,
    event_type: String,
    payload: Value,
    signature: String,
    status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    response_code: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error_detail: Option<String>,
    created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentUsageSummaryResponse {
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    turn_count: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    session_count: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    input_tokens: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    output_tokens: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    cached_tokens: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentUsageRecordResponse {
    turn_id: String,
    session_id: String,
    agent_id: String,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    owner_user_id: i64,
    status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    model_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    provider_id: Option<String>,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    input_tokens: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    output_tokens: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    cached_tokens: i64,
    created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    completed_at: Option<String>,
}

/// One grouped usage total on the backend-admin surface.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BackendAgentUsageGroupResponse {
    key: String,
    label: String,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    turn_count: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    session_count: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    input_tokens: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    output_tokens: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    cached_tokens: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    total_tokens: i64,
}

/// Backend-admin usage summary: the tenant totals plus, when `group_by` was
/// requested, the per-dimension grouped totals.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BackendAgentUsageSummaryResponse {
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    turn_count: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    session_count: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    input_tokens: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    output_tokens: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    cached_tokens: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    total_tokens: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    groups: Option<Vec<BackendAgentUsageGroupResponse>>,
}

/// Backend-admin audited usage export: CSV document plus coverage facts.
/// `truncated` is explicit when the hard row cap cut the result set.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BackendAgentUsageExportResponse {
    csv: String,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    row_count: i64,
    truncated: bool,
}

/// Backend-admin turn-level usage fact with the reporting dimensions.
///
/// `applicationId` is the Agents-owned application identity (the managed agent
/// definition id). `departmentId` is the owner's primary-department snapshot
/// from turn creation; its absence is the honest "unattributed" state for rows
/// created before the snapshot existed, never a placeholder.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BackendAgentUsageRecordResponse {
    turn_id: String,
    session_id: String,
    agent_id: String,
    application_id: String,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    user_id: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    owner_user_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    department_id: Option<String>,
    status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    model_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    provider_id: Option<String>,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    input_tokens: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    output_tokens: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    cached_tokens: i64,
    created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentSummaryResponse {
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    total: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    active: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    local_execution: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    archived: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentRecordResponse {
    id: String,
    agent_id: String,
    tenant_id: String,
    organization_id: String,
    owner_user_id: String,
    code: String,
    display_name: String,
    description: Option<String>,
    manifest: Value,
    default_code_task_intent: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    management_profile: Option<AgentManagementProfileResponse>,
    implementation_provider_id: Option<String>,
    implementation_kind: Option<String>,
    implementation_type: String,
    status: String,
    visibility: String,
    tags: Vec<String>,
    allowed_role_codes: Vec<String>,
    version: String,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentManagementProfileResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    avatar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    category_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cover_image: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    debug_mode: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    execution_route: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    icon_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    json_mode: Option<bool>,
    knowledge_base_ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    knowledge_top_k: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    knowledge_min_score: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    memory_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    model: Option<String>,
    skill_ids: Vec<String>,
    screenshots: Vec<String>,
    suggested_prompts: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    system_prompt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f64>,
    tool_ids: Vec<String>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    agent_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    users: Option<String>,
    voice_ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    welcome_message: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentAuditEventResponse {
    event_id: String,
    event_type: String,
    severity: String,
    payload: String,
    occurred_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CodeTaskIntentBody {
    prompt: String,
    context_paths: Option<Vec<String>>,
    constraints: Option<Vec<String>>,
}

impl From<CodeTaskIntentBody> for CodeTaskIntent {
    fn from(value: CodeTaskIntentBody) -> Self {
        Self {
            prompt: value.prompt,
            context_paths: value.context_paths.unwrap_or_default(),
            constraints: value.constraints.unwrap_or_default(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AgentManagementProfileBody {
    author: Option<String>,
    avatar: Option<String>,
    category_id: Option<String>,
    color: Option<String>,
    cover_image: Option<String>,
    debug_mode: Option<bool>,
    #[serde(default)]
    execution_route: Option<String>,
    icon_name: Option<String>,
    json_mode: Option<bool>,
    knowledge_base_ids: Option<Vec<String>>,
    knowledge_top_k: Option<u32>,
    knowledge_min_score: Option<f64>,
    memory_enabled: Option<bool>,
    model: Option<String>,
    skill_ids: Option<Vec<String>>,
    screenshots: Option<Vec<String>>,
    suggested_prompts: Option<Vec<String>>,
    system_prompt: Option<String>,
    temperature: Option<f64>,
    tool_ids: Option<Vec<String>>,
    #[serde(rename = "type")]
    agent_type: Option<String>,
    users: Option<String>,
    voice_ids: Option<Vec<String>>,
    welcome_message: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppCreateTurnBody {
    turn_id: Option<String>,
    content: String,
    content_type: Option<String>,
    turn_mode: String,
    system_prompt: Option<String>,
    runtime_binding_id: Option<String>,
    requested_model_id: Option<String>,
    access_mode_id: Option<String>,
    idempotency_key: String,
    payload_hash: String,
    client_request_id: Option<String>,
    /// Optional LLM wire protocol override (`chat_completions` default,
    /// `anthropic_messages`, `google_content`, `openai_responses`).
    #[serde(default)]
    wire_protocol: Option<String>,
    /// Optional execution-route override for this turn (`in_process` runs the
    /// conversation in this process; `sandbox` coordinates the execution
    /// inside an SDKWork Sandbox session). Additive, optional; when omitted
    /// the deployment default applies.
    #[serde(default)]
    execution_route: Option<String>,
    #[serde(default)]
    drive_refs: Vec<AgentItemDriveRefBody>,
    requested_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppCreateTurnInputQueueEntryBody {
    queue_entry_id: Option<String>,
    content: String,
    #[serde(default)]
    display_text: String,
    content_type: Option<String>,
    #[serde(default)]
    attachment_names: Vec<String>,
    #[serde(default)]
    drive_refs: Vec<AgentItemDriveRefBody>,
    turn_mode: String,
    runtime_binding_id: Option<String>,
    requested_model_id: Option<String>,
    access_mode_id: Option<String>,
    requested_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppUpdateTurnInputQueueEntryBody {
    content: String,
    #[serde(default)]
    display_text: String,
    content_type: Option<String>,
    #[serde(default)]
    attachment_names: Vec<String>,
    #[serde(default)]
    drive_refs: Vec<AgentItemDriveRefBody>,
    turn_mode: String,
    runtime_binding_id: Option<String>,
    requested_model_id: Option<String>,
    access_mode_id: Option<String>,
    expected_version: String,
    requested_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct AppRemoveTurnInputQueueEntryQueryParams {
    expected_version: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppReorderTurnInputQueueEntriesBody {
    ordered_entries: Vec<AppTurnInputQueueReorderEntryBody>,
    requested_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppTurnInputQueueReorderEntryBody {
    queue_entry_id: String,
    expected_version: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppClaimNextTurnInputQueueEntryBody {
    claim_owner: String,
    #[serde(default = "default_turn_input_queue_lease_seconds")]
    lease_seconds: u32,
    requested_at: String,
}

const fn default_turn_input_queue_lease_seconds() -> u32 {
    120
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppFailTurnInputQueueEntryBody {
    expected_version: String,
    fencing_token: String,
    claim_token: String,
    error_code: String,
    error_detail: Option<String>,
    requested_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppRetryTurnInputQueueEntryBody {
    expected_version: String,
    requested_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentTurnInputQueueDriveRefResponse {
    resource_role: String,
    drive_space_id: String,
    drive_node_id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentTurnInputQueueEntryResponse {
    queue_entry_id: String,
    session_id: String,
    agent_id: String,
    content: String,
    display_text: String,
    content_type: String,
    attachment_names: Vec<String>,
    drive_refs: Vec<AgentTurnInputQueueDriveRefResponse>,
    turn_mode: String,
    runtime_binding_id: Option<String>,
    requested_model_id: Option<String>,
    access_mode_id: Option<String>,
    idempotency_key: String,
    payload_hash: String,
    client_request_id: String,
    position: String,
    status: String,
    claim_owner: Option<String>,
    claim_expires_at: Option<String>,
    fencing_token: String,
    error_code: Option<String>,
    error_detail: Option<String>,
    version: String,
    created_at: String,
    updated_at: String,
    claimed_at: Option<String>,
    failed_at: Option<String>,
}

impl AgentTurnInputQueueEntryResponse {
    fn from_record(record: &AgentTurnInputQueueEntry) -> Self {
        Self {
            queue_entry_id: record.queue_entry_id.clone(),
            session_id: record.session_id.clone(),
            agent_id: record.agent_id.clone(),
            content: record.content.clone(),
            display_text: record.display_text.clone(),
            content_type: record.content_type.clone(),
            attachment_names: record.attachment_names.clone(),
            drive_refs: record
                .drive_refs
                .iter()
                .map(|value| AgentTurnInputQueueDriveRefResponse {
                    resource_role: value.resource_role.as_str().to_string(),
                    drive_space_id: value.drive_space_id.clone(),
                    drive_node_id: value.drive_node_id.clone(),
                })
                .collect(),
            turn_mode: record.turn_mode.as_str().to_string(),
            runtime_binding_id: record.runtime_binding_id.clone(),
            requested_model_id: record.requested_model_id.clone(),
            access_mode_id: record.access_mode_id.clone(),
            idempotency_key: record.idempotency_key.clone(),
            payload_hash: record.payload_hash.clone(),
            client_request_id: record.client_request_id.clone(),
            position: record.position.to_string(),
            status: record.status.as_str().to_string(),
            claim_owner: record.claim_owner.clone(),
            claim_expires_at: record.claim_expires_at.clone(),
            fencing_token: record.fencing_token.to_string(),
            error_code: record.error_code.clone(),
            error_detail: record.error_detail.clone(),
            version: record.version.to_string(),
            created_at: record.created_at.clone(),
            updated_at: record.updated_at.clone(),
            claimed_at: record.claimed_at.clone(),
            failed_at: record.failed_at.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ClaimNextTurnInputQueueEntryResponse {
    outcome: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    entry: Option<AgentTurnInputQueueEntryResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    claim_token: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ClearTurnInputQueueEntriesResponse {
    cleared_count: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ReorderTurnInputQueueEntriesResponse {
    items: Vec<AgentTurnInputQueueEntryResponse>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CreateTurnBody {
    turn_id: Option<String>,
    content: String,
    content_type: Option<String>,
    turn_mode: String,
    system_prompt: Option<String>,
    runtime_binding_id: Option<String>,
    requested_model_id: Option<String>,
    idempotency_key: String,
    payload_hash: String,
    client_request_id: Option<String>,
    /// Optional execution-route override for this turn (`in_process` runs the
    /// conversation in this process; `sandbox` coordinates the execution
    /// inside an SDKWork Sandbox session). Additive, optional; when omitted
    /// the deployment default applies.
    #[serde(default)]
    execution_route: Option<String>,
    #[serde(default)]
    drive_refs: Vec<AgentItemDriveRefBody>,
    requested_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AgentItemDriveRefBody {
    resource_role: String,
    drive_space_id: String,
    drive_node_id: String,
}

impl AgentItemDriveRefBody {
    fn into_input(self) -> Result<AgentItemDriveRefInput, ApiProblem> {
        let resource_role = match self.resource_role.as_str() {
            "attachment" => AgentItemResourceRole::Attachment,
            "image" => AgentItemResourceRole::Image,
            "audio" => AgentItemResourceRole::Audio,
            "artifact" => AgentItemResourceRole::Artifact,
            _ => return Err(ApiProblem::validation("invalid driveRefs.resourceRole")),
        };
        Ok(AgentItemDriveRefInput {
            resource_role,
            drive_space_id: self.drive_space_id,
            drive_node_id: self.drive_node_id,
        })
    }

    fn into_queue_ref(self) -> Result<AgentTurnInputQueueDriveRef, ApiProblem> {
        let resource_role = match self.resource_role.as_str() {
            "attachment" => AgentItemResourceRole::Attachment,
            "image" => AgentItemResourceRole::Image,
            "audio" => AgentItemResourceRole::Audio,
            _ => return Err(ApiProblem::validation("invalid driveRefs.resourceRole")),
        };
        Ok(AgentTurnInputQueueDriveRef {
            resource_role,
            drive_space_id: self.drive_space_id,
            drive_node_id: self.drive_node_id,
        })
    }
}

impl From<AgentManagementProfileBody> for AgentManagementProfileDto {
    fn from(value: AgentManagementProfileBody) -> Self {
        Self {
            author: value.author,
            avatar: value.avatar,
            category_id: value.category_id,
            color: value.color,
            cover_image: value.cover_image,
            debug_mode: value.debug_mode,
            execution_route: value.execution_route,
            icon_name: value.icon_name,
            json_mode: value.json_mode,
            knowledge_base_ids: value.knowledge_base_ids.unwrap_or_default(),
            knowledge_top_k: value.knowledge_top_k,
            knowledge_min_score: value.knowledge_min_score,
            memory_enabled: value.memory_enabled,
            model: value.model,
            skill_ids: value.skill_ids.unwrap_or_default(),
            screenshots: value.screenshots.unwrap_or_default(),
            suggested_prompts: value.suggested_prompts.unwrap_or_default(),
            system_prompt: value.system_prompt,
            temperature: value.temperature,
            tool_ids: value.tool_ids.unwrap_or_default(),
            agent_type: value.agent_type,
            users: value.users,
            voice_ids: value.voice_ids.unwrap_or_default(),
            welcome_message: value.welcome_message,
        }
    }
}

impl AgentManagementProfileBody {
    /// Normalizes optional profile fields before validation.
    ///
    /// Form clients commonly serialize an untouched optional input as an empty
    /// string. Every optional management-profile field therefore treats a
    /// blank string as absent (clearing the stored value) and drops blank list
    /// entries, so `avatar: ""` or `systemPrompt: "   "` never fails as
    /// `<field> is required`.
    fn normalized(mut self) -> Self {
        self.author = normalize_optional_profile_string(self.author);
        self.avatar = normalize_optional_profile_string(self.avatar);
        self.category_id = normalize_optional_profile_string(self.category_id);
        self.color = normalize_optional_profile_string(self.color);
        self.cover_image = normalize_optional_profile_string(self.cover_image);
        self.execution_route = normalize_optional_profile_string(self.execution_route);
        self.icon_name = normalize_optional_profile_string(self.icon_name);
        self.model = normalize_optional_profile_string(self.model);
        self.system_prompt = normalize_optional_profile_string(self.system_prompt);
        self.agent_type = normalize_optional_profile_string(self.agent_type);
        self.users = normalize_optional_profile_string(self.users);
        self.welcome_message = normalize_optional_profile_string(self.welcome_message);
        self.knowledge_base_ids = normalize_optional_profile_string_array(self.knowledge_base_ids);
        self.skill_ids = normalize_optional_profile_string_array(self.skill_ids);
        self.screenshots = normalize_optional_profile_string_array(self.screenshots);
        self.suggested_prompts = normalize_optional_profile_string_array(self.suggested_prompts);
        self.tool_ids = normalize_optional_profile_string_array(self.tool_ids);
        self.voice_ids = normalize_optional_profile_string_array(self.voice_ids);
        self
    }

    fn into_validated_dto(self) -> Result<AgentManagementProfileDto, ApiProblem> {
        let normalized = self.normalized();
        validate_agent_management_profile_body(&normalized)?;
        Ok(normalized.into())
    }
}

fn normalize_optional_profile_string(value: Option<String>) -> Option<String> {
    value.and_then(|value| {
        let trimmed = value.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_string())
    })
}

fn normalize_optional_profile_string_array(values: Option<Vec<String>>) -> Option<Vec<String>> {
    values.map(|items| {
        items
            .into_iter()
            .filter_map(|value| {
                let trimmed = value.trim();
                (!trimmed.is_empty()).then(|| trimmed.to_string())
            })
            .collect()
    })
}

/// The category a request's management profile authors, as a tri-state
/// projection onto the stored agent record.
///
/// The console is the authoring surface for the agent category, but the list
/// filter reads the generated `ai_agent.category_code` column, which derives
/// from `manifest_json.category_code`. Returning a projection here (rather than
/// reading the profile back out of the merged intent) is what lets the service
/// tell "this request did not touch the category" apart from "this request
/// cleared it": `None` vs `Some(None)`.
fn management_profile_category_projection(
    profile: Option<&AgentManagementProfileBody>,
) -> Option<Option<String>> {
    let profile = profile?;
    Some(
        profile
            .category_id
            .as_deref()
            .map(str::trim)
            .filter(|code| !code.is_empty())
            .map(str::to_string),
    )
}

fn validate_agent_management_profile_body(
    profile: &AgentManagementProfileBody,
) -> Result<(), ApiProblem> {
    validate_optional_profile_string(profile.author.as_deref(), "managementProfile.author", 128)?;
    validate_optional_profile_string(profile.avatar.as_deref(), "managementProfile.avatar", 512)?;
    validate_optional_profile_string(
        profile.category_id.as_deref(),
        "managementProfile.categoryId",
        64,
    )?;
    validate_optional_profile_string(profile.color.as_deref(), "managementProfile.color", 32)?;
    validate_optional_profile_string(
        profile.cover_image.as_deref(),
        "managementProfile.coverImage",
        512,
    )?;
    validate_optional_profile_string(
        profile.icon_name.as_deref(),
        "managementProfile.iconName",
        64,
    )?;
    if let Some(model) = profile.model.as_deref() {
        validate_standard_id(model, "managementProfile.model", Some(ID_PREFIX_MODEL))
            .map_err(ApiProblem::from_kernel_error)?;
    }
    validate_profile_suggested_prompts(profile.suggested_prompts.as_deref().unwrap_or_default())?;
    validate_profile_image_ref_array(
        profile.screenshots.as_deref(),
        "managementProfile.screenshots",
        8,
        512,
    )?;
    validate_optional_profile_string(
        profile.system_prompt.as_deref(),
        "managementProfile.systemPrompt",
        32768,
    )?;
    if let Some(temperature) = profile.temperature {
        if temperature < 0.0 {
            return Err(ApiProblem::validation(
                "managementProfile.temperature must be greater than or equal to 0",
            ));
        }
        if temperature > 2.0 {
            return Err(ApiProblem::validation(
                "managementProfile.temperature must be less than or equal to 2",
            ));
        }
    }
    if let Some(agent_type) = profile.agent_type.as_deref() {
        if !matches!(agent_type, "normal" | "independent") {
            return Err(ApiProblem::validation(
                "managementProfile.type must be one of normal, independent",
            ));
        }
    }
    validate_optional_profile_string(profile.users.as_deref(), "managementProfile.users", 128)?;
    validate_optional_profile_string(
        profile.welcome_message.as_deref(),
        "managementProfile.welcomeMessage",
        4096,
    )?;
    validate_profile_standard_id_array(
        profile.knowledge_base_ids.as_deref(),
        "managementProfile.knowledgeBaseIds",
        "knowledge.base.",
        128,
    )?;
    if let Some(top_k) = profile.knowledge_top_k {
        if !(1..=32).contains(&top_k) {
            return Err(ApiProblem::validation(
                "managementProfile.knowledgeTopK must be between 1 and 32",
            ));
        }
    }
    if let Some(min_score) = profile.knowledge_min_score {
        if !(0.0..=1.0).contains(&min_score) {
            return Err(ApiProblem::validation(
                "managementProfile.knowledgeMinScore must be between 0 and 1",
            ));
        }
    }
    validate_profile_standard_id_array(
        profile.skill_ids.as_deref(),
        "managementProfile.skillIds",
        "skill.",
        128,
    )?;
    validate_profile_standard_id_array(
        profile.tool_ids.as_deref(),
        "managementProfile.toolIds",
        "tool.",
        128,
    )?;
    validate_profile_standard_id_array(
        profile.voice_ids.as_deref(),
        "managementProfile.voiceIds",
        "voice.",
        16,
    )?;
    Ok(())
}

fn validate_profile_standard_id_array(
    values: Option<&[String]>,
    field_name: &str,
    prefix: &str,
    max_items: usize,
) -> Result<(), ApiProblem> {
    let Some(values) = values else {
        return Ok(());
    };
    if values.len() > max_items {
        return Err(ApiProblem::validation(format!(
            "{field_name} must contain at most {max_items} items"
        )));
    }
    for value in values {
        if is_trimmed_blank(value) {
            return Err(ApiProblem::validation(format!(
                "{field_name} items is required"
            )));
        }
        if !value.starts_with(prefix) {
            return Err(ApiProblem::validation(format!(
                "{field_name} items must start with {prefix}"
            )));
        }
        validate_standard_id(value, field_name, Some(prefix))
            .map_err(ApiProblem::from_kernel_error)?;
    }
    Ok(())
}

fn validate_optional_profile_string(
    value: Option<&str>,
    field_name: &str,
    max_length: usize,
) -> Result<(), ApiProblem> {
    let Some(value) = value else {
        return Ok(());
    };
    let length = value.chars().count();
    if length == 0 {
        return Err(ApiProblem::validation(format!("{field_name} is required")));
    }
    if length > max_length {
        return Err(ApiProblem::validation(format!(
            "{field_name} must be at most {max_length} characters"
        )));
    }
    Ok(())
}

fn validate_profile_suggested_prompts(values: &[String]) -> Result<(), ApiProblem> {
    if values.len() > 12 {
        return Err(ApiProblem::validation(
            "managementProfile.suggestedPrompts must contain at most 12 items",
        ));
    }
    for value in values {
        let length = value.chars().count();
        if length == 0 {
            return Err(ApiProblem::validation(
                "managementProfile.suggestedPrompts items is required",
            ));
        }
        if length > 256 {
            return Err(ApiProblem::validation(
                "managementProfile.suggestedPrompts items must be at most 256 characters",
            ));
        }
    }
    Ok(())
}

/// Validates an ordered image-reference list (catalog screenshots).
///
/// Each reference is either a canonical `drive://` URI or an absolute
/// `http(s)`/root-relative URL, so a screenshot list can never carry an opaque
/// blob or a data URL into the catalog.
fn validate_profile_image_ref_array(
    values: Option<&[String]>,
    field_name: &str,
    max_items: usize,
    max_length: usize,
) -> Result<(), ApiProblem> {
    let Some(values) = values else {
        return Ok(());
    };
    if values.len() > max_items {
        return Err(ApiProblem::validation(format!(
            "{field_name} must contain at most {max_items} items"
        )));
    }
    for value in values {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(ApiProblem::validation(format!(
                "{field_name} items is required"
            )));
        }
        if trimmed.chars().count() > max_length {
            return Err(ApiProblem::validation(format!(
                "{field_name} items must be at most {max_length} characters"
            )));
        }
        if !is_catalog_image_reference(trimmed) {
            return Err(ApiProblem::validation(format!(
                "{field_name} items must be a drive://, http(s) or root-relative image reference"
            )));
        }
    }
    Ok(())
}

fn is_catalog_image_reference(value: &str) -> bool {
    value.starts_with("drive://")
        || value.starts_with("https://")
        || value.starts_with("http://")
        || value.starts_with('/')
}

/// Kernel- and axum-rejection-aware constructors for the canonical
/// `crate::response::ApiProblem`. These live here (not in `response.rs`) because
/// they depend on `sdkwork-agent-kernel` and axum extractors that the generic
/// response module must not import.
impl ApiProblem {
    pub(crate) fn from_kernel_error(error: KernelError) -> Self {
        // Structured not-found classification first: adapters may construct
        // validation errors whose message contains "not found" without meaning
        // HTTP 404, so the mapping must key on the structured marker.
        if error.detail_value("sdkwork.not_found") == Some("true") {
            return Self::not_found(error.safe_message());
        }
        let safe_message = error.safe_message();
        match error.kind() {
            KernelErrorKind::ValidationError => Self::validation(error.safe_message()),
            KernelErrorKind::Conflict => {
                if error.detail_value("sdkwork.version_mismatch") == Some("true")
                    || safe_message.contains("version mismatch")
                {
                    Self::version_conflict(safe_message)
                } else {
                    Self::conflict(safe_message)
                }
            }
            KernelErrorKind::PermissionRequired | KernelErrorKind::PolicyDenied => {
                Self::permission(error.safe_message())
            }
            KernelErrorKind::CapabilityMissing | KernelErrorKind::SecurityViolation => {
                Self::permission(error.safe_message())
            }
            KernelErrorKind::ProviderUnavailable | KernelErrorKind::ProviderError => {
                // A transport-resolution failure is a *deployment* defect, not
                // an upstream outage: no amount of client retrying fixes a
                // composition root that never wired the in-process port. Give
                // it its own machine-readable marker so operators and clients
                // can tell it apart from a genuine provider fault, while
                // keeping the 50301 envelope the client already understands.
                if error
                    .detail_value(crate::cloud_router_executor::TRANSPORT_FAILURE_DETAIL_KEY)
                    .is_some()
                {
                    return Self::dependency_unavailable(error.safe_message())
                        .with_result_code(SdkWorkResultCode::ServiceUnavailable)
                        .with_action(ProblemAction {
                            kind: "deployment_misconfiguration",
                            href: None,
                            label: None,
                        });
                }
                // Same category: a sandbox execution route that cannot be
                // honored is a deployment/configuration defect (no sandbox
                // session port assembled, or no sandbox session bound), not
                // an upstream provider fault.
                if error
                    .detail_value(crate::turn_runtime::SANDBOX_ROUTE_UNAVAILABLE_DETAIL_KEY)
                    .is_some()
                {
                    return Self::dependency_unavailable(error.safe_message())
                        .with_result_code(SdkWorkResultCode::ServiceUnavailable)
                        .with_action(ProblemAction {
                            kind: "deployment_misconfiguration",
                            href: None,
                            label: None,
                        });
                }
                // Carry the standard 50301 result code so the problem body
                // includes `code`/`i18nKey` and keeps the business-safe
                // message (provider/account-pool reason) in `detail`.
                Self::dependency_unavailable(error.safe_message())
                    .with_result_code(SdkWorkResultCode::ServiceUnavailable)
            }
            KernelErrorKind::Timeout => Self::gateway_timeout(error.safe_message()),
            KernelErrorKind::Cancelled => Self::conflict(error.safe_message()),
            KernelErrorKind::RateLimited => Self::too_many_requests(error.safe_message(), None),
            KernelErrorKind::ResourceExhausted => {
                // A funding shortfall rides on `ResourceExhausted` (the kernel
                // taxonomy has no dedicated wallet variant) and is tagged with
                // the shared `funding_shortfall` detail by the cloudrouter
                // mappers. It must surface as an actionable 402/40201 — the
                // user can recharge — instead of a 50301 that reads as an
                // infrastructure outage.
                if error.detail_value(sdkwork_agents_tool_cloudrouter::FUNDING_SHORTFALL_DETAIL_KEY)
                    == Some("insufficient_balance")
                {
                    // Attach the funding remedy so the client renders a
                    // recharge affordance rather than a bare error string.
                    Self::payment_required(error.safe_message()).with_recharge_action()
                } else {
                    Self::dependency_unavailable(error.safe_message())
                        .with_result_code(SdkWorkResultCode::ServiceUnavailable)
                }
            }
            KernelErrorKind::UnsafeContent => Self::unprocessable(error.safe_message()),
            KernelErrorKind::InternalError => Self::internal(error.safe_message()),
        }
    }

    pub(crate) fn from_json_rejection(rejection: JsonRejection) -> Self {
        Self::validation(format!("invalid json request: {}", rejection.body_text()))
    }

    pub(crate) fn from_query_rejection(rejection: QueryRejection) -> Self {
        Self::validation(format!("invalid query request: {}", rejection.body_text()))
    }

    pub(crate) fn from_path_rejection(rejection: PathRejection) -> Self {
        Self::validation(format!("invalid path request: {}", rejection.body_text()))
    }
}

async fn app_list_agents(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    query: Result<Query<AppListAgentsQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentRecordResponse>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let query = ListAgentsQueryParams {
            scope: query.scope,
            include_deleted: query.include_deleted,
            // The app surface has no status narrowing: its storefront and
            // owner scopes already decide visibility server-side.
            status: None,
            q: query.q,
            category_code: query.category_code,
            // App role visibility is server-resolved; the query has no role
            // selector at all anymore.
            role_codes: None,
            page: query.page,
            page_size: query.page_size,
        };
        execute_list(state, query, scope, true).await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_list_agents(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    query: Result<Query<ListAgentsQueryParams>, QueryRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result: ApiResult<PageData<AgentRecordResponse>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        execute_list(state, query, RequestScope::from_context(context), false).await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// `agents.summary.retrieve`: count every managed agent row matching the same
/// filters as `agents.list`, across all pages, within the caller's resolved
/// tenant/organization scope.
async fn backend_get_agent_summary(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    query: Result<Query<AgentSummaryQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<AgentSummaryResponse> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let list_query = query.as_list_query();
        let command = build_agent_list_command(&state, &list_query, &scope, false).await?;
        let summary =
            with_service(&state, move |service| service.summarize_agents(command)).await?;
        Ok(AgentSummaryResponse {
            total: summary.total,
            active: summary.active,
            local_execution: summary.local_execution,
            archived: summary.archived,
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentVisibilityPolicyResponse {
    role_restriction_enabled: bool,
    version: String,
    updated_at: String,
    updated_by: String,
}

impl From<crate::ports::AgentVisibilityPolicyRecord> for AgentVisibilityPolicyResponse {
    fn from(record: crate::ports::AgentVisibilityPolicyRecord) -> Self {
        Self {
            role_restriction_enabled: record.role_restriction_enabled,
            version: record.version.to_string(),
            updated_at: record.updated_at,
            updated_by: record.updated_by.to_string(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateAgentVisibilityPolicyBody {
    role_restriction_enabled: bool,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    expected_version: u64,
}

async fn backend_get_agent_visibility_policy(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
) -> Response {
    let result: ApiResult<ResourceData<AgentVisibilityPolicyResponse>> = async {
        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        let record = with_service(&state, move |service| {
            service.get_visibility_policy(tenant_id, organization_id)
        })
        .await?;
        Ok(ResourceData {
            item: record.into(),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_update_agent_visibility_policy(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    body: Result<Json<UpdateAgentVisibilityPolicyBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentVisibilityPolicyResponse>> = async {
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        let updated_by = scope.owner_user_id.parse::<u64>().unwrap_or(0);
        let record = with_service(&state, move |service| {
            service.update_visibility_policy(
                tenant_id,
                organization_id,
                body.role_restriction_enabled,
                body.expected_version,
                updated_by,
            )
        })
        .await?;
        Ok(ResourceData {
            item: record.into(),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ListExecutionHostsQueryParams {
    page: Option<usize>,
    page_size: Option<usize>,
    host_kind: Option<String>,
    status: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ExecutionHostRecordResponse {
    id: String,
    host_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    display_name: Option<String>,
    host_kind: String,
    endpoint: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    region: Option<String>,
    max_concurrent_sessions: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    capabilities_json: Option<String>,
    status: String,
    version: String,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExecutionHostUpsertBody {
    #[serde(default)]
    display_name: Option<String>,
    host_kind: String,
    endpoint: String,
    #[serde(default)]
    region: Option<String>,
    max_concurrent_sessions: u32,
    #[serde(default)]
    capabilities_json: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    expected_version: Option<u64>,
}

fn map_execution_host_record(
    record: &crate::domain::AgentExecutionHostRecord,
) -> ExecutionHostRecordResponse {
    ExecutionHostRecordResponse {
        id: record.id.to_string(),
        host_id: record.host_id.clone(),
        display_name: record.display_name.clone(),
        host_kind: record.host_kind.as_str().to_string(),
        endpoint: record.endpoint.clone(),
        region: record.region.clone(),
        max_concurrent_sessions: i64::from(record.max_concurrent_sessions),
        capabilities_json: Some(record.capabilities_json.clone()),
        status: record.status.as_str().to_string(),
        version: record.version.to_string(),
        created_at: record.created_at.clone(),
        updated_at: record.updated_at.clone(),
    }
}

async fn backend_list_execution_hosts(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    query: Result<Query<ListExecutionHostsQueryParams>, QueryRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result: ApiResult<PageData<ExecutionHostRecordResponse>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let (page, page_size) = normalized_pagination(query.page, query.page_size)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let subject = scope.subject.clone();
        let mut command =
            crate::ExecutionHostListQuery::for_scope(tenant_id, scope.organization_id_u64()?)
                .with_pagination(
                    PaginationParams::default()
                        .with_page_size(page_size)
                        .with_page(page),
                );
        if let Some(kind) = query.host_kind.as_deref() {
            let kind = crate::domain::AgentExecutionHostKind::parse(Some(kind))
                .ok_or_else(|| ApiProblem::validation("unknown hostKind"))?;
            command = command.with_host_kind(kind);
        }
        if let Some(status) = query.status.as_deref() {
            let status = crate::domain::AgentExecutionHostStatus::parse(Some(status))
                .ok_or_else(|| ApiProblem::validation("unknown status"))?;
            command = command.with_status(status);
        }
        let subject_for_list = subject.clone();
        let result = with_service(&state, move |service| {
            service.list_execution_hosts(command, subject_for_list)
        })
        .await?;
        let items: Vec<ExecutionHostRecordResponse> =
            result.items.iter().map(map_execution_host_record).collect();
        let total_items = result.total_count.unwrap_or(0) as usize;
        Ok(PageData {
            items,
            page_info: PageInfo {
                mode: PageMode::Offset,
                page: Some(page as i32),
                page_size: Some(page_size as i32),
                total_items: Some(total_items.to_string()),
                total_pages: Some(total_pages(total_items, page_size) as i32),
                next_cursor: None,
                has_more: Some(result.has_more),
            },
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_get_execution_host(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    Extension(context): Extension<AgentRequestContext>,
    Path(host_id): Path<String>,
) -> Response {
    let result: ApiResult<ResourceData<ExecutionHostRecordResponse>> = async {
        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let subject = scope.subject.clone();
        let organization_id = scope.organization_id_u64()?;
        let record = with_service(&state, move |service| {
            service.get_execution_host(tenant_id, organization_id, &host_id, subject)
        })
        .await?
        .ok_or_else(|| ApiProblem::not_found("execution host not found"))?;
        Ok(ResourceData {
            item: map_execution_host_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_update_execution_host(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    Extension(context): Extension<AgentRequestContext>,
    Path(host_id): Path<String>,
    body: Result<Json<ExecutionHostUpsertBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<ExecutionHostRecordResponse>> = async {
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let subject = scope.subject.clone();
        let host_kind = crate::domain::AgentExecutionHostKind::parse(Some(body.host_kind.as_str()))
            .ok_or_else(|| ApiProblem::validation("unknown hostKind"))?;
        let status = match body.status.as_deref() {
            Some(code) => crate::domain::AgentExecutionHostStatus::parse(Some(code))
                .ok_or_else(|| ApiProblem::validation("unknown status"))?,
            None => crate::domain::AgentExecutionHostStatus::Active,
        };
        let (record_version, expected_version) = match body.expected_version {
            Some(existing) => (existing.saturating_add(1), existing),
            None => (1, 1),
        };
        let record = crate::domain::AgentExecutionHostRecord {
            id: 0,
            tenant_id,
            organization_id: scope.organization_id_u64()?,
            host_id: host_id.clone(),
            display_name: body.display_name.clone(),
            host_kind,
            endpoint: body.endpoint.clone(),
            region: body.region.clone(),
            max_concurrent_sessions: body.max_concurrent_sessions,
            capabilities_json: body
                .capabilities_json
                .clone()
                .unwrap_or_else(|| "{}".to_string()),
            status,
            created_by: 0,
            updated_by: 0,
            version: record_version,
            created_at: String::new(),
            updated_at: String::new(),
            deleted_at: None,
            deleted_by: None,
        };
        let registered = with_service(&state, move |service| {
            service.register_execution_host(record, expected_version, subject)
        })
        .await?;
        Ok(ResourceData {
            item: map_execution_host_record(&registered),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_create_agent(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    body: Result<Json<CreateAgentBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentRecordResponse>> = async {
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        execute_create(state, RequestScope::from_context(context), body).await
    }
    .await;
    match result {
        Ok(data) => created_json(&web_ctx, data)
            .unwrap_or_else(|problem| problem.into_response_for(&web_ctx)),
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn backend_create_agent(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    body: Result<Json<CreateAgentBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentRecordResponse>> = async {
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        execute_create(state, RequestScope::from_context(context), body).await
    }
    .await;
    match result {
        Ok(data) => created_json(&web_ctx, data)
            .unwrap_or_else(|problem| problem.into_response_for(&web_ctx)),
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn app_get_agent(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentRecordResponse>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        execute_get(state, RequestScope::from_context(context), agent_id).await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_get_agent(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentRecordResponse>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        execute_get_with_surface(state, RequestScope::from_context(context), agent_id, false).await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_update_agent(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
    body: Result<Json<UpdateAgentBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentRecordResponse>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        execute_update(state, RequestScope::from_context(context), agent_id, body).await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_update_agent(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<UpdateAgentBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentRecordResponse>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        execute_update(state, RequestScope::from_context(context), agent_id, body).await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_delete_agent(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
) -> Response {
    let result: ApiResult<()> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        execute_delete(state, RequestScope::from_context(context), agent_id).await
    }
    .await;
    match result {
        Ok(()) => {
            no_content(&web_ctx).unwrap_or_else(|problem| problem.into_response_for(&web_ctx))
        }
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn open_delete_agent(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result: ApiResult<()> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        execute_delete(state, RequestScope::from_context(context), agent_id).await
    }
    .await;
    match result {
        Ok(()) => {
            no_content(&web_ctx).unwrap_or_else(|problem| problem.into_response_for(&web_ctx))
        }
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn app_restore_agent(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
    body: Result<Json<RestoreAgentBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentRecordResponse>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        execute_restore(state, RequestScope::from_context(context), agent_id, body).await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_update_agent_status(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<UpdateAgentStatusBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentRecordResponse>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let organization_id = scope.organization_id_u64()?;
        let subject = scope.subject.clone();
        let command = UpdateAgentStatusRequestDto {
            tenant_id: scope.tenant_id,
            agent_id,
            expected_version: body.expected_version,
            target_status: body.target_status,
            requested_at: body.requested_at,
        }
        .into_command(subject)
        .map_err(ApiProblem::from_kernel_error)?;

        let record = with_service(&state, move |service| {
            service.change_status_in_organization(command, organization_id)
        })
        .await?;
        Ok(ResourceData {
            item: map_agent_record(&AgentRecordDto::from_record(&record))?,
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_restore_agent(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<RestoreAgentBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentRecordResponse>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        execute_restore(state, scope, agent_id, body).await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Upper bound of one bulk status command.
///
/// The endpoint is a bounded administrative convenience, not an import tool:
/// an unbounded id list would let one request pin the service worker pool.
const MAX_BULK_AGENT_STATUS_IDS: usize = 100;

/// Upper bound of the tenant-wide bulk mode's resolved id set. The flip runs
/// through the per-agent status command (transition table, optimistic
/// concurrency, audit), so the bound keeps one request from pinning the
/// service worker; an operator above it narrows with `categoryCode`.
const MAX_BULK_ALL_AGENT_STATUS_IDS: usize = 2_000;

/// `DELETE /backend/v3/api/ai/agents/{agentId}` — soft-deletes one managed
/// agent.
///
/// The record is moved to `deleted` through the same
/// [`ChangeAgentStatusCommand`] the status endpoint uses, so the transition
/// table, the optimistic-concurrency check, and the audit event are the ones
/// already established. The updated record is returned (200) so an
/// administrator sees the terminal state without a follow-up read.
async fn backend_delete_agent(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    Extension(context): Extension<AgentRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
    query: Result<Query<DeleteAgentQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentRecordResponse>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let organization_id = scope.organization_id_u64()?;
        let command = UpdateAgentStatusRequestDto {
            tenant_id: scope.tenant_id,
            agent_id,
            expected_version: query.expected_version,
            target_status: crate::domain::AgentBusinessStatus::Deleted
                .as_str()
                .to_owned(),
            requested_at: query.requested_at.unwrap_or_else(server_requested_at),
        }
        .into_command(scope.subject)
        .map_err(ApiProblem::from_kernel_error)?;

        let record = with_service(&state, move |service| {
            service.change_status_in_organization(command, organization_id)
        })
        .await?;
        Ok(ResourceData {
            item: map_agent_record(&AgentRecordDto::from_record(&record))?,
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// `POST /backend/v3/api/ai/agents/bulk_status` — moves many agents to one
/// status.
///
/// Each id runs through [`ChangeAgentStatusCommand`] independently, so the
/// transition rules and per-agent optimistic concurrency are exactly the
/// single-agent behavior; there is no bypass path. Partial success is reported
/// per agent instead of aborting the batch, and the envelope-level parse
/// (unknown target status, malformed version, bad timestamp) is validated
/// before the first mutation so a bad request cannot half-apply.
///
/// Omitting `agentIds` selects the tenant-wide mode: every agent at the
/// source status paired with the target (`active`/`disabled` only) moves,
/// optionally narrowed by `categoryCode`, resolved through the same paged
/// list the admin page reads and capped at
/// [`MAX_BULK_ALL_AGENT_STATUS_IDS`] resolved ids.
///
/// The existing status command requires `expectedVersion`. When the caller
/// omits one for an agent, the handler reads the current version first and
/// passes it, so the command's transition table and audit trail still apply;
/// the version check then only catches a write that raced the read.
async fn backend_bulk_update_agent_status(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<BulkAgentStatusBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<BulkAgentStatusResponse> = async {
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let organization_id = scope.organization_id_u64()?;
        let target = crate::domain::AgentBusinessStatus::from_code(body.target_status.as_str())
            .ok_or_else(|| {
                ApiProblem::validation(
                    "targetStatus must be one of draft, active, disabled, archived, deleted",
                )
            })?;
        let explicit_ids = body.agent_ids.clone().unwrap_or_default();
        // Tenant-wide mode: no ids named, so every agent at the source status
        // paired with the target moves. Resolution pages the managed list
        // (status-narrowed, optionally category-narrowed) and reuses the
        // per-agent path below unchanged — transition table, optimistic
        // concurrency and audit apply exactly as for an explicit list.
        let (agent_ids, resolved_versions) = if explicit_ids.is_empty() {
            let source = target.bulk_source_status().ok_or_else(|| {
                ApiProblem::validation(
                    "tenant-wide bulk status requires targetStatus active or disabled",
                )
            })?;
            let mut resolved: Vec<(String, String)> = Vec::new();
            let mut page_number = 1_usize;
            loop {
                let dto = ListAgentsRequestDto {
                    tenant_id: scope.tenant_id.clone(),
                    organization_id: Some(scope.organization_id.clone()),
                    owner_user_id: None,
                    include_deleted: false,
                    search_query: None,
                    visibility: None,
                    category_code: body.category_code.clone(),
                    role_codes: None,
                    pagination: PaginationParams::default()
                        .with_page_size(200)
                        .with_page(page_number),
                };
                let mut command = dto
                    .into_command(scope.subject.clone())
                    .map_err(ApiProblem::from_kernel_error)?;
                command.query.status = Some(source);
                let result = with_service(&state, move |service| service.list_agents(command))
                    .await?;
                let has_more = result.has_more;
                for record in &result.items {
                    resolved.push((record.agent_id.clone(), record.version.to_string()));
                    if resolved.len() > MAX_BULK_ALL_AGENT_STATUS_IDS {
                        return Err(ApiProblem::validation(format!(
                            "tenant-wide bulk status matches more than {MAX_BULK_ALL_AGENT_STATUS_IDS} agents; narrow it with categoryCode"
                        )));
                    }
                }
                if !has_more {
                    break;
                }
                page_number += 1;
            }
            let versions = resolved
                .iter()
                .map(|(agent_id, version)| (agent_id.clone(), version.clone()))
                .collect::<std::collections::BTreeMap<_, _>>();
            (
                resolved.into_iter().map(|(agent_id, _)| agent_id).collect(),
                versions,
            )
        } else {
            if explicit_ids.len() > MAX_BULK_AGENT_STATUS_IDS {
                return Err(ApiProblem::validation(format!(
                    "agentIds must not contain more than {MAX_BULK_AGENT_STATUS_IDS} entries"
                )));
            }
            (explicit_ids, std::collections::BTreeMap::new())
        };
        let mut expected_versions = body.expected_versions.unwrap_or_default();
        for (agent_id, version) in resolved_versions {
            expected_versions.entry(agent_id).or_insert(version);
        }
        let requested_at = body.requested_at.unwrap_or_else(server_requested_at);
        let mut seen = std::collections::BTreeSet::new();
        let mut requested = Vec::with_capacity(agent_ids.len());
        for agent_id in agent_ids {
            let agent_id = agent_id.trim();
            if agent_id.is_empty() {
                return Err(ApiProblem::validation(
                    "agentIds must not contain an empty id",
                ));
            }
            if !seen.insert(agent_id.to_owned()) {
                // A repeated id is one intent, not two mutations.
                continue;
            }
            let explicit_version = expected_versions.get(agent_id).cloned();
            // Validate the request-level parses (timestamp, explicit version)
            // before the first mutation; the command is rebuilt per agent once
            // a missing version has been resolved.
            UpdateAgentStatusRequestDto {
                tenant_id: scope.tenant_id.clone(),
                agent_id: agent_id.to_owned(),
                expected_version: explicit_version.clone(),
                target_status: body.target_status.clone(),
                requested_at: requested_at.clone(),
            }
            .into_command(scope.subject.clone())
            .map_err(ApiProblem::from_kernel_error)?;
            requested.push((agent_id.to_owned(), explicit_version));
        }

        let mut items = Vec::with_capacity(requested.len());
        let mut succeeded = 0usize;
        for (agent_id, explicit_version) in requested {
            // The existing status command requires an optimistic token. When
            // the caller does not supply one, resolve the current version
            // immediately before the command: the transition still runs
            // through `change_status`, and a concurrent write inside that
            // window still surfaces as a 409 row.
            let expected_version = match explicit_version {
                Some(version) => Some(version),
                None => {
                    let lookup = GetAgentRequestDto {
                        tenant_id: scope.tenant_id.clone(),
                        agent_id: agent_id.clone(),
                    }
                    .into_command(scope.subject.clone())
                    .map_err(ApiProblem::from_kernel_error)?;
                    match with_service(&state, move |service| {
                        service.get_agent_in_organization(lookup, organization_id)
                    }).await {
                        Ok(record) => Some(record.version.to_string()),
                        Err(problem) => {
                            items.push(bulk_agent_status_failure(&agent_id, &problem));
                            continue;
                        }
                    }
                }
            };
            let command = UpdateAgentStatusRequestDto {
                tenant_id: scope.tenant_id.clone(),
                agent_id: agent_id.clone(),
                expected_version,
                target_status: body.target_status.clone(),
                requested_at: requested_at.clone(),
            }
            .into_command(scope.subject.clone())
            .map_err(ApiProblem::from_kernel_error)?;
            match with_service(&state, move |service| {
                service.change_status_in_organization(command, organization_id)
            }).await {
                Ok(record) => {
                    succeeded += 1;
                    items.push(BulkAgentStatusItem {
                        agent_id,
                        ok: true,
                        status: Some(record.status.as_str().to_owned()),
                        version: Some(record.version.to_string()),
                        error: None,
                    });
                }
                Err(problem) => items.push(bulk_agent_status_failure(&agent_id, &problem)),
            }
        }
        let total = items.len();
        let failed = total - succeeded;
        Ok(BulkAgentStatusResponse {
            items,
            total,
            succeeded,
            failed,
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

fn bulk_agent_status_failure(agent_id: &str, problem: &ApiProblem) -> BulkAgentStatusItem {
    BulkAgentStatusItem {
        agent_id: agent_id.to_owned(),
        ok: false,
        status: None,
        version: None,
        error: Some(BulkAgentStatusFailure {
            http_status: problem.status().as_u16(),
            message: problem.message.clone(),
        }),
    }
}

async fn backend_list_agent_audit_events(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentPathParams>, PathRejection>,
    query: Result<Query<AuditEventsQueryParams>, QueryRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result: ApiResult<PageData<AgentAuditEventResponse>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let subject = scope.subject.clone();
        let page_size = normalized_cursor_page_size(query.page_size)?;
        let cursor = query
            .cursor
            .as_deref()
            .map(decode_audit_event_list_cursor)
            .transpose()
            .map_err(ApiProblem::from_kernel_error)?;
        validate_audit_action_filter(query.action.as_deref())?;
        validate_audit_range(query.from.as_deref(), query.to.as_deref())?;
        let organization_id =
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
        let audit_query = AuditEventListQuery::for_agent(tenant_id, path.agent_id.clone())
            .with_organization(organization_id)
            .with_cursor_page(page_size, cursor);
        let audit_query = if let Some(action) = query.action.clone() {
            audit_query.with_action(action)
        } else {
            audit_query
        };
        let audit_query = if let Some(from) = query.from.clone() {
            audit_query.with_from(from)
        } else {
            audit_query
        };
        let audit_query = if let Some(to) = query.to.clone() {
            audit_query.with_to(to)
        } else {
            audit_query
        };
        let result = with_service(&state, move |service| {
            service.list_agent_audit_events(ListAgentAuditEventsCommand {
                query: audit_query,
                requested_by: subject,
            })
        })
        .await?;
        let items: Vec<AgentAuditEventResponse> = result
            .items
            .into_iter()
            .map(|event| AgentAuditEventResponse {
                event_id: event.event_id,
                event_type: event.event_type,
                severity: kernel_event_severity(event.severity).to_string(),
                payload: event.payload,
                occurred_at: event.occurred_at.unwrap_or_default(),
            })
            .collect();

        Ok(PageData {
            items,
            page_info: sdkwork_utils_rust::http_api::cursor_window_page_info(
                Some(page_size),
                result.next_page_token,
                result.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_list_provider_bindings(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentPathParams>, PathRejection>,
    query: Result<Query<AppListQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentProviderBindingRecordResponse>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        ensure_app_agent_readable(&state, &scope, &path.agent_id).await?;
        execute_list_provider_bindings(state, scope, query.page, query.page_size, path.agent_id)
            .await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_list_provider_bindings(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentPathParams>, PathRejection>,
    query: Result<Query<AppListQueryParams>, QueryRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result: ApiResult<PageData<AgentProviderBindingRecordResponse>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        execute_list_provider_bindings(
            state,
            RequestScope::from_context(context),
            query.page,
            query.page_size,
            path.agent_id,
        )
        .await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_add_provider_binding(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentPathParams>, PathRejection>,
    body: Result<Json<AgentProviderBindingBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentProviderBindingRecordResponse>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let organization_id = scope.organization_id_u64()?;
        ensure_agent_in_request_organization(&state, &scope, &path.agent_id).await?;
        execute_add_provider_binding(state, scope, path.agent_id, body, Some(organization_id)).await
    }
    .await;
    match result {
        Ok(data) => created_json(&web_ctx, data)
            .unwrap_or_else(|problem| problem.into_response_for(&web_ctx)),
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn backend_add_provider_binding(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentPathParams>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<AgentProviderBindingBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentProviderBindingRecordResponse>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let organization_id = scope.organization_id_u64()?;
        ensure_agent_in_request_organization(&state, &scope, &path.agent_id).await?;
        execute_add_provider_binding(state, scope, path.agent_id, body, Some(organization_id)).await
    }
    .await;
    match result {
        Ok(data) => created_json(&web_ctx, data)
            .unwrap_or_else(|problem| problem.into_response_for(&web_ctx)),
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn app_activate_provider_binding(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentBindingPathParams>, PathRejection>,
    body: Result<Json<ActivateProviderBindingBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentProviderBindingRecordResponse>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let organization_id = scope.organization_id_u64()?;
        ensure_agent_in_request_organization(&state, &scope, &path.agent_id).await?;
        execute_activate_provider_binding(state, scope, path, body, Some(organization_id)).await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_activate_provider_binding(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentBindingPathParams>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<ActivateProviderBindingBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentProviderBindingRecordResponse>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let organization_id = scope.organization_id_u64()?;
        ensure_agent_in_request_organization(&state, &scope, &path.agent_id).await?;
        execute_activate_provider_binding(state, scope, path, body, Some(organization_id)).await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_create_preview_response(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentPathParams>, PathRejection>,
    body: Result<Json<AgentPreviewResponseBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentRuntimeExecutionRecordResponse>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        execute_create_preview_response(
            state,
            RequestScope::from_context(context),
            path.agent_id,
            body,
        )
        .await
    }
    .await;
    finish_created_api_json(&web_ctx, result)
}

async fn app_create_prompt_optimization(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentPathParams>, PathRejection>,
    body: Result<Json<AgentPromptOptimizationBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentRuntimeExecutionRecordResponse>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        execute_create_prompt_optimization(
            state,
            RequestScope::from_context(context),
            path.agent_id,
            body,
        )
        .await
    }
    .await;
    finish_created_api_json(&web_ctx, result)
}

async fn app_create_agent_call(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentPathParams>, PathRejection>,
    body: Result<Json<AgentCallBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<(ResourceData<AgentCallRecordResponse>, bool)> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        execute_create_agent_call(
            state,
            RequestScope::from_context(context),
            path.agent_id,
            body,
        )
        .await
    }
    .await;
    match result {
        Ok((data, is_async)) => {
            // Async creations return 202 Accepted with the queued record;
            // sync executions keep the canonical 201 with the terminal record.
            let finish = if is_async {
                accepted_json
            } else {
                created_json
            };
            finish(&web_ctx, data).unwrap_or_else(|problem| problem.into_response_for(&web_ctx))
        }
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn app_list_agent_calls(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
    query: Result<Query<AppListAgentCallsQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentCallRecordResponse>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        ensure_app_agent_readable(&state, &scope, &agent_id).await?;
        let page_size = normalized_cursor_page_size(query.page_size)?;
        let cursor = query
            .cursor
            .as_deref()
            .map(crate::runtime_execution_cursor::decode_runtime_execution_cursor)
            .transpose()
            .map_err(ApiProblem::from_kernel_error)?;
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        let records = {
            let cursor_token = query.cursor.clone();
            let status = query.status.clone();
            with_service(&state, move |service| {
                service.list_agent_calls(
                    tenant_id,
                    organization_id,
                    agent_id.as_str(),
                    status,
                    crate::ports::PaginationParams {
                        page_size,
                        ..crate::ports::PaginationParams::default()
                    },
                    cursor_token,
                    scope.subject,
                )
            })
            .await?
        };
        let items = records
            .items
            .iter()
            .map(map_agent_call_record)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(PageData {
            items,
            page_info: sdkwork_utils_rust::http_api::cursor_window_page_info(
                Some(page_size),
                records.next_page_token,
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_get_agent_call(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentCallRecordResponse>> = async {
        let Path((agent_id, execution_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        ensure_app_agent_readable(&state, &scope, &agent_id).await?;
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        let record = with_service(&state, move |service| {
            service.get_agent_call(
                tenant_id,
                organization_id,
                agent_id.as_str(),
                execution_id.as_str(),
                scope.subject,
            )
        })
        .await?;
        Ok(ResourceData {
            item: map_agent_call_record(&record)?,
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AppUsageQueryParams {
    agent_id: Option<String>,
    session_id: Option<String>,
    model_id: Option<String>,
    from: Option<String>,
    to: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AppUsageRecordsQueryParams {
    agent_id: Option<String>,
    session_id: Option<String>,
    model_id: Option<String>,
    from: Option<String>,
    to: Option<String>,
    cursor: Option<String>,
    page_size: Option<usize>,
}

/// Backend-admin usage summary filters. `group_by` selects the reporting
/// dimension and turns the response into the totals plus per-group breakdown.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BackendUsageQueryParams {
    agent_id: Option<String>,
    session_id: Option<String>,
    model_id: Option<String>,
    user_id: Option<String>,
    department_id: Option<String>,
    application_id: Option<String>,
    from: Option<String>,
    to: Option<String>,
    group_by: Option<String>,
}

/// Backend-admin usage export filters (POST body mirrors the record filters
/// without pagination: the export walks the whole filtered window up to the
/// service-side hard cap and reports truncation explicitly).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BackendUsageExportBody {
    agent_id: Option<String>,
    session_id: Option<String>,
    model_id: Option<String>,
    user_id: Option<String>,
    department_id: Option<String>,
    application_id: Option<String>,
    from: Option<String>,
    to: Option<String>,
}

/// Backend-admin usage record filters: the summary filters plus cursor
/// pagination.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BackendUsageRecordsQueryParams {
    agent_id: Option<String>,
    session_id: Option<String>,
    model_id: Option<String>,
    user_id: Option<String>,
    department_id: Option<String>,
    application_id: Option<String>,
    from: Option<String>,
    to: Option<String>,
    cursor: Option<String>,
    page_size: Option<usize>,
}

async fn app_create_agent_version(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentPathParams>, PathRejection>,
    Extension(request_context): Extension<AgentRequestContext>,
    body: Result<Json<CreateAgentVersionBody>, JsonRejection>,
) -> Response {
    let _ = request_context;
    let result: ApiResult<ResourceData<AgentVersionResponse>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        ensure_agent_in_request_organization(&state, &scope, &path.agent_id).await?;
        let occurred_at = server_now_rfc3339();
        let record = with_service(&state, move |service| {
            service.create_agent_version(
                tenant_id,
                organization_id,
                path.agent_id.as_str(),
                body.version_id,
                body.description,
                scope.subject,
                occurred_at.as_str(),
            )
        })
        .await?;
        let item = map_agent_version(&record)?;
        Ok(ResourceData { item })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_list_agent_versions(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentPathParams>, PathRejection>,
    query: Result<Query<AppListAgentVersionsQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentVersionResponse>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        ensure_agent_in_request_organization(&state, &scope, &path.agent_id).await?;
        let page_size = normalized_cursor_page_size(query.page_size)?;
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        let cursor_token = query.cursor.clone();
        let items = with_service(&state, move |service| {
            service.list_agent_versions(
                tenant_id,
                organization_id,
                path.agent_id.as_str(),
                crate::ports::PaginationParams {
                    page_size,
                    ..crate::ports::PaginationParams::default()
                },
                cursor_token,
                scope.subject,
            )
        })
        .await?;
        let mapped = items
            .items
            .iter()
            .map(map_agent_version)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(PageData {
            items: mapped,
            page_info: sdkwork_utils_rust::http_api::cursor_window_page_info(
                Some(page_size),
                items.next_page_token,
                items.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_get_agent_version(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentVersionResponse>> = async {
        let Path((agent_id, version_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        ensure_agent_in_request_organization(&state, &scope, &agent_id).await?;
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        let record = with_service(&state, move |service| {
            service.get_agent_version(
                tenant_id,
                organization_id,
                agent_id.as_str(),
                version_id.as_str(),
                scope.subject,
            )
        })
        .await?;
        let item = map_agent_version(&record)?;
        Ok(ResourceData { item })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_activate_agent_version(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentVersionResponse>> = async {
        let Path((agent_id, version_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        ensure_agent_in_request_organization(&state, &scope, &agent_id).await?;
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        let occurred_at = server_now_rfc3339();
        let (record, _) = with_service(&state, move |service| {
            service.activate_agent_version(
                tenant_id,
                organization_id,
                agent_id.as_str(),
                version_id.as_str(),
                scope.subject,
                occurred_at.as_str(),
            )
        })
        .await?;
        let item = map_agent_version(&record)?;
        Ok(ResourceData { item })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct AppListAgentVersionsQueryParams {
    pub(crate) cursor: Option<String>,
    pub(crate) page_size: Option<usize>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateAgentVersionBody {
    version_id: String,
    #[serde(default)]
    description: Option<String>,
}

fn map_agent_version(
    record: &crate::domain::AgentVersionRecord,
) -> Result<AgentVersionResponse, ApiProblem> {
    let manifest: Value = serde_json::from_str(record.manifest_json.as_str()).map_err(|error| {
        ApiProblem::internal(format!("version manifest decode failed: {error}"))
    })?;
    let default_code_task_intent = record
        .default_code_task_intent_json
        .as_deref()
        .map(|json| serde_json::from_str(json))
        .transpose()
        .map_err(|error| ApiProblem::internal(format!("version intent decode failed: {error}")))?;
    Ok(AgentVersionResponse {
        version_id: record.version_id.clone(),
        agent_id: record.agent_id.clone(),
        version_number: record.version_number.min(i64::MAX as u64) as i64,
        manifest,
        default_code_task_intent,
        implementation_provider_id: record.implementation_provider_id.clone(),
        implementation_kind: record
            .implementation_kind
            .as_ref()
            .map(|kind| kind.as_str().to_string()),
        implementation_type: record.implementation_type.as_str().to_string(),
        description: record.description.clone(),
        created_by: record.created_by.min(i64::MAX as u64) as i64,
        created_at: record.created_at.clone(),
        activated_at: record.activated_at.clone(),
    })
}

// registry:allow §5.2.2 out-of-scope — the only outbound client in this module is
// `webhook_http_client`, which delivers to a subscription endpoint registered by
// the user. That destination is data, not a base URL this process resolves; the
// `/app/v3/api/...` paths in this file are the route table it *serves*.
static WEBHOOK_HTTP_CLIENT: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();

fn webhook_http_client() -> &'static reqwest::Client {
    WEBHOOK_HTTP_CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            // Webhook endpoints must not be reached through redirects: the
            // signature header would follow the redirect, and the redirect
            // target is not re-validated by the SSRF guard.
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap_or_else(|_| reqwest::Client::new())
    })
}

fn map_webhook_subscription(
    record: &crate::webhook::AgentWebhookRecord,
) -> AgentWebhookSubscriptionResponse {
    AgentWebhookSubscriptionResponse {
        webhook_id: record.webhook_id.clone(),
        url: record.url.clone(),
        event_types: record
            .event_types
            .iter()
            .map(|event_type| event_type.as_str().to_string())
            .collect(),
        status: record.status.as_str().to_string(),
        description: record.description.clone(),
        created_by: record.created_by.min(i64::MAX as u64) as i64,
        created_at: record.created_at.clone(),
        updated_at: record.updated_at.clone(),
    }
}

fn map_webhook_subscription_created(
    record: &crate::webhook::AgentWebhookRecord,
) -> AgentWebhookSubscriptionCreatedResponse {
    AgentWebhookSubscriptionCreatedResponse {
        webhook_id: record.webhook_id.clone(),
        url: record.url.clone(),
        event_types: record
            .event_types
            .iter()
            .map(|event_type| event_type.as_str().to_string())
            .collect(),
        status: record.status.as_str().to_string(),
        secret: record.secret.clone(),
        description: record.description.clone(),
        created_by: record.created_by.min(i64::MAX as u64) as i64,
        created_at: record.created_at.clone(),
        updated_at: record.updated_at.clone(),
    }
}

fn map_webhook_delivery(
    record: &crate::webhook::AgentWebhookDeliveryRecord,
) -> Result<AgentWebhookDeliveryResponse, ApiProblem> {
    let payload: Value = serde_json::from_str(record.payload_json.as_str())
        .map_err(|error| ApiProblem::internal(format!("webhook payload decode failed: {error}")))?;
    Ok(AgentWebhookDeliveryResponse {
        delivery_id: record.delivery_id.clone(),
        webhook_id: record.webhook_id.clone(),
        event_type: record.event_type.clone(),
        payload,
        signature: record.signature.clone(),
        status: record.status.clone(),
        response_code: record.response_code,
        error_detail: record.error_detail.clone(),
        created_at: record.created_at.clone(),
        completed_at: record.completed_at.clone(),
    })
}

fn parse_webhook_event_types(
    codes: &[String],
) -> Result<Vec<crate::webhook::AgentWebhookEventType>, ApiProblem> {
    codes
        .iter()
        .map(|code| {
            crate::webhook::AgentWebhookEventType::from_code(code).ok_or_else(|| {
                ApiProblem::validation(format!("unknown webhook event type: {code}"))
            })
        })
        .collect()
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct AppListWebhooksQueryParams {
    pub(crate) page: Option<usize>,
    pub(crate) page_size: Option<usize>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CreateWebhookSubscriptionBody {
    webhook_id: String,
    url: String,
    event_types: Vec<String>,
    #[serde(default)]
    description: Option<String>,
}

async fn app_create_webhook(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    body: Result<Json<CreateWebhookSubscriptionBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentWebhookSubscriptionCreatedResponse>> = async {
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        let created_by = scope.owner_scope()?.unwrap_or(0);
        let event_types = parse_webhook_event_types(&body.event_types)?;
        let occurred_at = server_now_rfc3339();
        let record = with_service(&state, move |service| {
            service.create_webhook_subscription(
                tenant_id,
                organization_id,
                body.webhook_id,
                body.url,
                event_types,
                body.description,
                created_by,
                scope.subject,
                occurred_at.as_str(),
            )
        })
        .await?;
        let item = map_webhook_subscription_created(&record);
        Ok(ResourceData { item })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_list_webhooks(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    query: Result<Query<AppListWebhooksQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentWebhookSubscriptionResponse>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let (page, page_size) = normalized_pagination(query.page, query.page_size)?;
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        let items = with_service(&state, move |service| {
            service.list_webhook_subscriptions(
                tenant_id,
                organization_id,
                crate::ports::PaginationParams::default()
                    .with_page_size(page_size)
                    .with_page(page),
                scope.subject,
            )
        })
        .await?;
        // API_SPEC §16.2: offset-mode pageInfo carries the real total, not a
        // placeholder. The subscription set is a low-volume config list, so
        // the count query is cheap; has_more stays derived from the page.
        let total_count = with_service(&state, move |service| {
            service.count_webhook_subscriptions(tenant_id, organization_id)
        })
        .await?;
        let has_more = (page as u64 * page_size as u64) < total_count;
        let mapped = items
            .items
            .iter()
            .map(map_webhook_subscription)
            .collect::<Vec<_>>();
        Ok(PageData {
            items: mapped,
            page_info: offset_page_info(page, page_size, total_count, has_more),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_get_webhook(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentWebhookSubscriptionResponse>> = async {
        let Path(webhook_id) = path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        let record = with_service(&state, move |service| {
            service.get_webhook_subscription(
                tenant_id,
                organization_id,
                webhook_id.as_str(),
                scope.subject,
            )
        })
        .await?;
        let item = map_webhook_subscription(&record);
        Ok(ResourceData { item })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_delete_webhook(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
) -> Response {
    let result: ApiResult<()> = async {
        let Path(webhook_id) = path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        with_service(&state, move |service| {
            service.delete_webhook_subscription(
                tenant_id,
                organization_id,
                webhook_id.as_str(),
                scope.subject,
            )
        })
        .await?;
        Ok(())
    }
    .await;
    match result {
        Ok(()) => {
            no_content(&web_ctx).unwrap_or_else(|problem| problem.into_response_for(&web_ctx))
        }
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn app_test_webhook(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentWebhookDeliveryResponse>> = async {
        let Path(webhook_id) = path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        let occurred_at = server_now_rfc3339();
        let webhook_id_for_call = webhook_id.clone();
        let outcome = with_service(&state, move |service| {
            service.test_webhook(
                tenant_id,
                organization_id,
                webhook_id_for_call.as_str(),
                scope.subject,
                occurred_at.as_str(),
            )
        })
        .await?;
        // Outbound transport: validate the endpoint against the shared SSRF
        // guard at delivery time (the subscription-time check cannot cover
        // DNS changes), then POST the signed test payload with a bounded
        // timeout and record the terminal delivery state.
        crate::network_guard::ensure_outbound_target_is_public(&outcome.url)
            .await
            .map_err(|error| ApiProblem::validation(error.0))?;
        let response = webhook_http_client()
            .post(&outcome.url)
            .header("Sdkwork-Signature", outcome.delivery.signature.clone())
            .header("Content-Type", "application/json")
            .body(outcome.delivery.payload_json.clone())
            .send()
            .await;
        let (status, response_code, error_detail) = match response {
            Ok(response) => {
                let response_code = response.status().as_u16() as i32;
                let status = if response.status().is_success() {
                    "succeeded"
                } else {
                    "failed"
                };
                (status, Some(response_code), None)
            }
            Err(error) => {
                let mut detail = error.to_string();
                detail.truncate(512);
                ("failed", None, Some(detail))
            }
        };
        let completed_at = server_now_rfc3339();
        let delivery_id = outcome.delivery.delivery_id.clone();
        let delivery = with_service(&state, move |service| {
            service.complete_webhook_delivery(
                tenant_id,
                organization_id,
                webhook_id.as_str(),
                delivery_id.as_str(),
                status,
                response_code,
                error_detail,
                completed_at.as_str(),
            )
        })
        .await?;
        let item = map_webhook_delivery(&delivery)?;
        Ok(ResourceData { item })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_get_usage_summary(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    query: Result<Query<AppUsageQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentUsageSummaryResponse>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        let filters = crate::usage::UsageFilterSet {
            agent_id: query.agent_id,
            session_id: query.session_id,
            model_id: query.model_id,
            from: query.from,
            to: query.to,
            ..crate::usage::UsageFilterSet::default()
        };
        let summary = with_service(&state, move |service| {
            service.get_usage_summary(tenant_id, organization_id, filters, None, scope.subject)
        })
        .await?;
        Ok(ResourceData {
            item: map_usage_summary(&summary),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_list_usage_records(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    query: Result<Query<AppUsageRecordsQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentUsageRecordResponse>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let page_size = normalized_cursor_page_size(query.page_size)?;
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        let filters = crate::usage::UsageFilterSet {
            agent_id: query.agent_id,
            session_id: query.session_id,
            model_id: query.model_id,
            from: query.from,
            to: query.to,
            ..crate::usage::UsageFilterSet::default()
        };
        let cursor_token = query.cursor;
        let records = with_service(&state, move |service| {
            service.list_usage_records(
                tenant_id,
                organization_id,
                filters,
                crate::ports::PaginationParams {
                    page_size,
                    ..crate::ports::PaginationParams::default()
                },
                cursor_token,
                scope.subject,
            )
        })
        .await?;
        let items = records
            .items
            .iter()
            .map(map_usage_record)
            .collect::<Vec<_>>();
        Ok(PageData {
            items,
            page_info: sdkwork_utils_rust::http_api::cursor_window_page_info(
                Some(page_size),
                records.next_page_token,
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Parses the optional `group_by` query value into the closed dimension set.
fn parse_usage_group_by(group_by: Option<String>) -> ApiResult<Option<crate::usage::UsageGroupBy>> {
    group_by
        .as_deref()
        .map(crate::usage::UsageGroupBy::parse)
        .transpose()
        .map_err(ApiProblem::from_kernel_error)
}

async fn backend_get_usage_summary(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    query: Result<Query<BackendUsageQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<ResourceData<BackendAgentUsageSummaryResponse>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        let group_by = parse_usage_group_by(query.group_by)?;
        let filters = crate::usage::UsageFilterSet {
            agent_id: query.agent_id,
            session_id: query.session_id,
            model_id: query.model_id,
            user_id: query.user_id,
            department_id: query.department_id,
            application_id: query.application_id,
            from: query.from,
            to: query.to,
        };
        let summary = with_service(&state, move |service| {
            service.get_usage_summary(tenant_id, organization_id, filters, group_by, scope.subject)
        })
        .await?;
        Ok(ResourceData {
            item: map_backend_usage_summary(&summary),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_list_usage_records(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    query: Result<Query<BackendUsageRecordsQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<BackendAgentUsageRecordResponse>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let page_size = normalized_cursor_page_size(query.page_size)?;
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        let filters = crate::usage::UsageFilterSet {
            agent_id: query.agent_id,
            session_id: query.session_id,
            model_id: query.model_id,
            user_id: query.user_id,
            department_id: query.department_id,
            application_id: query.application_id,
            from: query.from,
            to: query.to,
        };
        let cursor_token = query.cursor;
        let records = with_service(&state, move |service| {
            service.list_usage_records(
                tenant_id,
                organization_id,
                filters,
                crate::ports::PaginationParams {
                    page_size,
                    ..crate::ports::PaginationParams::default()
                },
                cursor_token,
                scope.subject,
            )
        })
        .await?;
        let items = records
            .items
            .iter()
            .map(map_backend_usage_record)
            .collect::<Vec<_>>();
        Ok(PageData {
            items,
            page_info: sdkwork_utils_rust::http_api::cursor_window_page_info(
                Some(page_size),
                records.next_page_token,
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_create_usage_export(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    body: Result<Json<BackendUsageExportBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<BackendAgentUsageExportResponse>> = async {
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id = scope.organization_id_u64()?;
        let filters = crate::usage::UsageFilterSet {
            agent_id: body.agent_id,
            session_id: body.session_id,
            model_id: body.model_id,
            user_id: body.user_id,
            department_id: body.department_id,
            application_id: body.application_id,
            from: body.from,
            to: body.to,
        };
        let export = with_service(&state, move |service| {
            service.export_usage_records(tenant_id, organization_id, filters, scope.subject)
        })
        .await?;
        Ok(ResourceData {
            item: map_backend_usage_export(&export),
        })
    }
    .await;
    finish_created_api_json(&web_ctx, result)
}

async fn open_create_preview_response(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentPathParams>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<AgentPreviewResponseBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentRuntimeExecutionRecordResponse>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        execute_create_preview_response(
            state,
            RequestScope::from_context(context),
            path.agent_id,
            body,
        )
        .await
    }
    .await;
    finish_created_api_json(&web_ctx, result)
}

async fn open_create_prompt_optimization(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentPathParams>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<AgentPromptOptimizationBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentRuntimeExecutionRecordResponse>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        execute_create_prompt_optimization(
            state,
            RequestScope::from_context(context),
            path.agent_id,
            body,
        )
        .await
    }
    .await;
    finish_created_api_json(&web_ctx, result)
}

async fn app_list_composition_slots(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentPathParams>, PathRejection>,
    query: Result<Query<ListCompositionSlotsQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentCompositionSlotRecordResponse>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let organization_id = scope.organization_id_u64()?;
        ensure_agent_in_request_organization(&state, &scope, &path.agent_id).await?;
        execute_list_composition_slots(
            state,
            scope,
            path.agent_id,
            query.page,
            query.page_size,
            Some(organization_id),
        )
        .await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_list_agent_engines(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
) -> Response {
    let result: ApiResult<ResourceData<AgentEngineCatalog>> = async {
        let scope = RequestScope::from_context(context);
        let subject = scope.subject().clone();
        let catalog =
            with_service(&state, |service| service.list_agent_engine_catalog(subject)).await?;
        Ok(ResourceData { item: catalog })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_get_agent_toolkit(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<crate::toolkit::AgentToolkitOverview>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        ensure_app_agent_readable(&state, &scope, &agent_id).await?;
        let tenant_id = scope.tenant_id_u64()?;
        let subject = scope.subject().clone();
        with_service(&state, move |service| {
            service.describe_agent_toolkit(AgentToolkitDescribeCommand {
                tenant_id,
                agent_id,
                requested_by: subject,
            })
        })
        .await
        .map(|toolkit| ResourceData { item: toolkit })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_list_mcp_servers(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    query: Result<Query<ListMcpServersQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<McpServerMarketplaceRecord>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let subject = scope.subject().clone();
        let (page, page_size) = normalized_pagination(query.page, query.page_size)?;
        let mut list_query = McpMarketplaceListQuery::for_tenant(tenant_id).with_pagination(
            PaginationParams::default()
                .with_page_size(page_size)
                .with_page(page),
        );
        if let Some(q) = query.q {
            list_query = list_query.with_q(q);
        }
        let result = with_service(&state, move |service| {
            service.list_mcp_marketplace(ListMcpMarketplaceCommand {
                query: list_query,
                requested_by: subject,
            })
        })
        .await?;
        let total_items = result.total_count.unwrap_or(0) as usize;
        Ok(PageData {
            items: result.items,
            page_info: PageInfo {
                mode: PageMode::Offset,
                page: Some(page as i32),
                page_size: Some(page_size as i32),
                total_items: Some(total_items.to_string()),
                total_pages: Some(total_pages(total_items, page_size) as i32),
                next_cursor: None,
                has_more: Some(result.has_more),
            },
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_create_composition_slot(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentPathParams>, PathRejection>,
    body: Result<Json<AgentCompositionSlotCreateRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentCompositionSlotRecordResponse>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        ensure_agent_in_request_organization(&state, &scope, &path.agent_id).await?;
        execute_create_composition_slot(state, scope, path.agent_id, body).await
    }
    .await;
    match result {
        Ok(data) => created_json(&web_ctx, data)
            .unwrap_or_else(|problem| problem.into_response_for(&web_ctx)),
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn app_get_composition_slot(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentSlotPathParams>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentCompositionSlotRecordResponse>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        ensure_agent_in_request_organization(&state, &scope, &path.agent_id).await?;
        execute_get_composition_slot(state, scope, path.agent_id, path.slot_id).await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_update_composition_slot(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentSlotPathParams>, PathRejection>,
    body: Result<Json<AgentCompositionSlotUpdateRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentCompositionSlotRecordResponse>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        ensure_agent_in_request_organization(&state, &scope, &path.agent_id).await?;
        execute_update_composition_slot(state, scope, path.agent_id, path.slot_id, body).await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_delete_composition_slot(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentSlotPathParams>, PathRejection>,
) -> Response {
    let result: ApiResult<()> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        ensure_agent_in_request_organization(&state, &scope, &path.agent_id).await?;
        execute_delete_composition_slot(state, scope, path.agent_id, path.slot_id).await
    }
    .await;
    match result {
        Ok(()) => {
            no_content(&web_ctx).unwrap_or_else(|problem| problem.into_response_for(&web_ctx))
        }
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn backend_list_composition_slots(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentPathParams>, PathRejection>,
    query: Result<Query<AppListQueryParams>, QueryRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result: ApiResult<PageData<AgentCompositionSlotRecordResponse>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let organization_id = scope.organization_id_u64()?;
        execute_list_composition_slots(
            state,
            scope,
            path.agent_id,
            query.page,
            query.page_size,
            Some(organization_id),
        )
        .await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_create_composition_slot(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentPathParams>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<AgentCompositionSlotCreateRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentCompositionSlotRecordResponse>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        ensure_agent_in_request_organization(&state, &scope, &path.agent_id).await?;
        execute_create_composition_slot(state, scope, path.agent_id, body).await
    }
    .await;
    match result {
        Ok(data) => created_json(&web_ctx, data)
            .unwrap_or_else(|problem| problem.into_response_for(&web_ctx)),
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn backend_get_composition_slot(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentSlotPathParams>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result: ApiResult<ResourceData<AgentCompositionSlotRecordResponse>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        ensure_agent_in_request_organization(&state, &scope, &path.agent_id).await?;
        execute_get_composition_slot(state, scope, path.agent_id, path.slot_id).await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_update_composition_slot(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentSlotPathParams>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<AgentCompositionSlotUpdateRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentCompositionSlotRecordResponse>> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        ensure_agent_in_request_organization(&state, &scope, &path.agent_id).await?;
        execute_update_composition_slot(state, scope, path.agent_id, path.slot_id, body).await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_delete_composition_slot(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<TenantAgentSlotPathParams>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result: ApiResult<()> = async {
        let Path(path) = path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        ensure_agent_in_request_organization(&state, &scope, &path.agent_id).await?;
        execute_delete_composition_slot(state, scope, path.agent_id, path.slot_id).await
    }
    .await;
    match result {
        Ok(()) => {
            no_content(&web_ctx).unwrap_or_else(|problem| problem.into_response_for(&web_ctx))
        }
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}
async fn execute_list_composition_slots(
    state: AgentHttpState,
    scope: RequestScope,
    agent_id: String,
    page: Option<usize>,
    page_size: Option<usize>,
    organization_id: Option<u64>,
) -> ApiResult<PageData<AgentCompositionSlotRecordResponse>> {
    let (page, page_size) = normalized_pagination(page, page_size)?;
    let tenant_id = scope.tenant_id_u64()?;
    let subject = scope.subject.clone();
    let result = with_service(&state, move |service| {
        let query = CompositionSlotListQuery::for_agent(tenant_id, agent_id);
        let query = match organization_id {
            Some(organization_id) => query.with_organization(organization_id),
            None => query,
        };
        service.list_composition_slots(AgentCompositionSlotListCommand {
            query: query.with_pagination(
                PaginationParams::default()
                    .with_page_size(page_size)
                    .with_page(page),
            ),
            requested_by: subject,
        })
    })
    .await?;
    let items: Vec<AgentCompositionSlotRecordResponse> = result
        .items
        .iter()
        .map(|record| {
            map_composition_slot_record(&AgentCompositionSlotRecordDto::from_record(record))
        })
        .collect();
    let total_items = result.total_count.unwrap_or(0) as usize;
    Ok(PageData {
        items,
        page_info: PageInfo {
            mode: PageMode::Offset,
            page: Some(page as i32),
            page_size: Some(page_size as i32),
            total_items: Some(total_items.to_string()),
            total_pages: Some(total_pages(total_items, page_size) as i32),
            next_cursor: None,
            has_more: Some(result.has_more),
        },
    })
}

async fn execute_create_composition_slot(
    state: AgentHttpState,
    scope: RequestScope,
    agent_id: String,
    body: AgentCompositionSlotCreateRequestDto,
) -> ApiResult<ResourceData<AgentCompositionSlotRecordResponse>> {
    let tenant_id = scope.tenant_id_u64()?;
    let organization_id =
        parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
    validate_requested_at(body.requested_at.as_str()).map_err(ApiProblem::from_kernel_error)?;
    let slot_kind = AgentCompositionSlotKind::try_from_str(body.slot_kind.as_str())
        .ok_or_else(|| ApiProblem::bad_request("invalid slotKind"))?;
    let target_module = AgentCompositionTargetModule::try_from_str(body.target_module.as_str())
        .ok_or_else(|| ApiProblem::bad_request("invalid targetModule"))?;
    let command = AgentCompositionSlotCreateCommand {
        tenant_id,
        organization_id,
        agent_id,
        slot_id: body.slot_id,
        slot_kind,
        target_module,
        target_ref: body.target_ref,
        target_version_ref: body.target_version_ref,
        priority: body.priority.unwrap_or(0),
        enabled: body.enabled.unwrap_or(true),
        policy_json: body.policy_json.unwrap_or_else(|| "{}".to_string()),
        requested_by: scope.subject,
        requested_at: body.requested_at,
    };
    let record = with_service(&state, move |service| {
        service.create_composition_slot(command)
    })
    .await?;
    Ok(ResourceData {
        item: map_composition_slot_record(&AgentCompositionSlotRecordDto::from_record(&record)),
    })
}

async fn execute_get_composition_slot(
    state: AgentHttpState,
    scope: RequestScope,
    agent_id: String,
    slot_id: String,
) -> ApiResult<ResourceData<AgentCompositionSlotRecordResponse>> {
    let tenant_id = scope.tenant_id_u64()?;
    let organization_id = scope.organization_id_u64()?;
    let command = AgentCompositionSlotGetCommand {
        tenant_id,
        organization_id,
        agent_id,
        slot_id,
        requested_by: scope.subject,
    };
    let record = with_service(&state, move |service| service.get_composition_slot(command)).await?;
    Ok(ResourceData {
        item: map_composition_slot_record(&AgentCompositionSlotRecordDto::from_record(&record)),
    })
}

async fn execute_update_composition_slot(
    state: AgentHttpState,
    scope: RequestScope,
    agent_id: String,
    slot_id: String,
    body: AgentCompositionSlotUpdateRequestDto,
) -> ApiResult<ResourceData<AgentCompositionSlotRecordResponse>> {
    let tenant_id = scope.tenant_id_u64()?;
    let organization_id = scope.organization_id_u64()?;
    validate_requested_at(body.requested_at.as_str()).map_err(ApiProblem::from_kernel_error)?;
    let expected_version = body
        .expected_version
        .as_deref()
        .map(parse_expected_version)
        .transpose()
        .map_err(ApiProblem::from_kernel_error)?;
    let slot_kind = body
        .slot_kind
        .as_deref()
        .map(|value| {
            AgentCompositionSlotKind::try_from_str(value)
                .ok_or_else(|| KernelError::validation("invalid slotKind"))
        })
        .transpose()
        .map_err(ApiProblem::from_kernel_error)?;
    let target_module = body
        .target_module
        .as_deref()
        .map(|value| {
            AgentCompositionTargetModule::try_from_str(value)
                .ok_or_else(|| KernelError::validation("invalid targetModule"))
        })
        .transpose()
        .map_err(ApiProblem::from_kernel_error)?;
    let command = AgentCompositionSlotUpdateCommand {
        tenant_id,
        organization_id,
        agent_id,
        slot_id,
        expected_version,
        slot_kind,
        target_module,
        target_ref: body.target_ref,
        target_version_ref: body.target_version_ref,
        priority: body.priority,
        enabled: body.enabled,
        policy_json: body.policy_json,
        requested_by: scope.subject,
        requested_at: body.requested_at,
    };
    let record = with_service(&state, move |service| {
        service.update_composition_slot(command)
    })
    .await?;
    Ok(ResourceData {
        item: map_composition_slot_record(&AgentCompositionSlotRecordDto::from_record(&record)),
    })
}

async fn execute_delete_composition_slot(
    state: AgentHttpState,
    scope: RequestScope,
    agent_id: String,
    slot_id: String,
) -> ApiResult<()> {
    let tenant_id = scope.tenant_id_u64()?;
    let organization_id = scope.organization_id_u64()?;
    let command = AgentCompositionSlotDeleteCommand {
        tenant_id,
        organization_id,
        agent_id,
        slot_id,
        expected_version: None,
        requested_by: scope.subject,
        requested_at: server_requested_at(),
    };
    with_service(&state, move |service| {
        service.delete_composition_slot(command)
    })
    .await?;
    Ok(())
}

fn map_composition_slot_record(
    record: &AgentCompositionSlotRecordDto,
) -> AgentCompositionSlotRecordResponse {
    AgentCompositionSlotRecordResponse {
        id: record.id.clone(),
        tenant_id: record.tenant_id.clone(),
        organization_id: record.organization_id.clone(),
        agent_id: record.agent_id.clone(),
        slot_id: record.slot_id.clone(),
        slot_kind: record.slot_kind.clone(),
        target_module: record.target_module.clone(),
        target_ref: record.target_ref.clone(),
        target_version_ref: record.target_version_ref.clone(),
        priority: record.priority,
        enabled: record.enabled,
        policy_json: record.policy_json.clone(),
        status: record.status.clone(),
        version: record.version.clone(),
        created_at: record.created_at.clone(),
        updated_at: record.updated_at.clone(),
        deleted_at: record.deleted_at.clone(),
    }
}

// ===========================================================================
// Project handlers - App API
// ===========================================================================

async fn app_ensure_default_workspace(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    body: Result<Json<AppEnsureDefaultWorkspaceBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentWorkspaceRecordResponse>> = async {
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let command = EnsureDefaultWorkspaceCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            owner_user_id,
            default_name: body.name,
            requested_by: scope.subject,
            requested_at: server_requested_at(),
        };
        let record = with_service(&state, move |service| {
            service.ensure_default_workspace(command)
        })
        .await?;
        Ok(ResourceData {
            item: workspace_response(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_create_workspace(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    body: Result<Json<AppCreateWorkspaceBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentWorkspaceRecordResponse>> = async {
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let command = CreateWorkspaceCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            owner_user_id,
            name: body.name,
            description: body.description,
            requested_by: scope.subject,
            requested_at: server_requested_at(),
        };
        let record = with_service(&state, move |service| service.create_workspace(command)).await?;
        Ok(ResourceData {
            item: workspace_response(&record),
        })
    }
    .await;
    finish_created_api_json(&web_ctx, result)
}

async fn app_get_workspace(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    workspace_id: Result<Path<String>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentWorkspaceRecordResponse>> = async {
        let Path(workspace_id) = workspace_id.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let command = GetWorkspaceCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            workspace_id,
            owner_user_id,
            requested_by: scope.subject,
        };
        let record = with_service(&state, move |service| service.get_workspace(command)).await?;
        Ok(ResourceData {
            item: workspace_response(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_update_workspace(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    workspace_id: Result<Path<String>, PathRejection>,
    body: Result<Json<AppUpdateWorkspaceBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentWorkspaceRecordResponse>> = async {
        let Path(workspace_id) = workspace_id.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let command = UpdateWorkspaceCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            workspace_id,
            owner_user_id,
            expected_version: body
                .expected_version
                .as_deref()
                .map(parse_expected_version)
                .transpose()
                .map_err(ApiProblem::from_kernel_error)?,
            name: body.name,
            description: body.description,
            requested_by: scope.subject,
            requested_at: server_requested_at(),
        };
        let record = with_service(&state, move |service| service.update_workspace(command)).await?;
        Ok(ResourceData {
            item: workspace_response(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_archive_workspace(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    workspace_id: Result<Path<String>, PathRejection>,
    body: Result<Json<AppWorkspaceMutationBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentWorkspaceRecordResponse>> = async {
        let Path(workspace_id) = workspace_id.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let command = WorkspaceMutationCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            workspace_id,
            owner_user_id,
            expected_version: body
                .expected_version
                .as_deref()
                .map(parse_expected_version)
                .transpose()
                .map_err(ApiProblem::from_kernel_error)?,
            requested_by: scope.subject,
            requested_at: server_requested_at(),
        };
        let record =
            with_service(&state, move |service| service.archive_workspace(command)).await?;
        Ok(ResourceData {
            item: workspace_response(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_delete_workspace(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    workspace_id: Result<Path<String>, PathRejection>,
    query: Result<Query<AppDeleteWorkspaceQuery>, QueryRejection>,
) -> Response {
    let result: ApiResult<()> = async {
        let Path(workspace_id) = workspace_id.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let command = WorkspaceMutationCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            workspace_id,
            owner_user_id,
            expected_version: query
                .expected_version
                .as_deref()
                .map(parse_expected_version)
                .transpose()
                .map_err(ApiProblem::from_kernel_error)?,
            requested_by: scope.subject,
            requested_at: server_requested_at(),
        };
        with_service(&state, move |service| service.delete_workspace(command)).await?;
        Ok(())
    }
    .await;
    match result {
        Ok(()) => {
            no_content(&web_ctx).unwrap_or_else(|problem| problem.into_response_for(&web_ctx))
        }
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn app_list_workspaces(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    query: Result<Query<AppListWorkspacesQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentWorkspaceRecordResponse>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let (page, page_size) = normalized_pagination(query.page, query.page_size)?;
        let mut workspace_query = WorkspaceListQuery::for_owner(
            scope.tenant_id_u64()?,
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?,
            owner_user_id,
        )
        .with_pagination(
            PaginationParams::default()
                .with_page_size(page_size)
                .with_page(page),
        );
        workspace_query.status = query
            .status
            .as_deref()
            .map(parse_workspace_status)
            .transpose()?;
        workspace_query.include_deleted = query.include_deleted.unwrap_or(false);
        let records = with_service(&state, move |service| {
            service.list_workspaces(ListWorkspacesCommand {
                query: workspace_query,
                requested_by: scope.subject,
            })
        })
        .await?;
        Ok(PageData {
            items: records.items.iter().map(workspace_response).collect(),
            page_info: offset_page_info(
                page,
                page_size,
                records.total_count.unwrap_or(0),
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_list_projects(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    query: Result<Query<AppListProjectsQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentProjectRecordResponse>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id =
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
        let owner_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let (page, page_size) = normalized_pagination(query.page, query.page_size)?;
        let mut project_query = ProjectListQuery::for_organization(tenant_id, organization_id)
            .for_owner(owner_user_id)
            .with_pagination(
                PaginationParams::default()
                    .with_page_size(page_size)
                    .with_page(page),
            );
        if query.name_exact.is_some() && query.workspace_id.is_none() {
            return Err(ApiProblem::validation(
                "workspaceId is required when name_exact is provided",
            ));
        }
        if let Some(workspace_id) = query.workspace_id {
            project_query = project_query.for_workspace(workspace_id);
        }
        if let Some(exact_name) = query.name_exact {
            if exact_name.trim().len() > 255 {
                return Err(ApiProblem::validation("name_exact exceeds 255 bytes"));
            }
            project_query = project_query.with_exact_name(exact_name);
        }
        if let Some(search) = query.q {
            project_query = project_query.with_search(search);
        }
        if let Some(status) = query.status {
            project_query = project_query.with_status(parse_project_status(&status)?);
        }
        project_query.include_deleted = query.include_deleted.unwrap_or(false);
        let records = with_service(&state, move |service| {
            service.list_projects(ListProjectsCommand {
                query: project_query,
                requested_by: scope.subject,
            })
        })
        .await?;
        Ok(PageData {
            items: records.items.iter().map(project_response).collect(),
            page_info: offset_page_info(
                page,
                page_size,
                records.total_count.unwrap_or(0),
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_create_project(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    body: Result<Json<AppCreateProjectBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentProjectRecordResponse>> = async {
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let command = CreateProjectCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            project_id: body.project_id.unwrap_or_default(),
            workspace_id: body.workspace_id,
            owner_user_id,
            name: body.name,
            description: body.description,
            visibility: parse_project_visibility(body.visibility.as_deref().unwrap_or("private"))?,
            drive_access_mode: parse_project_drive_access(
                body.drive_access_mode.as_deref().unwrap_or("owner_library"),
            )?,
            default_agent_id: body.default_agent_id,
            default_model_id: body.default_model_id,
            requested_by: scope.subject,
            requested_at: server_requested_at(),
        };
        let record = with_service(&state, move |service| service.create_project(command)).await?;
        Ok(ResourceData {
            item: project_response(&record),
        })
    }
    .await;
    finish_created_api_json(&web_ctx, result)
}

async fn app_import_project(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    body: Result<Json<AppImportProjectBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentProjectRecordResponse>> = async {
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let command = ImportProjectCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            workspace_id: body.workspace_id,
            project_id: body.project_id.unwrap_or_default(),
            owner_user_id,
            name: body.name,
            description: body.description,
            source_kind: body.source_kind,
            source_ref: body.source_ref,
            drive_space_id: body.drive_space_id,
            drive_root_entry_id: body.drive_root_entry_id,
            drive_logical_path: body.drive_logical_path.unwrap_or_default(),
            requested_by: scope.subject,
            requested_at: server_requested_at(),
        };
        let record = with_service(&state, move |service| service.import_project(command)).await?;
        Ok(ResourceData {
            item: project_response(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_get_project(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    project_id: Result<Path<String>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentProjectRecordResponse>> = async {
        let Path(project_id) = project_id.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = GetProjectCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            project_id,
            owner_scope: scope.owner_scope()?,
            requested_by: scope.subject,
        };
        let record = with_service(&state, move |service| service.get_project(command)).await?;
        Ok(ResourceData {
            item: project_response(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_update_project(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    project_id: Result<Path<String>, PathRejection>,
    body: Result<Json<AppUpdateProjectBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentProjectRecordResponse>> = async {
        let Path(project_id) = project_id.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let requested_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let command = UpdateProjectCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            project_id,
            owner_scope: Some(requested_user_id),
            expected_version: body
                .expected_version
                .as_deref()
                .map(parse_expected_version)
                .transpose()
                .map_err(ApiProblem::from_kernel_error)?,
            name: body.name,
            description: body.description,
            visibility: body
                .visibility
                .as_deref()
                .map(parse_project_visibility)
                .transpose()?,
            drive_access_mode: body
                .drive_access_mode
                .as_deref()
                .map(parse_project_drive_access)
                .transpose()?,
            default_agent_id: body.default_agent_id,
            default_model_id: body.default_model_id,
            requested_user_id,
            requested_by: scope.subject,
            requested_at: server_requested_at(),
        };
        let record = with_service(&state, move |service| service.update_project(command)).await?;
        Ok(ResourceData {
            item: project_response(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_archive_project(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    project_id: Result<Path<String>, PathRejection>,
    body: Result<Json<AppProjectMutationBody>, JsonRejection>,
) -> Response {
    app_mutate_project(state, context, web_ctx, project_id, body, false).await
}

async fn app_delete_project(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    project_id: Result<Path<String>, PathRejection>,
) -> Response {
    let result: ApiResult<()> = async {
        let Path(project_id) = project_id.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let requested_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let command = ProjectMutationCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            project_id,
            owner_scope: Some(requested_user_id),
            expected_version: None,
            requested_user_id,
            requested_by: scope.subject,
            requested_at: server_requested_at(),
        };
        with_service(&state, move |service| service.delete_project(command)).await?;
        Ok(())
    }
    .await;
    match result {
        Ok(()) => {
            no_content(&web_ctx).unwrap_or_else(|problem| problem.into_response_for(&web_ctx))
        }
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn app_mutate_project(
    state: AgentHttpState,
    context: AgentRequestContext,
    web_ctx: sdkwork_web_core::WebRequestContext,
    project_id: Result<Path<String>, PathRejection>,
    body: Result<Json<AppProjectMutationBody>, JsonRejection>,
    _delete_project: bool,
) -> Response {
    let result: ApiResult<ResourceData<AgentProjectRecordResponse>> = async {
        let Path(project_id) = project_id.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let requested_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let command = ProjectMutationCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            project_id,
            owner_scope: Some(requested_user_id),
            expected_version: body
                .expected_version
                .as_deref()
                .map(parse_expected_version)
                .transpose()
                .map_err(ApiProblem::from_kernel_error)?,
            requested_user_id,
            requested_by: scope.subject,
            requested_at: server_requested_at(),
        };
        let record = with_service(&state, move |service| service.archive_project(command)).await?;
        Ok(ResourceData {
            item: project_response(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

fn project_response(record: &AgentProjectRecord) -> AgentProjectRecordResponse {
    AgentProjectRecordResponse {
        id: record.id.to_string(),
        project_id: record.project_id.clone(),
        workspace_id: record.workspace_id.clone(),
        tenant_id: record.tenant_id.to_string(),
        organization_id: record.organization_id.to_string(),
        owner_user_id: record.owner_user_id.to_string(),
        name: record.name.clone(),
        description: record.description.clone(),
        visibility: record.visibility.as_str().to_string(),
        status: record.status.as_str().to_string(),
        drive_access_mode: record.drive_access_mode.as_str().to_string(),
        default_agent_id: record.default_agent_id.clone(),
        default_model_id: record.default_model_id.clone(),
        import_source_kind: record.import_source_kind.clone(),
        import_source_ref: record.import_source_ref.clone(),
        drive_space_id: record.drive_space_id.clone(),
        drive_root_entry_id: record.drive_root_entry_id.clone(),
        drive_logical_path: record.drive_logical_path.clone(),
        version: record.version.to_string(),
        created_at: record.created_at.clone(),
        updated_at: record.updated_at.clone(),
        archived_at: record.archived_at.clone(),
    }
}

fn workspace_response(record: &AgentWorkspaceRecord) -> AgentWorkspaceRecordResponse {
    AgentWorkspaceRecordResponse {
        id: record.id.to_string(),
        workspace_id: record.workspace_id.clone(),
        tenant_id: record.tenant_id.to_string(),
        organization_id: record.organization_id.to_string(),
        owner_user_id: record.owner_user_id.to_string(),
        name: record.name.clone(),
        description: record.description.clone(),
        is_default: record.is_default,
        status: record.status.as_str().to_string(),
        version: record.version.to_string(),
        created_at: record.created_at.clone(),
        updated_at: record.updated_at.clone(),
        archived_at: record.archived_at.clone(),
    }
}

async fn app_list_project_composition_slots(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    project_id: Result<Path<String>, PathRejection>,
    query: Result<Query<AppListProjectCompositionSlotsQuery>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentProjectCompositionSlotRecordResponse>> = async {
        let Path(project_id) = project_id.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let (page, page_size) = normalized_pagination(query.page, query.page_size)?;
        let mut slot_query = ProjectCompositionSlotListQuery::for_project(
            scope.tenant_id_u64()?,
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?,
            project_id,
        )
        .with_pagination(
            PaginationParams::default()
                .with_page_size(page_size)
                .with_page(page),
        );
        slot_query.slot_kind = query
            .slot_kind
            .as_deref()
            .map(parse_project_composition_slot_kind)
            .transpose()?;
        slot_query.enabled = query.enabled;
        let records = with_service(&state, move |service| {
            service.list_project_composition_slots(ListProjectCompositionSlotsCommand {
                query: slot_query,
                owner_scope: Some(owner_user_id),
                requested_by: scope.subject,
            })
        })
        .await?;
        Ok(PageData {
            items: records
                .items
                .iter()
                .map(project_composition_slot_response)
                .collect(),
            page_info: offset_page_info(
                page,
                page_size,
                records.total_count.unwrap_or(0),
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_create_project_composition_slot(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    project_id: Result<Path<String>, PathRejection>,
    body: Result<Json<AppCreateProjectCompositionSlotBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentProjectCompositionSlotRecordResponse>> = async {
        let Path(project_id) = project_id.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let requested_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let command = CreateProjectCompositionSlotCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            project_id,
            slot_id: body.slot_id,
            slot_kind: parse_project_composition_slot_kind(&body.slot_kind)?,
            target_module: parse_project_composition_target_module(&body.target_module)?,
            target_ref: body.target_ref,
            target_version_ref: body.target_version_ref,
            priority: body.priority.unwrap_or(0),
            enabled: body.enabled.unwrap_or(true),
            policy_json: body.policy_json.unwrap_or_else(|| "{}".to_string()),
            owner_scope: Some(requested_user_id),
            requested_user_id,
            requested_by: scope.subject,
            requested_at: server_requested_at(),
        };
        let record = with_service(&state, move |service| {
            service.create_project_composition_slot(command)
        })
        .await?;
        Ok(ResourceData {
            item: project_composition_slot_response(&record),
        })
    }
    .await;
    finish_created_api_json(&web_ctx, result)
}

async fn app_get_project_composition_slot(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentProjectCompositionSlotRecordResponse>> = async {
        let Path((project_id, slot_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = GetProjectCompositionSlotCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            project_id,
            slot_id,
            owner_scope: scope.owner_scope()?,
            requested_by: scope.subject,
        };
        let record = with_service(&state, move |service| {
            service.get_project_composition_slot(command)
        })
        .await?;
        Ok(ResourceData {
            item: project_composition_slot_response(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_update_project_composition_slot(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    body: Result<Json<AppUpdateProjectCompositionSlotBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentProjectCompositionSlotRecordResponse>> = async {
        let Path((project_id, slot_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        if body.target_version_ref.is_some() && body.clear_target_version_ref.unwrap_or(false) {
            return Err(ApiProblem::validation(
                "targetVersionRef and clearTargetVersionRef cannot be supplied together",
            ));
        }
        let scope = RequestScope::from_context(context);
        let requested_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let target_version_ref = if body.clear_target_version_ref.unwrap_or(false) {
            Some(None)
        } else {
            body.target_version_ref.map(Some)
        };
        let command = UpdateProjectCompositionSlotCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            project_id,
            slot_id,
            expected_version: body
                .expected_version
                .as_deref()
                .map(parse_expected_version)
                .transpose()
                .map_err(ApiProblem::from_kernel_error)?,
            slot_kind: body
                .slot_kind
                .as_deref()
                .map(parse_project_composition_slot_kind)
                .transpose()?,
            target_module: body
                .target_module
                .as_deref()
                .map(parse_project_composition_target_module)
                .transpose()?,
            target_ref: body.target_ref,
            target_version_ref,
            priority: body.priority,
            enabled: body.enabled,
            policy_json: body.policy_json,
            owner_scope: Some(requested_user_id),
            requested_user_id,
            requested_by: scope.subject,
            requested_at: server_requested_at(),
        };
        let record = with_service(&state, move |service| {
            service.update_project_composition_slot(command)
        })
        .await?;
        Ok(ResourceData {
            item: project_composition_slot_response(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_delete_project_composition_slot(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<AppDeleteProjectCompositionSlotQuery>, QueryRejection>,
) -> Response {
    let result: ApiResult<()> = async {
        let Path((project_id, slot_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let requested_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let command = DeleteProjectCompositionSlotCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            project_id,
            slot_id,
            expected_version: query
                .expected_version
                .as_deref()
                .map(parse_expected_version)
                .transpose()
                .map_err(ApiProblem::from_kernel_error)?,
            owner_scope: Some(requested_user_id),
            requested_user_id,
            requested_by: scope.subject,
            requested_at: server_requested_at(),
        };
        with_service(&state, move |service| {
            service.delete_project_composition_slot(command)
        })
        .await?;
        Ok(())
    }
    .await;
    match result {
        Ok(()) => {
            no_content(&web_ctx).unwrap_or_else(|problem| problem.into_response_for(&web_ctx))
        }
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

fn project_composition_slot_response(
    record: &AgentProjectCompositionSlotRecord,
) -> AgentProjectCompositionSlotRecordResponse {
    AgentProjectCompositionSlotRecordResponse {
        id: record.id.to_string(),
        tenant_id: record.tenant_id.to_string(),
        organization_id: record.organization_id.to_string(),
        project_id: record.project_id.clone(),
        slot_id: record.slot_id.clone(),
        slot_kind: record.slot_kind.as_str().to_string(),
        target_module: record.target_module.as_str().to_string(),
        target_ref: record.target_ref.clone(),
        target_version_ref: record.target_version_ref.clone(),
        priority: record.priority,
        enabled: record.enabled,
        policy_json: record.policy_json.clone(),
        created_by: record.created_by.to_string(),
        updated_by: record.updated_by.to_string(),
        version: record.version.to_string(),
        created_at: record.created_at.clone(),
        updated_at: record.updated_at.clone(),
    }
}

fn parse_project_composition_slot_kind(value: &str) -> ApiResult<AgentCompositionSlotKind> {
    AgentCompositionSlotKind::try_from_str(value)
        .ok_or_else(|| ApiProblem::validation("invalid project composition slot kind"))
}

fn parse_project_composition_target_module(value: &str) -> ApiResult<AgentCompositionTargetModule> {
    AgentCompositionTargetModule::try_from_str(value)
        .ok_or_else(|| ApiProblem::validation("invalid project composition target module"))
}

fn parse_project_status(value: &str) -> ApiResult<AgentProjectStatus> {
    match value {
        "active" => Ok(AgentProjectStatus::Active),
        "archived" => Ok(AgentProjectStatus::Archived),
        "deleted" => Ok(AgentProjectStatus::Deleted),
        _ => Err(ApiProblem::validation("invalid project status")),
    }
}

fn parse_workspace_status(value: &str) -> ApiResult<AgentWorkspaceStatus> {
    match value {
        "active" => Ok(AgentWorkspaceStatus::Active),
        "archived" => Ok(AgentWorkspaceStatus::Archived),
        "deleted" => Ok(AgentWorkspaceStatus::Deleted),
        _ => Err(ApiProblem::validation("invalid workspace status")),
    }
}

fn parse_project_visibility(value: &str) -> ApiResult<AgentProjectVisibility> {
    match value {
        "private" => Ok(AgentProjectVisibility::Private),
        "organization" => Ok(AgentProjectVisibility::Organization),
        "shared" => Ok(AgentProjectVisibility::Shared),
        _ => Err(ApiProblem::validation("invalid project visibility")),
    }
}

fn parse_project_drive_access(value: &str) -> ApiResult<AgentProjectDriveAccessMode> {
    match value {
        "disabled" => Ok(AgentProjectDriveAccessMode::Disabled),
        "owner_library" => Ok(AgentProjectDriveAccessMode::OwnerLibrary),
        "explicit_resources" => Ok(AgentProjectDriveAccessMode::ExplicitResources),
        _ => Err(ApiProblem::validation("invalid project drive access mode")),
    }
}

// ===========================================================================
// Session handlers  - App API
// ===========================================================================

async fn app_list_session_activity_summaries(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    query: Result<Query<AppListSessionActivitySummariesQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<SessionActivitySummaryDto>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let page_size = query.page_size.unwrap_or(20);
        if page_size == 0 || page_size > MAX_PAGE_SIZE {
            return Err(ApiProblem::invalid_parameter(
                "page_size must be between 1 and 200",
            ));
        }

        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id =
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
        let owner_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let cursor = match query.cursor.as_deref() {
            Some(cursor) if !(1..=2048).contains(&cursor.chars().count()) => {
                return Err(ApiProblem::invalid_parameter(
                    "cursor must be between 1 and 2048 characters",
                ));
            }
            cursor => cursor,
        };
        let cursor = cursor
            .map(decode_session_activity_cursor)
            .transpose()
            .map_err(|error| ApiProblem::invalid_parameter(error.message()))?;

        let validate_scope_id =
            |value: Option<String>, field_name: &str, prefix: &str| -> ApiResult<Option<String>> {
                if let Some(value) = value {
                    validate_standard_id(&value, field_name, Some(prefix))
                        .map_err(|error| ApiProblem::invalid_parameter(error.message()))?;
                    Ok(Some(value))
                } else {
                    Ok(None)
                }
            };
        let workspace_id = validate_scope_id(query.workspace_id, "workspace_id", "workspace.")?;
        let project_id = validate_scope_id(query.project_id, "project_id", "project.")?;
        let agent_id = validate_scope_id(query.agent_id, "agent_id", "agent.")?;

        let mut activity_query =
            SessionActivitySummaryListQuery::for_owner(tenant_id, organization_id, owner_user_id)
                .with_page_size(page_size);
        if let Some(workspace_id) = workspace_id {
            activity_query = activity_query.for_workspace(workspace_id);
        }
        if let Some(project_id) = project_id {
            activity_query = activity_query.for_project(project_id);
        }
        if let Some(agent_id) = agent_id {
            activity_query = activity_query.for_agent(agent_id);
        }
        if let Some(cursor) = cursor {
            if cursor.scope_fingerprint != activity_query.scope_fingerprint() {
                return Err(ApiProblem::invalid_parameter(
                    "cursor does not belong to the requested Session activity scope",
                ));
            }
            activity_query = activity_query.after(cursor);
        }

        let records = with_service(&state, move |service| {
            service.list_session_activity_summaries(ListSessionActivitySummariesCommand {
                query: activity_query,
                requested_by: scope.subject,
            })
        })
        .await?;
        let items = records
            .items
            .into_iter()
            .map(enrich_provider_session_activity)
            .map(|record| SessionActivitySummaryDto::from_record(&record))
            .collect::<KernelResult<Vec<_>>>()
            .map_err(ApiProblem::from_kernel_error)?;
        Ok(PageData {
            items,
            page_info: PageInfo {
                mode: PageMode::Cursor,
                page: None,
                page_size: Some(page_size as i32),
                total_items: None,
                total_pages: None,
                next_cursor: records.next_page_token,
                has_more: Some(records.has_more),
            },
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

fn enrich_provider_session_activity(
    summary: SessionActivitySummaryRecord,
) -> SessionActivitySummaryRecord {
    let Some(provider_session_id) = summary.provider_identity.provider_session_id.as_deref() else {
        return summary;
    };
    let observation = engine_key_for_provider_identity(
        summary.provider_identity.provider_binding_id.as_deref(),
        summary.provider_identity.provider_id.as_deref(),
    )
    .and_then(|engine_key| {
        shared_agent_engine_host().map(|host| {
            host.get_provider_session_activity(engine_key, provider_session_id)
                .map(|snapshot| {
                    SessionProviderActivityObservation::from_provider_snapshot(
                        provider_session_id,
                        snapshot,
                    )
                })
                .unwrap_or_else(|error| {
                    tracing::warn!(
                        target: "sdkwork.agents.session_activity",
                        engine_key,
                        provider_session_id,
                        error = %error,
                        "provider Session activity observation is unavailable"
                    );
                    SessionProviderActivityObservation::unavailable(provider_session_id)
                })
        })
    })
    .unwrap_or_else(|| SessionProviderActivityObservation::unavailable(provider_session_id));
    summary.with_provider_activity(observation)
}

async fn app_list_sessions(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
    query: Result<Query<AppListSessionsQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentSessionRecordDto>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let page_size = normalized_cursor_page_size(query.page_size)?;
        let cursor = query
            .cursor
            .as_deref()
            .map(decode_session_list_cursor)
            .transpose()
            .map_err(ApiProblem::from_kernel_error)?;
        let mut command = ListSessionsRequestDto {
            tenant_id: scope.tenant_id,
            owner_user_id: Some(scope.owner_user_id),
            status: query.status,
            include_archived: query.include_archived.unwrap_or(false),
        }
        .into_command(scope.subject)
        .map_err(ApiProblem::from_kernel_error)?;
        command.query = command
            .query
            .for_organization(
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
            )
            .for_agent(agent_id)
            .with_cursor_page(page_size, cursor);
        if let Some(project_id) = query.project_id {
            command.query = command.query.for_project(project_id);
        }
        let records = with_service(&state, move |service| service.list_sessions(command)).await?;
        Ok(PageData {
            items: records
                .items
                .iter()
                .map(AgentSessionRecordDto::from_record)
                .collect(),
            page_info: sdkwork_utils_rust::http_api::cursor_window_page_info(
                Some(page_size),
                records.next_page_token,
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_list_project_sessions(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    project_id: Result<Path<String>, PathRejection>,
    query: Result<Query<ListProjectSessionsQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentSessionRecordDto>> = async {
        let Path(project_id) = project_id.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let organization_id =
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
        let owner_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let page_size = normalized_cursor_page_size(query.page_size)?;
        let cursor = query
            .cursor
            .as_deref()
            .map(decode_session_list_cursor)
            .transpose()
            .map_err(ApiProblem::from_kernel_error)?;
        let mut command = ListSessionsRequestDto {
            tenant_id: scope.tenant_id,
            owner_user_id: Some(owner_user_id.to_string()),
            status: query.status,
            include_archived: query.include_archived.unwrap_or(false),
        }
        .into_command(scope.subject.clone())
        .map_err(ApiProblem::from_kernel_error)?;
        command.query = command
            .query
            .for_organization(organization_id)
            .for_project(project_id.clone())
            .with_cursor_page(page_size, cursor);
        let records = with_service(&state, move |service| service.list_sessions(command)).await?;
        Ok(PageData {
            items: records
                .items
                .iter()
                .map(AgentSessionRecordDto::from_record)
                .collect(),
            page_info: sdkwork_utils_rust::http_api::cursor_window_page_info(
                Some(page_size),
                records.next_page_token,
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_synchronize_project_sessions(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    project_id: Result<Path<String>, PathRejection>,
) -> Response {
    use crate::provider_session_sync::{
        clear_provider_session_sync_in_flight, mark_provider_session_sync_in_flight,
        provider_session_sync_cache_key, read_completed_provider_session_sync,
        synchronize_project_provider_sessions, synchronize_project_provider_sessions_at_cwd,
        ProviderSessionSynchronizationResult, PROVIDER_SESSION_SYNC_REFRESH_TTL,
    };

    let trace_id = web_ctx.resolved_trace_id();
    let result: Result<Response, ApiProblem> = async {
        let Path(project_id) = project_id.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id =
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
        let owner_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let subject = scope.subject;
        let subject_for_project = subject.clone();
        let provider_session_cwd_resolver = state.provider_session_cwd_resolver.clone();
        // Project validation and cwd resolution stay in the request (fast);
        // the provider discovery scan and the inventory sweeps run on a
        // background worker so a cold synchronization never occupies an HTTP
        // request for up to the 15-second reconciliation timeout.
        let project = with_owned_service(&state, move |service| {
            service.get_project(GetProjectCommand {
                tenant_id,
                organization_id,
                project_id: project_id.clone(),
                owner_scope: Some(owner_user_id),
                requested_by: subject_for_project,
            })
        })
        .await?;
        let exact_cwd = provider_session_cwd_resolver
            .as_ref()
            .map(|resolver| {
                resolver.resolve_project_cwd(
                    &sdkwork_agents_runtime_facade::ProviderSessionProjectCwdSelector {
                        tenant_id: project.tenant_id,
                        organization_id: project.organization_id,
                        owner_user_id: project.owner_user_id,
                        project_id: project.project_id.clone(),
                        project_name: project.name.clone(),
                    },
                )
            })
            .transpose()
            .map_err(crate::provider_session_sync::runtime_facade_error)
            .map_err(ApiProblem::from_kernel_error)?
            .flatten();
        let cache_key = provider_session_sync_cache_key(&project);
        let project_id_dto = project.project_id.clone();
        // Fast path: a completed synchronization inside the refresh window is
        // returned immediately with the cached outcome.
        if let Some(cached) = read_completed_provider_session_sync(&cache_key) {
            if cached.completed_at.elapsed() < PROVIDER_SESSION_SYNC_REFRESH_TTL {
                tracing::debug!(
                    target: "sdkwork.agents.provider_session_sync",
                    project_id = %project.project_id,
                    "provider Session synchronization served from the refresh cache"
                );
                let item = ProjectSessionSynchronizationResultDto::from_result(
                    &cached.result,
                    project_id_dto,
                    "completed",
                );
                return Ok(crate::response::success_response(
                    &web_ctx,
                    StatusCode::OK,
                    ResourceData { item },
                )?);
            }
        }
        // In-flight dedupe: a burst of concurrent requests for the same
        // project must never duplicate the discovery scan or the sweeps.
        // The RAII guard releases the marker on every exit path (including
        // worker panics), so a project can never wedge into a permanent
        // `202 pending`.
        if !mark_provider_session_sync_in_flight(&cache_key) {
            tracing::debug!(
                target: "sdkwork.agents.provider_session_sync",
                project_id = %project.project_id,
                "provider Session synchronization already in flight"
            );
            let item = ProjectSessionSynchronizationResultDto::from_result(
                &ProviderSessionSynchronizationResult::default(),
                project_id_dto,
                "pending",
            );
            return Ok(crate::response::success_response(
                &web_ctx,
                StatusCode::ACCEPTED,
                ResourceData { item },
            )?);
        }
        // Enqueue the synchronization on a bounded background worker. The
        // worker permit keeps the total in-process synchronization concurrency
        // inside SERVICE_WORKER_LIMIT; the 15-second reconciliation timeout
        // bounds each run.
        let _sync_guard =
            crate::provider_session_sync::ProviderSessionSyncGuard::new(cache_key.clone());
        let service = Arc::clone(&state.service);
        let project_for_worker = project.clone();
        let subject_for_worker = subject.clone();
        let permit = SERVICE_WORKER_LIMIT
            .clone()
            .try_acquire_owned()
            .map_err(|_| {
                clear_provider_session_sync_in_flight(&cache_key);
                crate::infrastructure::AgentMetricsRegistry::global()
                    .record_service_worker_rejection();
                ApiProblem::too_many_requests("agents service concurrency limit reached", Some(1))
            })?;
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            let outcome = if exact_cwd.is_some() {
                synchronize_project_provider_sessions_at_cwd(
                    service,
                    &project_for_worker,
                    subject_for_worker,
                    exact_cwd,
                )
            } else {
                synchronize_project_provider_sessions(
                    service,
                    &project_for_worker,
                    subject_for_worker,
                )
            };
            match outcome {
                Ok(result) => tracing::info!(
                    target: "sdkwork.agents.provider_session_sync",
                    project_id = %project_for_worker.project_id,
                    synchronized_session_count = result.synchronized_session_count,
                    failed_session_count = result.failed_session_count,
                    "provider Session inventory synchronization completed in background"
                ),
                Err(error) => tracing::error!(
                    target: "sdkwork.agents.provider_session_sync",
                    project_id = %project_for_worker.project_id,
                    error_kind = error.kind().as_str(),
                    "background provider Session synchronization failed: {error}"
                ),
            }
            // In-flight marker released by ProviderSessionSyncGuard on drop.
        });
        let item = ProjectSessionSynchronizationResultDto::from_result(
            &ProviderSessionSynchronizationResult::default(),
            project_id_dto,
            "accepted",
        );
        tracing::info!(
            target: "sdkwork.agents.provider_session_sync",
            trace_id = %trace_id,
            operation_id = "agents.projectSessions.synchronize",
            project_id = %project.project_id,
            "provider Session inventory synchronization accepted for background execution"
        );
        Ok(crate::response::success_response(
            &web_ctx,
            StatusCode::ACCEPTED,
            ResourceData { item },
        )?)
    }
    .await;
    crate::response::finish_api_response(&web_ctx, result)
}

async fn app_get_project_session(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentSessionRecordDto>> = async {
        let Path((project_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id =
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
        let owner_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let record = with_service(&state, move |service| {
            service.get_project_session(GetProjectSessionCommand {
                tenant_id,
                organization_id,
                project_id,
                session_id,
                owner_scope: Some(owner_user_id),
                requested_by: scope.subject,
            })
        })
        .await?;
        Ok(ResourceData {
            item: AgentSessionRecordDto::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_list_workspace_sessions(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    workspace_id: Result<Path<String>, PathRejection>,
    query: Result<Query<ListSessionsQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentSessionRecordDto>> = async {
        let Path(workspace_id) = workspace_id.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id =
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
        let owner_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let page_size = normalized_cursor_page_size(query.page_size)?;
        let cursor = query
            .cursor
            .as_deref()
            .map(decode_session_list_cursor)
            .transpose()
            .map_err(ApiProblem::from_kernel_error)?;
        let mut command = ListSessionsRequestDto {
            tenant_id: scope.tenant_id,
            owner_user_id: Some(owner_user_id.to_string()),
            status: query.status,
            include_archived: query.include_archived.unwrap_or(false),
        }
        .into_command(scope.subject.clone())
        .map_err(ApiProblem::from_kernel_error)?;
        command.query = command
            .query
            .for_organization(organization_id)
            .for_workspace(workspace_id.clone())
            .with_cursor_page(page_size, cursor);
        let records = with_service(&state, move |service| {
            service.get_workspace(GetWorkspaceCommand {
                tenant_id,
                organization_id,
                workspace_id,
                owner_user_id,
                requested_by: scope.subject,
            })?;
            service.list_sessions(command)
        })
        .await?;
        Ok(PageData {
            items: records
                .items
                .iter()
                .map(AgentSessionRecordDto::from_record)
                .collect(),
            page_info: sdkwork_utils_rust::http_api::cursor_window_page_info(
                Some(page_size),
                records.next_page_token,
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_list_session_user_states(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
    query: Result<Query<AppListSessionUserStatesQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentResourceUserStateRecordDto>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let organization_id =
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
        let (page, page_size) = normalized_pagination(query.page, query.page_size)?;
        let session_ids = query
            .session_ids
            .as_deref()
            .map(|value| {
                value
                    .split(',')
                    .map(str::trim)
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        if session_ids.iter().any(String::is_empty) {
            return Err(ApiProblem::validation(
                "session_ids must contain only non-empty Session ids",
            ));
        }
        let mut state_query = ResourceUserStateListQuery::for_user_sessions(
            scope.tenant_id_u64()?,
            organization_id,
            owner_user_id,
        )
        .for_agent(agent_id.clone())
        .for_resource_ids(session_ids)
        .with_pagination(
            PaginationParams::default()
                .with_page_size(page_size)
                .with_page(page),
        );
        state_query.pinned_only = query.pinned_only.unwrap_or(false);
        state_query.include_hidden = query.include_hidden.unwrap_or(false);
        let records = with_service(&state, move |service| {
            service.list_session_user_states(ListSessionUserStatesCommand {
                query: state_query,
                path_agent_id: agent_id,
                requested_by: scope.subject,
            })
        })
        .await?;
        Ok(PageData {
            items: records
                .items
                .iter()
                .map(AgentResourceUserStateRecordDto::from_record)
                .collect(),
            page_info: offset_page_info(
                page,
                page_size,
                records.total_count.unwrap_or(0),
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_get_session_user_state(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentResourceUserStateRecordDto>> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let command = GetSessionUserStateCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            user_id,
            path_agent_id: agent_id,
            session_id,
            requested_by: scope.subject,
        };
        let record = with_service(&state, move |service| {
            service.get_session_user_state(command)
        })
        .await?;
        Ok(ResourceData {
            item: AgentResourceUserStateRecordDto::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_update_session_user_state(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    body: Result<Json<AppUpdateSessionUserStateBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentResourceUserStateRecordDto>> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        if body.custom_title.is_some() && body.clear_custom_title.unwrap_or(false) {
            return Err(ApiProblem::validation(
                "customTitle and clearCustomTitle cannot be supplied together",
            ));
        }
        let custom_title = if body.clear_custom_title.unwrap_or(false) {
            Some(None)
        } else {
            body.custom_title.map(Some)
        };
        let last_read_item_sequence = body
            .last_read_item_sequence
            .map(|value| {
                value.parse::<u64>().map_err(|_| {
                    ApiProblem::validation("lastReadItemSequence must be an unsigned integer")
                })
            })
            .transpose()?;
        let expected_version = body
            .expected_version
            .as_deref()
            .map(parse_expected_version)
            .transpose()
            .map_err(ApiProblem::from_kernel_error)?;
        let scope = RequestScope::from_context(context);
        let user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let command = UpdateSessionUserStateCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            user_id,
            path_agent_id: agent_id,
            session_id,
            pinned: body.pinned,
            hidden: body.hidden,
            mark_opened: body.mark_opened.unwrap_or(false),
            last_read_item_sequence,
            custom_title,
            expected_version,
            requested_by: scope.subject,
            requested_at: server_requested_at(),
        };
        let record = with_service(&state, move |service| {
            service.update_session_user_state(command)
        })
        .await?;
        Ok(ResourceData {
            item: AgentResourceUserStateRecordDto::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_list_item_feedback(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<AppListItemFeedbackQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentItemFeedbackRecordDto>> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let (page, page_size) = normalized_pagination(query.page, query.page_size)?;
        let feedback_query = ItemFeedbackListQuery::for_user_session(
            scope.tenant_id_u64()?,
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?,
            user_id,
            session_id,
        )
        .with_pagination(
            PaginationParams::default()
                .with_page_size(page_size)
                .with_page(page),
        );
        let records = with_service(&state, move |service| {
            service.list_item_feedback(ListItemFeedbackCommand {
                query: feedback_query,
                path_agent_id: agent_id,
                requested_by: scope.subject,
            })
        })
        .await?;
        Ok(PageData {
            items: records
                .items
                .iter()
                .map(AgentItemFeedbackRecordDto::from_record)
                .collect(),
            page_info: offset_page_info(
                page,
                page_size,
                records.total_count.unwrap_or(0),
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_update_item_feedback(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    body: Result<Json<AppUpdateItemFeedbackBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentItemFeedbackRecordDto>> = async {
        let Path((agent_id, session_id, item_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let clear_feedback = body.clear_feedback.unwrap_or(false);
        if clear_feedback && body.rating.is_some() {
            return Err(ApiProblem::validation(
                "rating and clearFeedback cannot be supplied together",
            ));
        }
        let rating = if clear_feedback {
            None
        } else {
            match body.rating.as_deref() {
                Some("up") => Some(AgentItemFeedbackRating::Up),
                Some("down") => Some(AgentItemFeedbackRating::Down),
                Some(_) => return Err(ApiProblem::validation("rating must be up or down")),
                None => {
                    return Err(ApiProblem::validation(
                        "rating or clearFeedback is required",
                    ))
                }
            }
        };
        let scope = RequestScope::from_context(context);
        let user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let command = UpdateItemFeedbackCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            user_id,
            path_agent_id: agent_id,
            session_id,
            item_id,
            rating,
            reason_code: body.reason_code,
            comment: body.comment,
            expected_version: body
                .expected_version
                .as_deref()
                .map(parse_expected_version)
                .transpose()
                .map_err(ApiProblem::from_kernel_error)?,
            requested_by: scope.subject,
            requested_at: server_requested_at(),
        };
        let record =
            with_service(&state, move |service| service.update_item_feedback(command)).await?;
        Ok(ResourceData {
            item: AgentItemFeedbackRecordDto::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_create_session(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
    body: Result<Json<CreateSessionRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentSessionRecordDto>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        let Json(mut body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        if let Some(body_agent_id) = body.agent_id.take() {
            if body_agent_id != agent_id {
                return Err(ApiProblem::validation(
                    "agentId must match the agentId path parameter",
                ));
            }
        }
        let command = body
            .into_command(
                scope.tenant_id_u64()?,
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
                scope
                    .owner_scope()?
                    .ok_or_else(|| ApiProblem::validation("owner user id is required"))?,
                agent_id,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        let record = with_service(&state, move |service| service.create_session(command)).await?;
        Ok(ResourceData {
            item: AgentSessionRecordDto::from_record(&record),
        })
    }
    .await;
    match result {
        Ok(data) => created_json(&web_ctx, data)
            .unwrap_or_else(|problem| problem.into_response_for(&web_ctx)),
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn app_create_project_session(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    project_id: Result<Path<String>, PathRejection>,
    body: Result<Json<CreateSessionRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentSessionRecordDto>> = async {
        let Path(project_id) = project_id.map_err(ApiProblem::from_path_rejection)?;
        let Json(mut body) = body.map_err(ApiProblem::from_json_rejection)?;
        if let Some(body_project_id) = body.project_id.as_deref() {
            if body_project_id != project_id {
                return Err(ApiProblem::validation(
                    "projectId must match the projectId path parameter",
                ));
            }
        }
        body.project_id = Some(project_id.clone());

        let scope = RequestScope::from_context(context);
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id =
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
        let owner_user_id = scope
            .owner_scope()?
            .ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let requested_by = scope.subject;
        let record = with_service(&state, move |service| {
            let project = service.get_project(GetProjectCommand {
                tenant_id,
                organization_id,
                project_id,
                owner_scope: Some(owner_user_id),
                requested_by: requested_by.clone(),
            })?;
            let agent_id = body
                .agent_id
                .take()
                .or(project.default_agent_id)
                .ok_or_else(|| {
                    KernelError::validation(
                        "agentId is required when the project has no defaultAgentId",
                    )
                })?;
            let command = body.into_command(
                tenant_id,
                organization_id,
                owner_user_id,
                agent_id,
                requested_by,
            )?;
            service.create_session(command)
        })
        .await?;
        Ok(ResourceData {
            item: AgentSessionRecordDto::from_record(&record),
        })
    }
    .await;
    match result {
        Ok(data) => created_json(&web_ctx, data)
            .unwrap_or_else(|problem| problem.into_response_for(&web_ctx)),
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn app_get_session(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentSessionRecordDto>> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        let command = GetSessionCommand {
            tenant_id: parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            session_id,
            owner_scope,
            requested_by: scope.subject,
        };
        let record = with_service(&state, move |service| service.get_session(command)).await?;
        Ok(ResourceData {
            item: AgentSessionRecordDto::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_update_session(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    body: Result<Json<AppUpdateSessionBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentSessionRecordDto>> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        if body.title.is_none() && body.project_id.is_none() && !body.clear_project.unwrap_or(false)
        {
            return Err(ApiProblem::validation(
                "session update requires a changed field",
            ));
        }
        if body.project_id.is_some() && body.clear_project.unwrap_or(false) {
            return Err(ApiProblem::validation(
                "projectId and clearProject cannot be supplied together",
            ));
        }
        let scope = RequestScope::from_context(context);
        let project_id = if body.clear_project.unwrap_or(false) {
            Some(None)
        } else {
            body.project_id.map(Some)
        };
        let command = UpdateSessionCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            session_id,
            title: body.title,
            project_id,
            expected_version: body
                .expected_version
                .as_deref()
                .map(parse_expected_version)
                .transpose()
                .map_err(ApiProblem::from_kernel_error)?,
            owner_scope: scope.owner_scope()?,
            requested_by: scope.subject,
            requested_at: server_requested_at(),
        };
        let record = with_service(&state, move |service| service.update_session(command)).await?;
        Ok(ResourceData {
            item: AgentSessionRecordDto::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_delete_session(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
) -> Response {
    let result: ApiResult<()> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = DeleteSessionCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            session_id,
            owner_scope: scope.owner_scope()?,
            requested_by: scope.subject,
            requested_at: server_requested_at(),
        };
        with_service(&state, move |service| service.delete_session(command)).await?;
        Ok(())
    }
    .await;
    match result {
        Ok(()) => {
            no_content(&web_ctx).unwrap_or_else(|problem| problem.into_response_for(&web_ctx))
        }
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn app_close_session(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    body: Result<Json<CloseSessionRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentSessionRecordDto>> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        let mut command = body
            .into_command(
                scope.tenant_id_u64()?,
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
                agent_id,
                session_id,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        command.owner_scope = owner_scope;
        let record = with_service(&state, move |service| service.close_session(command)).await?;
        Ok(ResourceData {
            item: AgentSessionRecordDto::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

// ===========================================================================
// Task handlers  - App API
// ===========================================================================

async fn app_list_tasks(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
    query: Result<Query<AppListTasksQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentTaskRecordDto>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        ensure_app_agent_readable(&state, &scope, &agent_id).await?;
        let page_size = normalized_cursor_page_size(query.page_size)?;
        let cursor = query
            .cursor
            .as_deref()
            .map(decode_task_cursor)
            .transpose()
            .map_err(ApiProblem::from_kernel_error)?;
        let mut command = ListTasksRequestDto {
            tenant_id: scope.tenant_id,
            organization_id: scope.organization_id,
            owner_user_id: Some(scope.owner_user_id),
            status: query.status,
        }
        .into_command(scope.subject)
        .map_err(ApiProblem::from_kernel_error)?;
        command.query = command
            .query
            .for_agent(agent_id)
            .with_cursor_page(page_size, cursor);
        let records = with_service(&state, move |service| service.list_tasks(command)).await?;
        Ok(PageData {
            items: records
                .items
                .iter()
                .map(AgentTaskRecordDto::from_record)
                .collect(),
            page_info: sdkwork_utils_rust::http_api::cursor_window_page_info(
                Some(page_size),
                records.next_page_token,
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_create_task(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
    body: Result<Json<CreateTaskRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTaskRecordDto>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = body
            .into_command(
                scope.tenant_id_u64()?,
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
                scope
                    .owner_scope()?
                    .ok_or_else(|| ApiProblem::validation("owner user id is required"))?,
                agent_id,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        let record = with_service(&state, move |service| service.create_task(command)).await?;
        Ok(ResourceData {
            item: AgentTaskRecordDto::from_record(&record),
        })
    }
    .await;
    match result {
        Ok(data) => created_json(&web_ctx, data)
            .unwrap_or_else(|problem| problem.into_response_for(&web_ctx)),
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn app_get_task(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTaskRecordDto>> = async {
        let Path((agent_id, task_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        ensure_app_agent_readable(&state, &scope, &agent_id).await?;
        let owner_scope = scope.owner_scope()?;
        let command = GetTaskCommand {
            tenant_id: parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            task_id,
            owner_scope,
            requested_by: scope.subject,
        };
        let record = with_service(&state, move |service| service.get_task(command)).await?;
        Ok(ResourceData {
            item: AgentTaskRecordDto::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_cancel_task(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    body: Result<Json<CancelTaskRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTaskRecordDto>> = async {
        let Path((agent_id, task_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        let mut command = body
            .into_command(
                scope.tenant_id_u64()?,
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
                agent_id,
                task_id,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        command.owner_scope = owner_scope;
        let record = with_service(&state, move |service| service.cancel_task(command)).await?;
        Ok(ResourceData {
            item: AgentTaskRecordDto::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_execute_task(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    body: Result<Json<ExecuteTaskRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTaskRunRecordDto>> = async {
        let Path((agent_id, task_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        let mut command = body
            .into_command(
                scope.tenant_id_u64()?,
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
                agent_id,
                task_id,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        command.owner_scope = owner_scope;
        let run = with_service(&state, move |service| service.execute_task(command)).await?;
        Ok(ResourceData {
            item: AgentTaskRunRecordDto::from_record(&run),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn replace_task(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    body: Result<Json<ReplaceTaskRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTaskRecordDto>> = async {
        let Path((agent_id, task_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = body
            .into_command(
                scope.tenant_id_u64()?,
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
                agent_id,
                task_id,
                scope.owner_scope()?,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        let record = with_service(&state, move |service| service.replace_task(command)).await?;
        Ok(ResourceData {
            item: AgentTaskRecordDto::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn pause_task(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    body: Result<Json<TaskStateChangeRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTaskRecordDto>> = async {
        let Path((agent_id, task_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = body
            .into_pause_command(
                scope.tenant_id_u64()?,
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
                agent_id,
                task_id,
                scope.owner_scope()?,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        let record = with_service(&state, move |service| service.pause_task(command)).await?;
        Ok(ResourceData {
            item: AgentTaskRecordDto::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn resume_task(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    body: Result<Json<TaskStateChangeRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTaskRecordDto>> = async {
        let Path((agent_id, task_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = body
            .into_resume_command(
                scope.tenant_id_u64()?,
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
                agent_id,
                task_id,
                scope.owner_scope()?,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        let record = with_service(&state, move |service| service.resume_task(command)).await?;
        Ok(ResourceData {
            item: AgentTaskRecordDto::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn list_task_runs(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<ListTaskRunsQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentTaskRunRecordDto>> = async {
        let Path((agent_id, task_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let page_size = normalized_cursor_page_size(query.page_size)?;
        let cursor = query
            .cursor
            .as_deref()
            .map(decode_task_run_cursor)
            .transpose()
            .map_err(ApiProblem::from_kernel_error)?;
        let command = ListTaskRunsRequestDto {
            status: query.status,
            trigger_kind: query.trigger_kind,
        }
        .into_command(
            scope.tenant_id_u64()?,
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?,
            agent_id,
            task_id,
            scope.owner_scope()?,
            page_size,
            cursor,
            scope.subject,
        )
        .map_err(ApiProblem::from_kernel_error)?;
        let records = with_service(&state, move |service| service.list_task_runs(command)).await?;
        Ok(PageData {
            items: records
                .items
                .iter()
                .map(AgentTaskRunRecordDto::from_record)
                .collect(),
            page_info: sdkwork_utils_rust::http_api::cursor_window_page_info(
                Some(page_size),
                records.next_page_token,
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Application-surface wrapper around [`list_task_runs`].
///
/// The shared handler also backs the open-api and backend route trees, so the
/// agent visibility gate lives in the app wrapper rather than in the handler
/// itself. The backend administration surface keeps reading every record.
async fn app_list_task_runs(
    state: State<AgentHttpState>,
    context: Extension<AgentRequestContext>,
    web_ctx: Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<ListTaskRunsQueryParams>, QueryRejection>,
) -> Response {
    if let Ok(Path((agent_id, _task_id))) = &path {
        let scope = RequestScope::from_context(context.0.clone());
        if let Err(problem) = ensure_app_agent_readable(&state, &scope, agent_id).await {
            return problem.into_response_for(&web_ctx);
        }
    }
    list_task_runs(state, context, web_ctx, path, query).await
}

async fn get_task_run(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTaskRunRecordDto>> = async {
        let Path((agent_id, task_id, run_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = GetTaskRunCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            task_id,
            run_id,
            owner_scope: scope.owner_scope()?,
            requested_by: scope.subject,
        };
        let run = with_service(&state, move |service| service.get_task_run(command)).await?;
        Ok(ResourceData {
            item: AgentTaskRunRecordDto::from_record(&run),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Application-surface wrapper around [`get_task_run`]; see
/// [`app_list_task_runs`] for why the gate sits in the wrapper.
async fn app_get_task_run(
    state: State<AgentHttpState>,
    context: Extension<AgentRequestContext>,
    web_ctx: Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
) -> Response {
    if let Ok(Path((agent_id, _task_id, _run_id))) = &path {
        let scope = RequestScope::from_context(context.0.clone());
        if let Err(problem) = ensure_app_agent_readable(&state, &scope, agent_id).await {
            return problem.into_response_for(&web_ctx);
        }
    }
    get_task_run(state, context, web_ctx, path).await
}

async fn retry_task_run(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    body: Result<Json<RetryTaskRunRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTaskRunRecordDto>> = async {
        let Path((agent_id, task_id, run_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = body
            .into_command(
                scope.tenant_id_u64()?,
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
                agent_id,
                task_id,
                run_id,
                scope.owner_scope()?,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        let run = with_service(&state, move |service| service.retry_task_run(command)).await?;
        Ok(ResourceData {
            item: AgentTaskRunRecordDto::from_record(&run),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn cancel_task_run(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    body: Result<Json<CancelTaskRunRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTaskRunRecordDto>> = async {
        let Path((agent_id, task_id, run_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = body
            .into_command(
                scope.tenant_id_u64()?,
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
                agent_id,
                task_id,
                run_id,
                scope.owner_scope()?,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        let run = with_service(&state, move |service| service.cancel_task_run(command)).await?;
        Ok(ResourceData {
            item: AgentTaskRunRecordDto::from_record(&run),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn list_task_run_attempts(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    query: Result<Query<ListTaskRunAttemptsQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentTaskRunAttemptRecordDto>> = async {
        let Path((agent_id, task_id, run_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let page_size = normalized_cursor_page_size(query.page_size)?;
        let cursor = query
            .cursor
            .as_deref()
            .map(decode_task_run_attempt_cursor)
            .transpose()
            .map_err(ApiProblem::from_kernel_error)?;
        let command = ListTaskRunAttemptsRequestDto::into_command(
            scope.tenant_id_u64()?,
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?,
            agent_id,
            task_id,
            run_id,
            scope.owner_scope()?,
            page_size,
            cursor,
            scope.subject,
        );
        let records = with_service(&state, move |service| {
            service.list_task_run_attempts(command)
        })
        .await?;
        Ok(PageData {
            items: records
                .items
                .iter()
                .map(AgentTaskRunAttemptRecordDto::from_record)
                .collect(),
            page_info: sdkwork_utils_rust::http_api::cursor_window_page_info(
                Some(page_size),
                records.next_page_token,
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Application-surface wrapper around [`list_task_run_attempts`]; see
/// [`app_list_task_runs`] for why the gate sits in the wrapper.
async fn app_list_task_run_attempts(
    state: State<AgentHttpState>,
    context: Extension<AgentRequestContext>,
    web_ctx: Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    query: Result<Query<ListTaskRunAttemptsQueryParams>, QueryRejection>,
) -> Response {
    if let Ok(Path((agent_id, _task_id, _run_id))) = &path {
        let scope = RequestScope::from_context(context.0.clone());
        if let Err(problem) = ensure_app_agent_readable(&state, &scope, agent_id).await {
            return problem.into_response_for(&web_ctx);
        }
    }
    list_task_run_attempts(state, context, web_ctx, path, query).await
}

async fn reconcile_task_run(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    body: Result<Json<ReconcileTaskRunRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTaskRunRecordDto>> = async {
        let Path((agent_id, task_id, run_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = body
            .into_command(
                scope.tenant_id_u64()?,
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
                agent_id,
                task_id,
                run_id,
                scope.owner_scope()?,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        let run = with_service(&state, move |service| service.reconcile_task_run(command)).await?;
        Ok(ResourceData {
            item: AgentTaskRunRecordDto::from_record(&run),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

// ===========================================================================
// Interaction handlers  - App API
// ===========================================================================

async fn app_list_interactions(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<AppListInteractionsQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentInteractionRecordDto>> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        let page_size = normalized_cursor_page_size(query.page_size)?;
        let cursor = query
            .cursor
            .as_deref()
            .map(|value| decode_created_at_cursor(value, "interaction"))
            .transpose()
            .map_err(ApiProblem::from_kernel_error)?;
        let mut command = ListInteractionsRequestDto {
            tenant_id: scope.tenant_id,
            organization_id: scope.organization_id,
            kind: query.kind,
            status: query.status,
        }
        .into_command(session_id, scope.subject)
        .map_err(ApiProblem::from_kernel_error)?;
        command.path_agent_id = agent_id;
        command.owner_scope = owner_scope;
        command.query = command.query.with_cursor_page(page_size, cursor);
        let records =
            with_service(&state, move |service| service.list_interactions(command)).await?;
        Ok(PageData {
            items: records
                .items
                .iter()
                .map(AgentInteractionRecordDto::from_record)
                .collect::<KernelResult<Vec<_>>>()
                .map_err(ApiProblem::from_kernel_error)?,
            page_info: sdkwork_utils_rust::http_api::cursor_window_page_info(
                Some(page_size),
                records.next_page_token,
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_create_interaction(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    body: Result<Json<CreateInteractionRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentInteractionRecordDto>> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?;
        let organization_id =
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
        let owner_scope = scope.owner_scope()?;
        let mut command = body
            .into_command(
                tenant_id,
                organization_id,
                agent_id,
                session_id,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        command.owner_scope = owner_scope;
        let record =
            with_service(&state, move |service| service.create_interaction(command)).await?;
        Ok(ResourceData {
            item: AgentInteractionRecordDto::from_record(&record)
                .map_err(ApiProblem::from_kernel_error)?,
        })
    }
    .await;
    match result {
        Ok(data) => created_json(&web_ctx, data)
            .unwrap_or_else(|problem| problem.into_response_for(&web_ctx)),
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn app_get_interaction(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentInteractionRecordDto>> = async {
        let Path((agent_id, session_id, interaction_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        let command = GetInteractionCommand {
            tenant_id: parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            session_id,
            interaction_id,
            owner_scope,
            requested_by: scope.subject,
        };
        let record = with_service(&state, move |service| service.get_interaction(command)).await?;
        Ok(ResourceData {
            item: AgentInteractionRecordDto::from_record(&record)
                .map_err(ApiProblem::from_kernel_error)?,
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_claim_interaction(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    body: Result<Json<ClaimInteractionRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<InteractionClaimResultDto>> = async {
        let Path((agent_id, session_id, interaction_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?;
        let organization_id =
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
        let owner_scope = scope.owner_scope()?;
        let mut command = body
            .into_command(
                tenant_id,
                organization_id,
                agent_id,
                session_id,
                interaction_id,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        command.owner_scope = owner_scope;
        let claim = with_service(&state, move |service| service.claim_interaction(command)).await?;
        Ok(ResourceData {
            item: InteractionClaimResultDto::from_result(&claim)
                .map_err(ApiProblem::from_kernel_error)?,
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_approve_interaction(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    body: Result<Json<ApproveInteractionRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentInteractionRecordDto>> = async {
        let Path((agent_id, session_id, interaction_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?;
        let organization_id =
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
        let owner_scope = scope.owner_scope()?;
        let mut command = body
            .into_command(
                tenant_id,
                organization_id,
                agent_id,
                session_id,
                interaction_id,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        command.owner_scope = owner_scope;
        let record =
            with_service(&state, move |service| service.approve_interaction(command)).await?;
        Ok(ResourceData {
            item: AgentInteractionRecordDto::from_record(&record)
                .map_err(ApiProblem::from_kernel_error)?,
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_answer_interaction(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    body: Result<Json<AnswerInteractionRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentInteractionRecordDto>> = async {
        let Path((agent_id, session_id, interaction_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?;
        let organization_id =
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
        let owner_scope = scope.owner_scope()?;
        let mut command = body
            .into_command(
                tenant_id,
                organization_id,
                agent_id,
                session_id,
                interaction_id,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        command.owner_scope = owner_scope;
        let record =
            with_service(&state, move |service| service.answer_interaction(command)).await?;
        Ok(ResourceData {
            item: AgentInteractionRecordDto::from_record(&record)
                .map_err(ApiProblem::from_kernel_error)?,
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_resolve_interaction(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    body: Result<Json<ResolveInteractionRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentInteractionRecordDto>> = async {
        let Path((agent_id, session_id, interaction_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?;
        let organization_id =
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
        let owner_scope = scope.owner_scope()?;
        let mut command = body
            .into_command(
                tenant_id,
                organization_id,
                agent_id,
                session_id,
                interaction_id,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        command.owner_scope = owner_scope;
        let record =
            with_service(&state, move |service| service.resolve_interaction(command)).await?;
        Ok(ResourceData {
            item: AgentInteractionRecordDto::from_record(&record)
                .map_err(ApiProblem::from_kernel_error)?,
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

// ===========================================================================
// Session item and turn handlers  - App API
// ===========================================================================

/// Outcome of the best-effort provider transcript synchronization returned by
/// `agents.sessionItems.synchronize`. The command never returns an item
/// window: the persisted window is read through `agents.sessionItems.list`
/// (API_SPEC §14.1.3 — commands MUST NOT hide list behavior behind POST).
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AgentSessionItemSynchronizationResultDto {
    pub(crate) status: &'static str,
    pub(crate) imported_item_count: String,
}

async fn app_list_session_items(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<AppListItemsQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentSessionItemRecordDto>> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        let page_size = normalized_cursor_page_size(query.page_size)?;
        let cursor = query
            .cursor
            .as_deref()
            .map(decode_session_item_cursor)
            .transpose()
            .map_err(ApiProblem::from_kernel_error)?;
        let mut command = ListSessionItemsRequestDto {
            tenant_id: scope.tenant_id,
            organization_id: scope.organization_id,
            kind: query.kind,
            status: query.status,
            sort: query.sort,
        }
        .into_command(agent_id, session_id, scope.subject)
        .map_err(ApiProblem::from_kernel_error)?;
        command.owner_scope = owner_scope;
        command.query = command.query.with_cursor_page(page_size, cursor);
        let records = with_service(&state, move |service| {
            service.list_session_items_with_drive_refs(command)
        })
        .await?;
        Ok(PageData {
            items: records
                .items
                .iter()
                .map(|item| {
                    AgentSessionItemRecordDto::from_record_with_drive_refs(
                        &item.item,
                        &item.drive_refs,
                    )
                    .map_err(ApiProblem::from_kernel_error)
                })
                .collect::<Result<Vec<_>, _>>()?,
            page_info: sdkwork_utils_rust::http_api::cursor_window_page_info(
                Some(page_size),
                records.next_page_token,
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_synchronize_session_items(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentSessionItemSynchronizationResultDto>> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        let tenant_id = scope.tenant_id_u64()?;
        let organization_id =
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
        let owner_user_id =
            owner_scope.ok_or_else(|| ApiProblem::validation("owner user id is required"))?;
        let cwd_resolver = state.provider_session_cwd_resolver.clone();
        let outcome = with_service(&state, move |service| {
            crate::provider_session_sync::synchronize_provider_session_transcript(
                service,
                tenant_id,
                organization_id,
                owner_user_id,
                agent_id.clone(),
                session_id.clone(),
                scope.subject.clone(),
                cwd_resolver.as_deref(),
            )
        })
        .await?;
        tracing::info!(
            target: "sdkwork.agents.provider_session_sync",
            trace_id = %web_ctx.resolved_trace_id(),
            operation_id = "agents.sessionItems.synchronize",
            synchronization_status = outcome.status_code(),
            synchronized_item_count = outcome.imported_item_count(),
            "provider Session transcript synchronization completed"
        );
        Ok(ResourceData {
            item: AgentSessionItemSynchronizationResultDto {
                status: outcome.status_code(),
                imported_item_count: outcome.imported_item_count().to_string(),
            },
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_list_turns(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<AppTurnsQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentTurnRecordDto>> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let page_size = normalized_cursor_page_size(query.page_size)?;
        let cursor = query
            .cursor
            .as_deref()
            .map(|value| decode_created_at_cursor(value, "turn"))
            .transpose()
            .map_err(ApiProblem::from_kernel_error)?;
        let command = ListTurnsCommand {
            query: TurnListQuery::for_session(
                parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
                session_id,
            )
            .with_cursor_page(page_size, cursor),
            path_agent_id: agent_id,
            owner_scope: scope.owner_scope()?,
            requested_by: scope.subject,
        };
        let records = with_service(&state, move |service| service.list_turns(command)).await?;
        Ok(PageData {
            items: records
                .items
                .iter()
                .map(AgentTurnRecordDto::from_record)
                .collect(),
            page_info: sdkwork_utils_rust::http_api::cursor_window_page_info(
                Some(page_size),
                records.next_page_token,
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_create_turn(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    headers: HeaderMap,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<AppCreateTurnQueryParams>, QueryRejection>,
    body: Result<Json<AppCreateTurnBody>, JsonRejection>,
) -> Response {
    let result: Result<Response, ApiProblem> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        let stream_requested = query.stream.unwrap_or(false);
        let rich_events_requested =
            resolve_rich_turn_event_protocol(stream_requested, query.event_protocol.as_deref())?;
        validate_requested_at(body.requested_at.as_str()).map_err(ApiProblem::from_kernel_error)?;
        let drive_refs = body
            .drive_refs
            .into_iter()
            .map(AgentItemDriveRefBody::into_input)
            .collect::<Result<Vec<_>, _>>()?;
        let system_prompt = crate::chat_agent_prompt::effective_system_prompt(
            agent_id.as_str(),
            body.system_prompt.as_deref(),
        );
        let command = CreateTurnCommand {
            tenant_id: parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            agent_id,
            session_id,
            turn_id: body.turn_id,
            content: body.content,
            content_type: body
                .content_type
                .unwrap_or_else(|| "text/plain".to_string()),
            turn_mode: crate::agent_turn::AgentTurnMode::from_code(&body.turn_mode)
                .ok_or_else(|| ApiProblem::validation("invalid turnMode"))?,
            system_prompt,
            runtime_binding_id: body.runtime_binding_id,
            requested_model_id: body.requested_model_id,
            access_mode_id: body.access_mode_id,
            idempotency_key: body.idempotency_key,
            payload_hash: body.payload_hash,
            client_request_id: body.client_request_id,
            drive_refs,
            owner_scope,
            requested_by: scope.subject,
            requested_at: body.requested_at,
            prefer_stream: stream_requested,
            // Transient auth token for cloudrouter account-pool routing; the
            // bearer value is never persisted on the turn record.
            auth_token: extract_bearer_auth_token(&headers),
            access_token: extract_access_token(&headers),
            // Fail closed on unknown protocol identifiers so a typo can never
            // silently downgrade to a different provider API.
            wire_protocol: body
                .wire_protocol
                .map(|value| {
                    sdkwork_agents_tool_cloudrouter::WireProtocol::parse(&value)
                        .map(|protocol| protocol.as_str().to_string())
                        .ok_or_else(|| ApiProblem::validation("invalid wireProtocol"))
                })
                .transpose()?,
            // Fail closed on unknown execution-route codes for the same
            // reason: a typo must never silently change execution placement.
            execution_route: validate_execution_route_override(body.execution_route)?,
        };
        execute_turn_http_response(
            &state,
            &web_ctx,
            command,
            stream_requested,
            rich_events_requested,
        )
        .await
    }
    .await;
    crate::response::finish_api_response(&web_ctx, result)
}

async fn app_get_session_item(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentSessionItemRecordDto>> = async {
        let Path((agent_id, session_id, item_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        let command = GetSessionItemCommand {
            tenant_id: parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            session_id,
            item_id,
            owner_scope,
            requested_by: scope.subject,
        };
        let record = with_service(&state, move |service| {
            service.get_session_item_with_drive_refs(command)
        })
        .await?;
        Ok(ResourceData {
            item: AgentSessionItemRecordDto::from_record_with_drive_refs(
                &record.item,
                &record.drive_refs,
            )
            .map_err(ApiProblem::from_kernel_error)?,
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_get_turn(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTurnRecordDto>> = async {
        let Path((agent_id, session_id, turn_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = GetTurnCommand {
            tenant_id: parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            session_id,
            turn_id,
            owner_scope: scope.owner_scope()?,
            requested_by: scope.subject,
        };
        let record = with_service(&state, move |service| service.get_turn(command)).await?;
        Ok(ResourceData {
            item: AgentTurnRecordDto::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_cancel_turn(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    body: Result<Json<AppCancelTurnBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTurnRecordDto>> = async {
        let Path((agent_id, session_id, turn_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        validate_requested_at(&body.requested_at).map_err(ApiProblem::from_kernel_error)?;
        let scope = RequestScope::from_context(context);
        let command = CancelTurnCommand {
            tenant_id: parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            session_id,
            turn_id,
            expected_version: Some(
                parse_expected_version(&body.expected_version)
                    .map_err(ApiProblem::from_kernel_error)?,
            ),
            owner_scope: scope.owner_scope()?,
            requested_by: scope.subject,
            requested_at: body.requested_at,
        };
        let record =
            with_owned_service_timeout(&state, TURN_CANCEL_SERVICE_TIMEOUT, move |service| {
                service.cancel_turn(command)
            })
            .await?;
        Ok(ResourceData {
            item: AgentTurnRecordDto::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_list_turn_input_queue_entries(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<AppListQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<PageData<AgentTurnInputQueueEntryResponse>> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let (page, page_size) = normalized_pagination(query.page, query.page_size)?;
        let command = ListTurnInputQueueEntriesCommand {
            query: TurnInputQueueListQuery::for_session(
                scope.tenant_id_u64()?,
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
                session_id,
            )
            .with_pagination(
                PaginationParams::default()
                    .with_page_size(page_size)
                    .with_page(page),
            ),
            path_agent_id: agent_id,
            owner_scope: scope.owner_scope()?,
            requested_by: scope.subject,
        };
        let records = with_service(&state, move |service| {
            service.list_turn_input_queue_entries(command)
        })
        .await?;
        Ok(PageData {
            items: records
                .items
                .iter()
                .map(AgentTurnInputQueueEntryResponse::from_record)
                .collect(),
            page_info: offset_page_info(
                page,
                page_size,
                records.total_count.unwrap_or(0),
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_create_turn_input_queue_entry(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    body: Result<Json<AppCreateTurnInputQueueEntryBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTurnInputQueueEntryResponse>> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let drive_refs = body
            .drive_refs
            .into_iter()
            .map(AgentItemDriveRefBody::into_queue_ref)
            .collect::<Result<Vec<_>, _>>()?;
        let command = CreateTurnInputQueueEntryCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            session_id,
            queue_entry_id: body.queue_entry_id,
            content: body.content,
            display_text: body.display_text,
            content_type: body
                .content_type
                .unwrap_or_else(|| "text/plain".to_string()),
            attachment_names: body.attachment_names,
            drive_refs,
            turn_mode: crate::agent_turn::AgentTurnMode::from_code(&body.turn_mode)
                .ok_or_else(|| ApiProblem::validation("invalid turnMode"))?,
            runtime_binding_id: body.runtime_binding_id,
            requested_model_id: body.requested_model_id,
            access_mode_id: body.access_mode_id,
            owner_scope: scope.owner_scope()?,
            requested_by: scope.subject,
            requested_at: body.requested_at,
        };
        let record = with_service(&state, move |service| {
            service.create_turn_input_queue_entry(command)
        })
        .await?;
        Ok(ResourceData {
            item: AgentTurnInputQueueEntryResponse::from_record(&record),
        })
    }
    .await;
    finish_created_api_json(&web_ctx, result)
}

async fn app_update_turn_input_queue_entry(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    body: Result<Json<AppUpdateTurnInputQueueEntryBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTurnInputQueueEntryResponse>> = async {
        let Path((agent_id, session_id, queue_entry_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let drive_refs = body
            .drive_refs
            .into_iter()
            .map(AgentItemDriveRefBody::into_queue_ref)
            .collect::<Result<Vec<_>, _>>()?;
        let command = UpdateTurnInputQueueEntryCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            session_id,
            queue_entry_id,
            content: body.content,
            display_text: body.display_text,
            content_type: body
                .content_type
                .unwrap_or_else(|| "text/plain".to_string()),
            attachment_names: body.attachment_names,
            drive_refs,
            turn_mode: crate::agent_turn::AgentTurnMode::from_code(&body.turn_mode)
                .ok_or_else(|| ApiProblem::validation("invalid turnMode"))?,
            runtime_binding_id: body.runtime_binding_id,
            requested_model_id: body.requested_model_id,
            access_mode_id: body.access_mode_id,
            expected_version: parse_expected_version(&body.expected_version)
                .map_err(ApiProblem::from_kernel_error)?,
            owner_scope: scope.owner_scope()?,
            requested_by: scope.subject,
            requested_at: body.requested_at,
        };
        let record = with_service(&state, move |service| {
            service.update_turn_input_queue_entry(command)
        })
        .await?;
        Ok(ResourceData {
            item: AgentTurnInputQueueEntryResponse::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_remove_turn_input_queue_entry(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    query: Result<Query<AppRemoveTurnInputQueueEntryQueryParams>, QueryRejection>,
) -> Response {
    let result: ApiResult<()> = async {
        let Path((agent_id, session_id, queue_entry_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = RemoveTurnInputQueueEntryCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            session_id,
            queue_entry_id,
            expected_version: parse_expected_version(&query.expected_version)
                .map_err(ApiProblem::from_kernel_error)?,
            owner_scope: scope.owner_scope()?,
            requested_by: scope.subject,
        };
        with_service(&state, move |service| {
            service.remove_turn_input_queue_entry(command)
        })
        .await?;
        Ok(())
    }
    .await;
    match result {
        Ok(()) => {
            no_content(&web_ctx).unwrap_or_else(|problem| problem.into_response_for(&web_ctx))
        }
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn app_clear_turn_input_queue_entries(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
) -> Response {
    let result: ApiResult<ClearTurnInputQueueEntriesResponse> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = ClearTurnInputQueueEntriesCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            session_id,
            owner_scope: scope.owner_scope()?,
            requested_by: scope.subject,
        };
        let cleared_count = with_service(&state, move |service| {
            service.clear_turn_input_queue_entries(command)
        })
        .await?;
        Ok(ClearTurnInputQueueEntriesResponse {
            cleared_count: cleared_count.to_string(),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_reorder_turn_input_queue_entries(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    body: Result<Json<AppReorderTurnInputQueueEntriesBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ReorderTurnInputQueueEntriesResponse> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let entries = body
            .ordered_entries
            .into_iter()
            .map(|entry| {
                Ok(TurnInputQueueReorderEntry {
                    queue_entry_id: entry.queue_entry_id,
                    expected_version: parse_expected_version(&entry.expected_version)
                        .map_err(ApiProblem::from_kernel_error)?,
                })
            })
            .collect::<Result<Vec<_>, ApiProblem>>()?;
        let command = ReorderTurnInputQueueEntriesCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            session_id,
            entries,
            owner_scope: scope.owner_scope()?,
            requested_by: scope.subject,
            requested_at: body.requested_at,
        };
        let records = with_service(&state, move |service| {
            service.reorder_turn_input_queue_entries(command)
        })
        .await?;
        Ok(ReorderTurnInputQueueEntriesResponse {
            items: records
                .iter()
                .map(AgentTurnInputQueueEntryResponse::from_record)
                .collect(),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_claim_next_turn_input_queue_entry(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    body: Result<Json<AppClaimNextTurnInputQueueEntryBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ClaimNextTurnInputQueueEntryResponse> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = ClaimNextTurnInputQueueEntryCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            session_id,
            claim_owner: body.claim_owner,
            lease_seconds: body.lease_seconds,
            owner_scope: scope.owner_scope()?,
            requested_by: scope.subject,
            requested_at: body.requested_at,
        };
        let outcome = with_service(&state, move |service| {
            service.claim_next_turn_input_queue_entry(command)
        })
        .await?;
        Ok(match outcome {
            crate::application::ClaimNextTurnInputQueueEntryResult::Claimed {
                entry,
                claim_token,
            } => ClaimNextTurnInputQueueEntryResponse {
                outcome: "claimed".to_string(),
                entry: Some(AgentTurnInputQueueEntryResponse::from_record(&entry)),
                claim_token: Some(claim_token),
            },
            crate::application::ClaimNextTurnInputQueueEntryResult::Busy(entry) => {
                ClaimNextTurnInputQueueEntryResponse {
                    outcome: "busy".to_string(),
                    entry: Some(AgentTurnInputQueueEntryResponse::from_record(&entry)),
                    claim_token: None,
                }
            }
            crate::application::ClaimNextTurnInputQueueEntryResult::Blocked(entry) => {
                ClaimNextTurnInputQueueEntryResponse {
                    outcome: "blocked".to_string(),
                    entry: Some(AgentTurnInputQueueEntryResponse::from_record(&entry)),
                    claim_token: None,
                }
            }
            crate::application::ClaimNextTurnInputQueueEntryResult::ActiveTurn => {
                ClaimNextTurnInputQueueEntryResponse {
                    outcome: "active_turn".to_string(),
                    entry: None,
                    claim_token: None,
                }
            }
            crate::application::ClaimNextTurnInputQueueEntryResult::Empty => {
                ClaimNextTurnInputQueueEntryResponse {
                    outcome: "empty".to_string(),
                    entry: None,
                    claim_token: None,
                }
            }
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_fail_turn_input_queue_entry(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    body: Result<Json<AppFailTurnInputQueueEntryBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTurnInputQueueEntryResponse>> = async {
        let Path((agent_id, session_id, queue_entry_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = FailTurnInputQueueEntryCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            session_id,
            queue_entry_id,
            expected_version: parse_expected_version(&body.expected_version)
                .map_err(ApiProblem::from_kernel_error)?,
            fencing_token: body
                .fencing_token
                .parse::<u64>()
                .map_err(|_| ApiProblem::validation("fencingToken must be int64 string"))?,
            claim_token: body.claim_token,
            error_code: body.error_code,
            error_detail: body.error_detail,
            owner_scope: scope.owner_scope()?,
            requested_by: scope.subject,
            requested_at: body.requested_at,
        };
        let record = with_service(&state, move |service| {
            service.fail_turn_input_queue_entry(command)
        })
        .await?;
        Ok(ResourceData {
            item: AgentTurnInputQueueEntryResponse::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_retry_turn_input_queue_entry(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    body: Result<Json<AppRetryTurnInputQueueEntryBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTurnInputQueueEntryResponse>> = async {
        let Path((agent_id, session_id, queue_entry_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = RetryTurnInputQueueEntryCommand {
            tenant_id: scope.tenant_id_u64()?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            session_id,
            queue_entry_id,
            expected_version: parse_expected_version(&body.expected_version)
                .map_err(ApiProblem::from_kernel_error)?,
            owner_scope: scope.owner_scope()?,
            requested_by: scope.subject,
            requested_at: body.requested_at,
        };
        let record = with_service(&state, move |service| {
            service.retry_turn_input_queue_entry(command)
        })
        .await?;
        Ok(ResourceData {
            item: AgentTurnInputQueueEntryResponse::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn list_session_checkpoints_data(
    state: &AgentHttpState,
    scope: RequestScope,
    agent_id: String,
    session_id: String,
    owner_scope: Option<u64>,
    page: Option<usize>,
    page_size: Option<usize>,
) -> ApiResult<PageData<AgentSessionCheckpointRecordDto>> {
    let (page, page_size) = normalized_pagination(page, page_size)?;
    let command = ListSessionCheckpointsCommand {
        query: SessionCheckpointListQuery::for_session(
            parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?,
            session_id,
        )
        .with_pagination(
            PaginationParams::default()
                .with_page_size(page_size)
                .with_page(page),
        ),
        path_agent_id: agent_id,
        owner_scope,
        requested_by: scope.subject,
    };
    let records = with_service(state, move |service| {
        service.list_session_checkpoints(command)
    })
    .await?;
    Ok(PageData {
        items: records
            .items
            .iter()
            .map(AgentSessionCheckpointRecordDto::from_record)
            .collect(),
        page_info: offset_page_info(
            page,
            page_size,
            records.total_count.unwrap_or(0),
            records.has_more,
        ),
    })
}

async fn create_session_checkpoint_data(
    state: &AgentHttpState,
    scope: RequestScope,
    agent_id: String,
    session_id: String,
    owner_scope: Option<u64>,
    body: CreateSessionCheckpointRequestDto,
) -> ApiResult<ResourceData<AgentSessionCheckpointRecordDto>> {
    let mut command = body
        .into_command(
            parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?,
            agent_id,
            session_id,
            scope.subject,
        )
        .map_err(ApiProblem::from_kernel_error)?;
    command.owner_scope = owner_scope;
    let record = with_service(state, move |service| {
        service.create_session_checkpoint(command)
    })
    .await?;
    Ok(ResourceData {
        item: AgentSessionCheckpointRecordDto::from_record(&record),
    })
}

async fn get_session_checkpoint_data(
    state: &AgentHttpState,
    scope: RequestScope,
    agent_id: String,
    session_id: String,
    checkpoint_id: String,
    owner_scope: Option<u64>,
) -> ApiResult<ResourceData<AgentSessionCheckpointRecordDto>> {
    let command = GetSessionCheckpointCommand {
        tenant_id: parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
        organization_id: parse_organization_id(&scope.organization_id)
            .map_err(ApiProblem::from_kernel_error)?,
        path_agent_id: agent_id,
        session_id,
        checkpoint_id,
        owner_scope,
        requested_by: scope.subject,
    };
    let record = with_service(state, move |service| {
        service.get_session_checkpoint(command)
    })
    .await?;
    Ok(ResourceData {
        item: AgentSessionCheckpointRecordDto::from_record(&record),
    })
}

enum SessionCheckpointTransition {
    Restore,
    Invalidate,
}

struct ChangeSessionCheckpointInput {
    scope: RequestScope,
    agent_id: String,
    session_id: String,
    checkpoint_id: String,
    owner_scope: Option<u64>,
    body: ChangeSessionCheckpointStatusRequestDto,
    transition: SessionCheckpointTransition,
}

async fn change_session_checkpoint_data(
    state: &AgentHttpState,
    input: ChangeSessionCheckpointInput,
) -> ApiResult<ResourceData<AgentSessionCheckpointRecordDto>> {
    let ChangeSessionCheckpointInput {
        scope,
        agent_id,
        session_id,
        checkpoint_id,
        owner_scope,
        body,
        transition,
    } = input;
    let mut command = body
        .into_command(
            parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?,
            agent_id,
            session_id,
            checkpoint_id,
            scope.subject,
        )
        .map_err(ApiProblem::from_kernel_error)?;
    command.owner_scope = owner_scope;
    let record = with_service(state, move |service| match transition {
        SessionCheckpointTransition::Restore => service.restore_session_checkpoint(command),
        SessionCheckpointTransition::Invalidate => service.invalidate_session_checkpoint(command),
    })
    .await?;
    Ok(ResourceData {
        item: AgentSessionCheckpointRecordDto::from_record(&record),
    })
}

async fn list_session_runtime_bindings_data(
    state: &AgentHttpState,
    scope: RequestScope,
    agent_id: String,
    session_id: String,
    owner_scope: Option<u64>,
    page: Option<usize>,
    page_size: Option<usize>,
) -> ApiResult<PageData<AgentSessionRuntimeBindingRecordDto>> {
    let (page, page_size) = normalized_pagination(page, page_size)?;
    let command = ListSessionRuntimeBindingsCommand {
        query: SessionRuntimeBindingListQuery::for_session(
            parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?,
            session_id,
        )
        .with_pagination(
            PaginationParams::default()
                .with_page_size(page_size)
                .with_page(page),
        ),
        path_agent_id: agent_id,
        owner_scope,
        requested_by: scope.subject,
    };
    let records = with_service(state, move |service| {
        service.list_session_runtime_bindings(command)
    })
    .await?;
    Ok(PageData {
        items: records
            .items
            .iter()
            .map(AgentSessionRuntimeBindingRecordDto::from_record)
            .collect(),
        page_info: offset_page_info(
            page,
            page_size,
            records.total_count.unwrap_or(0),
            records.has_more,
        ),
    })
}

async fn create_session_runtime_binding_data(
    state: &AgentHttpState,
    scope: RequestScope,
    agent_id: String,
    session_id: String,
    owner_scope: Option<u64>,
    body: CreateSessionRuntimeBindingRequestDto,
) -> ApiResult<ResourceData<AgentSessionRuntimeBindingRecordDto>> {
    let mut command = body
        .into_command(
            parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?,
            agent_id,
            session_id,
            scope.subject,
        )
        .map_err(ApiProblem::from_kernel_error)?;
    command.owner_scope = owner_scope;
    let record = with_service(state, move |service| {
        service.create_session_runtime_binding(command)
    })
    .await?;
    Ok(ResourceData {
        item: AgentSessionRuntimeBindingRecordDto::from_record(&record),
    })
}

async fn get_session_runtime_binding_data(
    state: &AgentHttpState,
    scope: RequestScope,
    agent_id: String,
    session_id: String,
    runtime_binding_id: String,
    owner_scope: Option<u64>,
) -> ApiResult<ResourceData<AgentSessionRuntimeBindingRecordDto>> {
    let command = GetSessionRuntimeBindingCommand {
        tenant_id: parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
        organization_id: parse_organization_id(&scope.organization_id)
            .map_err(ApiProblem::from_kernel_error)?,
        path_agent_id: agent_id,
        session_id,
        runtime_binding_id,
        owner_scope,
        requested_by: scope.subject,
    };
    let record = with_service(state, move |service| {
        service.get_session_runtime_binding(command)
    })
    .await?;
    Ok(ResourceData {
        item: AgentSessionRuntimeBindingRecordDto::from_record(&record),
    })
}

async fn update_session_runtime_binding_data(
    state: &AgentHttpState,
    scope: RequestScope,
    agent_id: String,
    session_id: String,
    runtime_binding_id: String,
    owner_scope: Option<u64>,
    body: UpdateSessionRuntimeBindingRequestDto,
) -> ApiResult<ResourceData<AgentSessionRuntimeBindingRecordDto>> {
    let mut command = body
        .into_command(
            parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?,
            agent_id,
            session_id,
            runtime_binding_id,
            scope.subject,
        )
        .map_err(ApiProblem::from_kernel_error)?;
    command.owner_scope = owner_scope;
    let record = with_service(state, move |service| {
        service.update_session_runtime_binding(command)
    })
    .await?;
    Ok(ResourceData {
        item: AgentSessionRuntimeBindingRecordDto::from_record(&record),
    })
}

enum SessionRuntimeBindingTransition {
    Activate,
    Deactivate,
}

struct ChangeSessionRuntimeBindingInput {
    scope: RequestScope,
    agent_id: String,
    session_id: String,
    runtime_binding_id: String,
    owner_scope: Option<u64>,
    body: ChangeSessionRuntimeBindingStatusRequestDto,
    transition: SessionRuntimeBindingTransition,
}

async fn change_session_runtime_binding_data(
    state: &AgentHttpState,
    input: ChangeSessionRuntimeBindingInput,
) -> ApiResult<ResourceData<AgentSessionRuntimeBindingRecordDto>> {
    let ChangeSessionRuntimeBindingInput {
        scope,
        agent_id,
        session_id,
        runtime_binding_id,
        owner_scope,
        body,
        transition,
    } = input;
    let mut command = body
        .into_command(
            parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?,
            agent_id,
            session_id,
            runtime_binding_id,
            scope.subject,
        )
        .map_err(ApiProblem::from_kernel_error)?;
    command.owner_scope = owner_scope;
    let record = with_service(state, move |service| match transition {
        SessionRuntimeBindingTransition::Activate => {
            service.activate_session_runtime_binding(command)
        }
        SessionRuntimeBindingTransition::Deactivate => {
            service.deactivate_session_runtime_binding(command)
        }
    })
    .await?;
    Ok(ResourceData {
        item: AgentSessionRuntimeBindingRecordDto::from_record(&record),
    })
}

async fn app_list_session_checkpoints(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<AppListQueryParams>, QueryRejection>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        list_session_checkpoints_data(
            &state,
            scope,
            agent_id,
            session_id,
            owner_scope,
            query.page,
            query.page_size,
        )
        .await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_create_session_checkpoint(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    body: Result<Json<CreateSessionCheckpointRequestDto>, JsonRejection>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        create_session_checkpoint_data(&state, scope, agent_id, session_id, owner_scope, body).await
    }
    .await;
    match result {
        Ok(data) => created_json(&web_ctx, data)
            .unwrap_or_else(|problem| problem.into_response_for(&web_ctx)),
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn app_get_session_checkpoint(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id, checkpoint_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        get_session_checkpoint_data(
            &state,
            scope,
            agent_id,
            session_id,
            checkpoint_id,
            owner_scope,
        )
        .await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_restore_session_checkpoint(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    body: Result<Json<ChangeSessionCheckpointStatusRequestDto>, JsonRejection>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id, checkpoint_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        change_session_checkpoint_data(
            &state,
            ChangeSessionCheckpointInput {
                scope,
                agent_id,
                session_id,
                checkpoint_id,
                owner_scope,
                body,
                transition: SessionCheckpointTransition::Restore,
            },
        )
        .await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_invalidate_session_checkpoint(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    body: Result<Json<ChangeSessionCheckpointStatusRequestDto>, JsonRejection>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id, checkpoint_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        change_session_checkpoint_data(
            &state,
            ChangeSessionCheckpointInput {
                scope,
                agent_id,
                session_id,
                checkpoint_id,
                owner_scope,
                body,
                transition: SessionCheckpointTransition::Invalidate,
            },
        )
        .await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_list_session_runtime_bindings(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<AppListQueryParams>, QueryRejection>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        list_session_runtime_bindings_data(
            &state,
            scope,
            agent_id,
            session_id,
            owner_scope,
            query.page,
            query.page_size,
        )
        .await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_create_session_runtime_binding(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    body: Result<Json<CreateSessionRuntimeBindingRequestDto>, JsonRejection>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        create_session_runtime_binding_data(&state, scope, agent_id, session_id, owner_scope, body)
            .await
    }
    .await;
    match result {
        Ok(data) => created_json(&web_ctx, data)
            .unwrap_or_else(|problem| problem.into_response_for(&web_ctx)),
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn app_get_session_runtime_binding(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id, runtime_binding_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        get_session_runtime_binding_data(
            &state,
            scope,
            agent_id,
            session_id,
            runtime_binding_id,
            owner_scope,
        )
        .await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_update_session_runtime_binding(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    body: Result<Json<UpdateSessionRuntimeBindingRequestDto>, JsonRejection>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id, runtime_binding_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        update_session_runtime_binding_data(
            &state,
            scope,
            agent_id,
            session_id,
            runtime_binding_id,
            owner_scope,
            body,
        )
        .await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_activate_session_runtime_binding(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    body: Result<Json<ChangeSessionRuntimeBindingStatusRequestDto>, JsonRejection>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id, runtime_binding_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        change_session_runtime_binding_data(
            &state,
            ChangeSessionRuntimeBindingInput {
                scope,
                agent_id,
                session_id,
                runtime_binding_id,
                owner_scope,
                body,
                transition: SessionRuntimeBindingTransition::Activate,
            },
        )
        .await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn app_deactivate_session_runtime_binding(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    body: Result<Json<ChangeSessionRuntimeBindingStatusRequestDto>, JsonRejection>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id, runtime_binding_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        change_session_runtime_binding_data(
            &state,
            ChangeSessionRuntimeBindingInput {
                scope,
                agent_id,
                session_id,
                runtime_binding_id,
                owner_scope,
                body,
                transition: SessionRuntimeBindingTransition::Deactivate,
            },
        )
        .await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

// ===========================================================================
// Session handlers  - Backend API
// ===========================================================================

async fn backend_list_organization_sessions(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    query: Result<Query<OrganizationSessionsQueryParams>, QueryRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result: ApiResult<PageData<AgentSessionRecordDto>> = async {
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let organization_id = scope.organization_id_u64()?;
        if organization_id == 0 {
            return Err(ApiProblem::organization_access_denied(
                "listing organization sessions requires an ORGANIZATION login",
            ));
        }
        let page_size = normalized_cursor_page_size(query.page_size)?;
        let cursor = query
            .cursor
            .as_deref()
            .map(decode_session_list_cursor)
            .transpose()
            .map_err(ApiProblem::from_kernel_error)?;
        let search_query = match query.q {
            Some(value) => {
                let trimmed = value.trim();
                if trimmed.is_empty() {
                    None
                } else if trimmed.chars().count() > 128 {
                    return Err(ApiProblem::invalid_parameter(
                        "q must be at most 128 characters",
                    ));
                } else {
                    Some(trimmed.to_string())
                }
            }
            None => None,
        };
        let mut command = ListSessionsRequestDto {
            tenant_id: scope.tenant_id.clone(),
            owner_user_id: query.owner_user_id,
            status: query.status,
            include_archived: query.include_archived.unwrap_or(false),
        }
        .into_command(scope.subject.clone())
        .map_err(ApiProblem::from_kernel_error)?;
        command.query = command
            .query
            .for_organization(organization_id)
            .with_cursor_page(page_size, cursor);
        if let Some(agent_id) = query.agent_id {
            validate_standard_id(&agent_id, "agentId", Some(ID_PREFIX_AGENT))
                .map_err(ApiProblem::from_kernel_error)?;
            command.query = command.query.for_agent(agent_id);
        }
        if let Some(search_query) = search_query {
            command.query = command.query.with_search(search_query);
        }
        let records = with_service(&state, move |service| service.list_sessions(command)).await?;
        Ok(PageData {
            items: records
                .items
                .iter()
                .map(AgentSessionRecordDto::from_record)
                .collect(),
            page_info: sdkwork_utils_rust::http_api::cursor_window_page_info(
                Some(page_size),
                records.next_page_token,
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_list_sessions(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
    query: Result<Query<ListSessionsQueryParams>, QueryRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result: ApiResult<PageData<AgentSessionRecordDto>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let page_size = normalized_cursor_page_size(query.page_size)?;
        let cursor = query
            .cursor
            .as_deref()
            .map(decode_session_list_cursor)
            .transpose()
            .map_err(ApiProblem::from_kernel_error)?;
        let mut command = ListSessionsRequestDto {
            tenant_id: scope.tenant_id,
            owner_user_id: None,
            status: query.status,
            include_archived: query.include_archived.unwrap_or(false),
        }
        .into_command(scope.subject)
        .map_err(ApiProblem::from_kernel_error)?;
        command.query = command
            .query
            .for_organization(
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
            )
            .for_agent(agent_id)
            .with_cursor_page(page_size, cursor);
        let records = with_service(&state, move |service| service.list_sessions(command)).await?;
        Ok(PageData {
            items: records
                .items
                .iter()
                .map(AgentSessionRecordDto::from_record)
                .collect(),
            page_info: sdkwork_utils_rust::http_api::cursor_window_page_info(
                Some(page_size),
                records.next_page_token,
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_create_session(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
    body: Result<Json<CreateSessionRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentSessionRecordDto>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = body
            .into_command(
                scope.tenant_id_u64()?,
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
                scope
                    .owner_scope()?
                    .ok_or_else(|| ApiProblem::validation("owner user id is required"))?,
                agent_id,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        let record = with_service(&state, move |service| service.create_session(command)).await?;
        Ok(ResourceData {
            item: AgentSessionRecordDto::from_record(&record),
        })
    }
    .await;
    match result {
        Ok(data) => created_json(&web_ctx, data)
            .unwrap_or_else(|problem| problem.into_response_for(&web_ctx)),
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn backend_get_session(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result: ApiResult<ResourceData<AgentSessionRecordDto>> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = GetSessionCommand {
            tenant_id: parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            session_id,
            owner_scope: None,
            requested_by: scope.subject,
        };
        let record = with_service(&state, move |service| service.get_session(command)).await?;
        Ok(ResourceData {
            item: AgentSessionRecordDto::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_close_session(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    body: Result<Json<CloseSessionRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentSessionRecordDto>> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = body
            .into_command(
                scope.tenant_id_u64()?,
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
                agent_id,
                session_id,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        let record = with_service(&state, move |service| service.close_session(command)).await?;
        Ok(ResourceData {
            item: AgentSessionRecordDto::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_archive_session(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    body: Result<Json<ArchiveSessionRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentSessionRecordDto>> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = body
            .into_command(
                scope.tenant_id_u64()?,
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
                agent_id,
                session_id,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        let record = with_service(&state, move |service| service.archive_session(command)).await?;
        Ok(ResourceData {
            item: AgentSessionRecordDto::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

// ===========================================================================
// Session item and turn handlers  - Backend API
// ===========================================================================

async fn backend_list_session_items(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<ListItemsQueryParams>, QueryRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result: ApiResult<PageData<AgentSessionItemRecordDto>> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        // High-volume ordered item feed: keyset cursor (opaque, scope-bound),
        // never deep OFFSET (PAGINATION_SPEC: cursor mode for P1 lists).
        let page_size = normalized_cursor_page_size(query.page_size)?;
        let cursor = query
            .cursor
            .as_deref()
            .map(decode_session_item_cursor)
            .transpose()
            .map_err(ApiProblem::from_kernel_error)?;
        let mut command = ListSessionItemsRequestDto {
            tenant_id: scope.tenant_id,
            organization_id: scope.organization_id,
            kind: query.kind,
            status: query.status,
            sort: query.sort,
        }
        .into_command(agent_id, session_id, scope.subject)
        .map_err(ApiProblem::from_kernel_error)?;
        command.owner_scope = None;
        command.query = command.query.with_cursor_page(page_size, cursor);
        let records = with_service(&state, move |service| {
            service.list_session_items_with_drive_refs(command)
        })
        .await?;
        Ok(PageData {
            items: records
                .items
                .iter()
                .map(|item| {
                    AgentSessionItemRecordDto::from_record_with_drive_refs(
                        &item.item,
                        &item.drive_refs,
                    )
                    .map_err(ApiProblem::from_kernel_error)
                })
                .collect::<Result<Vec<_>, _>>()?,
            page_info: sdkwork_utils_rust::http_api::cursor_window_page_info(
                Some(page_size),
                records.next_page_token,
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_list_turns(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<AppTurnsQueryParams>, QueryRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result: ApiResult<PageData<AgentTurnRecordDto>> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let page_size = normalized_cursor_page_size(query.page_size)?;
        let cursor = query
            .cursor
            .as_deref()
            .map(|value| decode_created_at_cursor(value, "turn"))
            .transpose()
            .map_err(ApiProblem::from_kernel_error)?;
        let command = ListTurnsCommand {
            query: TurnListQuery::for_session(
                parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
                session_id,
            )
            .with_cursor_page(page_size, cursor),
            path_agent_id: agent_id,
            owner_scope: None,
            requested_by: scope.subject,
        };
        let records = with_service(&state, move |service| service.list_turns(command)).await?;
        Ok(PageData {
            items: records
                .items
                .iter()
                .map(AgentTurnRecordDto::from_record)
                .collect(),
            page_info: sdkwork_utils_rust::http_api::cursor_window_page_info(
                Some(page_size),
                records.next_page_token,
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_create_turn(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    headers: HeaderMap,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<BackendCreateTurnQueryParams>, QueryRejection>,
    body: Result<Json<CreateTurnBody>, JsonRejection>,
) -> Response {
    let result: Result<Response, ApiProblem> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let stream_requested = query.stream.unwrap_or(false);
        let rich_events_requested =
            resolve_rich_turn_event_protocol(stream_requested, query.event_protocol.as_deref())?;
        validate_requested_at(body.requested_at.as_str()).map_err(ApiProblem::from_kernel_error)?;
        let drive_refs = body
            .drive_refs
            .into_iter()
            .map(AgentItemDriveRefBody::into_input)
            .collect::<Result<Vec<_>, _>>()?;
        let system_prompt = crate::chat_agent_prompt::effective_system_prompt(
            agent_id.as_str(),
            body.system_prompt.as_deref(),
        );
        let command = CreateTurnCommand {
            tenant_id: parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            agent_id,
            session_id,
            turn_id: body.turn_id,
            content: body.content,
            content_type: body
                .content_type
                .unwrap_or_else(|| "text/plain".to_string()),
            turn_mode: crate::agent_turn::AgentTurnMode::from_code(&body.turn_mode)
                .ok_or_else(|| ApiProblem::validation("invalid turnMode"))?,
            system_prompt,
            runtime_binding_id: body.runtime_binding_id,
            requested_model_id: body.requested_model_id,
            access_mode_id: None,
            idempotency_key: body.idempotency_key,
            payload_hash: body.payload_hash,
            client_request_id: body.client_request_id,
            drive_refs,
            owner_scope: None,
            requested_by: scope.subject,
            requested_at: body.requested_at,
            prefer_stream: stream_requested,
            // Transient auth token for cloudrouter account-pool routing; the
            // bearer value is never persisted on the turn record.
            auth_token: extract_bearer_auth_token(&headers),
            access_token: extract_access_token(&headers),
            wire_protocol: None,
            execution_route: validate_execution_route_override(body.execution_route)?,
        };
        execute_turn_http_response(
            &state,
            &web_ctx,
            command,
            stream_requested,
            rich_events_requested,
        )
        .await
    }
    .await;
    crate::response::finish_api_response(&web_ctx, result)
}

async fn backend_get_session_item(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result: ApiResult<ResourceData<AgentSessionItemRecordDto>> = async {
        let Path((agent_id, session_id, item_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = GetSessionItemCommand {
            tenant_id: parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            session_id,
            item_id,
            owner_scope: None,
            requested_by: scope.subject,
        };
        let record = with_service(&state, move |service| {
            service.get_session_item_with_drive_refs(command)
        })
        .await?;
        Ok(ResourceData {
            item: AgentSessionItemRecordDto::from_record_with_drive_refs(
                &record.item,
                &record.drive_refs,
            )
            .map_err(ApiProblem::from_kernel_error)?,
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_get_turn(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTurnRecordDto>> = async {
        let Path((agent_id, session_id, turn_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = GetTurnCommand {
            tenant_id: parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            session_id,
            turn_id,
            owner_scope: None,
            requested_by: scope.subject,
        };
        let record = with_service(&state, move |service| service.get_turn(command)).await?;
        Ok(ResourceData {
            item: AgentTurnRecordDto::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_cancel_turn(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<AppCancelTurnBody>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTurnRecordDto>> = async {
        let Path((agent_id, session_id, turn_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = CancelTurnCommand {
            tenant_id: parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            session_id,
            turn_id,
            expected_version: Some(
                parse_expected_version(&body.expected_version)
                    .map_err(ApiProblem::from_kernel_error)?,
            ),
            owner_scope: None,
            requested_by: scope.subject,
            requested_at: body.requested_at,
        };
        let record = with_service(&state, move |service| service.cancel_turn(command)).await?;
        Ok(ResourceData {
            item: AgentTurnRecordDto::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_list_session_checkpoints(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<AppListQueryParams>, QueryRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        list_session_checkpoints_data(
            &state,
            scope,
            agent_id,
            session_id,
            None,
            query.page,
            query.page_size,
        )
        .await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_create_session_checkpoint(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<CreateSessionCheckpointRequestDto>, JsonRejection>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        create_session_checkpoint_data(&state, scope, agent_id, session_id, None, body).await
    }
    .await;
    match result {
        Ok(data) => created_json(&web_ctx, data)
            .unwrap_or_else(|problem| problem.into_response_for(&web_ctx)),
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn backend_get_session_checkpoint(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id, checkpoint_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        get_session_checkpoint_data(&state, scope, agent_id, session_id, checkpoint_id, None).await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_restore_session_checkpoint(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<ChangeSessionCheckpointStatusRequestDto>, JsonRejection>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id, checkpoint_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        change_session_checkpoint_data(
            &state,
            ChangeSessionCheckpointInput {
                scope,
                agent_id,
                session_id,
                checkpoint_id,
                owner_scope: None,
                body,
                transition: SessionCheckpointTransition::Restore,
            },
        )
        .await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_invalidate_session_checkpoint(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<ChangeSessionCheckpointStatusRequestDto>, JsonRejection>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id, checkpoint_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        change_session_checkpoint_data(
            &state,
            ChangeSessionCheckpointInput {
                scope,
                agent_id,
                session_id,
                checkpoint_id,
                owner_scope: None,
                body,
                transition: SessionCheckpointTransition::Invalidate,
            },
        )
        .await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_list_session_runtime_bindings(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<AppListQueryParams>, QueryRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        list_session_runtime_bindings_data(
            &state,
            scope,
            agent_id,
            session_id,
            None,
            query.page,
            query.page_size,
        )
        .await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_create_session_runtime_binding(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<CreateSessionRuntimeBindingRequestDto>, JsonRejection>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        create_session_runtime_binding_data(&state, scope, agent_id, session_id, None, body).await
    }
    .await;
    match result {
        Ok(data) => created_json(&web_ctx, data)
            .unwrap_or_else(|problem| problem.into_response_for(&web_ctx)),
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn backend_get_session_runtime_binding(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id, runtime_binding_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        get_session_runtime_binding_data(
            &state,
            scope,
            agent_id,
            session_id,
            runtime_binding_id,
            None,
        )
        .await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_update_session_runtime_binding(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<UpdateSessionRuntimeBindingRequestDto>, JsonRejection>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id, runtime_binding_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        update_session_runtime_binding_data(
            &state,
            scope,
            agent_id,
            session_id,
            runtime_binding_id,
            None,
            body,
        )
        .await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_activate_session_runtime_binding(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<ChangeSessionRuntimeBindingStatusRequestDto>, JsonRejection>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id, runtime_binding_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        change_session_runtime_binding_data(
            &state,
            ChangeSessionRuntimeBindingInput {
                scope,
                agent_id,
                session_id,
                runtime_binding_id,
                owner_scope: None,
                body,
                transition: SessionRuntimeBindingTransition::Activate,
            },
        )
        .await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_deactivate_session_runtime_binding(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<ChangeSessionRuntimeBindingStatusRequestDto>, JsonRejection>,
) -> Response {
    let result = async {
        let Path((agent_id, session_id, runtime_binding_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        change_session_runtime_binding_data(
            &state,
            ChangeSessionRuntimeBindingInput {
                scope,
                agent_id,
                session_id,
                runtime_binding_id,
                owner_scope: None,
                body,
                transition: SessionRuntimeBindingTransition::Deactivate,
            },
        )
        .await
    }
    .await;
    finish_api_json(&web_ctx, result)
}

// ===========================================================================
// Task handlers  - Backend API
// ===========================================================================

async fn backend_list_tasks(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
    query: Result<Query<ListTasksQueryParams>, QueryRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result: ApiResult<PageData<AgentTaskRecordDto>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let page_size = normalized_cursor_page_size(query.page_size)?;
        let cursor = query
            .cursor
            .as_deref()
            .map(decode_task_cursor)
            .transpose()
            .map_err(ApiProblem::from_kernel_error)?;
        let mut command = ListTasksRequestDto {
            tenant_id: scope.tenant_id,
            organization_id: scope.organization_id,
            owner_user_id: Some(scope.owner_user_id),
            status: query.status,
        }
        .into_command(scope.subject)
        .map_err(ApiProblem::from_kernel_error)?;
        command.query = command
            .query
            .for_agent(agent_id)
            .with_cursor_page(page_size, cursor);
        let records = with_service(&state, move |service| service.list_tasks(command)).await?;
        Ok(PageData {
            items: records
                .items
                .iter()
                .map(AgentTaskRecordDto::from_record)
                .collect(),
            page_info: sdkwork_utils_rust::http_api::cursor_window_page_info(
                Some(page_size),
                records.next_page_token,
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_create_task(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    agent_id: Result<Path<String>, PathRejection>,
    body: Result<Json<CreateTaskRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTaskRecordDto>> = async {
        let Path(agent_id) = agent_id.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = body
            .into_command(
                scope.tenant_id_u64()?,
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
                scope
                    .owner_scope()?
                    .ok_or_else(|| ApiProblem::validation("owner user id is required"))?,
                agent_id,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        let record = with_service(&state, move |service| service.create_task(command)).await?;
        Ok(ResourceData {
            item: AgentTaskRecordDto::from_record(&record),
        })
    }
    .await;
    match result {
        Ok(data) => created_json(&web_ctx, data)
            .unwrap_or_else(|problem| problem.into_response_for(&web_ctx)),
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn backend_get_task(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTaskRecordDto>> = async {
        let Path((agent_id, task_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = GetTaskCommand {
            tenant_id: parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            task_id,
            owner_scope: scope.owner_scope()?,
            requested_by: scope.subject,
        };
        let record = with_service(&state, move |service| service.get_task(command)).await?;
        Ok(ResourceData {
            item: AgentTaskRecordDto::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_cancel_task(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<CancelTaskRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTaskRecordDto>> = async {
        let Path((agent_id, task_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        let mut command = body
            .into_command(
                scope.tenant_id_u64()?,
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
                agent_id,
                task_id,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        command.owner_scope = owner_scope;
        let record = with_service(&state, move |service| service.cancel_task(command)).await?;
        Ok(ResourceData {
            item: AgentTaskRecordDto::from_record(&record),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_execute_task(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<ExecuteTaskRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentTaskRunRecordDto>> = async {
        let Path((agent_id, task_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let owner_scope = scope.owner_scope()?;
        let mut command = body
            .into_command(
                scope.tenant_id_u64()?,
                parse_organization_id(&scope.organization_id)
                    .map_err(ApiProblem::from_kernel_error)?,
                agent_id,
                task_id,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        command.owner_scope = owner_scope;
        let run = with_service(&state, move |service| service.execute_task(command)).await?;
        Ok(ResourceData {
            item: AgentTaskRunRecordDto::from_record(&run),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

// ===========================================================================
// Interaction handlers  - Backend API
// ===========================================================================

async fn backend_list_interactions(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<ListInteractionsQueryParams>, QueryRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result: ApiResult<PageData<AgentInteractionRecordDto>> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Query(query) = query.map_err(ApiProblem::from_query_rejection)?;
        let scope = RequestScope::from_context(context);
        let page_size = normalized_cursor_page_size(query.page_size)?;
        let cursor = query
            .cursor
            .as_deref()
            .map(|value| decode_created_at_cursor(value, "interaction"))
            .transpose()
            .map_err(ApiProblem::from_kernel_error)?;
        let mut command = ListInteractionsRequestDto {
            tenant_id: scope.tenant_id,
            organization_id: scope.organization_id,
            kind: query.kind,
            status: query.status,
        }
        .into_command(session_id, scope.subject)
        .map_err(ApiProblem::from_kernel_error)?;
        command.path_agent_id = agent_id;
        command.query = command.query.with_cursor_page(page_size, cursor);
        let records =
            with_service(&state, move |service| service.list_interactions(command)).await?;
        Ok(PageData {
            items: records
                .items
                .iter()
                .map(AgentInteractionRecordDto::from_record)
                .collect::<KernelResult<Vec<_>>>()
                .map_err(ApiProblem::from_kernel_error)?,
            page_info: sdkwork_utils_rust::http_api::cursor_window_page_info(
                Some(page_size),
                records.next_page_token,
                records.has_more,
            ),
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_create_interaction(
    State(state): State<AgentHttpState>,
    Extension(context): Extension<AgentRequestContext>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    body: Result<Json<CreateInteractionRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentInteractionRecordDto>> = async {
        let Path((agent_id, session_id)) = path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?;
        let organization_id =
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
        let command = body
            .into_command(
                tenant_id,
                organization_id,
                agent_id,
                session_id,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        let record =
            with_service(&state, move |service| service.create_interaction(command)).await?;
        Ok(ResourceData {
            item: AgentInteractionRecordDto::from_record(&record)
                .map_err(ApiProblem::from_kernel_error)?,
        })
    }
    .await;
    match result {
        Ok(data) => created_json(&web_ctx, data)
            .unwrap_or_else(|problem| problem.into_response_for(&web_ctx)),
        Err(problem) => problem.into_response_for(&web_ctx),
    }
}

async fn backend_get_interaction(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
) -> Response {
    let result: ApiResult<ResourceData<AgentInteractionRecordDto>> = async {
        let Path((agent_id, session_id, interaction_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let scope = RequestScope::from_context(context);
        let command = GetInteractionCommand {
            tenant_id: parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?,
            organization_id: parse_organization_id(&scope.organization_id)
                .map_err(ApiProblem::from_kernel_error)?,
            path_agent_id: agent_id,
            session_id,
            interaction_id,
            owner_scope: None,
            requested_by: scope.subject,
        };
        let record = with_service(&state, move |service| service.get_interaction(command)).await?;
        Ok(ResourceData {
            item: AgentInteractionRecordDto::from_record(&record)
                .map_err(ApiProblem::from_kernel_error)?,
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_claim_interaction(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<ClaimInteractionRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<InteractionClaimResultDto>> = async {
        let Path((agent_id, session_id, interaction_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?;
        let organization_id =
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
        let command = body
            .into_command(
                tenant_id,
                organization_id,
                agent_id,
                session_id,
                interaction_id,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        let claim = with_service(&state, move |service| service.claim_interaction(command)).await?;
        Ok(ResourceData {
            item: InteractionClaimResultDto::from_result(&claim)
                .map_err(ApiProblem::from_kernel_error)?,
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_approve_interaction(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<ApproveInteractionRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentInteractionRecordDto>> = async {
        let Path((agent_id, session_id, interaction_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?;
        let organization_id =
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
        let command = body
            .into_command(
                tenant_id,
                organization_id,
                agent_id,
                session_id,
                interaction_id,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        let record =
            with_service(&state, move |service| service.approve_interaction(command)).await?;
        Ok(ResourceData {
            item: AgentInteractionRecordDto::from_record(&record)
                .map_err(ApiProblem::from_kernel_error)?,
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_answer_interaction(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<AnswerInteractionRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentInteractionRecordDto>> = async {
        let Path((agent_id, session_id, interaction_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?;
        let organization_id =
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
        let command = body
            .into_command(
                tenant_id,
                organization_id,
                agent_id,
                session_id,
                interaction_id,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        let record =
            with_service(&state, move |service| service.answer_interaction(command)).await?;
        Ok(ResourceData {
            item: AgentInteractionRecordDto::from_record(&record)
                .map_err(ApiProblem::from_kernel_error)?,
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

async fn backend_resolve_interaction(
    State(state): State<AgentHttpState>,
    Extension(web_ctx): Extension<sdkwork_web_core::WebRequestContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    Extension(context): Extension<AgentRequestContext>,
    body: Result<Json<ResolveInteractionRequestDto>, JsonRejection>,
) -> Response {
    let result: ApiResult<ResourceData<AgentInteractionRecordDto>> = async {
        let Path((agent_id, session_id, interaction_id)) =
            path.map_err(ApiProblem::from_path_rejection)?;
        let Json(body) = body.map_err(ApiProblem::from_json_rejection)?;
        let scope = RequestScope::from_context(context);
        let tenant_id = parse_tenant_id(&scope.tenant_id).map_err(ApiProblem::from_kernel_error)?;
        let organization_id =
            parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
        let command = body
            .into_command(
                tenant_id,
                organization_id,
                agent_id,
                session_id,
                interaction_id,
                scope.subject,
            )
            .map_err(ApiProblem::from_kernel_error)?;
        let record =
            with_service(&state, move |service| service.resolve_interaction(command)).await?;
        Ok(ResourceData {
            item: AgentInteractionRecordDto::from_record(&record)
                .map_err(ApiProblem::from_kernel_error)?,
        })
    }
    .await;
    finish_api_json(&web_ctx, result)
}

/// Invoke a service operation without Mutex locking.
///
/// Since `AgentsService`, `AgentRepository`, and `AgentAuditSink` are all
/// `&self`-based (Send + Sync), there is no need for a global Mutex. This
/// function simply calls the action directly, enabling true concurrent request
/// processing.
pub(crate) async fn with_service<T>(
    state: &AgentHttpState,
    action: impl FnOnce(&HttpService) -> KernelResult<T> + Send + 'static,
) -> Result<T, ApiProblem>
where
    T: Send + 'static,
{
    with_owned_service(state, move |service| action(service.as_ref())).await
}

async fn with_owned_service<T>(
    state: &AgentHttpState,
    action: impl FnOnce(Arc<HttpService>) -> KernelResult<T> + Send + 'static,
) -> Result<T, ApiProblem>
where
    T: Send + 'static,
{
    let permit = SERVICE_WORKER_LIMIT
        .clone()
        .try_acquire_owned()
        .map_err(|_| {
            crate::infrastructure::AgentMetricsRegistry::global().record_service_worker_rejection();
            ApiProblem::too_many_requests("agents service concurrency limit reached", Some(1))
        })?;
    let service = Arc::clone(&state.service);
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        action(service)
    })
    .await
    .map_err(|error| ApiProblem::internal(format!("agents service worker failed: {error}")))?
    .map_err(ApiProblem::from_kernel_error)
}

/// Executes a service action with a hard wall-clock bound.
///
/// Used for operations that synchronously call into provider machinery
/// (e.g. turn cancellation) where a hung provider must never leave the HTTP
/// request suspended indefinitely. The worker keeps running after the bound
/// (results are dropped); only the client wait is bounded.
async fn with_owned_service_timeout<T>(
    state: &AgentHttpState,
    timeout: std::time::Duration,
    action: impl FnOnce(Arc<HttpService>) -> KernelResult<T> + Send + 'static,
) -> Result<T, ApiProblem>
where
    T: Send + 'static,
{
    let permit = SERVICE_WORKER_LIMIT
        .clone()
        .try_acquire_owned()
        .map_err(|_| {
            crate::infrastructure::AgentMetricsRegistry::global().record_service_worker_rejection();
            ApiProblem::too_many_requests("agents service concurrency limit reached", Some(1))
        })?;
    let service = Arc::clone(&state.service);
    tokio::time::timeout(
        timeout,
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            action(service)
        }),
    )
    .await
    .map_err(|_| ApiProblem::gateway_timeout("agents service operation timed out"))?
    .map_err(|error| ApiProblem::internal(format!("agents service worker failed: {error}")))?
    .map_err(ApiProblem::from_kernel_error)
}
async fn execute_list(
    state: AgentHttpState,
    query: ListAgentsQueryParams,
    scope: RequestScope,
    owner_scoped: bool,
) -> ApiResult<PageData<AgentRecordResponse>> {
    let (page, page_size) = normalized_pagination(query.page, query.page_size)?;
    let mut command = build_agent_list_command(&state, &query, &scope, owner_scoped).await?;
    command.query.pagination = PaginationParams::default()
        .with_page_size(page_size)
        .with_page(page);

    let result = with_service(&state, move |service| service.list_agents(command)).await?;
    let total_items = result.total_count.unwrap_or(0) as usize;
    let total_pages = total_pages(total_items, page_size);

    let items: Vec<AgentRecordResponse> = result
        .items
        .iter()
        .map(|record| map_agent_record(&AgentRecordDto::from_record(record)))
        .collect::<Result<Vec<_>, _>>()?;

    Ok(PageData {
        items,
        page_info: PageInfo {
            mode: PageMode::Offset,
            page: Some(page as i32),
            page_size: Some(page_size as i32),
            total_items: Some(total_items.to_string()),
            total_pages: Some(total_pages as i32),
            next_cursor: None,
            has_more: Some(result.has_more),
        },
    })
}

/// Resolve the list filters shared by `agents.list` and
/// `agents.summary.retrieve`. Both operations build the exact same
/// [`ListAgentsCommand`]; the summary only ignores the pagination window, so
/// its `total` equals the list total for the same filters.
async fn build_agent_list_command(
    state: &AgentHttpState,
    query: &ListAgentsQueryParams,
    scope: &RequestScope,
    owner_scoped: bool,
) -> ApiResult<ListAgentsCommand> {
    let include_deleted = query.include_deleted.unwrap_or(false);
    let viewer_role_codes = scope.viewer_role_codes.clone();
    let policy_scope = (scope.tenant_id_u64()?, scope.organization_id_u64()?);
    // The marketplace scope is the public storefront: it lists only public
    // agents that are actually published, so a draft or archived agent the
    // console still owns never surfaces there.
    let market_scope = matches!(
        query.scope.as_deref(),
        Some("market" | "public" | "published")
    );
    let visibility = if market_scope {
        Some("public".to_string())
    } else {
        None
    };
    let request_dto = ListAgentsRequestDto {
        tenant_id: scope.tenant_id.clone(),
        organization_id: Some(scope.organization_id.clone()),
        owner_user_id: if owner_scoped && visibility.is_none() {
            Some(scope.owner_user_id.clone())
        } else {
            None
        },
        include_deleted,
        search_query: query.q.clone(),
        visibility,
        category_code: query.category_code.clone(),
        // Management/Open API keeps its explicit view filter; the app surface
        // never forwards a client-supplied role selector.
        role_codes: if owner_scoped {
            None
        } else {
            query.role_codes.clone()
        },
        pagination: PaginationParams::default(),
    };
    let mut command = request_dto
        .into_command(scope.subject.clone())
        .map_err(ApiProblem::from_kernel_error)?;
    command.query.viewer_role_codes =
        sdkwork_utils_rust::data_visibility::VisibilityViewer::new(viewer_role_codes);
    // The tenant switch only governs the public marketplace listing. An
    // owner-scoped console listing keeps the owner's view (the owner can see
    // their own records), and the backend management view keeps its explicit
    // `role_codes` preview filter instead of the consumer policy.
    command.query.role_restriction_enabled = false;
    if market_scope {
        let policy = with_service(state, move |service| {
            service.get_visibility_policy(policy_scope.0, policy_scope.1)
        })
        .await?;
        if owner_scoped {
            command.query.role_restriction_enabled = policy.role_restriction_enabled;
        }
    }
    if market_scope {
        command.query.status = Some(crate::domain::AgentBusinessStatus::Active);
    } else if let Some(raw_status) = query.status.as_deref() {
        let parsed =
            crate::domain::AgentBusinessStatus::from_code(raw_status).ok_or_else(|| {
                ApiProblem::validation(format!(
                    "status must be one of draft, active, disabled, archived, deleted; got {raw_status}"
                ))
            })?;
        command.query.status = Some(parsed);
    }
    Ok(command)
}

async fn execute_create(
    state: AgentHttpState,
    scope: RequestScope,
    body: CreateAgentBody,
) -> ApiResult<ResourceData<AgentRecordResponse>> {
    let manifest_extension = crate::persistence::manifest_extension_from_value(&body.manifest)
        .map_err(ApiProblem::from_kernel_error)?;
    crate::persistence::validate_manifest_extension(&manifest_extension)
        .map_err(ApiProblem::from_kernel_error)?;
    let manifest = parse_manifest(body.manifest)?;
    let profile_category_code =
        management_profile_category_projection(body.management_profile.as_ref());
    let mut default_code_task_intent = body.default_code_task_intent.map(Into::into);
    if let Some(management_profile) = body.management_profile {
        default_code_task_intent = management_profile
            .into_validated_dto()?
            .merge_into_default_code_task_intent(default_code_task_intent)
            .map_err(ApiProblem::from_kernel_error)?;
    }

    let mut command = CreateAgentRequestDto {
        agent_id: body.agent_id,
        tenant_id: scope.tenant_id,
        organization_id: scope.organization_id,
        owner_user_id: scope.owner_user_id,
        code: body.code,
        display_name: body.display_name,
        description: body.description,
        manifest,
        manifest_extension,
        visibility: body.visibility,
        tags: body.tags.unwrap_or_default(),
        allowed_role_codes: body.allowed_role_codes.unwrap_or_default(),
        default_code_task_intent,
        implementation_provider_id: body.implementation_provider_id,
        implementation_kind: body.implementation_kind,
        implementation_type: body.implementation_type,
        requested_at: body.requested_at,
    }
    .into_command(scope.subject)
    .map_err(ApiProblem::from_kernel_error)?;
    command.profile_category_code = profile_category_code;

    let record = with_service(&state, move |service| service.create_agent(command)).await?;
    Ok(ResourceData {
        item: map_agent_record(&AgentRecordDto::from_record(&record))?,
    })
}

/// Whether an application caller may read one agent record.
///
/// The application surface must not expose another user's `private` agent or
/// an `organization` agent from a different organization; the backend
/// administration surface reads every record and is not gated.
fn app_caller_may_read_agent(
    record: &crate::domain::AgentBusinessRecord,
    scope: &RequestScope,
) -> bool {
    use crate::domain::AgentVisibility;
    // Mirrors the catalog predicate the plugins and MCP modules apply: numeric
    // equality against the caller's organization scope / user id, with the
    // tenant-level sentinel `0` compared like any other value.
    // Fail closed: a malformed organization scope must never fall back to the
    // tenant-level sentinel `0` and expose another organization's agent.
    let Ok(caller_org) = scope.organization_id_u64() else {
        return false;
    };
    let caller_user = scope.owner_evidence().unwrap_or_default();
    // Lifecycle gate: a disabled agent is closed — unreadable to everyone
    // but its owner, who keeps managing it from the console. Disable wins
    // over visibility scope, the same order the expert catalog applies.
    // Drafts keep their existing visibility-matrix semantics (the market
    // list already pins active-only; this gate closes the by-key reads).
    if record.status == crate::domain::AgentBusinessStatus::Disabled
        && record.owner_user_id != caller_user
    {
        return false;
    }
    match record.visibility {
        AgentVisibility::Private => record.owner_user_id == caller_user,
        AgentVisibility::Organization => record.organization_id == caller_org,
        AgentVisibility::Tenant | AgentVisibility::Public => true,
    }
}

async fn execute_get(
    state: AgentHttpState,
    scope: RequestScope,
    agent_id: String,
) -> ApiResult<ResourceData<AgentRecordResponse>> {
    execute_get_with_surface(state, scope, agent_id, true).await
}

async fn execute_get_with_surface(
    state: AgentHttpState,
    scope: RequestScope,
    agent_id: String,
    app_surface: bool,
) -> ApiResult<ResourceData<AgentRecordResponse>> {
    let organization_id = (!app_surface)
        .then(|| scope.organization_id_u64())
        .transpose()?;
    let command = GetAgentRequestDto {
        tenant_id: scope.tenant_id.clone(),
        agent_id,
    }
    .into_command(scope.subject.clone())
    .map_err(ApiProblem::from_kernel_error)?;

    let record = with_service(&state, move |service| match organization_id {
        Some(organization_id) => service.get_agent_in_organization(command, organization_id),
        None => service.get_agent(command),
    })
    .await?;
    if app_surface && !app_caller_may_read_agent(&record, &scope) {
        // Hide the record instead of confirming it exists.
        return Err(ApiProblem::not_found("agent"));
    }
    Ok(ResourceData {
        item: map_agent_record(&AgentRecordDto::from_record(&record))?,
    })
}

/// Rejects an application-surface read when the caller may not read the agent
/// record whose content it addresses.
///
/// The app route tree keeps its per-operation IAM authorization, but a caller
/// holding only list permission can still address an arbitrary `agentId`; the
/// `agentId`-keyed read handlers therefore apply the same visibility decision
/// as `GET /app/v3/api/ai/agents/{agentId}` before touching stored content.
/// The record is loaded through [`AgentsService::find_agent_record`] rather
/// than [`AgentsService::get_agent`] so the visibility decision - not the
/// coarse IAM `retrieve` permission - decides the outcome. A record the caller
/// may not read is reported as `not_found`, never as a permission error, so
/// its existence does not leak.
async fn ensure_app_agent_readable(
    state: &AgentHttpState,
    scope: &RequestScope,
    agent_id: &str,
) -> ApiResult<()> {
    let tenant_id = scope.tenant_id_u64()?;
    let agent_id = agent_id.to_owned();
    let record = with_service(state, move |service| {
        service.find_agent_record(tenant_id, agent_id.as_str())
    })
    .await?;
    if app_caller_may_read_agent(&record, scope) {
        Ok(())
    } else {
        Err(ApiProblem::not_found("agent"))
    }
}

async fn execute_update(
    state: AgentHttpState,
    scope: RequestScope,
    agent_id: String,
    body: UpdateAgentBody,
) -> ApiResult<ResourceData<AgentRecordResponse>> {
    let acting_owner_user_id = scope.owner_evidence();
    let organization_id = scope.organization_id_u64()?;
    let profile_category_code =
        management_profile_category_projection(body.management_profile.as_ref());
    let mut default_code_task_intent = body.default_code_task_intent.map(Into::into);
    if let Some(management_profile) = body.management_profile {
        let base_intent = match default_code_task_intent.take() {
            Some(intent) => Some(intent),
            None => {
                let command = GetAgentRequestDto {
                    tenant_id: scope.tenant_id.clone(),
                    agent_id: agent_id.clone(),
                }
                .into_command(scope.subject.clone())
                .map_err(ApiProblem::from_kernel_error)?;
                let current = with_service(&state, move |service| {
                    service.get_agent_in_organization(command, organization_id)
                })
                .await?;
                current.default_code_task_intent
            }
        };
        default_code_task_intent = management_profile
            .into_validated_dto()?
            .merge_into_default_code_task_intent(base_intent)
            .map_err(ApiProblem::from_kernel_error)?;
    }
    // The manifest and its app-owned extension are authored as one object, so
    // the extension is read before the manifest is moved into the request DTO.
    let manifest_extension = body
        .manifest
        .as_ref()
        .map(crate::persistence::manifest_extension_from_value)
        .transpose()
        .map_err(ApiProblem::from_kernel_error)?;
    if let Some(extension) = manifest_extension.as_ref() {
        crate::persistence::validate_manifest_extension(extension)
            .map_err(ApiProblem::from_kernel_error)?;
    }
    let mut command = UpdateAgentRequestDto {
        tenant_id: scope.tenant_id,
        agent_id,
        expected_version: body.expected_version,
        display_name: body.display_name,
        description: body.description,
        manifest: body.manifest.map(parse_manifest).transpose()?,
        manifest_extension,
        visibility: body.visibility,
        tags: body.tags,
        allowed_role_codes: body.allowed_role_codes,
        default_code_task_intent,
        implementation_provider_id: body.implementation_provider_id,
        implementation_kind: body.implementation_kind,
        implementation_type: body.implementation_type,
        requested_at: body.requested_at,
    }
    .into_command(scope.subject)
    .map_err(ApiProblem::from_kernel_error)?;
    command.profile_category_code = profile_category_code;

    let record = with_service(&state, move |service| {
        service.update_agent_as_in_organization(command, acting_owner_user_id, organization_id)
    })
    .await?;
    Ok(ResourceData {
        item: map_agent_record(&AgentRecordDto::from_record(&record))?,
    })
}

async fn execute_delete(
    state: AgentHttpState,
    scope: RequestScope,
    agent_id: String,
) -> ApiResult<()> {
    let acting_owner_user_id = scope.owner_evidence();
    let organization_id = scope.organization_id_u64()?;
    let command = DeleteAgentRequestDto {
        tenant_id: scope.tenant_id,
        agent_id,
        expected_version: None,
        requested_at: server_requested_at(),
    }
    .into_command(scope.subject)
    .map_err(ApiProblem::from_kernel_error)?;

    with_service(&state, move |service| {
        service.delete_agent_as_in_organization(command, acting_owner_user_id, organization_id)
    })
    .await?;
    Ok(())
}

async fn execute_restore(
    state: AgentHttpState,
    scope: RequestScope,
    agent_id: String,
    body: RestoreAgentBody,
) -> ApiResult<ResourceData<AgentRecordResponse>> {
    let organization_id = scope.organization_id_u64()?;
    let command = RestoreAgentRequestDto {
        tenant_id: scope.tenant_id,
        agent_id,
        expected_version: body.expected_version,
        requested_at: body.requested_at,
    }
    .into_command(scope.subject)
    .map_err(ApiProblem::from_kernel_error)?;

    let record = with_service(&state, move |service| {
        service.restore_agent_in_organization(command, organization_id)
    })
    .await?;
    Ok(ResourceData {
        item: map_agent_record(&AgentRecordDto::from_record(&record))?,
    })
}

async fn execute_list_provider_bindings(
    state: AgentHttpState,
    scope: RequestScope,
    page: Option<usize>,
    page_size: Option<usize>,
    agent_id: String,
) -> ApiResult<PageData<AgentProviderBindingRecordResponse>> {
    let (page, page_size) = normalized_pagination(page, page_size)?;
    let tenant_id = scope.tenant_id_u64()?;
    let organization_id =
        parse_organization_id(&scope.organization_id).map_err(ApiProblem::from_kernel_error)?;
    let subject = scope.subject.clone();
    let result = with_service(&state, move |service| {
        service.list_provider_bindings(ProviderBindingListCommand {
            query: ProviderBindingListQuery::for_agent(tenant_id, agent_id)
                .with_organization(organization_id)
                .with_pagination(
                    PaginationParams::default()
                        .with_page_size(page_size)
                        .with_page(page),
                ),
            requested_by: subject,
        })
    })
    .await?;
    let total_items = result.total_count.unwrap_or(0) as usize;
    let items = result
        .items
        .iter()
        .map(|record| {
            map_provider_binding_record(&AgentProviderBindingRecordDto::from_record(record))
        })
        .collect();
    let total_pages = total_pages(total_items, page_size);

    Ok(PageData {
        items,
        page_info: PageInfo {
            mode: PageMode::Offset,
            page: Some(page as i32),
            page_size: Some(page_size as i32),
            total_items: Some(total_items.to_string()),
            total_pages: Some(total_pages as i32),
            next_cursor: None,
            has_more: Some(result.has_more),
        },
    })
}

async fn execute_add_provider_binding(
    state: AgentHttpState,
    scope: RequestScope,
    agent_id: String,
    body: AgentProviderBindingBody,
    organization_id: Option<u64>,
) -> ApiResult<ResourceData<AgentProviderBindingRecordResponse>> {
    let command = AgentProviderBindingRequestDto {
        tenant_id: scope.tenant_id,
        agent_id,
        binding_id: body.binding_id,
        provider_id: body.provider_id,
        implementation_kind: body.implementation_kind,
        configuration_profile_id: body.configuration_profile_id,
        capabilities: body.capabilities.unwrap_or_default(),
        make_default: body.make_default.unwrap_or(false),
        requested_at: body.requested_at,
    }
    .into_command(scope.subject)
    .map_err(ApiProblem::from_kernel_error)?;

    let record = with_service(&state, move |service| match organization_id {
        Some(organization_id) => {
            service.add_provider_binding_in_organization(command, organization_id)
        }
        None => service.add_provider_binding(command),
    })
    .await?;
    Ok(ResourceData {
        item: map_provider_binding_record(&AgentProviderBindingRecordDto::from_record(&record)),
    })
}

async fn ensure_agent_in_request_organization(
    state: &AgentHttpState,
    scope: &RequestScope,
    agent_id: &str,
) -> ApiResult<()> {
    let command = GetAgentRequestDto {
        tenant_id: scope.tenant_id.clone(),
        agent_id: agent_id.to_string(),
    }
    .into_command(scope.subject.clone())
    .map_err(ApiProblem::from_kernel_error)?;
    let organization_id = scope.organization_id_u64()?;
    with_service(state, move |service| {
        service.get_agent_in_organization(command, organization_id)
    })
    .await?;
    Ok(())
}

async fn execute_activate_provider_binding(
    state: AgentHttpState,
    scope: RequestScope,
    path: TenantAgentBindingPathParams,
    body: ActivateProviderBindingBody,
    organization_id: Option<u64>,
) -> ApiResult<ResourceData<AgentProviderBindingRecordResponse>> {
    let command = ActivateAgentProviderBindingRequestDto {
        tenant_id: scope.tenant_id,
        agent_id: path.agent_id,
        binding_id: path.binding_id,
        requested_at: body.requested_at,
    }
    .into_command(scope.subject)
    .map_err(ApiProblem::from_kernel_error)?;

    let record = with_service(&state, move |service| match organization_id {
        Some(organization_id) => {
            service.activate_provider_binding_in_organization(command, organization_id)
        }
        None => service.activate_provider_binding(command),
    })
    .await?;
    Ok(ResourceData {
        item: map_provider_binding_record(&AgentProviderBindingRecordDto::from_record(&record)),
    })
}

async fn execute_create_preview_response(
    state: AgentHttpState,
    scope: RequestScope,
    agent_id: String,
    body: AgentPreviewResponseBody,
) -> ApiResult<ResourceData<AgentRuntimeExecutionRecordResponse>> {
    let input_payload_json = json_value_to_string(
        body.input_payload
            .unwrap_or_else(|| json!({ "content": body.content })),
        "inputPayload",
    )?;
    let command = AgentPreviewResponseRequestDto {
        tenant_id: scope.tenant_id,
        organization_id: scope.organization_id,
        agent_id,
        execution_id: body.execution_id,
        content: body.content,
        debug_mode: body.debug_mode.unwrap_or(false),
        model: body.model,
        temperature: body.temperature,
        input_payload_json,
        requested_at: body.requested_at,
    }
    .into_command(scope.subject)
    .map_err(ApiProblem::from_kernel_error)?;

    let record = with_service(&state, move |service| {
        service.create_preview_response(command)
    })
    .await?;
    Ok(ResourceData {
        item: map_runtime_execution_record(&AgentRuntimeExecutionRecordDto::from_record(&record))?,
    })
}

async fn execute_create_prompt_optimization(
    state: AgentHttpState,
    scope: RequestScope,
    agent_id: String,
    body: AgentPromptOptimizationBody,
) -> ApiResult<ResourceData<AgentRuntimeExecutionRecordResponse>> {
    let input_payload_json = json_value_to_string(
        body.input_payload
            .unwrap_or_else(|| json!({ "prompt": body.prompt })),
        "inputPayload",
    )?;
    let command = AgentPromptOptimizationRequestDto {
        tenant_id: scope.tenant_id,
        organization_id: scope.organization_id,
        agent_id,
        execution_id: body.execution_id,
        prompt: body.prompt,
        input_payload_json,
        requested_at: body.requested_at,
    }
    .into_command(scope.subject)
    .map_err(ApiProblem::from_kernel_error)?;

    let record = with_service(&state, move |service| {
        service.create_prompt_optimization(command)
    })
    .await?;
    Ok(ResourceData {
        item: map_runtime_execution_record(&AgentRuntimeExecutionRecordDto::from_record(&record))?,
    })
}

async fn execute_create_agent_call(
    state: AgentHttpState,
    scope: RequestScope,
    agent_id: String,
    body: AgentCallBody,
) -> ApiResult<(ResourceData<AgentCallRecordResponse>, bool)> {
    let execution_mode = body.execution_mode.clone();
    let caller_tenant_id = scope.tenant_id_u64()?;
    let caller_organization_id = scope.organization_id_u64()?;
    let command = CreateAgentCallRequestDto {
        tenant_id: scope.tenant_id,
        organization_id: scope.organization_id,
        agent_id,
        execution_id: body.execution_id,
        mode: body.mode,
        prompt: body.prompt,
        params: body.params,
        param_schema: body.param_schema,
        output: body.output.map(|output| AgentCallOutputSpecDto {
            format: output.format,
            schema: output.schema,
            root_element: output.root_element,
            strict: output.strict,
        }),
        policy: body.policy.map(|policy| AgentCallPolicyDto {
            timeout_ms: policy.timeout_ms,
        }),
        execution_mode,
        requested_at: body.requested_at,
    }
    .into_command(scope.subject.clone())
    .map_err(ApiProblem::from_kernel_error)?;
    let is_async = command.execution_mode == crate::domain::AgentCallExecutionMode::Async;

    let record = with_service(&state, move |service| service.create_agent_call(command)).await?;
    if is_async {
        spawn_queued_agent_call_execution(
            &state,
            caller_tenant_id,
            caller_organization_id,
            record.agent_id.clone(),
            record.execution_id.clone(),
            scope.subject,
        );
    }
    Ok((
        ResourceData {
            item: map_agent_call_record(&record)?,
        },
        is_async,
    ))
}

/// Fires the in-process executor for one queued structured agent call.
///
/// The call record is already durable (`queued`); this task only drives it
/// to its terminal state. Process crashes leave the record in `queued`/
/// `running`, which `recover_stale_agent_calls` reconciles.
fn spawn_queued_agent_call_execution(
    state: &AgentHttpState,
    tenant_id: u64,
    organization_id: u64,
    agent_id: String,
    execution_id: String,
    subject: sdkwork_agent_kernel::PolicySubject,
) {
    let service = Arc::clone(&state.service);
    tokio::spawn(async move {
        // The detached executor holds the same global worker permit as every
        // other synchronous service work: without it a burst of async
        // `agents.calls.create` requests floods Tokio's blocking pool and
        // starves request handling. A full gate defers the execution to the
        // outbox dispatch round's agent-call recovery (the call record stays
        // `queued`).
        let Ok(permit) = SERVICE_WORKER_LIMIT.clone().try_acquire_owned() else {
            tracing::warn!(
                execution_id = %execution_id,
                "service worker gate is full; queued agent call execution deferred to recovery"
            );
            return;
        };
        let service = Arc::clone(&service);
        let agent_id = agent_id.clone();
        let result = tokio::task::spawn_blocking(move || {
            let _permit = permit;
            service.execute_queued_agent_call(
                tenant_id,
                organization_id,
                agent_id.as_str(),
                execution_id.as_str(),
                subject,
                server_now_rfc3339(),
            )
        })
        .await;
        match result {
            Ok(Ok(_)) => {}
            Ok(Err(error)) => {
                tracing::warn!(
                    execution_id = %error.safe_message(),
                    "queued agent call execution failed; recover via recover_stale_agent_calls"
                );
            }
            Err(join_error) => {
                tracing::warn!(error = %join_error, "queued agent call executor join failed");
            }
        }
    });
}

/// Server-side RFC 3339 instant used for state-transition timestamps so
/// terminal markers never depend on client-supplied clocks.
fn server_now_rfc3339() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

fn map_agent_call_record(
    record: &AgentRuntimeExecutionRecord,
) -> Result<AgentCallRecordResponse, ApiProblem> {
    let payload: AgentCallRecordDto = serde_json::from_str(record.output_payload_json.as_str())
        .map_err(|error| {
            ApiProblem::internal(format!("agent call payload decode failed: {error}"))
        })?;
    Ok(AgentCallRecordResponse {
        execution_id: payload.execution_id,
        agent_id: payload.agent_id,
        tenant_id: payload.tenant_id,
        status: payload.status,
        output: payload.output,
        raw_text: payload.raw_text,
        agent_error: payload.agent_error,
        validation: AgentCallValidationResponse {
            valid: payload.validation.valid,
            errors: payload.validation.errors,
        },
        usage: AgentCallUsageResponse {
            duration_ms: payload.usage.duration_ms,
            attempts: payload.usage.attempts,
            runtime_mode: payload.usage.runtime_mode,
        },
        correlation: AgentCallCorrelationResponse {
            execution_id: payload.correlation.execution_id,
            agent_id: payload.correlation.agent_id,
            tenant_id: payload.correlation.tenant_id,
        },
    })
}

fn map_usage_summary(summary: &crate::usage::AgentUsageSummary) -> AgentUsageSummaryResponse {
    AgentUsageSummaryResponse {
        turn_count: summary.turn_count.min(i64::MAX as u64) as i64,
        session_count: summary.session_count.min(i64::MAX as u64) as i64,
        input_tokens: summary.input_tokens.min(i64::MAX as u64) as i64,
        output_tokens: summary.output_tokens.min(i64::MAX as u64) as i64,
        cached_tokens: summary.cached_tokens.min(i64::MAX as u64) as i64,
    }
}

/// Saturating `u64` to wire `i64` conversion shared by the usage projections.
fn usage_int64(value: u64) -> i64 {
    value.min(i64::MAX as u64) as i64
}

fn map_backend_usage_group(
    group: &crate::usage::AgentUsageGroup,
) -> BackendAgentUsageGroupResponse {
    BackendAgentUsageGroupResponse {
        key: group.key.clone(),
        label: group.label.clone(),
        turn_count: usage_int64(group.turn_count),
        session_count: usage_int64(group.session_count),
        input_tokens: usage_int64(group.input_tokens),
        output_tokens: usage_int64(group.output_tokens),
        cached_tokens: usage_int64(group.cached_tokens),
        total_tokens: usage_int64(group.total_tokens),
    }
}

fn map_backend_usage_summary(
    summary: &crate::usage::AgentUsageSummary,
) -> BackendAgentUsageSummaryResponse {
    let total_tokens = summary.input_tokens.saturating_add(summary.output_tokens);
    BackendAgentUsageSummaryResponse {
        turn_count: usage_int64(summary.turn_count),
        session_count: usage_int64(summary.session_count),
        input_tokens: usage_int64(summary.input_tokens),
        output_tokens: usage_int64(summary.output_tokens),
        cached_tokens: usage_int64(summary.cached_tokens),
        total_tokens: usage_int64(total_tokens),
        groups: summary.groups.as_ref().map(|groups| {
            groups
                .iter()
                .map(map_backend_usage_group)
                .collect::<Vec<_>>()
        }),
    }
}

fn map_backend_usage_record(
    record: &crate::usage::AgentUsageRecord,
) -> BackendAgentUsageRecordResponse {
    let user_id = usage_int64(record.owner_user_id);
    BackendAgentUsageRecordResponse {
        turn_id: record.turn_id.clone(),
        session_id: record.session_id.clone(),
        agent_id: record.agent_id.clone(),
        application_id: record.application_id().to_string(),
        user_id,
        owner_user_id: user_id,
        // Creation-time department snapshot; absent (None) for rows created
        // before the snapshot existed — the honest unattributed state.
        department_id: record.department_id.clone(),
        status: record.status.clone(),
        model_id: record.model_id.clone(),
        provider_id: record.provider_id.clone(),
        input_tokens: usage_int64(record.input_tokens),
        output_tokens: usage_int64(record.output_tokens),
        cached_tokens: usage_int64(record.cached_tokens),
        created_at: record.created_at.clone(),
        completed_at: record.completed_at.clone(),
    }
}

fn map_backend_usage_export(
    export: &crate::usage::AgentUsageExport,
) -> BackendAgentUsageExportResponse {
    BackendAgentUsageExportResponse {
        csv: export.csv.clone(),
        row_count: usage_int64(export.row_count as u64),
        truncated: export.truncated,
    }
}

fn map_usage_record(record: &crate::usage::AgentUsageRecord) -> AgentUsageRecordResponse {
    AgentUsageRecordResponse {
        turn_id: record.turn_id.clone(),
        session_id: record.session_id.clone(),
        agent_id: record.agent_id.clone(),
        owner_user_id: record.owner_user_id.min(i64::MAX as u64) as i64,
        status: record.status.clone(),
        model_id: record.model_id.clone(),
        provider_id: record.provider_id.clone(),
        input_tokens: record.input_tokens.min(i64::MAX as u64) as i64,
        output_tokens: record.output_tokens.min(i64::MAX as u64) as i64,
        cached_tokens: record.cached_tokens.min(i64::MAX as u64) as i64,
        created_at: record.created_at.clone(),
        completed_at: record.completed_at.clone(),
    }
}

fn parse_manifest(value: Value) -> Result<AgentManifest, ApiProblem> {
    let json_string = serde_json::to_string(&value)
        .map_err(|error| ApiProblem::validation(format!("manifest json encode failed: {error}")))?;
    AgentManifest::from_json(json_string.as_str()).map_err(ApiProblem::from_kernel_error)
}

fn map_agent_record(record: &AgentRecordDto) -> Result<AgentRecordResponse, ApiProblem> {
    let manifest_value = manifest_to_value(record)?;
    let default_code_task_intent = record
        .default_code_task_intent
        .as_ref()
        .map(intent_to_value);

    Ok(AgentRecordResponse {
        id: record.id.clone(),
        agent_id: record.agent_id.clone(),
        tenant_id: record.tenant_id.clone(),
        organization_id: record.organization_id.clone(),
        owner_user_id: record.owner_user_id.clone(),
        code: record.code.clone(),
        display_name: record.display_name.clone(),
        description: record.description.clone(),
        manifest: manifest_value,
        default_code_task_intent,
        management_profile: record
            .management_profile
            .as_ref()
            .map(map_agent_management_profile),
        implementation_provider_id: record.implementation_provider_id.clone(),
        implementation_kind: record.implementation_kind.clone(),
        implementation_type: record.implementation_type.clone(),
        status: record.status.clone(),
        visibility: record.visibility.clone(),
        tags: record.tags.clone(),
        allowed_role_codes: record.allowed_role_codes.clone(),
        version: record.version.clone(),
        created_at: record.created_at.clone(),
        updated_at: record.updated_at.clone(),
        deleted_at: record.deleted_at.clone(),
    })
}

fn map_agent_management_profile(
    profile: &AgentManagementProfileDto,
) -> AgentManagementProfileResponse {
    AgentManagementProfileResponse {
        author: profile.author.clone(),
        avatar: profile.avatar.clone(),
        category_id: profile.category_id.clone(),
        color: profile.color.clone(),
        cover_image: profile.cover_image.clone(),
        debug_mode: profile.debug_mode,
        execution_route: profile.execution_route.clone(),
        icon_name: profile.icon_name.clone(),
        json_mode: profile.json_mode,
        knowledge_base_ids: profile.knowledge_base_ids.clone(),
        knowledge_top_k: profile.knowledge_top_k,
        knowledge_min_score: profile.knowledge_min_score,
        memory_enabled: profile.memory_enabled,
        model: profile.model.clone(),
        skill_ids: profile.skill_ids.clone(),
        screenshots: profile.screenshots.clone(),
        suggested_prompts: profile.suggested_prompts.clone(),
        system_prompt: profile.system_prompt.clone(),
        temperature: profile.temperature,
        tool_ids: profile.tool_ids.clone(),
        agent_type: profile.agent_type.clone(),
        users: profile.users.clone(),
        voice_ids: profile.voice_ids.clone(),
        welcome_message: profile.welcome_message.clone(),
    }
}

fn map_provider_binding_record(
    record: &AgentProviderBindingRecordDto,
) -> AgentProviderBindingRecordResponse {
    AgentProviderBindingRecordResponse {
        tenant_id: record.tenant_id.clone(),
        agent_id: record.agent_id.clone(),
        binding_id: record.binding_id.clone(),
        provider_id: record.provider_id.clone(),
        implementation_kind: record.implementation_kind.clone(),
        configuration_profile_id: record.configuration_profile_id.clone(),
        capabilities: record.capabilities.clone(),
        active: record.active,
        version: record.version.clone(),
        created_at: record.created_at.clone(),
        updated_at: record.updated_at.clone(),
    }
}

fn map_runtime_execution_record(
    record: &AgentRuntimeExecutionRecordDto,
) -> Result<AgentRuntimeExecutionRecordResponse, ApiProblem> {
    Ok(AgentRuntimeExecutionRecordResponse {
        tenant_id: record.tenant_id.clone(),
        agent_id: record.agent_id.clone(),
        execution_id: record.execution_id.clone(),
        operation: record.operation.clone(),
        status: record.status.clone(),
        input_payload: json_string_to_value(record.input_payload_json.as_str(), "inputPayload")?,
        output_payload: json_string_to_value(record.output_payload_json.as_str(), "outputPayload")?,
        requested_at: record.requested_at.clone(),
        completed_at: record.completed_at.clone(),
    })
}

/// Wire manifest of a managed agent.
///
/// The response keeps the historical projection (`owner` as an object, no
/// snapshot bookkeeping keys) and adds the app-owned extension keys the
/// delivery shape depends on — `agent_kind`, `runtime`, `distribution`,
/// `category_code` and any other authored key. Dropping them would make a
/// local-execution record read back as a conversation agent without its
/// archive (`AGENTS_AGENT_KIND_AND_RUNTIME_SPEC.md` §2, §3, §6).
fn manifest_to_value(record: &AgentRecordDto) -> Result<Value, ApiProblem> {
    let mut value = crate::persistence::manifest_value_with_extension(
        &record.manifest,
        &record.manifest_extension,
        record.category_code.as_deref(),
    )
    .map_err(ApiProblem::from_kernel_error)?;
    if let Some(object) = value.as_object_mut() {
        object.remove("implementation_provider_id");
        object.remove("implementation_kind");
        if let Some(owner_name) = object.remove("owner_name") {
            let mut owner = serde_json::Map::new();
            owner.insert("name".to_string(), owner_name);
            object.insert("owner".to_string(), Value::Object(owner));
        }
    }
    Ok(value)
}

fn intent_to_value(intent: &CodeTaskIntent) -> Value {
    json!({
        "prompt": intent.prompt,
        "contextPaths": intent.context_paths,
        "constraints": intent.constraints,
    })
}

fn json_value_to_string(value: Value, field_name: &str) -> Result<String, ApiProblem> {
    serde_json::to_string(&value).map_err(|error| {
        ApiProblem::validation(format!("{field_name} json encode failed: {error}"))
    })
}

fn json_string_to_value(value: &str, field_name: &str) -> Result<Value, ApiProblem> {
    serde_json::from_str(value)
        .map_err(|error| ApiProblem::internal(format!("{field_name} json decode failed: {error}")))
}

fn kernel_event_severity(severity: sdkwork_agent_kernel::KernelEventSeverity) -> &'static str {
    match severity {
        sdkwork_agent_kernel::KernelEventSeverity::Debug => "debug",
        sdkwork_agent_kernel::KernelEventSeverity::Info => "info",
        sdkwork_agent_kernel::KernelEventSeverity::Warn => "warn",
        sdkwork_agent_kernel::KernelEventSeverity::Error => "error",
    }
}

fn validate_audit_action_filter(action: Option<&str>) -> Result<(), ApiProblem> {
    let Some(action) = action else {
        return Ok(());
    };
    if !ALLOWED_AUDIT_ACTIONS.contains(&action) {
        return Err(ApiProblem::validation(format!(
            "action must be one of {}",
            ALLOWED_AUDIT_ACTIONS.join(", ")
        )));
    }
    Ok(())
}

fn validate_audit_range(from: Option<&str>, to: Option<&str>) -> Result<(), ApiProblem> {
    let from = parse_optional_query_datetime("from", from)?;
    let to = parse_optional_query_datetime("to", to)?;
    if let (Some(from_value), Some(to_value)) = (from.as_ref(), to.as_ref()) {
        if from_value > to_value {
            return Err(ApiProblem::validation(
                "from must be less than or equal to to",
            ));
        }
    }
    Ok(())
}

fn parse_optional_query_datetime(
    field_name: &str,
    value: Option<&str>,
) -> Result<Option<OffsetDateTime>, ApiProblem> {
    parse_optional_rfc3339_datetime(value, field_name).map_err(ApiProblem::from_kernel_error)
}

fn server_requested_at() -> String {
    format_utc_seconds(OffsetDateTime::now_utc())
}

fn format_utc_seconds(value: OffsetDateTime) -> String {
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        value.year(),
        u8::from(value.month()),
        value.day(),
        value.hour(),
        value.minute(),
        value.second()
    )
}

fn env_usize(key: &str, default: usize, minimum: usize, maximum: usize) -> usize {
    std::env::var(key)
        .ok()
        .and_then(|value| value.trim().parse::<usize>().ok())
        .filter(|value| (minimum..=maximum).contains(value))
        .unwrap_or(default)
}

pub(crate) fn normalized_pagination(
    page: Option<usize>,
    page_size: Option<usize>,
) -> Result<(usize, usize), ApiProblem> {
    // Pagination parameter violations carry the INVALID_PARAMETER code
    // (40003) per PAGINATION_SPEC §3 / API_SPEC §16.2, not the generic
    // validation envelope.
    if page == Some(0) {
        return Err(ApiProblem::invalid_parameter(
            "page must be greater than or equal to 1",
        ));
    }
    if page_size == Some(0) {
        return Err(ApiProblem::invalid_parameter(
            "page_size must be greater than or equal to 1",
        ));
    }
    if let Some(size) = page_size {
        if size > MAX_PAGE_SIZE {
            return Err(ApiProblem::invalid_parameter(format!(
                "page_size must be less than or equal to {MAX_PAGE_SIZE}"
            )));
        }
    }
    if page.is_some_and(|value| value as i64 > sdkwork_utils_rust::http_api::MAX_LIST_PAGE) {
        return Err(ApiProblem::invalid_parameter(format!(
            "page must be less than or equal to {}",
            sdkwork_utils_rust::http_api::MAX_LIST_PAGE
        )));
    }

    let params = sdkwork_utils_rust::http_api::OffsetListPageParams::parse(
        page.map(|value| value as i64),
        page_size.map(|value| value as i64),
    );
    Ok((params.page as usize, params.page_size as usize))
}

fn normalized_cursor_page_size(page_size: Option<usize>) -> Result<usize, ApiProblem> {
    let page_size = page_size.unwrap_or(crate::ports::DEFAULT_PAGE_SIZE);
    if !(1..=MAX_PAGE_SIZE).contains(&page_size) {
        return Err(ApiProblem::validation(format!(
            "page_size must be between 1 and {MAX_PAGE_SIZE}",
        )));
    }
    Ok(page_size)
}

async fn execute_turn_http_response(
    state: &AgentHttpState,
    ctx: &sdkwork_web_core::WebRequestContext,
    command: CreateTurnCommand,
    stream_requested: bool,
    rich_events_requested: bool,
) -> Result<Response, ApiProblem> {
    if !stream_requested {
        let result = with_service(state, move |service| service.execute_turn(command)).await?;
        return turn_execution_http_response(ctx, &result, false, rich_events_requested);
    }

    streaming_turn_execution_http_response(state, ctx, command, rich_events_requested).await
}

#[derive(Debug)]
enum TurnHttpStreamSignal {
    Chunk(String),
    Failed(ApiProblem),
}

#[derive(Debug, PartialEq, Eq)]
struct TurnHttpStreamIdentity {
    session_id: String,
    turn_id: String,
}

struct HttpTurnExecutionStreamSink {
    service: Arc<HttpService>,
    tenant_id: u64,
    organization_id: u64,
    agent_id: String,
    requested_by: PolicySubject,
    requested_at: String,
    sender: mpsc::Sender<TurnHttpStreamSignal>,
    rich_events_requested: bool,
    /// Best-effort mirror of the turn onto subscribed realtime sockets.
    ///
    /// Absent when the command has no user identity to publish for; publishing
    /// never blocks the turn and never fails it.
    realtime: Option<Arc<RealtimeTurnPublisher>>,
    identity: OnceLock<TurnHttpStreamIdentity>,
    delta_index: AtomicUsize,
    event_sequence: AtomicUsize,
    closed: AtomicBool,
    // Streaming checkpoint (H4): accumulated deltas flushed to the turn row on
    // a size/time throttle so a crash mid-turn retains the partial reply.
    streaming_buffer: std::sync::Mutex<String>,
    streaming_last_persist: std::sync::Mutex<std::time::Instant>,
}

/// Flush the streaming checkpoint after at most this many accumulated bytes.
const TURN_STREAMING_CHECKPOINT_BYTES: usize = 8 * 1024;
/// Flush the streaming checkpoint at least this often while deltas arrive.
const TURN_STREAMING_CHECKPOINT_INTERVAL: std::time::Duration = std::time::Duration::from_secs(2);

impl HttpTurnExecutionStreamSink {
    fn new(
        service: Arc<HttpService>,
        command: &CreateTurnCommand,
        sender: mpsc::Sender<TurnHttpStreamSignal>,
        rich_events_requested: bool,
        realtime: Option<Arc<RealtimeTurnPublisher>>,
    ) -> Self {
        Self {
            service,
            tenant_id: command.tenant_id,
            organization_id: command.organization_id,
            agent_id: command.agent_id.clone(),
            requested_by: command.requested_by.clone(),
            requested_at: command.requested_at.clone(),
            sender,
            rich_events_requested,
            realtime,
            identity: OnceLock::new(),
            delta_index: AtomicUsize::new(0),
            event_sequence: AtomicUsize::new(0),
            closed: AtomicBool::new(false),
            streaming_buffer: std::sync::Mutex::new(String::new()),
            streaming_last_persist: std::sync::Mutex::new(std::time::Instant::now()),
        }
    }

    /// Publishes the terminal turn envelope to subscribed sockets.
    fn publish_completion(&self, trace_id: &str, result: &crate::application::TurnExecutionResult) {
        let (Some(publisher), Some(identity)) = (self.realtime.as_ref(), self.identity.get())
        else {
            return;
        };
        let Ok(envelope) = turn_completion_envelope(trace_id, result) else {
            return;
        };
        publisher.publish_completion(&identity.session_id, &identity.turn_id, envelope);
    }

    /// Publishes a terminal turn failure to subscribed sockets.
    fn publish_error(&self, problem: &ApiProblem) {
        let (Some(publisher), Some(identity)) = (self.realtime.as_ref(), self.identity.get())
        else {
            return;
        };
        publisher.publish_error(
            &identity.session_id,
            &identity.turn_id,
            "TURN_FAILED",
            problem.message.clone(),
            problem.is_retryable(),
        );
    }

    fn flush_streaming_checkpoint(&self) {
        let Some(identity) = self.identity.get() else {
            return;
        };
        let content = {
            let mut buffer = self.streaming_buffer.lock().expect("streaming buffer lock");
            if buffer.is_empty() {
                return;
            }
            std::mem::take(&mut *buffer)
        };
        *self
            .streaming_last_persist
            .lock()
            .expect("streaming persist lock") = std::time::Instant::now();
        if let Err(error) = self.service.checkpoint_turn_streaming_content(
            self.tenant_id,
            self.organization_id,
            &identity.turn_id,
            &content,
        ) {
            // Checkpoint failures are non-fatal for streaming: the durable
            // completion write remains authoritative. Log for observability.
            tracing::warn!(
                target: "sdkwork.agents.streaming",
                turn_id = %identity.turn_id,
                error = %error,
                "failed to checkpoint streaming content"
            );
        }
    }

    fn send_chunk(&self, chunk: Result<String, ApiProblem>) {
        match chunk {
            Ok(chunk) => {
                if self.closed.load(Ordering::Acquire) {
                    return;
                }
                if self
                    .sender
                    .blocking_send(TurnHttpStreamSignal::Chunk(chunk))
                    .is_err()
                {
                    self.closed.store(true, Ordering::Release);
                }
            }
            Err(problem) => self.fail(problem),
        }
    }

    fn fail(&self, problem: ApiProblem) {
        if self.closed.swap(true, Ordering::AcqRel) {
            return;
        }
        let _ = self
            .sender
            .blocking_send(TurnHttpStreamSignal::Failed(problem));
    }
}

impl TurnExecutionStreamSink for HttpTurnExecutionStreamSink {
    fn begin_turn(&self, session_id: &str, turn_id: &str) {
        let identity = TurnHttpStreamIdentity {
            session_id: session_id.to_string(),
            turn_id: turn_id.to_string(),
        };
        if self
            .identity
            .set(TurnHttpStreamIdentity {
                session_id: identity.session_id.clone(),
                turn_id: identity.turn_id.clone(),
            })
            .is_err()
            && self.identity.get() != Some(&identity)
        {
            self.fail(ApiProblem::internal(
                "Turn stream identity changed during execution",
            ));
        }
    }

    fn push_delta(&self, delta: &str) {
        let index = self.delta_index.fetch_add(1, Ordering::AcqRel);
        if let (Some(publisher), Some(identity)) = (self.realtime.as_ref(), self.identity.get()) {
            publisher.publish_delta(&identity.session_id, &identity.turn_id, index as u64, delta);
        }
        let mut chunk = String::new();
        let encoded = append_turn_delta_event(&mut chunk, index, delta).map(|_| chunk);
        self.send_chunk(encoded);

        // Streaming checkpoint (H4): accumulate and flush on a size/time
        // throttle so a crash mid-turn retains the partial reply.
        let mut buffer = self.streaming_buffer.lock().expect("streaming buffer lock");
        buffer.push_str(delta);
        let size_threshold_reached = buffer.len() >= TURN_STREAMING_CHECKPOINT_BYTES;
        let interval_elapsed = self
            .streaming_last_persist
            .lock()
            .expect("streaming persist lock")
            .elapsed()
            >= TURN_STREAMING_CHECKPOINT_INTERVAL;
        drop(buffer);
        if size_threshold_reached || interval_elapsed {
            self.flush_streaming_checkpoint();
        }
    }

    fn push_event(&self, event: &sdkwork_agent_kernel::KernelEvent) -> KernelResult<()> {
        let Some(identity) = self.identity.get() else {
            self.fail(ApiProblem::internal(
                "Turn stream event arrived before execution identity was established",
            ));
            return Err(KernelError::Internal {
                message: "Turn stream event arrived before execution identity was established"
                    .to_string(),
            });
        };
        if matches!(
            event.event_type.as_str(),
            "agent.policy.paused" | "agent.message.paused"
        ) {
            self.service.persist_provider_interaction_event(
                PersistProviderInteractionEventCommand {
                    tenant_id: self.tenant_id,
                    organization_id: self.organization_id,
                    path_agent_id: self.agent_id.clone(),
                    session_id: identity.session_id.clone(),
                    turn_id: identity.turn_id.clone(),
                    requested_by: self.requested_by.clone(),
                    received_at: event
                        .occurred_at
                        .clone()
                        .unwrap_or_else(|| self.requested_at.clone()),
                    event: event.clone(),
                },
            )?;
        }
        let sequence = self.event_sequence.fetch_add(1, Ordering::AcqRel);
        if let Some(publisher) = self.realtime.as_ref() {
            publisher.publish_event(sequence, &identity.session_id, &identity.turn_id, event);
        }
        if !self.rich_events_requested || self.closed.load(Ordering::Acquire) {
            return Ok(());
        }
        let encoded =
            agent_turn_runtime_event_json(sequence, event, &identity.session_id, &identity.turn_id)
                .and_then(|payload| {
                    let mut chunk = String::new();
                    append_sse_json_event(&mut chunk, "event", &payload, "turn runtime event")?;
                    Ok(chunk)
                });
        self.send_chunk(encoded);
        Ok(())
    }

    fn close(&self) {
        self.closed.store(true, Ordering::Release);
        // Flush any remaining checkpoint so the last deltas are durable even
        // if the consumer disconnects mid-turn.
        self.flush_streaming_checkpoint();
    }
}

/// Builds the realtime mirror for a turn when the command names a person.
///
/// A turn requested by a non-person subject (a system task) has no user topic to
/// publish to; the hub still serves the session/agent topics, but nothing is
/// mirrored because no human could have subscribed.
fn realtime_turn_publisher(
    state: &AgentHttpState,
    command: &CreateTurnCommand,
) -> Option<Arc<RealtimeTurnPublisher>> {
    let user_id = command.requested_by.subject_id.trim();
    if user_id.is_empty() {
        return None;
    }
    Some(Arc::new(RealtimeTurnPublisher::new(
        state.realtime.hub.clone(),
        command.tenant_id.to_string(),
        user_id.to_owned(),
        command.agent_id.clone(),
    )))
}

async fn streaming_turn_execution_http_response(
    state: &AgentHttpState,
    ctx: &sdkwork_web_core::WebRequestContext,
    command: CreateTurnCommand,
    rich_events_requested: bool,
) -> Result<Response, ApiProblem> {
    let permit = SERVICE_WORKER_LIMIT
        .clone()
        .try_acquire_owned()
        .map_err(|_| {
            crate::infrastructure::AgentMetricsRegistry::global().record_service_worker_rejection();
            ApiProblem::too_many_requests("agents service concurrency limit reached", Some(1))
        })?;
    let service = Arc::clone(&state.service);
    let trace_id = ctx.resolved_trace_id();
    let (sender, mut receiver) = mpsc::channel(TURN_STREAM_CHANNEL_CAPACITY);
    let realtime_publisher = realtime_turn_publisher(state, &command);
    let transport_sink = Arc::new(HttpTurnExecutionStreamSink::new(
        Arc::clone(&service),
        &command,
        sender.clone(),
        rich_events_requested,
        realtime_publisher,
    ));
    let execution_sink: Arc<dyn TurnExecutionStreamSink> = transport_sink.clone();
    let terminal_sender = sender.clone();
    let completion_trace_id = trace_id.clone();
    let execution = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let result = service.execute_turn_with_stream_sink(command, execution_sink);
        transport_sink.close();
        let signal = match result {
            Ok(result) => {
                transport_sink.publish_completion(&completion_trace_id, &result);
                turn_completion_sse_chunk(&completion_trace_id, &result)
                    .map(TurnHttpStreamSignal::Chunk)
                    .unwrap_or_else(TurnHttpStreamSignal::Failed)
            }
            Err(error) => {
                let problem = ApiProblem::from_kernel_error(error);
                transport_sink.publish_error(&problem);
                TurnHttpStreamSignal::Failed(problem)
            }
        };
        let _ = terminal_sender.blocking_send(signal);
    });
    tokio::spawn(async move {
        if let Err(error) = execution.await {
            let _ = sender
                .send(TurnHttpStreamSignal::Failed(ApiProblem::internal(format!(
                    "agents service worker failed: {error}"
                ))))
                .await;
        }
    });

    let first = receiver.recv().await.ok_or_else(|| {
        ApiProblem::internal("Turn stream closed before the first event or error")
    })?;
    let first = match first {
        TurnHttpStreamSignal::Failed(problem) => return Err(problem),
        chunk @ TurnHttpStreamSignal::Chunk(_) => chunk,
    };

    // Heartbeat: long inference silences must not look like a dead stream to
    // intermediate proxies. A comment line every 15 seconds is the standard
    // SSE keep-alive and is ignored by event parsers. The stream ends when
    // the receiver closes (terminal completion or disconnect) — the
    // heartbeat must never keep the response open.
    let mut heartbeat = tokio::time::interval(std::time::Duration::from_secs(15));
    heartbeat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let first_bytes = match first {
        TurnHttpStreamSignal::Chunk(chunk) => Ok::<Bytes, std::io::Error>(Bytes::from(chunk)),
        TurnHttpStreamSignal::Failed(problem) => Err(std::io::Error::other(problem.message)),
    };
    let body_stream = tokio_stream::iter([first_bytes]).chain(futures_util::stream::unfold(
        (receiver, heartbeat),
        |(mut receiver, mut heartbeat)| async move {
            tokio::select! {
                signal = receiver.recv() => {
                    match signal {
                        Some(TurnHttpStreamSignal::Chunk(chunk)) => Some((
                            Ok::<Bytes, std::io::Error>(Bytes::from(chunk)),
                            (receiver, heartbeat),
                        )),
                        Some(TurnHttpStreamSignal::Failed(problem)) => Some((
                            Ok::<Bytes, std::io::Error>(Bytes::from(
                                turn_stream_failure_chunk(&problem),
                            )),
                            (receiver, heartbeat),
                        )),
                        None => None,
                    }
                }
                _ = heartbeat.tick() => Some((
                    Ok::<Bytes, std::io::Error>(Bytes::from_static(b": keep-alive

")),
                    (receiver, heartbeat),
                )),
            }
        },
    ));
    let mut response = Response::builder()
        .status(StatusCode::OK)
        .header(CONTENT_TYPE, "text/event-stream")
        .body(Body::from_stream(body_stream))
        .map_err(|error| ApiProblem::internal(format!("failed to build SSE response: {error}")))?;
    if let Ok(value) = HeaderValue::from_str(&trace_id) {
        response
            .headers_mut()
            .insert(HeaderName::from_static("x-sdkwork-trace-id"), value);
    }
    Ok(response)
}

fn turn_completion_envelope(
    trace_id: &str,
    result: &crate::application::TurnExecutionResult,
) -> Result<Value, ApiProblem> {
    let execution =
        AgentTurnExecutionDto::from_result(result).map_err(ApiProblem::from_kernel_error)?;
    let envelope = sdkwork_utils_rust::SdkWorkApiResponse::success(
        ResourceData { item: execution },
        trace_id.to_string(),
    );
    Ok(json!({
        "eventType": "completion",
        "response": envelope,
    }))
}

fn turn_completion_sse_chunk(
    trace_id: &str,
    result: &crate::application::TurnExecutionResult,
) -> Result<String, ApiProblem> {
    let payload = turn_completion_envelope(trace_id, result)?;
    let mut chunk = String::new();
    append_sse_json_event(&mut chunk, "completion", &payload, "turn completion")?;
    Ok(chunk)
}

/// Mid-stream terminal failure chunk: a structured `error` SSE event in the
/// same wire shape as every other stream event, carrying the full problem
/// body (status, numeric code, i18nKey, machine action). Clients classify it
/// exactly like a non-stream problem response — a funding shortfall lights
/// the recharge affordance even when deltas already flowed.
fn turn_stream_failure_chunk(problem: &ApiProblem) -> String {
    let mut chunk = String::new();
    let payload = problem.stream_error_frame();
    if append_sse_json_event(&mut chunk, "error", &payload, "turn stream failure").is_err() {
        // Serializing an in-memory JSON value cannot fail; keep a minimal
        // terminal frame anyway so the client never sees a bare hangup.
        return "data: {\"eventType\":\"error\"}

"
        .to_string();
    }
    chunk
}

/// Build the durable turn execution response.
/// Non-streaming returns `200 OK` with the SDKWork response envelope.
/// Streaming returns ordered delta events followed by a completion envelope.
fn turn_execution_http_response(
    ctx: &sdkwork_web_core::WebRequestContext,
    result: &crate::application::TurnExecutionResult,
    stream_requested: bool,
    rich_events_requested: bool,
) -> Result<Response, ApiProblem> {
    let execution =
        AgentTurnExecutionDto::from_result(result).map_err(ApiProblem::from_kernel_error)?;
    let trace_id = ctx.resolved_trace_id();

    if stream_requested {
        let mut body = String::new();
        if rich_events_requested {
            append_rich_turn_events(&mut body, result)?;
        } else {
            for (index, delta) in result.stream_deltas.iter().enumerate() {
                append_turn_delta_event(&mut body, index, delta)?;
            }
        }
        body.push_str(&turn_completion_sse_chunk(&trace_id, result)?);
        let mut response = Response::builder()
            .status(StatusCode::OK)
            .header(CONTENT_TYPE, "text/event-stream")
            .body(Body::from(body))
            .map_err(|error| {
                ApiProblem::internal(format!("failed to build SSE response: {error}"))
            })?;
        if let Ok(value) = HeaderValue::from_str(&trace_id) {
            response
                .headers_mut()
                .insert(HeaderName::from_static("x-sdkwork-trace-id"), value);
        }
        return Ok(response);
    }

    success_json(ctx, ResourceData { item: execution })
}

const TURN_EVENT_PROTOCOL_KERNEL_V1: &str = "kernel-v1";

fn resolve_rich_turn_event_protocol(
    stream_requested: bool,
    event_protocol: Option<&str>,
) -> Result<bool, ApiProblem> {
    let Some(event_protocol) = event_protocol
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return Ok(false);
    };
    if !stream_requested {
        return Err(ApiProblem::validation(
            "event_protocol requires stream=true",
        ));
    }
    if event_protocol != TURN_EVENT_PROTOCOL_KERNEL_V1 {
        return Err(ApiProblem::validation(format!(
            "event_protocol must be {TURN_EVENT_PROTOCOL_KERNEL_V1}",
        )));
    }
    Ok(true)
}

fn append_rich_turn_events(
    body: &mut String,
    result: &crate::application::TurnExecutionResult,
) -> Result<(), ApiProblem> {
    let mut delta_index = 0usize;
    let mut agent_message_text_by_item = HashMap::new();
    for (event_index, event) in result.stream_events.iter().enumerate() {
        let payload = agent_turn_runtime_event_json(
            event_index,
            event,
            &result.session.session_id,
            &result.turn.turn_id,
        )?;
        append_sse_json_event(body, "event", &payload, "turn runtime event")?;
        if let Some(expected_delta) =
            kernel_event_agent_message_delta(event, &mut agent_message_text_by_item)
        {
            if let Some(delta) = result
                .stream_deltas
                .get(delta_index)
                .filter(|delta| delta.as_str() == expected_delta)
            {
                append_turn_delta_event(body, delta_index, delta)?;
                delta_index += 1;
            }
        }
    }
    for (index, delta) in result.stream_deltas.iter().enumerate().skip(delta_index) {
        append_turn_delta_event(body, index, delta)?;
    }
    Ok(())
}

fn append_turn_delta_event(body: &mut String, index: usize, delta: &str) -> Result<(), ApiProblem> {
    append_sse_json_event(
        body,
        "delta",
        &json!({
            "eventType": "delta",
            "index": index,
            "delta": delta,
        }),
        "turn delta",
    )
}

fn append_sse_json_event(
    body: &mut String,
    event_name: &str,
    value: &Value,
    description: &str,
) -> Result<(), ApiProblem> {
    let payload = serde_json::to_string(value).map_err(|error| {
        ApiProblem::internal(format!("failed to encode {description}: {error}"))
    })?;
    body.push_str("event: ");
    body.push_str(event_name);
    body.push('\n');
    body.push_str("data: ");
    body.push_str(&payload);
    body.push_str("\n\n");
    Ok(())
}

fn kernel_event_agent_message_delta(
    event: &sdkwork_agent_kernel::KernelEvent,
    text_by_item: &mut HashMap<String, String>,
) -> Option<String> {
    if !matches!(
        event.event_type.as_str(),
        "agent.message.started" | "agent.message.updated" | "agent.message.completed"
    ) {
        return None;
    }
    let payload = serde_json::from_str::<Value>(&event.payload).ok()?;
    let item = payload.get("item")?;
    if item.get("type")?.as_str()? != "agent_message" {
        return None;
    }
    let item_id = item.get("id")?.as_str()?.to_string();
    let current = item.get("text")?.as_str()?.to_string();
    let previous = text_by_item
        .insert(item_id, current.clone())
        .unwrap_or_default();
    if event.event_type == "agent.message.started"
        || !current.starts_with(&previous)
        || current.len() == previous.len()
    {
        return None;
    }
    Some(current[previous.len()..].to_string())
}

fn agent_turn_runtime_event_json(
    sequence: usize,
    event: &sdkwork_agent_kernel::KernelEvent,
    session_id: &str,
    turn_id: &str,
) -> Result<Value, ApiProblem> {
    let event = kernel_v1_event_inner(sequence, event, session_id, turn_id)
        .map_err(ApiProblem::internal)?;
    Ok(json!({
        "eventType": "event",
        "event": event,
    }))
}

/// Builds the `kernel-v1` event inner object shared by the SSE stream and the
/// realtime `event` frame.
///
/// A `Secret` or `Regulated` payload is replaced by `{"redacted": true}` before
/// it is encoded, so no transport (SSE or WebSocket) can publish a payload the
/// redaction classification says must not leave the process.
pub(crate) fn kernel_v1_event_inner(
    sequence: usize,
    event: &sdkwork_agent_kernel::KernelEvent,
    session_id: &str,
    turn_id: &str,
) -> Result<Value, String> {
    let payload = match event.redaction_classification {
        sdkwork_agent_kernel::KernelEventRedaction::Secret
        | sdkwork_agent_kernel::KernelEventRedaction::Regulated => json!({ "redacted": true }),
        _ => serde_json::from_str(&event.payload)
            .map_err(|error| format!("turn runtime event payload is invalid JSON: {error}"))?,
    };
    let provider_session_id = payload
        .get("providerSessionId")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        // Compatibility for provider events emitted before the normalized
        // payload adopted providerSessionId. event.session_id is canonical.
        .or_else(|| {
            payload
                .get("threadId")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
        });
    let trace_context = event.trace_context.as_ref().map(|trace| {
        json!({
            "traceId": trace.trace_id,
            "spanId": trace.span_id,
            "parentSpanId": trace.parent_span_id,
        })
    });
    Ok(json!({
        "eventId": event.event_id,
        "type": event.event_type,
        "version": event.event_version,
        "sequence": sequence,
        "occurredAt": event.occurred_at,
        "source": kernel_event_source(event.source),
        "severity": kernel_event_severity(event.severity),
        "sessionId": session_id,
        "turnId": turn_id,
        "providerSessionId": provider_session_id,
        "taskId": event.task_id,
        "runId": event.run_id,
        "itemId": event.step_id,
        "traceContext": trace_context,
        "correlationId": event.correlation_id,
        "causationId": event.causation_id,
        "redactionClassification": kernel_event_redaction(event.redaction_classification),
        "payloadSchema": event.payload_schema,
        "payload": payload,
        "replay": event.replay,
    }))
}

fn kernel_event_source(source: sdkwork_agent_kernel::KernelEventSource) -> &'static str {
    match source {
        sdkwork_agent_kernel::KernelEventSource::Runtime => "runtime",
        sdkwork_agent_kernel::KernelEventSource::Manifest => "manifest",
        sdkwork_agent_kernel::KernelEventSource::Provider => "provider",
        sdkwork_agent_kernel::KernelEventSource::Model => "model",
        sdkwork_agent_kernel::KernelEventSource::Tool => "tool",
        sdkwork_agent_kernel::KernelEventSource::Context => "context",
        sdkwork_agent_kernel::KernelEventSource::Memory => "memory",
        sdkwork_agent_kernel::KernelEventSource::Policy => "policy",
        sdkwork_agent_kernel::KernelEventSource::Host => "host",
        sdkwork_agent_kernel::KernelEventSource::ProtocolAdapter => "protocol_adapter",
        sdkwork_agent_kernel::KernelEventSource::KernelUi => "kernel_ui",
        sdkwork_agent_kernel::KernelEventSource::CodeKernel => "code_kernel",
        sdkwork_agent_kernel::KernelEventSource::Telemetry => "telemetry",
        sdkwork_agent_kernel::KernelEventSource::Unknown => "unknown",
    }
}

fn kernel_event_redaction(redaction: sdkwork_agent_kernel::KernelEventRedaction) -> &'static str {
    match redaction {
        sdkwork_agent_kernel::KernelEventRedaction::Public => "public",
        sdkwork_agent_kernel::KernelEventRedaction::Internal => "internal",
        sdkwork_agent_kernel::KernelEventRedaction::TenantSensitive => "tenant_sensitive",
        sdkwork_agent_kernel::KernelEventRedaction::PersonalData => "personal_data",
        sdkwork_agent_kernel::KernelEventRedaction::Secret => "secret",
        sdkwork_agent_kernel::KernelEventRedaction::Regulated => "regulated",
        sdkwork_agent_kernel::KernelEventRedaction::Unknown => "unknown",
    }
}

fn total_pages(total_items: usize, page_size: usize) -> usize {
    if total_items == 0 {
        0
    } else {
        total_items.div_ceil(page_size)
    }
}

/// Extracts the `Access-Token` header from the request for dual-token
/// cloudrouter routing (API_SPEC §819/§824). Returns `None` when the header is
/// absent; the value is never persisted.
pub(crate) fn extract_access_token(headers: &HeaderMap) -> Option<String> {
    let token = headers
        .get("Access-Token")
        .or_else(|| headers.get("access-token"))?
        .to_str()
        .ok()?
        .trim();
    (!token.is_empty()).then(|| token.to_string())
}

/// Extracts the raw `Authorization: Bearer <token>` credential from request
/// headers for transient cloudrouter account-pool routing. Returns `None` when
/// the header is absent or does not use the Bearer scheme; the value is never
/// persisted.
pub(crate) fn extract_bearer_auth_token(headers: &HeaderMap) -> Option<String> {
    let value = headers
        .get(axum::http::header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .trim();
    // The auth scheme is case-insensitive (RFC 9110 §11.1), and deployments
    // behind a gateway/proxy have shown up sending `BEARER`. Matching only the
    // two lowercase forms silently dropped the caller's identity, which turned a
    // user-scoped turn into a caller-less one (deployment-key billing).
    let (scheme, token) = value.split_once(char::is_whitespace)?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let token = token.trim();
    (!token.is_empty()).then(|| token.to_string())
}

/// Validates a client-supplied execution-route override, preserving `None`
/// (fall through to the deployment default) and failing closed on unknown
/// codes so a typo can never silently change execution placement.
pub(crate) fn validate_execution_route_override(
    execution_route: Option<String>,
) -> Result<Option<String>, ApiProblem> {
    match execution_route.as_deref() {
        None | Some("") => Ok(None),
        Some(code) => {
            if sdkwork_agents_runtime_facade::AgentConversationExecutionRoute::parse(Some(code))
                .is_some()
            {
                Ok(Some(code.to_string()))
            } else {
                Err(ApiProblem::validation(
                    "invalid executionRoute: must be one of in_process, sandbox",
                ))
            }
        }
    }
}

fn offset_page_info(page: usize, page_size: usize, total_count: u64, has_more: bool) -> PageInfo {
    let params = sdkwork_utils_rust::http_api::OffsetListPageParams {
        page: page as i64,
        page_size: page_size as i64,
        offset: ((page as i64) - 1) * (page_size as i64),
    };
    let mut info = sdkwork_utils_rust::http_api::offset_list_page_info(total_count as i64, params);
    info.has_more = Some(has_more);
    info
}

#[cfg(test)]
mod tests {
    use super::testing::test_web_context;
    use super::*;
    use crate::infrastructure::{
        IamGatedPolicyProvider, InMemoryAgentAuditSink, InMemoryAgentRepository,
    };
    use axum::body::{to_bytes, Body};
    use axum::http::{Request, StatusCode};
    use axum::Extension;
    use tower::ServiceExt;

    /// The auth scheme is case-insensitive (RFC 9110 §11.1). Dropping a
    /// `BEARER` credential turned a user-scoped turn into a caller-less one,
    /// which ran it under the deployment key instead of the logged-in user.
    #[test]
    fn bearer_scheme_is_case_insensitive_and_never_yields_an_empty_token() {
        let mut headers = HeaderMap::new();
        for (value, expected) in [
            ("Bearer tok", Some("tok")),
            ("bearer tok", Some("tok")),
            ("BEARER tok", Some("tok")),
            ("Bearer   tok  ", Some("tok")),
            ("Bearer ", None),
            ("Bearer    ", None),
            ("Basic tok", None),
            ("tok", None),
            ("", None),
        ] {
            headers.insert(axum::http::header::AUTHORIZATION, value.parse().unwrap());
            assert_eq!(
                extract_bearer_auth_token(&headers).as_deref(),
                expected,
                "Authorization: {value:?}"
            );
        }
        assert_eq!(extract_bearer_auth_token(&HeaderMap::new()), None);
    }

    /// The HTTP turn stream mirrors its deltas and `kernel-v1` events onto the
    /// realtime hub, so a socket subscribed to the session sees the same turn
    /// the SSE caller sees. This is the sink half of the publish path; the
    /// hub→socket half is covered by the live WebSocket contract test.
    #[test]
    fn a_streaming_turn_publishes_deltas_and_events_to_the_realtime_hub() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            IamGatedPolicyProvider::new("policy.agents.realtime.mirror"),
        );
        let hub = state.realtime_hub().clone();
        let mut subscriber = hub.register(crate::realtime::ConnectionIdentity::user(
            "100001",
            "100",
            "instance.test",
            crate::realtime::RealtimeSurface::Browser,
        ));
        subscriber.subscribe(
            &[
                "session:session.1".to_owned(),
                "agent:agent.1".to_owned(),
                "user:100".to_owned(),
            ],
            None,
        );

        let command = CreateTurnCommand {
            tenant_id: 100_001,
            organization_id: 0,
            agent_id: "agent.1".to_owned(),
            session_id: "session.1".to_owned(),
            turn_id: None,
            content: "hello".to_owned(),
            content_type: "text/plain".to_owned(),
            turn_mode: crate::agent_turn::AgentTurnMode::Interactive,
            runtime_binding_id: None,
            requested_model_id: None,
            access_mode_id: None,
            idempotency_key: "idempotency.realtime.1".to_owned(),
            payload_hash: "payload-hash".to_owned(),
            client_request_id: None,
            drive_refs: Vec::new(),
            owner_scope: None,
            requested_by: PolicySubject::new("100", "100001"),
            requested_at: "2026-01-01T00:00:00Z".to_owned(),
            prefer_stream: true,
            system_prompt: None,
            auth_token: None,
            access_token: None,
            wire_protocol: None,
            execution_route: None,
        };

        let publisher = realtime_turn_publisher(&state, &command)
            .expect("a person-scoped turn is mirrored onto the hub");
        let (sender, _receiver) = mpsc::channel(4);
        let sink = HttpTurnExecutionStreamSink::new(
            Arc::clone(&state.service),
            &command,
            sender,
            false,
            Some(publisher),
        );
        sink.begin_turn("session.1", "turn.1");
        sink.push_delta("hello");
        let mut event = sdkwork_agent_kernel::KernelEvent::new(
            "event.realtime.1",
            "agent.message.updated",
            sdkwork_agent_kernel::KernelEventSeverity::Info,
            "{\"item\":{\"type\":\"agent_message\",\"id\":\"item.1\",\"text\":\"hello\"}}",
        );
        event.source = sdkwork_agent_kernel::KernelEventSource::Model;
        sink.push_event(&event).expect("the event must be accepted");

        let frames: Vec<crate::realtime::ServerFrame> =
            std::iter::from_fn(|| subscriber.frames.try_recv().ok()).collect();
        assert!(
            frames
                .iter()
                .any(|frame| matches!(frame, crate::realtime::ServerFrame::Delta { delta, .. } if delta == "hello")),
            "the delta must reach a subscribed socket"
        );
        assert!(
            frames
                .iter()
                .any(|frame| matches!(frame, crate::realtime::ServerFrame::Event { .. })),
            "the kernel event must reach a subscribed socket"
        );
    }

    /// Serializes model configuration tests: applying a configuration now
    /// materializes into the real CLI-native config files (codex config.toml,
    /// claude settings.json, ...), which parallel tests would corrupt with
    /// concurrent writes.
    static MODEL_CONFIGURATION_TEST_LOCK: std::sync::OnceLock<std::sync::Mutex<()>> =
        std::sync::OnceLock::new();

    fn model_configuration_test_guard() -> std::sync::MutexGuard<'static, ()> {
        MODEL_CONFIGURATION_TEST_LOCK
            .get_or_init(|| std::sync::Mutex::new(()))
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }

    /// The projection is tri-state so an unrelated update never erases a
    /// category the console set: no profile → untouched, profile without a
    /// category → cleared, profile with one → set.
    #[test]
    fn management_profile_category_projection_is_tri_state() {
        assert_eq!(management_profile_category_projection(None), None);

        let mut profile = AgentManagementProfileBody::default();
        assert_eq!(
            management_profile_category_projection(Some(&profile)),
            Some(None)
        );

        profile.category_id = Some("   ".to_string());
        assert_eq!(
            management_profile_category_projection(Some(&profile)),
            Some(None)
        );

        profile.category_id = Some(" engineering ".to_string());
        assert_eq!(
            management_profile_category_projection(Some(&profile)),
            Some(Some("engineering".to_string()))
        );
    }

    #[test]
    fn management_profile_blank_optional_strings_normalize_to_absent() {
        let profile = AgentManagementProfileBody {
            author: Some("   ".to_string()),
            avatar: Some(String::new()),
            category_id: Some(" expert-design ".to_string()),
            color: Some("".to_string()),
            cover_image: Some("  ".to_string()),
            execution_route: Some("".to_string()),
            icon_name: Some("".to_string()),
            model: Some("".to_string()),
            system_prompt: Some("   ".to_string()),
            agent_type: Some("".to_string()),
            users: Some(" ".to_string()),
            welcome_message: Some("\n".to_string()),
            knowledge_base_ids: Some(vec![
                "".to_string(),
                " knowledge.base.product ".to_string(),
                "   ".to_string(),
            ]),
            skill_ids: Some(vec!["".to_string()]),
            suggested_prompts: Some(vec!["  ".to_string(), " Ask me ".to_string()]),
            tool_ids: Some(vec!["".to_string()]),
            voice_ids: Some(vec!["   ".to_string()]),
            screenshots: Some(vec![" ".to_string()]),
            ..AgentManagementProfileBody::default()
        };

        let dto = profile
            .into_validated_dto()
            .expect("blank optional fields should be treated as absent");
        assert_eq!(dto.author, None);
        assert_eq!(dto.avatar, None);
        assert_eq!(dto.category_id.as_deref(), Some("expert-design"));
        assert_eq!(dto.color, None);
        assert_eq!(dto.cover_image, None);
        assert_eq!(dto.execution_route, None);
        assert_eq!(dto.icon_name, None);
        assert_eq!(dto.model, None);
        assert_eq!(dto.system_prompt, None);
        assert_eq!(dto.agent_type, None);
        assert_eq!(dto.users, None);
        assert_eq!(dto.welcome_message, None);
        assert_eq!(dto.knowledge_base_ids, vec!["knowledge.base.product"]);
        assert!(dto.skill_ids.is_empty());
        assert_eq!(dto.suggested_prompts, vec!["Ask me"]);
        assert!(dto.tool_ids.is_empty());
        assert!(dto.voice_ids.is_empty());
        assert!(dto.screenshots.is_empty());
    }

    /// The marketplace is the public storefront: it lists only public agents
    /// that are actually published, while the owner still sees their drafts
    /// through the owner-scoped list.
    #[tokio::test]
    async fn marketplace_list_publishes_only_active_agents() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);

        let mut versions = std::collections::HashMap::new();
        for (agent_id, code) in [
            ("agent.market.live", "live"),
            ("agent.market.draft", "draft"),
        ] {
            let body = json!({
                "agentId": agent_id,
                "code": code,
                "displayName": code,
                "description": "marketplace fixture",
                "manifest": test_manifest(),
                "visibility": "public",
                "requestedAt": "2026-06-01T00:00:00Z"
            });
            let request = Request::builder()
                .method("POST")
                .uri("/backend/v3/api/ai/agents")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string()))
                .expect("create request should be built");
            let response = app
                .clone()
                .oneshot(request)
                .await
                .expect("create request should succeed");
            assert_eq!(response.status(), StatusCode::CREATED);
            let bytes = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("create body should read");
            let created: Value =
                serde_json::from_slice(&bytes).expect("create body should be json");
            versions.insert(
                agent_id,
                created["data"]["item"]["version"]
                    .as_str()
                    .expect("create response carries the version")
                    .to_string(),
            );
        }

        // Publish the first agent; the second stays a draft.
        let status_body = json!({
            "targetStatus": "active",
            "expectedVersion": versions["agent.market.live"],
            "requestedAt": "2026-06-01T00:01:00Z"
        });
        let request = Request::builder()
            .method("POST")
            .uri("/backend/v3/api/ai/agents/agent.market.live/status")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(status_body.to_string()))
            .expect("status request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("status request should succeed");
        assert_eq!(response.status(), StatusCode::OK);

        let request = Request::builder()
            .method("GET")
            .uri("/app/v3/api/ai/agents?scope=market")
            .body(Body::empty())
            .expect("marketplace list request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("marketplace list request should succeed");
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("marketplace list body should read");
        let body: Value = serde_json::from_slice(&bytes).expect("marketplace list should be json");
        let items = body["data"]["items"]
            .as_array()
            .expect("marketplace list carries items");
        assert_eq!(
            items.len(),
            1,
            "a draft public agent must stay out of the marketplace: {body}"
        );
        assert_eq!(items[0]["agentId"], "agent.market.live");

        // The owner-scoped list still shows both.
        let request = Request::builder()
            .method("GET")
            .uri("/app/v3/api/ai/agents")
            .body(Body::empty())
            .expect("owner list request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("owner list request should succeed");
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("owner list body should read");
        let body: Value = serde_json::from_slice(&bytes).expect("owner list should be json");
        assert_eq!(
            body["data"]["items"]
                .as_array()
                .expect("owner list carries items")
                .len(),
            2,
            "the owner must still see their drafts: {body}"
        );
    }

    /// The application surface must not expose another user's `private` agent
    /// by key; the owner and the tenant-wide `organization` visibility still
    /// read normally.
    #[tokio::test]
    async fn app_retrieve_hides_another_users_private_agent() {
        fn context_for(owner: &str) -> AgentRequestContext {
            AgentRequestContext::new("100001", owner)
                .with_organization_id("0")
                .with_subject_id(owner)
                .with_roles(["ai.agents.manage"])
                .with_trace_id("trace-test-fixed")
                .with_request_id("req-test-fixed")
        }

        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let owner_router = build_test_router_with_context(state.clone(), context_for("100"));
        let other_router = build_test_router_with_context(state, context_for("101"));

        for (agent_id, visibility) in [
            ("agent.scope.private", "private"),
            ("agent.scope.organization", "organization"),
        ] {
            let body = json!({
                "agentId": agent_id,
                "code": agent_id,
                "displayName": agent_id,
                "description": "visibility fixture",
                "manifest": test_manifest(),
                "visibility": visibility,
                "requestedAt": "2026-06-01T00:00:00Z"
            });
            let request = Request::builder()
                .method("POST")
                .uri("/app/v3/api/ai/agents")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string()))
                .expect("create request should be built");
            let response = owner_router
                .clone()
                .oneshot(request)
                .await
                .expect("create request should succeed");
            assert_eq!(response.status(), StatusCode::CREATED);
        }

        async fn retrieve(router: axum::Router, agent_id: &str) -> StatusCode {
            let request = Request::builder()
                .method("GET")
                .uri(format!("/app/v3/api/ai/agents/{agent_id}"))
                .body(Body::empty())
                .expect("retrieve request should be built");
            router
                .oneshot(request)
                .await
                .expect("retrieve request should succeed")
                .status()
        }

        // The owner reads both records.
        assert_eq!(
            retrieve(owner_router.clone(), "agent.scope.private").await,
            StatusCode::OK
        );
        // Another user is told the private record does not exist.
        assert_eq!(
            retrieve(other_router.clone(), "agent.scope.private").await,
            StatusCode::NOT_FOUND
        );
        // Organization visibility at the tenant-level scope (org 0) stays
        // readable for other users of the same tenant.
        assert_eq!(
            retrieve(other_router, "agent.scope.organization").await,
            StatusCode::OK
        );
    }

    /// The visibility decision matrix: `private` is owner-only,
    /// `organization` is same-organization, and `tenant` / `public` are readable
    /// by any caller of the tenant.
    #[test]
    fn app_caller_may_read_agent_applies_visibility_matrix() {
        fn visibility_record(
            visibility: crate::domain::AgentVisibility,
            owner_user_id: u64,
            organization_id: u64,
        ) -> crate::domain::AgentBusinessRecord {
            crate::domain::AgentBusinessRecord {
                id: 1,
                agent_id: "agent.scope.private".to_string(),
                tenant_id: 100001,
                organization_id,
                owner_user_id,
                code: "agent.scope.private".to_string(),
                display_name: "visibility".to_string(),
                description: None,
                manifest: parse_manifest(test_manifest()).expect("test manifest should parse"),
                manifest_extension: crate::domain::AgentManifestExtension::new(),
                category_code: None,
                default_code_task_intent: None,
                implementation_provider_id: None,
                implementation_kind: None,
                implementation_type: crate::domain::AgentImplementationType::default(),
                status: crate::domain::AgentBusinessStatus::Active,
                visibility,
                tags: Vec::new(),
                allowed_role_codes: Vec::new(),
                version: 1,
                created_at: "2026-06-01T00:00:00Z".to_string(),
                updated_at: "2026-06-01T00:00:00Z".to_string(),
                deleted_at: None,
            }
        }

        fn scope_for(owner_user_id: &str, organization_id: &str) -> RequestScope {
            RequestScope::from_context(
                AgentRequestContext::new("100001", owner_user_id)
                    .with_organization_id(organization_id)
                    .with_subject_id(owner_user_id)
                    .with_roles(["ai.agents.manage"]),
            )
        }

        use crate::domain::AgentVisibility;

        let owner = scope_for("100", "0");
        let same_org_user = scope_for("101", "0");
        let other_org_user = scope_for("101", "42");

        let private = visibility_record(AgentVisibility::Private, 100, 0);
        assert!(app_caller_may_read_agent(&private, &owner));
        assert!(!app_caller_may_read_agent(&private, &same_org_user));

        let organization = visibility_record(AgentVisibility::Organization, 100, 0);
        assert!(app_caller_may_read_agent(&organization, &owner));
        assert!(app_caller_may_read_agent(&organization, &same_org_user));
        assert!(!app_caller_may_read_agent(&organization, &other_org_user));

        let tenant = visibility_record(AgentVisibility::Tenant, 100, 7);
        assert!(app_caller_may_read_agent(&tenant, &other_org_user));

        let public = visibility_record(AgentVisibility::Public, 100, 7);
        assert!(app_caller_may_read_agent(&public, &other_org_user));
    }

    /// Every `{agentId}`-keyed application read must apply the retrieve gate,
    /// not only `GET /app/v3/api/ai/agents/{agentId}`: a guessed id must not
    /// expose a private agent's versions, calls, bindings, slots, toolkit or
    /// tasks to another user, while the backend administration surface keeps
    /// reading every record.
    #[tokio::test]
    async fn app_agent_scoped_reads_hide_another_users_private_agent() {
        fn context_for(owner: &str) -> AgentRequestContext {
            AgentRequestContext::new("100001", owner)
                .with_organization_id("0")
                .with_subject_id(owner)
                .with_roles(["ai.agents.manage"])
                .with_trace_id("trace-test-fixed")
                .with_request_id("req-test-fixed")
        }

        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let owner_router = build_test_router_with_context(state.clone(), context_for("100"));
        let other_router = build_test_router_with_context(state, context_for("101"));

        for (agent_id, visibility) in [
            ("agent.scope.private", "private"),
            ("agent.scope.organization", "organization"),
        ] {
            let body = json!({
                "agentId": agent_id,
                "code": agent_id,
                "displayName": agent_id,
                "description": "visibility fixture",
                "manifest": test_manifest(),
                "visibility": visibility,
                "requestedAt": "2026-06-01T00:00:00Z"
            });
            let request = Request::builder()
                .method("POST")
                .uri("/app/v3/api/ai/agents")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string()))
                .expect("create request should be built");
            let response = owner_router
                .clone()
                .oneshot(request)
                .await
                .expect("create request should succeed");
            assert_eq!(response.status(), StatusCode::CREATED);
        }

        async fn get(router: axum::Router, uri: String) -> (StatusCode, String) {
            let request = Request::builder()
                .method("GET")
                .uri(uri)
                .body(Body::empty())
                .expect("get request should be built");
            let response = router
                .oneshot(request)
                .await
                .expect("get request should succeed");
            let status = response.status();
            let bytes = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("get body should read");
            (status, String::from_utf8_lossy(&bytes).to_string())
        }
        // Every app read under the private agent's id is owner-only.
        for suffix in [
            "",
            "/versions",
            "/calls",
            "/provider_bindings",
            "/composition_slots",
            "/tasks",
            "/toolkit",
        ] {
            let uri = format!("/app/v3/api/ai/agents/agent.scope.private{suffix}");
            let (status, body) = get(owner_router.clone(), uri.clone()).await;
            assert_eq!(status, StatusCode::OK, "the owner must read {uri}: {body}");
            let (status, body) = get(other_router.clone(), uri.clone()).await;
            assert_eq!(
                status,
                StatusCode::NOT_FOUND,
                "another user must not read {uri}: {body}"
            );
        }

        // A second user may read the shared organization-scope agent.
        let (status, body) = get(
            other_router.clone(),
            "/app/v3/api/ai/agents/agent.scope.organization/versions".to_string(),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::OK,
            "organization agent versions: {body}"
        );

        // The same gate applies to a stored version record read by id.
        let version_body = json!({ "versionId": "version.private.1" });
        let request = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents/agent.scope.private/versions")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(version_body.to_string()))
            .expect("version create request should be built");
        let response = owner_router
            .clone()
            .oneshot(request)
            .await
            .expect("version create request should succeed");
        assert_eq!(response.status(), StatusCode::OK);
        let (status, body) = get(
            owner_router.clone(),
            "/app/v3/api/ai/agents/agent.scope.private/versions/version.private.1".to_string(),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "owner version read: {body}");
        let (status, body) = get(
            other_router.clone(),
            "/app/v3/api/ai/agents/agent.scope.private/versions/version.private.1".to_string(),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "other version read: {body}");

        // The backend administration surface is not gated.
        let (status, body) = get(
            other_router.clone(),
            "/backend/v3/api/ai/agents/agent.scope.private".to_string(),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "backend retrieve: {body}");
        let (status, body) = get(
            other_router,
            "/backend/v3/api/ai/agents/agent.scope.private/tasks".to_string(),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "backend tasks: {body}");
    }

    /// The built-in chat agent is canonical and unique per tenant, so every
    /// member shares one record. Clients used to create it with `private`
    /// visibility, which made their own read succeed but everybody else's
    /// retrieve answer 404 (and their fallback create answer 409). The create
    /// boundary must normalize it to tenant visibility.
    #[tokio::test]
    async fn builtin_chat_agent_is_readable_by_every_tenant_member() {
        fn context_for(owner: &str) -> AgentRequestContext {
            AgentRequestContext::new("100001", owner)
                .with_organization_id("0")
                .with_subject_id(owner)
                .with_roles(["ai.agents.manage"])
                .with_trace_id("trace-test-fixed")
                .with_request_id("req-test-fixed")
        }

        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let owner_router = build_test_router_with_context(state.clone(), context_for("100"));
        let other_router = build_test_router_with_context(state, context_for("101"));

        let body = json!({
            "agentId": crate::chat_agent_prompt::DEFAULT_CHAT_AGENT_ID,
            "code": "agent-chat-default",
            "displayName": "SDKWork Agents",
            "description": "built-in assistant",
            "manifest": test_manifest(),
            "visibility": "private",
            "requestedAt": "2026-06-01T00:00:00Z"
        });
        let request = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .expect("create request should be built");
        let response = owner_router
            .clone()
            .oneshot(request)
            .await
            .expect("create request should succeed");
        assert_eq!(response.status(), StatusCode::CREATED);

        let request = Request::builder()
            .method("GET")
            .uri("/app/v3/api/ai/agents/agent.chat.default")
            .body(Body::empty())
            .expect("retrieve request should be built");
        let response = other_router
            .oneshot(request)
            .await
            .expect("retrieve request should succeed");
        assert_eq!(
            response.status(),
            StatusCode::OK,
            "another tenant member must read the shared built-in agent"
        );
    }

    struct AmbiguousProviderSessionProjectCwdResolver;

    impl sdkwork_agents_runtime_facade::ProviderSessionProjectCwdResolver
        for AmbiguousProviderSessionProjectCwdResolver
    {
        fn resolve_project_cwd(
            &self,
            _selector: &sdkwork_agents_runtime_facade::ProviderSessionProjectCwdSelector,
        ) -> sdkwork_agents_runtime_facade::RuntimeFacadeResult<Option<String>> {
            Err(
                sdkwork_agents_runtime_facade::RuntimeFacadeError::InvalidInput(
                    "multiple desktop roots are bound to this project".to_string(),
                ),
            )
        }
    }

    fn test_manifest() -> Value {
        json!({
            "schema_version": "1.0.0",
            "manifest_type": "agent",
            "agent_id": "agent.alpha",
            "name": "sample-agent",
            "display_name": "Sample Agent",
            "description": "sample",
            "version": "0.1.0",
            "domain": "intelligence",
            "required_capabilities": ["model.chat"],
            "optional_capabilities": ["tool.invoke"],
            "event_families": ["agent.lifecycle"],
            "owner": { "name": "sdkwork" },
            "status": "active"
        })
    }

    fn test_policy_provider() -> IamGatedPolicyProvider {
        IamGatedPolicyProvider::new("policy.agents.test.iam-gated")
    }

    fn build_test_router(state: AgentHttpState) -> axum::Router {
        build_test_router_with_context(state, test_agent_context())
    }

    fn build_test_router_with_context(
        state: AgentHttpState,
        context: AgentRequestContext,
    ) -> axum::Router {
        build_combined_routes()
            .with_state(state)
            .layer(Extension(context))
            .layer(Extension(test_web_context()))
    }

    fn create_agent_body(agent_id: &str, code: &str) -> Value {
        json!({
            "agentId": agent_id,
            "code": code,
            "displayName": code,
            "description": "contract test agent",
            "manifest": test_manifest(),
            "visibility": "organization",
            "requestedAt": "2026-06-01T00:00:00Z"
        })
    }

    async fn create_app_agent(app: &axum::Router, agent_id: &str, code: &str) {
        let request = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(create_agent_body(agent_id, code).to_string()))
            .expect("request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("create request should succeed");
        assert_eq!(response.status(), StatusCode::CREATED);
    }

    async fn create_app_provider_binding(app: &axum::Router, agent_id: &str) {
        let binding_body = json!({
            "bindingId": "binding.codex",
            "providerId": "provider.codex",
            "implementationKind": "process-adapter",
            "configurationProfileId": "profile.codex.default",
            "capabilities": ["agent.runtime.preview", "agent.runtime.prompt_optimization"],
            "makeDefault": true,
            "requestedAt": "2026-06-01T00:01:00Z"
        });
        let request = Request::builder()
            .method("POST")
            .uri(format!(
                "/app/v3/api/ai/agents/{agent_id}/provider_bindings"
            ))
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(binding_body.to_string()))
            .expect("request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("provider binding request should succeed");
        assert_eq!(response.status(), StatusCode::CREATED);
    }

    #[tokio::test]
    async fn backend_provider_binding_add_rejects_a_foreign_organization_agent() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let owner = build_test_router_with_context(state.clone(), test_agent_context());
        create_app_agent(&owner, "agent.binding.owner", "binding-owner").await;
        let foreign =
            build_test_router_with_context(state, test_agent_context().with_organization_id("42"));
        let body = json!({
            "bindingId": "binding.foreign",
            "providerId": "provider.codex",
            "implementationKind": "process-adapter",
            "configurationProfileId": "profile.codex.default",
            "capabilities": ["agent.runtime.preview"],
            "makeDefault": true,
            "requestedAt": "2026-06-01T00:01:00Z"
        });
        let request = Request::builder()
            .method("POST")
            .uri("/backend/v3/api/ai/agents/agent.binding.owner/provider_bindings")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .expect("foreign provider binding request should be built");
        let response = foreign
            .oneshot(request)
            .await
            .expect("foreign provider binding request should complete");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn backend_provider_binding_activate_rejects_a_foreign_organization_agent() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let owner = build_test_router_with_context(state.clone(), test_agent_context());
        create_app_agent(&owner, "agent.binding.activate", "binding-activate").await;
        create_app_provider_binding(&owner, "agent.binding.activate").await;
        let foreign =
            build_test_router_with_context(state, test_agent_context().with_organization_id("42"));
        let request = Request::builder()
            .method("POST")
            .uri("/backend/v3/api/ai/agents/agent.binding.activate/provider_bindings/binding.codex/activate")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({ "requestedAt": "2026-06-01T00:02:00Z" }).to_string(),
            ))
            .expect("foreign provider binding activation request should be built");
        let response = foreign
            .oneshot(request)
            .await
            .expect("foreign provider binding activation request should complete");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn backend_provider_binding_list_rejects_a_foreign_organization_agent() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let owner = build_test_router_with_context(state.clone(), test_agent_context());
        create_app_agent(&owner, "agent.binding.list", "binding-list").await;
        create_app_provider_binding(&owner, "agent.binding.list").await;
        let foreign =
            build_test_router_with_context(state, test_agent_context().with_organization_id("42"));
        let request = Request::builder()
            .method("GET")
            .uri("/backend/v3/api/ai/agents/agent.binding.list/provider_bindings?page_size=50")
            .body(Body::empty())
            .expect("foreign provider binding list request should be built");
        let response = foreign
            .oneshot(request)
            .await
            .expect("foreign provider binding list request should complete");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn app_provider_binding_mutations_reject_a_foreign_organization_agent() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let owner = build_test_router_with_context(state.clone(), test_agent_context());
        create_app_agent(&owner, "agent.app.binding", "app-binding").await;
        create_app_provider_binding(&owner, "agent.app.binding").await;
        let foreign =
            build_test_router_with_context(state, test_agent_context().with_organization_id("42"));
        let add = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents/agent.app.binding/provider_bindings")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "bindingId": "binding.foreign",
                    "providerId": "provider.codex",
                    "implementationKind": "process-adapter",
                    "configurationProfileId": "profile.codex.default",
                    "capabilities": ["agent.runtime.preview"],
                    "makeDefault": true,
                    "requestedAt": "2026-06-01T00:01:00Z"
                })
                .to_string(),
            ))
            .expect("foreign app provider binding request should be built");
        assert_eq!(
            foreign
                .clone()
                .oneshot(add)
                .await
                .expect("foreign app provider binding request should complete")
                .status(),
            StatusCode::NOT_FOUND
        );
        let activate = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents/agent.app.binding/provider_bindings/binding.codex/activate")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({ "requestedAt": "2026-06-01T00:02:00Z" }).to_string(),
            ))
            .expect("foreign app provider binding activation request should be built");
        assert_eq!(
            foreign
                .oneshot(activate)
                .await
                .expect("foreign app provider binding activation request should complete")
                .status(),
            StatusCode::NOT_FOUND
        );
    }

    #[tokio::test]
    async fn app_agent_version_writes_reject_a_foreign_organization_agent() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let owner = build_test_router_with_context(state.clone(), test_agent_context());
        create_app_agent(&owner, "agent.app.version", "app-version").await;
        let create_version = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents/agent.app.version/versions")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({ "versionId": "version.app.1" }).to_string(),
            ))
            .expect("owner version create request should be built");
        assert_eq!(
            owner
                .clone()
                .oneshot(create_version)
                .await
                .expect("owner version create request should complete")
                .status(),
            StatusCode::OK
        );
        let foreign =
            build_test_router_with_context(state, test_agent_context().with_organization_id("42"));
        let foreign_create = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents/agent.app.version/versions")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({ "versionId": "version.app.foreign" }).to_string(),
            ))
            .expect("foreign version create request should be built");
        assert_eq!(
            foreign
                .clone()
                .oneshot(foreign_create)
                .await
                .expect("foreign version create request should complete")
                .status(),
            StatusCode::NOT_FOUND
        );
        let foreign_activate = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents/agent.app.version/versions/version.app.1/activate")
            .body(Body::empty())
            .expect("foreign version activate request should be built");
        assert_eq!(
            foreign
                .oneshot(foreign_activate)
                .await
                .expect("foreign version activate request should complete")
                .status(),
            StatusCode::NOT_FOUND
        );
    }

    #[tokio::test]
    async fn app_composition_slots_reject_a_foreign_organization_agent() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let owner = build_test_router_with_context(state.clone(), test_agent_context());
        create_app_agent(&owner, "agent.app.composition", "app-composition").await;
        let body = json!({
            "slotId": "slot.skill.primary",
            "slotKind": "skill",
            "targetModule": "skills",
            "targetRef": "skill.primary",
            "priority": 10,
            "enabled": true,
            "policyJson": "{}",
            "requestedAt": "2026-06-01T00:04:00Z"
        });
        let create = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents/agent.app.composition/composition_slots")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .expect("owner app composition slot create request should be built");
        assert_eq!(
            owner
                .clone()
                .oneshot(create)
                .await
                .expect("owner app composition slot create request should complete")
                .status(),
            StatusCode::CREATED
        );
        let foreign =
            build_test_router_with_context(state, test_agent_context().with_organization_id("42"));
        for request in [
            Request::builder()
                .method("GET")
                .uri("/app/v3/api/ai/agents/agent.app.composition/composition_slots?page_size=50")
                .body(Body::empty())
                .expect("foreign app composition slot list request should be built"),
            Request::builder()
                .method("GET")
                .uri("/app/v3/api/ai/agents/agent.app.composition/composition_slots/slot.skill.primary")
                .body(Body::empty())
                .expect("foreign app composition slot get request should be built"),
            Request::builder()
                .method("PATCH")
                .uri("/app/v3/api/ai/agents/agent.app.composition/composition_slots/slot.skill.primary")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({ "priority": 20, "requestedAt": "2026-06-01T00:05:00Z" }).to_string(),
                ))
                .expect("foreign app composition slot update request should be built"),
            Request::builder()
                .method("DELETE")
                .uri("/app/v3/api/ai/agents/agent.app.composition/composition_slots/slot.skill.primary")
                .body(Body::empty())
                .expect("foreign app composition slot delete request should be built"),
        ] {
            assert_eq!(
                foreign
                    .clone()
                    .oneshot(request)
                    .await
                    .expect("foreign app composition slot request should complete")
                    .status(),
                StatusCode::NOT_FOUND
            );
        }
    }

    #[tokio::test]
    async fn backend_composition_slot_list_rejects_a_foreign_organization_agent() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let owner = build_test_router_with_context(state.clone(), test_agent_context());
        create_app_agent(&owner, "agent.composition.list", "composition-list").await;
        let foreign =
            build_test_router_with_context(state, test_agent_context().with_organization_id("42"));
        let request = Request::builder()
            .method("GET")
            .uri("/backend/v3/api/ai/agents/agent.composition.list/composition_slots?page_size=50")
            .body(Body::empty())
            .expect("foreign composition slot list request should be built");
        let response = foreign
            .oneshot(request)
            .await
            .expect("foreign composition slot list request should complete");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn backend_composition_slot_create_rejects_a_foreign_organization_agent() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let owner = build_test_router_with_context(state.clone(), test_agent_context());
        create_app_agent(&owner, "agent.composition.create", "composition-create").await;
        let foreign =
            build_test_router_with_context(state, test_agent_context().with_organization_id("42"));
        let body = json!({
            "slotId": "slot.skill.primary",
            "slotKind": "skill",
            "targetModule": "skills",
            "targetRef": "skill.primary",
            "priority": 10,
            "enabled": true,
            "policyJson": "{}",
            "requestedAt": "2026-06-01T00:04:00Z"
        });
        let request = Request::builder()
            .method("POST")
            .uri("/backend/v3/api/ai/agents/agent.composition.create/composition_slots")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .expect("foreign composition slot create request should be built");
        let response = foreign
            .oneshot(request)
            .await
            .expect("foreign composition slot create request should complete");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn backend_composition_slot_get_rejects_a_foreign_organization_agent() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let owner = build_test_router_with_context(state.clone(), test_agent_context());
        create_app_agent(&owner, "agent.composition.get", "composition-get").await;
        let body = json!({
            "slotId": "slot.skill.primary",
            "slotKind": "skill",
            "targetModule": "skills",
            "targetRef": "skill.primary",
            "priority": 10,
            "enabled": true,
            "policyJson": "{}",
            "requestedAt": "2026-06-01T00:04:00Z"
        });
        let create = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents/agent.composition.get/composition_slots")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .expect("owner composition slot create request should be built");
        assert_eq!(
            owner
                .clone()
                .oneshot(create)
                .await
                .expect("owner composition slot create request should complete")
                .status(),
            StatusCode::CREATED
        );
        let foreign =
            build_test_router_with_context(state, test_agent_context().with_organization_id("42"));
        let request = Request::builder()
            .method("GET")
            .uri("/backend/v3/api/ai/agents/agent.composition.get/composition_slots/slot.skill.primary")
            .body(Body::empty())
            .expect("foreign composition slot get request should be built");
        let response = foreign
            .oneshot(request)
            .await
            .expect("foreign composition slot get request should complete");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn backend_composition_slot_update_and_delete_reject_a_foreign_organization_agent() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let owner = build_test_router_with_context(state.clone(), test_agent_context());
        create_app_agent(&owner, "agent.composition.mutate", "composition-mutate").await;
        let body = json!({
            "slotId": "slot.skill.primary",
            "slotKind": "skill",
            "targetModule": "skills",
            "targetRef": "skill.primary",
            "priority": 10,
            "enabled": true,
            "policyJson": "{}",
            "requestedAt": "2026-06-01T00:04:00Z"
        });
        let create = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents/agent.composition.mutate/composition_slots")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .expect("owner composition slot create request should be built");
        assert_eq!(
            owner
                .clone()
                .oneshot(create)
                .await
                .expect("owner composition slot create request should complete")
                .status(),
            StatusCode::CREATED
        );
        let foreign =
            build_test_router_with_context(state, test_agent_context().with_organization_id("42"));
        let update = Request::builder()
            .method("PATCH")
            .uri("/backend/v3/api/ai/agents/agent.composition.mutate/composition_slots/slot.skill.primary")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "requestedAt": "2026-06-01T00:05:00Z",
                    "priority": 20
                })
                .to_string(),
            ))
            .expect("foreign composition slot update request should be built");
        let response = foreign
            .clone()
            .oneshot(update)
            .await
            .expect("foreign composition slot update request should complete");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        let delete = Request::builder()
            .method("DELETE")
            .uri("/backend/v3/api/ai/agents/agent.composition.mutate/composition_slots/slot.skill.primary")
            .body(Body::empty())
            .expect("foreign composition slot delete request should be built");
        let response = foreign
            .oneshot(delete)
            .await
            .expect("foreign composition slot delete request should complete");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn backend_agent_audit_events_reject_a_foreign_organization_agent() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let owner = build_test_router_with_context(state.clone(), test_agent_context());
        create_app_agent(&owner, "agent.audit.owner", "audit-owner").await;
        let foreign =
            build_test_router_with_context(state, test_agent_context().with_organization_id("42"));
        let request = Request::builder()
            .method("GET")
            .uri("/backend/v3/api/ai/agents/agent.audit.owner/audit_events?page_size=50")
            .body(Body::empty())
            .expect("foreign audit event list request should be built");
        let response = foreign
            .oneshot(request)
            .await
            .expect("foreign audit event list request should complete");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    fn test_agent_context() -> AgentRequestContext {
        AgentRequestContext::new("100001", "100")
            .with_organization_id("0")
            .with_subject_id("100")
            .with_roles(["ai.agents.manage"])
            .with_trace_id("trace-test-fixed")
            .with_request_id("req-test-fixed")
    }

    /// Picks an engine whose provider is always compiled into the service
    /// build. Codex is optional (embedded client-local SQLite runtime store);
    /// every other engine is available in all builds.
    fn model_configuration_test_engine() -> &'static str {
        if sdkwork_agents_runtime_facade::codex_engine_enabled() {
            "codex"
        } else {
            "gemini"
        }
    }

    fn model_configuration_body(
        engine_id: &str,
        configuration_id: &str,
        api_key: Option<&str>,
    ) -> Value {
        let mut body = json!({
            "configurationId": configuration_id,
            "engineId": engine_id,
            "vendorCode": "openai-compatible",
            "baseUrl": "https://models.example.test/v1",
            "defaultModelId": "example-chat",
            "supportedModelIds": ["example-chat", "example-reasoning"],
            "inputContextTokens": "128000",
            "outputContextTokens": "16000",
            "toolCallRounds": "32",
            "supportsMultimodal": true
        });
        if let Some(api_key) = api_key {
            body["apiKey"] = Value::String(api_key.to_string());
        }
        body
    }

    async fn post_model_configuration(app: &axum::Router, body: Value) -> Response {
        app.clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/app/v3/api/ai/model_configurations/apply")
                    .header(CONTENT_TYPE, "application/json")
                    .body(Body::from(body.to_string()))
                    .expect("model configuration request should be built"),
            )
            .await
            .expect("model configuration request should complete")
    }

    fn model_selection_body(
        engine_id: &str,
        model_id: &str,
        configuration_id: Option<&str>,
    ) -> Value {
        let mut body = json!({
            "engineId": engine_id,
            "modelId": model_id
        });
        if let Some(configuration_id) = configuration_id {
            body["configurationId"] = Value::String(configuration_id.to_string());
        }
        body
    }

    async fn post_model_selection(app: &axum::Router, body: Value) -> Response {
        app.clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/app/v3/api/ai/model_selections/apply")
                    .header(CONTENT_TYPE, "application/json")
                    .body(Body::from(body.to_string()))
                    .expect("model selection request should be built"),
            )
            .await
            .expect("model selection request should complete")
    }

    #[tokio::test]
    async fn model_configuration_dispatches_all_providers_without_exposing_credentials() {
        let _guard = model_configuration_test_guard();
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);

        for engine_id in sdkwork_agents_runtime_facade::bootstrappable_engine_keys() {
            if engine_id == "codex" && !sdkwork_agents_runtime_facade::codex_engine_enabled() {
                // Codex is an optional per-application provider (embedded
                // client-local SQLite store); builds without the feature
                // reject codex model configuration by contract.
                continue;
            }
            let api_key = format!("secret-value-for-{engine_id}");
            let response = post_model_configuration(
                &app,
                model_configuration_body(
                    engine_id,
                    &format!("{ID_PREFIX_MODEL}{engine_id}.custom"),
                    Some(&api_key),
                ),
            )
            .await;
            assert_eq!(response.status(), StatusCode::OK, "engine {engine_id}");
            let bytes = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("response body should be readable");
            let response_text =
                String::from_utf8(bytes.to_vec()).expect("response body should be UTF-8");
            assert!(!response_text.contains(&api_key));
            assert!(!response_text.contains("secret-"));
            let payload: Value =
                serde_json::from_str(&response_text).expect("response should be JSON");
            let item = &payload["data"]["item"];
            assert_eq!(item["engineId"], engine_id);
            assert_eq!(item["apiKeyConfigured"], true);
            assert_eq!(
                item["supportedProviderIds"]
                    .as_array()
                    .expect("provider ids should be an array")
                    .len(),
                sdkwork_agents_runtime_facade::bootstrappable_engine_keys().len()
            );
        }
    }

    #[tokio::test]
    async fn model_configuration_rejects_numeric_int64_settings() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);
        let mut body = model_configuration_body("codex", "model.codex.custom", None);
        body["inputContextTokens"] = json!(128000);
        let response = post_model_configuration(&app, body).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn model_configuration_requires_a_credential_only_for_new_profiles() {
        let _guard = model_configuration_test_guard();
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);
        let engine_id = model_configuration_test_engine();
        let configuration_id = "model.reusable";

        let missing = post_model_configuration(
            &app,
            model_configuration_body(engine_id, configuration_id, None),
        )
        .await;
        assert_eq!(missing.status(), StatusCode::BAD_REQUEST);

        let created = post_model_configuration(
            &app,
            model_configuration_body(engine_id, configuration_id, Some("initial-secret")),
        )
        .await;
        assert_eq!(created.status(), StatusCode::OK);
        let created_payload: Value = serde_json::from_slice(
            &to_bytes(created.into_body(), usize::MAX)
                .await
                .expect("created response should be readable"),
        )
        .expect("created response should be JSON");

        let reapplied = post_model_configuration(
            &app,
            model_configuration_body(engine_id, configuration_id, None),
        )
        .await;
        assert_eq!(reapplied.status(), StatusCode::OK);
        let reapplied_payload: Value = serde_json::from_slice(
            &to_bytes(reapplied.into_body(), usize::MAX)
                .await
                .expect("reapplied response should be readable"),
        )
        .expect("reapplied response should be JSON");
        assert_eq!(
            created_payload["data"]["item"]["profileId"],
            reapplied_payload["data"]["item"]["profileId"]
        );
    }

    #[tokio::test]
    async fn model_configuration_is_isolated_across_tenants_on_http_surface() {
        let _guard = model_configuration_test_guard();
        let store = ScopedInMemoryAgentConfigurationStore::new();
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        )
        .with_model_configuration_providers(
            Box::new(sdkwork_agent_kernel::InMemorySecretProvider::new()),
            Box::new(store),
        );
        let engine_id = model_configuration_test_engine();
        let tenant_a_app = build_test_router_with_context(state.clone(), test_agent_context());
        let tenant_b_context = AgentRequestContext::new("200002", "100")
            .with_organization_id("0")
            .with_subject_id("100")
            .with_roles(["ai.agents.manage"])
            .with_trace_id("trace-test-fixed-b")
            .with_request_id("req-test-fixed-b");
        let tenant_b_app = build_test_router_with_context(state, tenant_b_context);

        // Tenant A applies a model configuration.
        let created = post_model_configuration(
            &tenant_a_app,
            model_configuration_body(engine_id, "model.cross-tenant", Some("tenant-a-secret")),
        )
        .await;
        assert_eq!(created.status(), StatusCode::OK);
        let created_payload: Value = serde_json::from_slice(
            &to_bytes(created.into_body(), usize::MAX)
                .await
                .expect("created response should be readable"),
        )
        .expect("created response should be JSON");
        let profile_id = created_payload["data"]["item"]["profileId"]
            .as_str()
            .expect("profileId should be present")
            .to_string();

        // Tenant B cannot list tenant A profiles.
        let tenant_b_list = get_model_configuration(
            &tenant_b_app,
            &format!("/app/v3/api/ai/model_configurations?engineId={engine_id}"),
        )
        .await;
        assert_eq!(tenant_b_list.status(), StatusCode::OK);
        let list_payload: Value = serde_json::from_slice(
            &to_bytes(tenant_b_list.into_body(), usize::MAX)
                .await
                .expect("list response should be readable"),
        )
        .expect("list response should be JSON");
        assert_eq!(
            list_payload["data"]["items"]
                .as_array()
                .expect("items")
                .len(),
            0,
            "tenant B must not observe tenant A model configurations"
        );

        // Tenant B cannot read or archive tenant A profiles by id.
        let detail_uri = format!("/app/v3/api/ai/model_configurations/{engine_id}/{profile_id}");
        let tenant_b_get = get_model_configuration(&tenant_b_app, &detail_uri).await;
        assert_eq!(tenant_b_get.status(), StatusCode::NOT_FOUND);
        let archive_request = Request::builder()
            .method("POST")
            .uri(format!("{detail_uri}/archive"))
            .body(Body::empty())
            .expect("archive request should be built");
        let tenant_b_archive = tenant_b_app
            .clone()
            .oneshot(archive_request)
            .await
            .expect("archive request should complete");
        assert!(
            tenant_b_archive.status() == StatusCode::NOT_FOUND
                || tenant_b_archive.status() == StatusCode::BAD_REQUEST,
            "tenant B archive must fail, got {}",
            tenant_b_archive.status()
        );

        // Tenant A still owns the profile.
        let tenant_a_get = get_model_configuration(&tenant_a_app, &detail_uri).await;
        assert_eq!(tenant_a_get.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn model_configuration_requires_selected_provider_support() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);
        let mut body = model_configuration_body(
            "codex",
            "model.codex.unsupported-selection",
            Some("unused-secret"),
        );
        body["supportedProviderIds"] = json!(["claude-code"]);

        let response = post_model_configuration(&app, body).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    async fn get_model_configuration(app: &axum::Router, uri: &str) -> Response {
        app.clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(uri)
                    .body(Body::empty())
                    .expect("model configuration read request should be built"),
            )
            .await
            .expect("model configuration read request should complete")
    }

    #[tokio::test]
    async fn model_configuration_read_back_list_get_status_and_archive() {
        let _guard = model_configuration_test_guard();
        // An in-memory profile store isolates the persistence surface for the
        // read-back lifecycle endpoints.
        let store = ScopedInMemoryAgentConfigurationStore::new();
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        )
        .with_model_configuration_providers(
            Box::new(sdkwork_agent_kernel::InMemorySecretProvider::new()),
            Box::new(store),
        );
        let app = build_test_router(state);

        // Codex is an optional build-time provider; any always-available
        // engine exercises the same lifecycle surface.
        let engine_id = model_configuration_test_engine();
        let created = post_model_configuration(
            &app,
            model_configuration_body(engine_id, "model.readback", Some("readback-secret")),
        )
        .await;
        assert_eq!(created.status(), StatusCode::OK);
        let created_payload: Value = serde_json::from_slice(
            &to_bytes(created.into_body(), usize::MAX)
                .await
                .expect("created response should be readable"),
        )
        .expect("created response should be JSON");
        let profile_id = created_payload["data"]["item"]["profileId"]
            .as_str()
            .expect("profileId should be present")
            .to_string();
        let detail_uri = format!("/app/v3/api/ai/model_configurations/{engine_id}/{profile_id}");
        let status_uri = format!("{detail_uri}/status");
        let archive_uri = format!("{detail_uri}/archive");

        // List returns the applied profile without exposing credentials.
        let list = get_model_configuration(
            &app,
            &format!("/app/v3/api/ai/model_configurations?engineId={engine_id}"),
        )
        .await;
        assert_eq!(list.status(), StatusCode::OK);
        let list_bytes = to_bytes(list.into_body(), usize::MAX)
            .await
            .expect("list response should be readable");
        let list_text = String::from_utf8(list_bytes.to_vec()).expect("list should be UTF-8");
        assert!(
            !list_text.contains("readback-secret"),
            "credentials must not be listed"
        );
        let list_payload: Value =
            serde_json::from_str(&list_text).expect("list response should be JSON");
        let items = list_payload["data"]["items"]
            .as_array()
            .expect("items should be an array");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["profileId"], profile_id);
        assert_eq!(items[0]["engineId"], engine_id);
        assert_eq!(
            items[0]["providerScope"],
            sdkwork_agents_runtime_facade::agent_engine_provider_scope(engine_id)
                .expect("engine scope")
        );
        assert_eq!(items[0]["baseUrl"], "https://models.example.test/v1");
        assert_eq!(items[0]["defaultModelId"], "example-chat");
        assert_eq!(items[0]["apiKeyConfigured"], true);
        assert_eq!(items[0]["status"], "active");

        // Detail resolves the stored profile with the same redaction rules.
        let detail = get_model_configuration(&app, &detail_uri).await;
        assert_eq!(detail.status(), StatusCode::OK);
        let detail_payload: Value = serde_json::from_slice(
            &to_bytes(detail.into_body(), usize::MAX)
                .await
                .expect("detail response should be readable"),
        )
        .expect("detail response should be JSON");
        assert_eq!(detail_payload["data"]["item"]["profileId"], profile_id);

        // Status reports the stored expectations plus the provider-native
        // read-back (the native surface state depends on the host).
        let status = get_model_configuration(&app, &status_uri).await;
        assert_eq!(status.status(), StatusCode::OK);
        let status_payload: Value = serde_json::from_slice(
            &to_bytes(status.into_body(), usize::MAX)
                .await
                .expect("status response should be readable"),
        )
        .expect("status response should be JSON");
        let status_item = &status_payload["data"]["item"];
        assert_eq!(status_item["profileId"], profile_id);
        assert_eq!(
            status_item["expectedBaseUrl"],
            "https://models.example.test/v1"
        );
        assert_eq!(status_item["expectedDefaultModel"], "example-chat");
        assert_eq!(status_item["credentialConfigured"], true);
        let derived_state = status_item["derivedState"]
            .as_str()
            .expect("derivedState should be present");
        assert!(
            [
                "materialized",
                "diverged",
                "not_materialized",
                "unsupported"
            ]
            .contains(&derived_state),
            "unexpected derived state {derived_state}"
        );

        // Archive marks the profile archived and restores the CLI config.
        let archive = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(&archive_uri)
                    .body(Body::empty())
                    .expect("archive request should be built"),
            )
            .await
            .expect("archive request should complete");
        assert_eq!(archive.status(), StatusCode::OK);
        let archive_payload: Value = serde_json::from_slice(
            &to_bytes(archive.into_body(), usize::MAX)
                .await
                .expect("archive response should be readable"),
        )
        .expect("archive response should be JSON");
        assert_eq!(archive_payload["data"]["item"]["profileId"], profile_id);
        assert_eq!(archive_payload["data"]["item"]["status"], "archived");

        // The detail still resolves with the archived status.
        let detail_after = get_model_configuration(&app, &detail_uri).await;
        assert_eq!(detail_after.status(), StatusCode::OK);
        let detail_after_payload: Value = serde_json::from_slice(
            &to_bytes(detail_after.into_body(), usize::MAX)
                .await
                .expect("detail response should be readable"),
        )
        .expect("detail response should be JSON");
        assert_eq!(detail_after_payload["data"]["item"]["status"], "archived");

        // Unknown profiles are 404 on every read surface.
        let missing = get_model_configuration(
            &app,
            "/app/v3/api/ai/model_configurations/codex/profile.model_configuration.missing",
        )
        .await;
        assert_eq!(missing.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn catalog_model_selection_dispatches_every_published_provider_config_spi() {
        let _guard = model_configuration_test_guard();
        // The OpenCode catalog model id is resolved from OPENCODE_MODEL or the
        // user config; pin it so the dispatch test does not depend on the host
        // machine's opencode configuration state.
        std::env::set_var("OPENCODE_MODEL", "opencode/deepseek-v4-flash-free");
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);
        let catalog = crate::agent_engine_catalog::list_agent_engine_catalog();
        assert!(!catalog.engines.is_empty(), "app catalog must not be empty");

        // The complete catalog always lists every bootstrappable engine, but
        // engines that failed to bootstrap in this runtime profile carry no
        // published models; only available engines can dispatch a selection.
        for engine in catalog.engines.iter().filter(|engine| engine.available) {
            let model_id = engine
                .models
                .first()
                .expect("available engine should publish a model")
                .model_id
                .clone();
            let response = post_model_selection(
                &app,
                model_selection_body(&engine.engine_key, &model_id, None),
            )
            .await;
            let response_status = response.status();
            let response_bytes = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("selection response should be readable");
            assert_eq!(
                response_status,
                StatusCode::OK,
                "engine {} model {} body {}",
                engine.engine_key,
                model_id,
                String::from_utf8_lossy(&response_bytes)
            );
            let payload: Value =
                serde_json::from_slice(&response_bytes).expect("selection response should be JSON");
            let item = &payload["data"]["item"];
            assert_eq!(item["engineId"], engine.engine_key);
            assert_eq!(item["modelId"], model_id);
            assert!(item.get("configurationId").is_none());
        }
    }

    #[tokio::test]
    async fn custom_model_selection_reuses_saved_configuration_and_supported_models() {
        let _guard = model_configuration_test_guard();
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);
        let configuration_id = "model.codex.selection";
        let configured = post_model_configuration(
            &app,
            model_configuration_body("codex", configuration_id, Some("selection-secret")),
        )
        .await;
        assert_eq!(configured.status(), StatusCode::OK);

        let selected = post_model_selection(
            &app,
            model_selection_body("codex", "example-reasoning", Some(configuration_id)),
        )
        .await;
        assert_eq!(selected.status(), StatusCode::OK);
        let response_text = String::from_utf8(
            to_bytes(selected.into_body(), usize::MAX)
                .await
                .expect("selection response should be readable")
                .to_vec(),
        )
        .expect("selection response should be UTF-8");
        assert!(!response_text.contains("selection-secret"));
        let payload: Value =
            serde_json::from_str(&response_text).expect("selection response should be JSON");
        assert_eq!(payload["data"]["item"]["configurationId"], configuration_id);
        assert_eq!(payload["data"]["item"]["modelId"], "example-reasoning");

        let unsupported = post_model_selection(
            &app,
            model_selection_body("codex", "outside-configuration", Some(configuration_id)),
        )
        .await;
        assert_eq!(unsupported.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn builtin_platform_model_selection_switches_without_saved_configuration() {
        let _guard = model_configuration_test_guard();
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);
        // Platform catalog models (for example the built-in official channels)
        // are not part of the agent-engine catalog. Switching one directly must
        // succeed without a saved configuration and without an API key.
        let response =
            post_model_selection(&app, model_selection_body("codex", "gpt-5.4", None)).await;
        let status = response.status();
        let response_bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        if status != StatusCode::OK {
            eprintln!(
                "model selection failure body: {}",
                String::from_utf8_lossy(&response_bytes)
            );
        }
        assert_eq!(status, StatusCode::OK);
        let payload: Value =
            serde_json::from_slice(&response_bytes).expect("selection response should be JSON");
        assert_eq!(payload["data"]["item"]["modelId"], "gpt-5.4");
    }

    fn facade_policy_subject() -> sdkwork_agent_kernel::PolicySubject {
        sdkwork_agent_kernel::PolicySubject::new("user:100", "100001").with_role("ai.agents.manage")
    }

    fn facade_actor() -> sdkwork_agents_runtime_facade::AgentsSessionActor {
        sdkwork_agents_runtime_facade::AgentsSessionActor {
            subject_id: "user:100".to_string(),
            roles: vec!["ai.agents.manage".to_string()],
        }
    }

    fn facade_runtime_binding(
        runtime_binding_id: &str,
    ) -> sdkwork_agents_runtime_facade::AgentsSessionRuntimeBindingDescriptor {
        sdkwork_agents_runtime_facade::AgentsSessionRuntimeBindingDescriptor {
            runtime_binding_id: runtime_binding_id.to_string(),
            runtime_location_id: Some("birdcoder-workspace-001".to_string()),
            host_mode: "desktop".to_string(),
            transport_kind: "process".to_string(),
            provider_binding_id: "binding.codex".to_string(),
            model_id: "model.gpt-5".to_string(),
            provider_id: "provider.codex".to_string(),
            provider_session_id: Some(format!("provider-{runtime_binding_id}")),
            provider_session_tree_id: Some("provider-tree-001".to_string()),
            provider_parent_session_id: Some("provider-parent-001".to_string()),
            provider_forked_from_session_id: Some("provider-origin-001".to_string()),
            provider_directory: None,
        }
    }

    fn facade_session_request(
        session_id: &str,
        runtime_binding_id: Option<&str>,
    ) -> sdkwork_agents_runtime_facade::ResolveAgentsSessionRequest {
        sdkwork_agents_runtime_facade::ResolveAgentsSessionRequest {
            tenant_id: 100_001,
            organization_id: 0,
            owner_user_id: 100,
            agent_id: "agent.facade".to_string(),
            session_id: session_id.to_string(),
            project_id: None,
            session_kind: sdkwork_agents_runtime_facade::AgentsSessionKind::Coding,
            entry_surface: sdkwork_agents_runtime_facade::AgentsSessionEntrySurface::Pc,
            source_module: None,
            source_context_kind: None,
            source_context_id: None,
            parent_session_id: None,
            forked_from_turn_id: None,
            title: format!("Facade session {session_id}"),
            idempotency_key: format!("create-{session_id}"),
            payload_hash: format!("sha256:create-{session_id}"),
            runtime_binding: runtime_binding_id.map(facade_runtime_binding),
            actor: facade_actor(),
            requested_at: "2026-07-22T12:00:00Z".to_string(),
        }
    }

    #[derive(Clone)]
    struct SessionRetrieveFailurePolicy;

    impl PolicyProvider for SessionRetrieveFailurePolicy {
        fn provider_manifest(&self) -> ProviderManifest {
            ProviderManifest::new(
                "policy.agents.test.session-retrieve-failure",
                "policy",
                "session-retrieve-failure-policy",
                "0.1.0",
                vec!["policy.evaluate".to_string()],
            )
        }

        fn evaluate(&self, request: PolicyRequest) -> KernelResult<PolicyDecision> {
            if request.action.as_deref() == Some("session.retrieve") {
                return Err(KernelError::Internal {
                    message: "injected session retrieval failure".to_string(),
                });
            }
            Ok(PolicyDecision::allow(
                format!("decision.{}", request.policy_request_id),
                request.policy_request_id,
                "policy.agents.test.session-retrieve-failure",
            ))
        }

        fn health(&self) -> ProviderHealth {
            ProviderHealth::available()
        }
    }

    #[tokio::test]
    async fn session_facade_persists_canonical_session_lineage_and_runtime_binding() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state.clone());
        create_app_agent(&app, "agent.facade", "facade").await;
        create_app_provider_binding(&app, "agent.facade").await;

        let subject = sdkwork_agent_kernel::PolicySubject::new("user:100", "100001")
            .with_role("ai.agents.manage");
        state
            .service
            .create_project(CreateProjectCommand {
                tenant_id: 100_001,
                organization_id: 0,
                project_id: "project.facade".to_string(),
                workspace_id: None,
                owner_user_id: 100,
                name: "Facade project".to_string(),
                description: Some("Canonical session ownership".to_string()),
                visibility: AgentProjectVisibility::Private,
                drive_access_mode: AgentProjectDriveAccessMode::OwnerLibrary,
                default_agent_id: Some("agent.facade".to_string()),
                default_model_id: Some("model.gpt-5".to_string()),
                requested_by: subject.clone(),
                requested_at: "2026-07-22T11:59:00Z".to_string(),
            })
            .expect("facade project should be created");

        let facade = state.session_facade();
        let parent_request = facade_session_request(
            "session.test.facade.parent",
            Some("runtime_binding.test.facade.parent"),
        );
        facade
            .resolve_or_create_session(parent_request)
            .expect("parent session should resolve");
        let parent_turn_facade = facade.clone();
        let parent_turn = tokio::task::spawn_blocking(move || {
            parent_turn_facade.complete_turn(
                sdkwork_agents_runtime_facade::CompleteAgentsTurnRequest {
                    tenant_id: 100_001,
                    organization_id: 0,
                    owner_user_id: 100,
                    agent_id: "agent.facade".to_string(),
                    session_id: "session.test.facade.parent".to_string(),
                    content: "Create a fork point".to_string(),
                    content_type: "text/plain".to_string(),
                    idempotency_key: "turn.facade.parent".to_string(),
                    client_request_id: "request.facade.parent".to_string(),
                    actor: facade_actor(),
                    requested_at: "2026-07-22T12:00:01Z".to_string(),
                },
            )
        })
        .await
        .expect("parent turn worker should complete")
        .expect("parent turn should complete");

        let mut child_request = facade_session_request(
            "session.test.facade.child",
            Some("runtime_binding.test.facade.child"),
        );
        child_request.project_id = Some("project.facade".to_string());
        child_request.source_module = Some("birdcoder".to_string());
        child_request.source_context_kind = Some("coding_project".to_string());
        child_request.source_context_id = Some("workspace-001".to_string());
        child_request.parent_session_id = Some("session.test.facade.parent".to_string());
        child_request.forked_from_turn_id = Some(parent_turn.turn_id.clone());

        let created = facade
            .resolve_or_create_session(child_request.clone())
            .expect("child session should resolve");
        assert!(created.created);

        let stored = state
            .service
            .get_session(GetSessionCommand {
                tenant_id: 100_001,
                organization_id: 0,
                path_agent_id: "agent.facade".to_string(),
                session_id: "session.test.facade.child".to_string(),
                owner_scope: Some(100),
                requested_by: subject.clone(),
            })
            .expect("child session should be persisted");
        assert_eq!(stored.project_id.as_deref(), Some("project.facade"));
        assert_eq!(stored.session_kind, AgentSessionKind::Coding);
        assert_eq!(stored.entry_surface, AgentSessionEntrySurface::Pc);
        assert_eq!(stored.source_module.as_deref(), Some("birdcoder"));
        assert_eq!(
            stored.source_context_kind.as_deref(),
            Some("coding_project")
        );
        assert_eq!(stored.source_context_id.as_deref(), Some("workspace-001"));
        assert_eq!(
            stored.parent_session_id.as_deref(),
            Some("session.test.facade.parent")
        );
        assert_eq!(
            stored.forked_from_turn_id.as_deref(),
            Some(parent_turn.turn_id.as_str())
        );

        let binding = state
            .service
            .get_session_runtime_binding(GetSessionRuntimeBindingCommand {
                tenant_id: 100_001,
                organization_id: 0,
                path_agent_id: "agent.facade".to_string(),
                session_id: "session.test.facade.child".to_string(),
                runtime_binding_id: "runtime_binding.test.facade.child".to_string(),
                owner_scope: Some(100),
                requested_by: subject,
            })
            .expect("child runtime binding should be persisted");
        let descriptor = child_request
            .runtime_binding
            .as_ref()
            .expect("child request has a runtime binding");
        assert!(runtime_binding_matches_descriptor(&binding, descriptor));

        let replay = facade
            .resolve_or_create_session(child_request.clone())
            .expect("same descriptor should resolve idempotently");
        assert!(!replay.created);
        assert_eq!(replay.session_id, created.session_id);

        child_request
            .runtime_binding
            .as_mut()
            .expect("child request has a runtime binding")
            .model_id = "model.conflict".to_string();
        let error = facade
            .resolve_or_create_session(child_request)
            .expect_err("conflicting descriptor must be rejected");
        assert!(matches!(
            error,
            sdkwork_agents_runtime_facade::RuntimeFacadeError::InvalidInput(message)
                if message.contains("runtime binding descriptor conflicts")
        ));
    }

    #[tokio::test]
    async fn session_facade_defaults_to_rig_runtime_binding() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state.clone());
        create_app_agent(&app, "agent.facade", "facade-no-binding").await;
        let facade = state.session_facade();
        facade
            .resolve_or_create_session(facade_session_request("session.test.facade.unbound", None))
            .expect("session without an explicit binding should still resolve");

        // Without a client descriptor the session is bound to the RIG
        // simple-agent engine by default (`binding.rig`), so the session
        // carries an active runtime binding after resolution.
        let bindings = state
            .service
            .list_session_runtime_bindings(crate::application::ListSessionRuntimeBindingsCommand {
                path_agent_id: "agent.facade".to_string(),
                query: crate::ports::SessionRuntimeBindingListQuery::for_session(
                    100_001,
                    0,
                    "session.test.facade.unbound",
                ),
                owner_scope: Some(100),
                requested_by: facade_policy_subject(),
            })
            .expect("session runtime bindings must list");
        assert_eq!(
            bindings.items.len(),
            1,
            "default RIG binding must be created"
        );
        assert_eq!(
            bindings.items[0].provider_binding_id, "binding.rig",
            "default binding must target the RIG simple-agent engine"
        );
        assert_eq!(bindings.items[0].model_id, "rig.default-chat");
        let provider_binding = state
            .service
            .get_provider_binding(
                100_001,
                "agent.facade",
                "binding.rig",
                facade_policy_subject(),
            )
            .expect("RIG provider binding must be bootstrapped");
        assert!(provider_binding.active);
    }

    #[tokio::test]
    async fn session_facade_resolves_canonical_rig_agent_without_registry_record() {
        // `agent.rig-general` is the rig engine's canonical agent id, and its
        // suffix (`rig-general`) differs from the engine key (`rig`). Session
        // creation must resolve the engine identity by reverse lookup instead
        // of an agent-registry record, so external dispatchers (IM) can target
        // the rig engine agent without provisioning an agent row first.
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let facade = state.session_facade();
        let mut request = facade_session_request("session.test.rig.canonical", None);
        request.agent_id = "agent.rig-general".to_string();
        request.session_kind = sdkwork_agents_runtime_facade::AgentsSessionKind::ImDispatch;
        request.entry_surface =
            sdkwork_agents_runtime_facade::AgentsSessionEntrySurface::ImDispatch;
        let resolved = facade
            .resolve_or_create_session(request)
            .expect("the canonical rig engine agent must resolve without a registry record");
        assert!(resolved.created);

        let bindings = state
            .service
            .list_session_runtime_bindings(crate::application::ListSessionRuntimeBindingsCommand {
                path_agent_id: "agent.rig-general".to_string(),
                query: crate::ports::SessionRuntimeBindingListQuery::for_session(
                    100_001,
                    0,
                    "session.test.rig.canonical",
                ),
                owner_scope: Some(100),
                requested_by: facade_policy_subject(),
            })
            .expect("session runtime bindings must list");
        assert_eq!(bindings.items.len(), 1);
        assert_eq!(bindings.items[0].provider_binding_id, "binding.rig");
        assert_eq!(bindings.items[0].model_id, "rig.default-chat");
    }

    #[tokio::test]
    async fn session_facade_archives_created_session_when_runtime_binding_creation_fails() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state.clone());
        create_app_agent(&app, "agent.facade", "facade-binding-failure").await;
        let facade = state.session_facade();
        // The descriptor passes request-level validation, but the agent has no
        // provider binding, so runtime binding creation fails after the
        // Session row has already been created.
        let request = facade_session_request(
            "session.test.facade.orphan-prevention",
            Some("runtime_binding.test.facade.invalid"),
        );

        let error = facade
            .resolve_or_create_session(request)
            .expect_err("binding creation failure must surface");

        assert!(matches!(
            error,
            sdkwork_agents_runtime_facade::RuntimeFacadeError::Handler(_)
        ));
        // The Session created without its canonical runtime binding must be
        // retired immediately instead of lingering as a permanently empty
        // conversation.
        let stored = state
            .service
            .get_session(GetSessionCommand {
                tenant_id: 100_001,
                organization_id: 0,
                path_agent_id: "agent.facade".to_string(),
                session_id: "session.test.facade.orphan-prevention".to_string(),
                owner_scope: Some(100),
                requested_by: sdkwork_agent_kernel::PolicySubject::new("user:100", "100001")
                    .with_role("ai.agents.manage"),
            })
            .expect("created Session should remain readable for audit");
        assert_eq!(
            stored.status,
            crate::domain::AgentSessionStatus::Archived,
            "an orphaned provider-history Session must be archived when its binding cannot be created"
        );
    }

    #[tokio::test]
    async fn session_facade_does_not_create_after_non_not_found_read_error() {
        let audit_sink = InMemoryAgentAuditSink::default();
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            audit_sink.clone(),
            SessionRetrieveFailurePolicy,
        );
        let app = build_test_router(state.clone());
        create_app_agent(&app, "agent.facade", "facade-read-error").await;
        let audit_count_before = audit_sink.events().len();

        let error = state
            .session_facade()
            .resolve_or_create_session(facade_session_request(
                "session.test.facade.read-error",
                None,
            ))
            .expect_err("non-not-found read errors must fail closed");
        assert!(matches!(
            error,
            sdkwork_agents_runtime_facade::RuntimeFacadeError::Handler(message)
                if message.contains("injected session retrieval failure")
        ));
        assert_eq!(audit_sink.events().len(), audit_count_before);
    }

    #[tokio::test]
    async fn app_create_and_retrieve_agent_should_work() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);

        let create_body = json!({
            "agentId": "agent.alpha",
            "code": "alpha",
            "displayName": "Alpha",
            "description": "first",
            "manifest": test_manifest(),
            "defaultCodeTaskIntent": {
                "prompt": "Refactor runtime",
                "contextPaths": ["src/lib.rs"],
                "constraints": ["safe"]
            },
            "visibility": "organization",
            "tags": ["starter"],
            "requestedAt": "2026-06-01T00:00:00Z"
        });

        let request = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(create_body.to_string()))
            .expect("request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("create request should succeed");
        assert_eq!(response.status(), StatusCode::CREATED);

        let request = Request::builder()
            .method("GET")
            .uri("/app/v3/api/ai/agents/agent.alpha")
            .body(Body::empty())
            .expect("request should be built");
        let response = app
            .oneshot(request)
            .await
            .expect("get request should succeed");
        assert_eq!(response.status(), StatusCode::OK);

        let body_bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("response body should be readable");
        let body_json: Value =
            serde_json::from_slice(&body_bytes).expect("response body should be valid json");
        // 信封形状：{ code: 0, data: { item: { agentId, ... } }, traceId }
        assert_eq!(body_json["code"], 0);
        assert_eq!(body_json["data"]["item"]["agentId"], "agent.alpha");
    }

    /// Manifest fields the kernel projection does not model must survive the
    /// whole write/read cycle. They are what `ai_agent.agent_kind`,
    /// `runtime_family`, `distribution_*` and `category_code` derive from, and
    /// what the console uses to render a local-execution agent as a local agent
    /// with its archive (`AGENTS_AGENT_KIND_AND_RUNTIME_SPEC.md` §2, §3, §6).
    #[tokio::test]
    async fn app_create_round_trips_the_authored_manifest_extension() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);

        let mut manifest = test_manifest();
        manifest["agent_id"] = json!("agent.local");
        manifest["agent_kind"] = json!("local-execution");
        manifest["runtime"] = json!({
            "family": "harness",
            "engine": "openclaw",
            "protocol": "harness.agent.runtime.v1",
            "implementation_kind": "process-adapter",
            "implementation_type": "custom",
            "provider_id": "provider.harness.local"
        });
        manifest["distribution"] = json!({
            "kind": "archive",
            "format": "zip",
            "archiveRef": "archive.sdkwork.openclaw",
            "version": "1.0.0",
            "entrypoint": "openclaw/manifest.json",
            "installMode": "extract",
            "checksum": null
        });
        manifest["category_code"] = json!("engineering");
        manifest["authored_by"] = json!("console");
        let create_body = json!({
            "agentId": "agent.local",
            "code": "agent.local",
            "displayName": "Local",
            "manifest": manifest,
            "managementProfile": { "categoryId": "engineering" },
            "implementationProviderId": "provider.harness.local",
            "implementationKind": "process-adapter",
            "implementationType": "custom",
            "visibility": "private",
            "tags": ["engineering"],
            "requestedAt": "2026-06-01T00:00:00Z"
        });
        let request = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(create_body.to_string()))
            .expect("create request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("create request should succeed");
        assert_eq!(response.status(), StatusCode::CREATED);
        let created: Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("create body should be readable"),
        )
        .expect("create body should be json");
        let item = created["data"]["item"].clone();
        assert_eq!(item["manifest"]["agent_kind"], "local-execution");
        assert_eq!(item["manifest"]["runtime"]["family"], "harness");
        assert_eq!(
            item["manifest"]["distribution"]["archiveRef"],
            "archive.sdkwork.openclaw"
        );
        assert_eq!(item["manifest"]["category_code"], "engineering");
        assert_eq!(item["manifest"]["authored_by"], "console");

        // Retrieve and list read the same stored manifest back.
        let request = Request::builder()
            .method("GET")
            .uri("/app/v3/api/ai/agents/agent.local")
            .body(Body::empty())
            .expect("retrieve request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("retrieve request should succeed");
        assert_eq!(response.status(), StatusCode::OK);
        let retrieved: Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("retrieve body should be readable"),
        )
        .expect("retrieve body should be json");
        assert_eq!(
            retrieved["data"]["item"]["manifest"]["agent_kind"],
            "local-execution"
        );

        let request = Request::builder()
            .method("GET")
            .uri("/app/v3/api/ai/agents?page_size=50&scope=mine")
            .body(Body::empty())
            .expect("list request should be built");
        let response = app
            .oneshot(request)
            .await
            .expect("list request should succeed");
        let listed: Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("list body should be readable"),
        )
        .expect("list body should be json");
        assert_eq!(
            listed["data"]["items"][0]["manifest"]["agent_kind"],
            "local-execution"
        );
    }

    #[tokio::test]
    async fn app_update_keeps_the_manifest_extension_and_replaces_the_archive_locator() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);
        create_app_agent(&app, "agent.patch", "agent.patch").await;

        let mut manifest = test_manifest();
        manifest["agent_id"] = json!("agent.patch");
        manifest["agent_kind"] = json!("local-execution");
        manifest["runtime"] = json!({
            "family": "harness",
            "engine": "workbuddy",
            "protocol": "harness.agent.runtime.v1",
            "implementation_kind": "process-adapter",
            "implementation_type": "custom",
            "provider_id": "provider.harness.local"
        });
        manifest["distribution"] = json!({
            "kind": "archive",
            "format": "zip",
            "driveUri": "drive://archive.uploaded",
            "fileName": "workbuddy.zip",
            "sizeBytes": "2048",
            "checksum": "f".repeat(64),
            "version": "1.2.0",
            "entrypoint": "workbuddy/manifest.json",
            "installMode": "extract"
        });
        manifest["category_code"] = json!("office");
        let update_body = json!({
            "manifest": manifest,
            "managementProfile": { "categoryId": "office" },
            "expectedVersion": "1",
            "requestedAt": "2026-06-01T00:05:00Z"
        });
        let request = Request::builder()
            .method("PATCH")
            .uri("/app/v3/api/ai/agents/agent.patch")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(update_body.to_string()))
            .expect("update request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("update request should succeed");
        assert_eq!(response.status(), StatusCode::OK);
        let updated: Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("update body should be readable"),
        )
        .expect("update body should be json");
        let item = &updated["data"]["item"];
        assert_eq!(item["manifest"]["agent_kind"], "local-execution");
        assert_eq!(item["manifest"]["runtime"]["engine"], "workbuddy");
        assert_eq!(
            item["manifest"]["distribution"]["driveUri"],
            "drive://archive.uploaded"
        );
        assert_eq!(item["manifest"]["distribution"]["version"], "1.2.0");
        assert_eq!(item["manifest"]["category_code"], "office");

        // The distribution change appends one immutable package version row so
        // desktop clients can read the local package history through the
        // public `agents.versions.*` surface.
        let version_request = Request::builder()
            .method("GET")
            .uri("/app/v3/api/ai/agents/agent.patch/versions")
            .body(Body::empty())
            .expect("version list request should be built");
        let version_response = app
            .oneshot(version_request)
            .await
            .expect("version list request should succeed");
        assert_eq!(version_response.status(), StatusCode::OK);
        let versions: Value = serde_json::from_slice(
            &to_bytes(version_response.into_body(), usize::MAX)
                .await
                .expect("version list body should be readable"),
        )
        .expect("version list body should be json");
        assert_eq!(versions["data"]["items"][0]["versionId"], "version.pkg.1-2-0.1");
        assert_eq!(
            versions["data"]["items"][0]["manifest"]["distribution"]["version"],
            "1.2.0"
        );
    }

    #[tokio::test]
    async fn app_create_rejects_a_local_agent_without_an_archive() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);

        let mut manifest = test_manifest();
        manifest["agent_id"] = json!("agent.broken");
        manifest["agent_kind"] = json!("local-execution");
        let create_body = json!({
            "agentId": "agent.broken",
            "code": "agent.broken",
            "displayName": "Broken",
            "manifest": manifest,
            "visibility": "private",
            "requestedAt": "2026-06-01T00:00:00Z"
        });
        let request = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(create_body.to_string()))
            .expect("create request should be built");
        let response = app
            .oneshot(request)
            .await
            .expect("create request should be answered");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn open_api_create_and_retrieve_agent_should_work() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);

        let mut manifest = test_manifest();
        manifest["agent_id"] = json!("agent.open");
        let create_body = json!({
            "agentId": "agent.open",
            "code": "open",
            "displayName": "Open Agent",
            "description": "developer api",
            "manifest": manifest,
            "visibility": "organization",
            "tags": ["developer"],
            "requestedAt": "2026-06-01T00:00:00Z"
        });

        let request = Request::builder()
            .method("POST")
            .uri("/agent/v3/api/ai/agents")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(create_body.to_string()))
            .expect("request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("create request should succeed");
        assert_eq!(response.status(), StatusCode::CREATED);

        let request = Request::builder()
            .method("GET")
            .uri("/agent/v3/api/ai/agents/agent.open")
            .body(Body::empty())
            .expect("request should be built");
        let response = app
            .oneshot(request)
            .await
            .expect("get request should succeed");
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn app_delete_agent_uses_204_without_json_body() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);

        create_app_agent(&app, "agent.delete", "delete").await;

        let request = Request::builder()
            .method("DELETE")
            .uri("/app/v3/api/ai/agents/agent.delete")
            .body(Body::empty())
            .expect("request should be built");
        let response = app
            .oneshot(request)
            .await
            .expect("delete request should succeed");

        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let body_bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("response body should be readable");
        assert!(body_bytes.is_empty());
    }

    #[tokio::test]
    async fn agent_category_catalog_end_to_end_contract() {
        async fn put_category(
            app: axum::Router,
            category_code: &str,
            body: serde_json::Value,
        ) -> (StatusCode, serde_json::Value) {
            let request = Request::builder()
                .method("PUT")
                .uri(format!(
                    "/backend/v3/api/ai/agent_categories/{category_code}"
                ))
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string()))
                .expect("upsert request should be built");
            let response = app.oneshot(request).await.expect("upsert should succeed");
            let status = response.status();
            let bytes = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("upsert body should be readable");
            let value = if bytes.is_empty() {
                serde_json::Value::Null
            } else {
                serde_json::from_slice(&bytes).expect("upsert body should be JSON")
            };
            (status, value)
        }

        async fn get_categories(app: axum::Router, uri: &str) -> (StatusCode, serde_json::Value) {
            let request = Request::builder()
                .method("GET")
                .uri(uri)
                .body(Body::empty())
                .expect("list request should be built");
            let response = app.oneshot(request).await.expect("list should succeed");
            let status = response.status();
            let bytes = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("list body should be readable");
            let value = serde_json::from_slice(&bytes).expect("list body should be JSON");
            (status, value)
        }

        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);

        // Empty catalog.
        let (status, empty) =
            get_categories(app.clone(), "/backend/v3/api/ai/agent_categories").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(empty["data"]["items"].as_array().expect("items").len(), 0);
        assert_eq!(empty["data"]["pageInfo"]["mode"], "offset");
        assert_eq!(empty["data"]["pageInfo"]["totalItems"], "0");

        // Create a top-level category with an icon reference.
        let (status, created) = put_category(
            app.clone(),
            "education",
            json!({
                "name": "Education",
                "description": "K-12 teachers",
                "sortOrder": 2,
                "iconRef": "drive://icons/education",
                "status": "active"
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(created["data"]["item"]["categoryCode"], "education");
        assert_eq!(created["data"]["item"]["name"], "Education");
        assert_eq!(created["data"]["item"]["sortOrder"], 2);
        assert_eq!(
            created["data"]["item"]["iconRef"],
            "drive://icons/education"
        );
        assert_eq!(created["data"]["item"]["parentId"], serde_json::Value::Null);
        assert_eq!(created["data"]["item"]["lifecycleStatus"], "active");
        assert_eq!(created["data"]["item"]["version"], "0");
        assert!(created["data"]["item"]["id"].is_string());
        let parent_id = created["data"]["item"]["id"].clone();

        // Create a disabled child under the active parent.
        let (status, child) = put_category(
            app.clone(),
            "education_k12",
            json!({
                "name": "K-12",
                "parentId": parent_id,
                "sortOrder": 5,
                "status": "disabled"
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(child["data"]["item"]["parentId"], parent_id);
        assert_eq!(child["data"]["item"]["lifecycleStatus"], "disabled");
        assert_eq!(child["data"]["item"]["version"], "0");
        let child_id = child["data"]["item"]["id"].clone();

        // The catalog is at most two levels deep.
        let (status, _) = put_category(
            app.clone(),
            "education_k12_math",
            json!({
                "name": "K-12 Math",
                "parentId": child_id,
            }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        // A parent must exist and be active.
        let (status, _) = put_category(
            app.clone(),
            "orphan",
            json!({
                "name": "Orphan",
                "parentId": "999999",
            }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        let (status, _) = put_category(
            app.clone(),
            "under_disabled",
            json!({
                "name": "Under disabled",
                "parentId": child_id,
            }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        // An optimistic update keeps identity and bumps the version.
        let (status, updated) = put_category(
            app.clone(),
            "education",
            json!({
                "name": "Education & Training",
                "sortOrder": 1,
                "status": "active",
                "expectedVersion": "0"
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(updated["data"]["item"]["id"], parent_id);
        assert_eq!(updated["data"]["item"]["name"], "Education & Training");
        assert_eq!(updated["data"]["item"]["sortOrder"], 1);
        assert_eq!(updated["data"]["item"]["version"], "1");
        assert_eq!(
            updated["data"]["item"]["description"],
            serde_json::Value::Null
        );

        // A stale expectedVersion is a 409 version conflict.
        let (status, stale) = put_category(
            app.clone(),
            "education",
            json!({
                "name": "Stale update",
                "expectedVersion": "0"
            }),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(stale["code"], 40901);

        // A category cannot become its own parent.
        let (status, _) = put_category(
            app.clone(),
            "education",
            json!({
                "name": "Self parent",
                "parentId": parent_id,
            }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        // The ordered catalog lists parent and child with pagination metadata.
        let (status, listed) =
            get_categories(app.clone(), "/backend/v3/api/ai/agent_categories").await;
        assert_eq!(status, StatusCode::OK);
        let items = listed["data"]["items"].as_array().expect("items");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0]["categoryCode"], "education");
        assert_eq!(items[1]["categoryCode"], "education_k12");
        assert_eq!(listed["data"]["pageInfo"]["totalItems"], "2");
        assert_eq!(listed["data"]["pageInfo"]["hasMore"], false);

        // Free-text filter applies to code, name, and description.
        let (status, filtered) =
            get_categories(app.clone(), "/backend/v3/api/ai/agent_categories?q=educa").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            filtered["data"]["items"].as_array().expect("items").len(),
            2
        );

        let (_, missed) =
            get_categories(app.clone(), "/backend/v3/api/ai/agent_categories?q=finance").await;
        assert_eq!(missed["data"]["items"].as_array().expect("items").len(), 0);

        // Invalid category codes, missing names, and server-owned `deleted`
        // statuses are rejected as 400 problems.
        let (status, _) = put_category(app.clone(), "Upper", json!({ "name": "Bad" })).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        let (status, _) = put_category(app.clone(), "finance", json!({ "sortOrder": 1 })).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        let (status, _) = put_category(
            app,
            "finance",
            json!({ "name": "Finance", "status": "deleted" }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn execution_host_registry_end_to_end_contract() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);

        // PUT upsert registers the host (version 1).
        let upsert = json!({
            "displayName": "Docker host 01",
            "hostKind": "docker",
            "endpoint": "unix:///run/sdkwork/hosts/docker-01",
            "region": "cn-east-1",
            "maxConcurrentSessions": 4,
            "status": "active"
        });
        let request = Request::builder()
            .method("PUT")
            .uri("/backend/v3/api/ai/execution_hosts/host.docker-01")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(upsert.to_string()))
            .expect("upsert request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("upsert should succeed");
        assert_eq!(response.status(), StatusCode::OK);
        let registered: serde_json::Value =
            serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                .expect("upsert body");
        assert_eq!(registered["data"]["item"]["hostId"], "host.docker-01");
        assert_eq!(registered["data"]["item"]["version"], "1");
        assert_eq!(registered["data"]["item"]["hostKind"], "docker");
        assert_eq!(registered["data"]["item"]["maxConcurrentSessions"], 4);

        // GET one returns the registered host.
        let request = Request::builder()
            .method("GET")
            .uri("/backend/v3/api/ai/execution_hosts/host.docker-01")
            .body(Body::empty())
            .expect("get request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("get should succeed");
        assert_eq!(response.status(), StatusCode::OK);
        let fetched: serde_json::Value =
            serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                .expect("get body");
        assert_eq!(
            fetched["data"]["item"]["endpoint"],
            "unix:///run/sdkwork/hosts/docker-01"
        );

        // List (unfiltered) contains exactly the registered host.
        let request = Request::builder()
            .method("GET")
            .uri("/backend/v3/api/ai/execution_hosts")
            .body(Body::empty())
            .expect("list request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("list should succeed");
        assert_eq!(response.status(), StatusCode::OK);
        let listed: serde_json::Value =
            serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                .expect("list body");
        assert_eq!(listed["data"]["items"].as_array().expect("items").len(), 1);
        assert_eq!(listed["data"]["pageInfo"]["mode"], "offset");

        // Draining the host removes it from the active-only list, while the
        // unfiltered admin list keeps it visible with the bumped version.
        let drain = json!({
            "displayName": "Docker host 01",
            "hostKind": "docker",
            "endpoint": "unix:///run/sdkwork/hosts/docker-01",
            "region": "cn-east-1",
            "maxConcurrentSessions": 4,
            "status": "draining",
            "expectedVersion": 1
        });
        let request = Request::builder()
            .method("PUT")
            .uri("/backend/v3/api/ai/execution_hosts/host.docker-01")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(drain.to_string()))
            .expect("drain request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("drain should succeed");
        assert_eq!(response.status(), StatusCode::OK);
        let drained: serde_json::Value =
            serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                .expect("drain body");
        assert_eq!(drained["data"]["item"]["status"], "draining");
        assert_eq!(drained["data"]["item"]["version"], "2");

        let request = Request::builder()
            .method("GET")
            .uri("/backend/v3/api/ai/execution_hosts?status=active")
            .body(Body::empty())
            .expect("active list should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("active list should succeed");
        assert_eq!(response.status(), StatusCode::OK);
        let active: serde_json::Value =
            serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                .expect("active list body");
        assert_eq!(active["data"]["items"].as_array().expect("items").len(), 0);

        // Unknown host ids read as a 404 problem detail.
        let request = Request::builder()
            .method("GET")
            .uri("/backend/v3/api/ai/execution_hosts/host.missing")
            .body(Body::empty())
            .expect("missing get should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("missing get should succeed");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn app_runtime_create_operations_use_201_status() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);

        create_app_agent(&app, "agent.runtime", "runtime").await;
        create_app_provider_binding(&app, "agent.runtime").await;

        let preview_body = json!({
            "executionId": "execution.preview",
            "content": "Summarize the repository state",
            "debugMode": false,
            "model": "codex",
            "temperature": 0.2,
            "requestedAt": "2026-06-01T00:02:00Z"
        });
        let request = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents/agent.runtime/preview_responses")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(preview_body.to_string()))
            .expect("request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("preview request should succeed");
        assert_eq!(response.status(), StatusCode::CREATED);

        let optimization_body = json!({
            "executionId": "execution.prompt",
            "prompt": "Make this prompt concise",
            "requestedAt": "2026-06-01T00:03:00Z"
        });
        let request = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents/agent.runtime/prompt_optimizations")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(optimization_body.to_string()))
            .expect("request should be built");
        let response = app
            .oneshot(request)
            .await
            .expect("prompt optimization request should succeed");
        assert_eq!(response.status(), StatusCode::CREATED);
    }

    #[tokio::test]
    async fn app_delete_composition_slot_uses_204_without_json_body() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);

        create_app_agent(&app, "agent.slot-delete", "slot-delete").await;
        let slot_body = json!({
            "slotId": "slot.skill.primary",
            "slotKind": "skill",
            "targetModule": "skills",
            "targetRef": "skill.primary",
            "priority": 10,
            "enabled": true,
            "policyJson": "{}",
            "requestedAt": "2026-06-01T00:04:00Z"
        });
        let request = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents/agent.slot-delete/composition_slots")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(slot_body.to_string()))
            .expect("request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("composition slot create request should succeed");
        assert_eq!(response.status(), StatusCode::CREATED);

        let request = Request::builder()
            .method("DELETE")
            .uri("/app/v3/api/ai/agents/agent.slot-delete/composition_slots/slot.skill.primary?requestedAt=2026-06-01T00:05:00Z")
            .body(Body::empty())
            .expect("request should be built");
        let response = app
            .oneshot(request)
            .await
            .expect("composition slot delete request should succeed");

        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let body_bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("response body should be readable");
        assert!(body_bytes.is_empty());
    }

    /// The editor attaches memory through one fixed composition slot, reads it
    /// back from the slot list, and only detaches it when the user switches
    /// long-term memory off. That contract is what `agentMemoryModel` and
    /// `CompositionSlotSyncService` in the PC client implement, so the backend
    /// must round-trip the slot and honour the tri-state.
    #[tokio::test]
    async fn app_memory_slot_round_trips_and_detaches_only_when_memory_is_off() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);
        create_app_agent(&app, "agent.memory", "agent.memory").await;

        let slot_body = json!({
            "slotId": "slot.agent.memory",
            "slotKind": "memory",
            "targetModule": "memory",
            "targetRef": "4242",
            "priority": 1,
            "enabled": true,
            "policyJson": "{}",
            "requestedAt": "2026-06-01T00:04:00Z"
        });
        let request = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents/agent.memory/composition_slots")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(slot_body.to_string()))
            .expect("slot create request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("slot create request should succeed");
        assert_eq!(response.status(), StatusCode::CREATED);

        async fn memory_slots(app: axum::Router) -> Vec<Value> {
            let request = Request::builder()
                .method("GET")
                .uri("/app/v3/api/ai/agents/agent.memory/composition_slots?page_size=50")
                .body(Body::empty())
                .expect("slot list request should be built");
            let response = app
                .oneshot(request)
                .await
                .expect("slot list request should succeed");
            assert_eq!(response.status(), StatusCode::OK);
            let body: Value = serde_json::from_slice(
                &to_bytes(response.into_body(), usize::MAX)
                    .await
                    .expect("slot list body should be readable"),
            )
            .expect("slot list body should be json");
            body["data"]["items"]
                .as_array()
                .expect("slot list items")
                .iter()
                .filter(|item| item["slotKind"] == "memory")
                .cloned()
                .collect::<Vec<Value>>()
        }

        let slots = memory_slots(app.clone()).await;
        assert_eq!(slots.len(), 1);
        assert_eq!(slots[0]["targetRef"], "4242");
        assert_eq!(slots[0]["targetModule"], "memory");

        // A save that reports long-term memory on leaves the attachment alone.
        let update_body = json!({
            "managementProfile": { "memoryEnabled": true },
            "expectedVersion": "1",
            "requestedAt": "2026-06-01T00:05:00Z"
        });
        let request = Request::builder()
            .method("PATCH")
            .uri("/app/v3/api/ai/agents/agent.memory")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(update_body.to_string()))
            .expect("update request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("update request should succeed");
        assert_eq!(response.status(), StatusCode::OK);
        let request = Request::builder()
            .method("GET")
            .uri("/app/v3/api/ai/agents/agent.memory")
            .body(Body::empty())
            .expect("retrieve request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("retrieve request should succeed");
        let body: Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("retrieve body should be readable"),
        )
        .expect("retrieve body should be json");
        assert_eq!(
            body["data"]["item"]["managementProfile"]["memoryEnabled"],
            true
        );
        assert_eq!(memory_slots(app.clone()).await.len(), 1);

        // Switching it off detaches every memory slot of the agent.
        let update_body = json!({
            "managementProfile": { "memoryEnabled": false },
            "expectedVersion": "2",
            "requestedAt": "2026-06-01T00:06:00Z"
        });
        let request = Request::builder()
            .method("PATCH")
            .uri("/app/v3/api/ai/agents/agent.memory")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(update_body.to_string()))
            .expect("update request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("update request should succeed");
        assert_eq!(response.status(), StatusCode::OK);
        assert!(memory_slots(app).await.is_empty());
    }

    #[tokio::test]
    async fn app_memory_slot_rejects_a_non_memory_target_module() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);
        create_app_agent(&app, "agent.memory-pair", "agent.memory-pair").await;

        let slot_body = json!({
            "slotId": "slot.agent.memory",
            "slotKind": "memory",
            "targetModule": "drive",
            "targetRef": "4242",
            "priority": 1,
            "enabled": true,
            "policyJson": "{}",
            "requestedAt": "2026-06-01T00:04:00Z"
        });
        let request = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents/agent.memory-pair/composition_slots")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(slot_body.to_string()))
            .expect("slot create request should be built");
        let response = app
            .oneshot(request)
            .await
            .expect("slot create request should be answered");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn backend_status_update_should_work() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);

        let create_body = json!({
            "agentId": "agent.beta",
            "code": "beta",
            "displayName": "Beta",
            "description": null,
            "manifest": {
                "schema_version": "1.0.0",
                "manifest_type": "agent",
                "agent_id": "agent.beta",
                "name": "sample-agent",
                "display_name": "Sample Agent",
                "description": "sample",
                "version": "0.1.0",
                "domain": "intelligence",
                "required_capabilities": ["model.chat"],
                "optional_capabilities": ["tool.invoke"],
                "event_families": ["agent.lifecycle"],
                "owner": { "name": "sdkwork" },
                "status": "active"
            },
            "visibility": "private",
            "requestedAt": "2026-06-01T01:00:00Z"
        });

        let create_request = Request::builder()
            .method("POST")
            .uri("/backend/v3/api/ai/agents")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(create_body.to_string()))
            .expect("request should be built");
        let create_response = app
            .clone()
            .oneshot(create_request)
            .await
            .expect("create request should succeed");
        assert_eq!(create_response.status(), StatusCode::CREATED);

        let update_status_body = json!({
            "targetStatus": "active",
            "expectedVersion": "1",
            "requestedAt": "2026-06-01T01:05:00Z"
        });

        let status_request = Request::builder()
            .method("POST")
            .uri("/backend/v3/api/ai/agents/agent.beta/status")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(update_status_body.to_string()))
            .expect("request should be built");
        let status_response = app
            .oneshot(status_request)
            .await
            .expect("status request should succeed");

        assert_eq!(status_response.status(), StatusCode::OK);
        let body_bytes = to_bytes(status_response.into_body(), usize::MAX)
            .await
            .expect("response body should be readable");
        let body_json: Value =
            serde_json::from_slice(&body_bytes).expect("response body should be valid json");
        // 信封形状：{ code: 0, data: { item: { status, ... } }, traceId }
        assert_eq!(body_json["code"], 0);
        assert_eq!(body_json["data"]["item"]["status"], "active");
    }

    /// Sends one backend-administration request and decodes the envelope.
    async fn admin_send_json(
        app: &axum::Router,
        method: &str,
        uri: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut builder = Request::builder().method(method).uri(uri);
        if body.is_some() {
            builder = builder.header(CONTENT_TYPE, "application/json");
        }
        let request = builder
            .body(match body {
                Some(value) => Body::from(value.to_string()),
                None => Body::empty(),
            })
            .expect("request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("request should be served");
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("response body should read");
        let body = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).expect("response body should be json")
        };
        (status, body)
    }

    #[tokio::test]
    async fn backend_delete_soft_deletes_an_agent_through_the_status_command() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);

        let (status, body) = admin_send_json(
            &app,
            "POST",
            "/backend/v3/api/ai/agents",
            Some(create_agent_body("agent.delete.1", "delete-one")),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");

        // A stale optimistic-concurrency token refuses the delete and leaves
        // the record untouched.
        let (status, body) = admin_send_json(
            &app,
            "DELETE",
            "/backend/v3/api/ai/agents/agent.delete.1?expectedVersion=99",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        let (status, body) = admin_send_json(
            &app,
            "GET",
            "/backend/v3/api/ai/agents/agent.delete.1",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(
            "draft",
            body["data"]["item"]["status"].as_str().unwrap_or_default()
        );

        let (status, body) = admin_send_json(
            &app,
            "DELETE",
            "/backend/v3/api/ai/agents/agent.delete.1?expectedVersion=1",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(
            "deleted",
            body["data"]["item"]["status"].as_str().unwrap_or_default()
        );
        assert_eq!(
            "2",
            body["data"]["item"]["version"].as_str().unwrap_or_default()
        );

        // A soft-deleted record is no longer addressable through the read
        // surface, and its status cannot be changed again.
        let (status, _) = admin_send_json(
            &app,
            "GET",
            "/backend/v3/api/ai/agents/agent.delete.1",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let (status, _) = admin_send_json(
            &app,
            "DELETE",
            "/backend/v3/api/ai/agents/agent.delete.1",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let (status, _) = admin_send_json(
            &app,
            "DELETE",
            "/backend/v3/api/ai/agents/agent.unknown",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        // Soft delete stays reversible through the existing restore command.
        let (status, body) = admin_send_json(
            &app,
            "POST",
            "/backend/v3/api/ai/agents/agent.delete.1/restore",
            Some(json!({
                "expectedVersion": "2",
                "requestedAt": "2026-06-01T02:00:00Z",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(
            "active",
            body["data"]["item"]["status"].as_str().unwrap_or_default()
        );
    }

    #[tokio::test]
    async fn backend_bulk_status_reports_per_agent_outcomes_without_bypassing_transitions() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);

        for (agent_id, code) in [
            ("agent.bulk.1", "bulk-one"),
            ("agent.bulk.2", "bulk-two"),
            ("agent.bulk.3", "bulk-three"),
        ] {
            let (status, body) = admin_send_json(
                &app,
                "POST",
                "/backend/v3/api/ai/agents",
                Some(create_agent_body(agent_id, code)),
            )
            .await;
            assert_eq!(status, StatusCode::CREATED, "{body}");
        }

        // One stale version fails on its own; the other transition applies.
        // The duplicated id is one intent, not a second mutation.
        let (status, body) = admin_send_json(
            &app,
            "POST",
            "/backend/v3/api/ai/agents/bulk_status",
            Some(json!({
                "agentIds": ["agent.bulk.1", "agent.bulk.2", "agent.bulk.1"],
                "targetStatus": "active",
                "expectedVersions": {
                    "agent.bulk.1": "1",
                    "agent.bulk.2": "99",
                },
                "requestedAt": "2026-06-01T03:00:00Z",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(2, body["data"]["total"].as_u64().unwrap_or(0));
        assert_eq!(1, body["data"]["succeeded"].as_u64().unwrap_or(0));
        assert_eq!(1, body["data"]["failed"].as_u64().unwrap_or(0));
        let items = body["data"]["items"]
            .as_array()
            .expect("bulk items must be an array");
        let first = items
            .iter()
            .find(|item| item["agentId"] == "agent.bulk.1")
            .expect("first result");
        assert_eq!(true, first["ok"].as_bool().unwrap_or(false));
        assert_eq!("active", first["status"].as_str().unwrap_or_default());
        assert_eq!("2", first["version"].as_str().unwrap_or_default());
        let second = items
            .iter()
            .find(|item| item["agentId"] == "agent.bulk.2")
            .expect("second result");
        assert_eq!(false, second["ok"].as_bool().unwrap_or(true));
        assert_eq!(409, second["error"]["httpStatus"].as_u64().unwrap_or(0));
        assert!(!second["error"]["message"]
            .as_str()
            .unwrap_or_default()
            .is_empty());

        // The refusal is the command's own transition table: draft cannot move
        // to disabled directly, and the record keeps its status.
        let (status, body) = admin_send_json(
            &app,
            "POST",
            "/backend/v3/api/ai/agents/bulk_status",
            Some(json!({
                "agentIds": ["agent.bulk.3"],
                "targetStatus": "disabled",
                "requestedAt": "2026-06-01T03:05:00Z",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(1, body["data"]["failed"].as_u64().unwrap_or(0));
        assert_eq!(
            400,
            body["data"]["items"][0]["error"]["httpStatus"]
                .as_u64()
                .unwrap_or(0)
        );
        let (status, body) =
            admin_send_json(&app, "GET", "/backend/v3/api/ai/agents/agent.bulk.3", None).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(
            "draft",
            body["data"]["item"]["status"].as_str().unwrap_or_default()
        );

        // The same command is the bulk soft delete: every row reaches deleted.
        let (status, body) = admin_send_json(
            &app,
            "POST",
            "/backend/v3/api/ai/agents/bulk_status",
            Some(json!({
                "agentIds": ["agent.bulk.1", "agent.bulk.2", "agent.bulk.3"],
                "targetStatus": "deleted",
                "requestedAt": "2026-06-01T03:10:00Z",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(3, body["data"]["succeeded"].as_u64().unwrap_or(0), "{body}");
        assert_eq!(0, body["data"]["failed"].as_u64().unwrap_or(0), "{body}");
        for agent_id in ["agent.bulk.1", "agent.bulk.2", "agent.bulk.3"] {
            let (status, _) = admin_send_json(
                &app,
                "GET",
                &format!("/backend/v3/api/ai/agents/{agent_id}"),
                None,
            )
            .await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{agent_id}");
        }

        // Envelope validation happens before any mutation. An empty id list
        // is the tenant-wide mode, which only accepts the active/disabled
        // pair — `deleted` stays an explicit-ids-only target.
        let (status, body) = admin_send_json(
            &app,
            "POST",
            "/backend/v3/api/ai/agents/bulk_status",
            Some(json!({"agentIds": [], "targetStatus": "deleted"})),
        )
        .await;
        assert_eq!(StatusCode::BAD_REQUEST, status, "{body}");
        let (status, body) = admin_send_json(
            &app,
            "POST",
            "/backend/v3/api/ai/agents/bulk_status",
            Some(json!({"agentIds": ["agent.bulk.1"], "targetStatus": "nonsense"})),
        )
        .await;
        assert_eq!(StatusCode::BAD_REQUEST, status, "{body}");

        // A repeated id is deduplicated into one command, which now reports the
        // already-deleted record as its own failure row.
        let (status, body) = admin_send_json(
            &app,
            "POST",
            "/backend/v3/api/ai/agents/bulk_status",
            Some(json!({
                "agentIds": ["agent.bulk.1", "agent.bulk.1"],
                "targetStatus": "active",
            })),
        )
        .await;
        assert_eq!(StatusCode::OK, status, "{body}");
        assert_eq!(1, body["data"]["total"].as_u64().unwrap_or(0));
        assert_eq!(1, body["data"]["failed"].as_u64().unwrap_or(0));
    }

    #[tokio::test]
    async fn app_project_and_agent_engine_lists_allow_read_only_subjects() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let read_context = AgentRequestContext::new("100001", "100")
            .with_organization_id("0")
            .with_subject_id("100")
            .with_roles(["ai.agents.read"]);
        let app = build_test_router_with_context(state, read_context);

        for uri in [
            "/app/v3/api/ai/agent_engines",
            "/app/v3/api/ai/projects?page=1&page_size=20",
        ] {
            let request = Request::builder()
                .method("GET")
                .uri(uri)
                .body(Body::empty())
                .expect("request should be built");
            let response = app
                .clone()
                .oneshot(request)
                .await
                .expect("list request should succeed");
            assert_eq!(response.status(), StatusCode::OK, "GET {uri}");
        }
    }

    #[tokio::test]
    async fn app_user_can_create_project_with_use_permission() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app_user_context = AgentRequestContext::new("100001", "100")
            .with_organization_id("0")
            .with_subject_id("100")
            .with_roles(["ai.agents.read", "ai.agents.use"]);
        let app = build_test_router_with_context(state, app_user_context);
        let request = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/projects")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "projectId": "project.app-user",
                    "name": "BirdCoder project"
                })
                .to_string(),
            ))
            .expect("request should be built");

        let response = app
            .oneshot(request)
            .await
            .expect("project create request should succeed");
        assert_eq!(response.status(), StatusCode::CREATED);
    }

    #[tokio::test]
    async fn app_project_list_supports_workspace_scoped_exact_name_lookup() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app_user_context = AgentRequestContext::new("100001", "100")
            .with_organization_id("0")
            .with_subject_id("100")
            .with_roles(["ai.agents.read", "ai.agents.use"]);
        let app = build_test_router_with_context(state, app_user_context);

        let mut workspace_id = String::new();
        for (project_id, name) in [
            ("project.exact-name", "Alpha Project"),
            ("project.exact-name-prefix", "Alpha Project Extra"),
        ] {
            let request = Request::builder()
                .method("POST")
                .uri("/app/v3/api/ai/projects")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "projectId": project_id,
                        "name": name
                    })
                    .to_string(),
                ))
                .unwrap();
            let response = app.clone().oneshot(request).await.unwrap();
            assert_eq!(response.status(), StatusCode::CREATED);
            let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
            let payload: Value = serde_json::from_slice(&body).unwrap();
            workspace_id = payload["data"]["item"]["workspaceId"]
                .as_str()
                .unwrap()
                .to_string();
        }

        let request = Request::builder()
            .method("GET")
            .uri(format!(
                "/app/v3/api/ai/projects?workspace_id={workspace_id}&name_exact=alpha%20project&page=1&page_size=20"
            ))
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let payload: Value = serde_json::from_slice(&body).unwrap();
        let items = payload["data"]["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["projectId"], "project.exact-name");
        assert_eq!(payload["data"]["pageInfo"]["totalItems"], "1");

        let request = Request::builder()
            .method("GET")
            .uri("/app/v3/api/ai/projects?name_exact=Alpha%20Project&page=1&page_size=20")
            .body(Body::empty())
            .unwrap();
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn app_session_list_routes_are_read_only_and_cwd_ambiguity_is_a_client_error() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        )
        .with_provider_session_cwd_resolver(std::sync::Arc::new(
            AmbiguousProviderSessionProjectCwdResolver,
        ));
        let app = build_test_router(state);
        create_app_agent(&app, "agent.alpha", "alpha").await;

        let create_project = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/projects")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "projectId": "project.sessions",
                    "name": "Project sessions",
                    "defaultAgentId": "agent.alpha"
                })
                .to_string(),
            ))
            .unwrap();
        let response = app.clone().oneshot(create_project).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let payload: Value = serde_json::from_slice(&body).unwrap();
        let workspace_id = payload["data"]["item"]["workspaceId"]
            .as_str()
            .expect("created project must expose its workspaceId")
            .to_string();

        let empty_list = Request::builder()
            .method("GET")
            .uri("/app/v3/api/ai/projects/project.sessions/sessions?page_size=20")
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(empty_list).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let payload: Value = serde_json::from_slice(&body).unwrap();
        assert!(payload["data"]["items"].as_array().unwrap().is_empty());

        let synchronize = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/projects/project.sessions/sessions/synchronize")
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(synchronize).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let problem: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(problem["status"], StatusCode::BAD_REQUEST.as_u16());
        assert!(problem["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("multiple desktop roots")));

        let create_session = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/projects/project.sessions/sessions")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "sessionId": "session.project-scoped",
                    "sessionKind": "coding",
                    "entrySurface": "pc",
                    "idempotencyKey": "create-session.project-scoped",
                    "payloadHash": "sha256:create-session.project-scoped",
                    "requestedAt": "2026-07-26T00:00:00Z"
                })
                .to_string(),
            ))
            .unwrap();
        let response = app.clone().oneshot(create_session).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let payload: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(payload["data"]["item"]["projectId"], "project.sessions");
        assert_eq!(payload["data"]["item"]["agentId"], "agent.alpha");

        let retrieve_project_session = Request::builder()
            .method("GET")
            .uri("/app/v3/api/ai/projects/project.sessions/sessions/session.project-scoped")
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(retrieve_project_session).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let payload: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            payload["data"]["item"]["sessionId"],
            "session.project-scoped"
        );
        assert_eq!(payload["data"]["item"]["projectId"], "project.sessions");

        let retrieve_from_wrong_project = Request::builder()
            .method("GET")
            .uri("/app/v3/api/ai/projects/project.other/sessions/session.project-scoped")
            .body(Body::empty())
            .unwrap();
        let response = app
            .clone()
            .oneshot(retrieve_from_wrong_project)
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        let create_second_project = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/projects")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "projectId": "project.sessions-secondary",
                    "workspaceId": workspace_id,
                    "name": "Secondary project"
                })
                .to_string(),
            ))
            .unwrap();
        let response = app.clone().oneshot(create_second_project).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);

        let create_second_session = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/projects/project.sessions-secondary/sessions")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "agentId": "agent.alpha",
                    "sessionId": "session.workspace-secondary",
                    "sessionKind": "assistant",
                    "entrySurface": "pc",
                    "idempotencyKey": "create-session.workspace-secondary",
                    "payloadHash": "sha256:create-session.workspace-secondary",
                    "requestedAt": "2026-07-26T00:00:01Z"
                })
                .to_string(),
            ))
            .unwrap();
        let response = app.clone().oneshot(create_second_session).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);

        let list = Request::builder()
            .method("GET")
            .uri(
                "/app/v3/api/ai/projects/project.sessions/sessions?page_size=20&status=active&include_archived=false",
            )
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(list).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let payload: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(payload["data"]["items"].as_array().unwrap().len(), 1);
        assert_eq!(
            payload["data"]["items"][0]["sessionId"],
            "session.project-scoped"
        );

        let missing_state_list = Request::builder()
            .method("GET")
            .uri("/app/v3/api/ai/agents/agent.alpha/sessions/user_states?session_ids=session.missing&include_hidden=true&page=1&page_size=20")
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(missing_state_list).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let payload: Value = serde_json::from_slice(&body).unwrap();
        assert!(payload["data"]["items"].as_array().unwrap().is_empty());

        for (uri, expected_session_count) in [
            (
                "/app/v3/api/ai/agents/agent.alpha/sessions?page_size=20&include_archived=false"
                    .to_string(),
                2,
            ),
            (
                format!(
                    "/app/v3/api/ai/workspaces/{workspace_id}/sessions?page_size=20&include_archived=false"
                ),
                2,
            ),
        ] {
            let list = Request::builder()
                .method("GET")
                .uri(&uri)
                .body(Body::empty())
                .unwrap();
            let response = app.clone().oneshot(list).await.unwrap();
            assert_eq!(response.status(), StatusCode::OK, "GET {uri}");
            let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
            let payload: Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(
                payload["data"]["items"].as_array().unwrap().len(),
                expected_session_count,
                "GET {uri} must return its complete scoped page"
            );
        }

        let invalid_query = Request::builder()
            .method("GET")
            .uri("/app/v3/api/ai/projects/project.sessions/sessions?projectId=project.sessions")
            .body(Body::empty())
            .unwrap();
        let response = app.oneshot(invalid_query).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn project_session_synchronize_enqueues_background_run_and_serves_cache_hits() {
        use crate::provider_session_sync::read_completed_provider_session_sync;

        crate::provider_session_sync::reset_provider_session_sync_cache_for_testing();
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state.clone());
        create_app_agent(&app, "agent.sync-async", "sync-async").await;

        let create_project = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/projects")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "projectId": "project.sync-async",
                    "name": "Sync async project",
                    "defaultAgentId": "agent.sync-async"
                })
                .to_string(),
            ))
            .unwrap();
        let response = app.clone().oneshot(create_project).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);

        // Cold request: the run is enqueued on a background worker instead of
        // occupying the HTTP request → 202 accepted.
        let synchronize = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/projects/project.sync-async/sessions/synchronize")
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(synchronize).await.unwrap();
        assert_eq!(response.status(), StatusCode::ACCEPTED);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let payload: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(payload["data"]["item"]["status"], "accepted");
        assert_eq!(payload["data"]["item"]["projectId"], "project.sync-async");

        // Seed the completed outcome deterministically (the background worker
        // is best-effort; the no-engine-host run records the skipped outcome
        // synchronously here), then verify the refresh-cache fast path.
        let subject = PolicySubject {
            subject_id: "100".to_string(),
            tenant_id: "100001".to_string(),
            roles: vec!["ai.agents.manage".to_string()],
        };
        let service = Arc::clone(&state.service);
        let project = service
            .get_project(GetProjectCommand {
                tenant_id: 100001,
                organization_id: 0,
                project_id: "project.sync-async".to_string(),
                owner_scope: Some(100),
                requested_by: subject.clone(),
            })
            .expect("project must exist");
        crate::provider_session_sync::synchronize_project_provider_sessions(
            Arc::clone(&service),
            &project,
            subject,
        )
        .expect("no-engine-host synchronization must settle with a skipped issue");
        let cache_key = format!("100001/0/100:project.sync-async");
        assert!(
            read_completed_provider_session_sync(&cache_key).is_some(),
            "the completed outcome must be recorded"
        );
        let response = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/projects/project.sync-async/sessions/synchronize")
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(response).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let payload: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(payload["data"]["item"]["status"], "completed");
        assert_eq!(payload["data"]["item"]["projectId"], "project.sync-async");
        assert!(
            payload["data"]["item"]["issues"]
                .as_array()
                .is_some_and(|issues| !issues.is_empty()),
            "the no-engine-host run must record a bounded aggregate issue"
        );
    }

    #[tokio::test]
    async fn read_only_subject_cannot_create_project() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let read_context = AgentRequestContext::new("100001", "100")
            .with_organization_id("0")
            .with_subject_id("100")
            .with_roles(["ai.agents.read"]);
        let app = build_test_router_with_context(state, read_context);
        let request = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/projects")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(json!({ "name": "Denied project" }).to_string()))
            .expect("request should be built");

        let response = app
            .oneshot(request)
            .await
            .expect("project create request should complete");
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    #[test]
    fn request_scope_rejects_zero_tenant_context() {
        let scope = RequestScope::from_context(AgentRequestContext::new("0", "100"));
        let err = scope
            .tenant_id_u64()
            .expect_err("tenant_id 0 must be rejected at the service scope boundary");
        assert!(err.message.contains("greater than 0"));
    }

    #[tokio::test]
    async fn app_session_user_state_routes_use_trusted_scope_and_optimistic_version() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state.clone());
        create_app_agent(&app, "agent.alpha", "alpha").await;

        let create_session = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents/agent.alpha/sessions")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "sessionId": "session.user-state",
                    "sessionKind": "assistant",
                    "entrySurface": "api",
                    "title": "User state contract",
                    "idempotencyKey": "create-session.user-state",
                    "payloadHash": "sha256:create-session.user-state",
                    "requestedAt": "2026-07-19T00:00:00Z"
                })
                .to_string(),
            ))
            .unwrap();
        let response = app.clone().oneshot(create_session).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);

        with_service(&state, |service| {
            service.create_session_item(crate::application::CreateSessionItemCommand {
                tenant_id: 100_001,
                organization_id: 0,
                session_id: "session.user-state".to_string(),
                item_id: "item.assistant".to_string(),
                kind: crate::domain::AgentSessionItemKind::AssistantOutput,
                content: "Assistant answer".to_string(),
                content_type: "text/plain".to_string(),
                input_tokens: 0,
                output_tokens: 2,
                model_id: None,
                provider_id: None,
                provider_payload_json: None,
                parent_item_id: None,
                requested_by: sdkwork_agent_kernel::PolicySubject::new("u-1", "100001")
                    .with_role("ai.agents.manage"),
                requested_at: "2026-07-19T00:00:01Z".to_string(),
            })
        })
        .await
        .expect("assistant item fixture should be created");

        let pin = Request::builder()
            .method("PATCH")
            .uri("/app/v3/api/ai/agents/agent.alpha/sessions/session.user-state/user_state")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(json!({ "pinned": true }).to_string()))
            .unwrap();
        let response = app.clone().oneshot(pin).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let payload: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(payload["data"]["item"]["resourceId"], "session.user-state");
        assert_eq!(payload["data"]["item"]["version"], "0");
        assert!(payload["data"]["item"]["pinnedAt"].is_string());
        assert!(payload["data"]["item"].get("hiddenAt").is_none());

        let list = Request::builder()
            .method("GET")
            .uri("/app/v3/api/ai/agents/agent.alpha/sessions/user_states?pinned_only=true&page=1")
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(list).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let payload: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(payload["data"]["items"].as_array().unwrap().len(), 1);

        let missing_version = Request::builder()
            .method("PATCH")
            .uri("/app/v3/api/ai/agents/agent.alpha/sessions/session.user-state/user_state")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(json!({ "pinned": false }).to_string()))
            .unwrap();
        let response = app.clone().oneshot(missing_version).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let unpin = Request::builder()
            .method("PATCH")
            .uri("/app/v3/api/ai/agents/agent.alpha/sessions/session.user-state/user_state")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({ "pinned": false, "expectedVersion": "0" }).to_string(),
            ))
            .unwrap();
        let response = app.clone().oneshot(unpin).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let payload: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(payload["data"]["item"]["version"], "1");
        assert!(payload["data"]["item"].get("pinnedAt").is_none());

        let feedback = Request::builder()
            .method("PATCH")
            .uri("/app/v3/api/ai/agents/agent.alpha/sessions/session.user-state/items/item.assistant/feedback")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(json!({ "rating": "up" }).to_string()))
            .unwrap();
        let response = app.clone().oneshot(feedback).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let payload: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(payload["data"]["item"]["rating"], "up");
        assert_eq!(payload["data"]["item"]["version"], "0");

        let feedback_list = Request::builder()
            .method("GET")
            .uri("/app/v3/api/ai/agents/agent.alpha/sessions/session.user-state/item_feedback")
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(feedback_list).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let payload: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(payload["data"]["items"].as_array().unwrap().len(), 1);

        let clear_feedback = Request::builder()
            .method("PATCH")
            .uri("/app/v3/api/ai/agents/agent.alpha/sessions/session.user-state/items/item.assistant/feedback")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({ "clearFeedback": true, "expectedVersion": "0" }).to_string(),
            ))
            .unwrap();
        let response = app.clone().oneshot(clear_feedback).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let payload: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(payload["data"]["item"]["version"], "1");
        assert!(payload["data"]["item"]["deletedAt"].is_string());
    }

    #[tokio::test]
    async fn app_session_item_get_is_read_only_and_post_synchronization_is_cursor_bounded() {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state.clone());
        create_app_agent(&app, "agent.alpha", "alpha").await;

        let create_session = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents/agent.alpha/sessions")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "sessionId": "session.item-sync-contract",
                    "sessionKind": "assistant",
                    "entrySurface": "api",
                    "title": "Session item synchronization contract",
                    "idempotencyKey": "create-session.item-sync-contract",
                    "payloadHash": "sha256:create-session.item-sync-contract",
                    "requestedAt": "2026-07-30T00:00:00Z"
                })
                .to_string(),
            ))
            .expect("create Session request");
        let response = app.clone().oneshot(create_session).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);

        with_service(&state, |service| {
            service.create_session_item(crate::application::CreateSessionItemCommand {
                tenant_id: 100_001,
                organization_id: 0,
                session_id: "session.item-sync-contract".to_string(),
                item_id: "item.item-sync-contract".to_string(),
                kind: crate::domain::AgentSessionItemKind::AssistantOutput,
                content: "Canonical Session Item".to_string(),
                content_type: "text/plain".to_string(),
                input_tokens: 0,
                output_tokens: 3,
                model_id: None,
                provider_id: None,
                provider_payload_json: None,
                parent_item_id: None,
                requested_by: sdkwork_agent_kernel::PolicySubject::new("100", "100001")
                    .with_role("ai.agents.manage"),
                requested_at: "2026-07-30T00:00:01Z".to_string(),
            })
        })
        .await
        .expect("Session Item fixture");

        let item_window_uri = "/app/v3/api/ai/agents/agent.alpha/sessions/\
            session.item-sync-contract/items?page_size=50&sort=-sequence"
            .replace(char::is_whitespace, "");
        let synchronization_uri = "/app/v3/api/ai/agents/agent.alpha/sessions/\
            session.item-sync-contract/items/synchronize"
            .replace(char::is_whitespace, "");
        let read_window = |method: &str, uri: &str| {
            Request::builder()
                .method(method)
                .uri(uri)
                .body(Body::empty())
                .expect("Session Item window request")
        };

        let response = app
            .clone()
            .oneshot(read_window("GET", &item_window_uri))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
        let get_payload: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(get_payload["data"]["pageInfo"]["mode"], "cursor");
        assert_eq!(get_payload["data"]["pageInfo"]["hasMore"], false);
        assert_eq!(
            get_payload["data"]["items"][0]["itemId"],
            "item.item-sync-contract"
        );

        // The synchronization command reports its best-effort outcome and
        // never returns the item window (API_SPEC §14.1.3); a non-agent engine
        // Session reports a skipped synchronization instead of hiding it.
        let response = app
            .clone()
            .oneshot(read_window("POST", &synchronization_uri))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
        let synchronization_payload: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            synchronization_payload["data"],
            json!({
                "item": {
                    "status": "not-provider-session",
                    "importedItemCount": "0",
                }
            })
        );

        let response = app
            .clone()
            .oneshot(read_window(
                "POST",
                &format!("{synchronization_uri}?cursor=continuation-token"),
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);

        let response = app
            .oneshot(read_window("GET", &item_window_uri))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
        let repeated_get_payload: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(repeated_get_payload["data"], get_payload["data"]);
    }

    async fn create_app_agent_with_roles(
        app: &axum::Router,
        agent_id: &str,
        code: &str,
        allowed_role_codes: &[&str],
    ) {
        let mut body = create_agent_body(agent_id, code);
        body["allowedRoleCodes"] = json!(allowed_role_codes);
        let request = Request::builder()
            .method("POST")
            .uri("/app/v3/api/ai/agents")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .expect("request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("create request should succeed");
        assert_eq!(response.status(), StatusCode::CREATED);
    }

    async fn list_agent_ids_at(app: &axum::Router, uri: &str) -> Vec<String> {
        let request = Request::builder()
            .method("GET")
            .uri(uri)
            .body(Body::empty())
            .expect("request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("list request should succeed");
        assert_eq!(response.status(), StatusCode::OK, "list uri: {uri}");
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("response body should be readable");
        let payload: Value =
            serde_json::from_slice(&bytes).expect("list response should be a JSON envelope");
        let mut agent_ids = payload["data"]["items"]
            .as_array()
            .expect("items should be an array")
            .iter()
            .map(|item| {
                item["agentId"]
                    .as_str()
                    .expect("agent item should carry agentId")
                    .to_string()
            })
            .collect::<Vec<_>>();
        agent_ids.sort();
        agent_ids
    }

    async fn seeded_agent_scope_router() -> axum::Router {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let app = build_test_router(state);
        create_app_agent_with_roles(&app, "agent.alpha", "alpha", &[]).await;
        create_app_agent_with_roles(&app, "agent.beta", "beta", &["org_admin"]).await;
        create_app_agent_with_roles(&app, "agent.gamma", "gamma", &["org_finance"]).await;
        app
    }

    #[tokio::test]
    async fn agent_list_all_data_view_returns_every_agent_for_both_surfaces() {
        let app = seeded_agent_scope_router().await;
        let expected = vec![
            "agent.alpha".to_string(),
            "agent.beta".to_string(),
            "agent.gamma".to_string(),
        ];

        assert_eq!(
            list_agent_ids_at(&app, "/app/v3/api/ai/agents?page_size=50").await,
            expected
        );
        assert_eq!(
            list_agent_ids_at(&app, "/backend/v3/api/ai/agents?page_size=50").await,
            expected
        );
        // The `all` category sentinel is still the all-data view.
        assert_eq!(
            list_agent_ids_at(&app, "/app/v3/api/ai/agents?page_size=50&categoryCode=all").await,
            expected
        );
        assert_eq!(
            list_agent_ids_at(
                &app,
                "/backend/v3/api/ai/agents?page_size=50&category_code=all&role_codes="
            )
            .await,
            expected
        );
    }

    #[tokio::test]
    async fn agent_list_role_scope_keeps_open_agents_and_the_named_role() {
        let app = seeded_agent_scope_router().await;

        // snake_case wire name (API_SPEC section 14.1.1) on the backend surface.
        assert_eq!(
            list_agent_ids_at(
                &app,
                "/backend/v3/api/ai/agents?page_size=50&role_codes=org_finance"
            )
            .await,
            vec!["agent.alpha".to_string(), "agent.gamma".to_string()]
        );
        // An unrelated role keeps only the open agent.
        assert_eq!(
            list_agent_ids_at(
                &app,
                "/backend/v3/api/ai/agents?page_size=50&role_codes=org_operations"
            )
            .await,
            vec!["agent.alpha".to_string()]
        );
    }

    async fn send_agent_test_json(
        app: &axum::Router,
        method: &str,
        uri: &str,
        body: Value,
    ) -> (StatusCode, Value) {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .expect("request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("request should be served");
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("response body should read");
        let body = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).expect("response body should be json")
        };
        (status, body)
    }

    async fn create_market_agent(
        app: &axum::Router,
        agent_id: &str,
        code: &str,
        allowed_role_codes: &[&str],
    ) {
        let mut body = create_agent_body(agent_id, code);
        body["visibility"] = json!("public");
        body["allowedRoleCodes"] = json!(allowed_role_codes);
        let (status, created) =
            send_agent_test_json(app, "POST", "/backend/v3/api/ai/agents", body).await;
        assert_eq!(status, StatusCode::CREATED, "{created}");
        let version = created["data"]["item"]["version"]
            .as_str()
            .expect("created agent version")
            .to_string();
        let (status, published) = send_agent_test_json(
            app,
            "POST",
            &format!("/backend/v3/api/ai/agents/{agent_id}/status"),
            json!({
                "targetStatus": "active",
                "expectedVersion": version,
                "requestedAt": "2026-06-01T00:01:00Z"
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{published}");
    }

    async fn seeded_market_agent_state(enabled: bool) -> AgentHttpState {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let setup = build_test_router(state.clone());
        create_market_agent(&setup, "agent.alpha", "alpha", &[]).await;
        create_market_agent(&setup, "agent.beta", "beta", &["org_admin"]).await;
        create_market_agent(&setup, "agent.gamma", "gamma", &["org_finance"]).await;
        create_market_agent(&setup, "agent.delta", "delta", &[]).await;
        if enabled {
            let (status, body) = send_agent_test_json(
                &setup,
                "PUT",
                "/backend/v3/api/ai/agents/visibility_policy",
                json!({
                    "roleRestrictionEnabled": true,
                    "expectedVersion": "1"
                }),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
        }
        state
    }

    fn app_agent_router_with_viewer_roles(
        state: AgentHttpState,
        viewer_roles: &[&str],
    ) -> axum::Router {
        let context = AgentRequestContext::new("100001", "100")
            .with_organization_id("0")
            .with_subject_id("100")
            .with_roles(["ai.agents.read", "ai.agents.use", "ai.agents.manage"])
            .with_viewer_role_codes(viewer_roles.iter().map(|role| (*role).to_owned()))
            .with_trace_id("trace-test-fixed")
            .with_request_id("req-test-fixed");
        build_combined_routes()
            .with_state(state)
            .layer(Extension(context))
            .layer(Extension(test_web_context()))
    }

    async fn agent_page_at(app: &axum::Router, uri: &str) -> Value {
        let request = Request::builder()
            .method("GET")
            .uri(uri)
            .body(Body::empty())
            .expect("request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("list request should succeed");
        assert_eq!(response.status(), StatusCode::OK, "list uri: {uri}");
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("response body should be readable");
        serde_json::from_slice(&bytes).expect("list response should be a JSON envelope")
    }

    #[tokio::test]
    async fn app_agent_market_uses_server_viewer_roles_and_ignores_client_role_claims() {
        let state = seeded_market_agent_state(true).await;

        // The principal's permission scopes are not role codes: org_finance
        // sees the finance-granted agent because it is in viewer_role_codes.
        let app = app_agent_router_with_viewer_roles(state.clone(), &["org_finance"]);
        let page = agent_page_at(
            &app,
            "/app/v3/api/ai/agents?scope=market&page_size=2&page=1",
        )
        .await;
        let first_ids = page["data"]["items"]
            .as_array()
            .expect("items")
            .iter()
            .map(|item| item["agentId"].as_str().expect("agent id").to_string())
            .collect::<Vec<_>>();
        assert_eq!(first_ids.len(), 2);
        assert_eq!(page["data"]["pageInfo"]["totalItems"], "3");
        assert_eq!(page["data"]["pageInfo"]["totalPages"], 2);
        assert_eq!(page["data"]["pageInfo"]["hasMore"], true);
        let page_two = agent_page_at(
            &app,
            "/app/v3/api/ai/agents?scope=market&page_size=2&page=2",
        )
        .await;
        let second_ids = page_two["data"]["items"]
            .as_array()
            .expect("items")
            .iter()
            .map(|item| item["agentId"].as_str().expect("agent id").to_string())
            .collect::<Vec<_>>();
        assert_eq!(second_ids.len(), 1);
        let mut combined = first_ids;
        combined.extend(second_ids);
        combined.sort();
        assert_eq!(combined, vec!["agent.alpha", "agent.delta", "agent.gamma"]);
        assert_eq!(page_two["data"]["pageInfo"]["totalItems"], "3");
        assert_eq!(page_two["data"]["pageInfo"]["hasMore"], false);

        // A client-supplied role selector is no longer part of the app query
        // contract and cannot widen the server decision.
        let request = Request::builder()
            .method("GET")
            .uri("/app/v3/api/ai/agents?scope=market&roleCodes=org_admin")
            .body(Body::empty())
            .expect("request should be built");
        let response = app.clone().oneshot(request).await.expect("response");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        // No IAM roles: only open records, never the restricted one.
        let no_roles = app_agent_router_with_viewer_roles(state.clone(), &[]);
        let page =
            agent_page_at(&no_roles, "/app/v3/api/ai/agents?scope=market&page_size=50").await;
        let mut ids = page["data"]["items"]
            .as_array()
            .expect("items")
            .iter()
            .map(|item| item["agentId"].as_str().expect("agent id").to_string())
            .collect::<Vec<_>>();
        ids.sort();
        assert_eq!(ids, vec!["agent.alpha", "agent.delta"]);
        assert_eq!(page["data"]["pageInfo"]["totalItems"], "2");

        // A matching IAM role adds exactly its granted record.
        let admin = app_agent_router_with_viewer_roles(state, &["org_admin"]);
        let page = agent_page_at(&admin, "/app/v3/api/ai/agents?scope=market&page_size=50").await;
        let mut ids = page["data"]["items"]
            .as_array()
            .expect("items")
            .iter()
            .map(|item| item["agentId"].as_str().expect("agent id").to_string())
            .collect::<Vec<_>>();
        ids.sort();
        assert_eq!(ids, vec!["agent.alpha", "agent.beta", "agent.delta"]);
        assert_eq!(page["data"]["pageInfo"]["totalItems"], "3");
    }

    #[tokio::test]
    async fn agent_list_category_filter_narrows_and_composes_with_the_role_scope() {
        let app = seeded_agent_scope_router().await;

        // None of the agents declares a category, so a specific category filter
        // removes every agent instead of leaving the listing untouched.
        assert!(list_agent_ids_at(
            &app,
            "/app/v3/api/ai/agents?page_size=50&categoryCode=engineering"
        )
        .await
        .is_empty());

        // The filters compose: the role scope still applies under a category filter.
        assert!(list_agent_ids_at(
            &app,
            "/backend/v3/api/ai/agents?page_size=50&category_code=engineering&role_codes=org_admin"
        )
        .await
        .is_empty());
        // The role scope alone keeps the open agent plus the named role.
        assert_eq!(
            list_agent_ids_at(
                &app,
                "/backend/v3/api/ai/agents?page_size=50&category_code=all&role_codes=org_admin"
            )
            .await,
            vec!["agent.alpha".to_string(), "agent.beta".to_string()]
        );
    }

    #[test]
    fn list_agents_query_params_parse_the_wire_category_and_role_codes() {
        let query: ListAgentsQueryParams =
            serde_urlencoded::from_str("category_code=all&role_codes=org_admin,org_operations")
                .expect("list query string parses");
        assert_eq!(query.category_code.as_deref(), Some("all"));
        assert_eq!(
            query.role_codes.as_deref(),
            Some("org_admin,org_operations")
        );

        let command = ListAgentsRequestDto {
            tenant_id: "100001".to_string(),
            organization_id: None,
            owner_user_id: None,
            include_deleted: false,
            search_query: None,
            visibility: None,
            category_code: query.category_code,
            role_codes: query.role_codes,
            pagination: PaginationParams::default(),
        }
        .into_command(PolicySubject::new("u-1", "100001"))
        .expect("list request should map");

        let filter = command.query.catalog_view;
        // `all` keeps every category, while the role scope still narrows.
        assert_eq!(filter.category_code(), None);
        assert!(!filter.is_all_data());
        assert_eq!(
            filter.role_codes(),
            vec!["org_admin".to_string(), "org_operations".to_string()]
        );
    }

    fn summary_agent_record(
        id: u64,
        agent_id: &str,
        tenant_id: u64,
        organization_id: u64,
        status: crate::domain::AgentBusinessStatus,
        kind: Option<&str>,
        category_code: Option<&str>,
        allowed_role_codes: &[&str],
        deleted: bool,
    ) -> crate::domain::AgentBusinessRecord {
        let mut manifest_extension = crate::domain::AgentManifestExtension::new();
        if let Some(kind) = kind {
            manifest_extension.insert("agent_kind".to_string(), json!(kind));
        }
        crate::domain::AgentBusinessRecord {
            id,
            agent_id: agent_id.to_string(),
            tenant_id,
            organization_id,
            owner_user_id: 100,
            code: agent_id.replace('.', "_"),
            display_name: agent_id.to_string(),
            description: Some(format!("summary fixture {agent_id}")),
            manifest: parse_manifest(test_manifest()).expect("test manifest should parse"),
            manifest_extension,
            category_code: category_code.map(str::to_string),
            default_code_task_intent: None,
            implementation_provider_id: None,
            implementation_kind: None,
            implementation_type: crate::domain::AgentImplementationType::default(),
            status,
            visibility: crate::domain::AgentVisibility::Organization,
            tags: Vec::new(),
            allowed_role_codes: allowed_role_codes
                .iter()
                .map(|code| (*code).to_string())
                .collect(),
            version: 1,
            created_at: format!("2026-06-01T00:00:{id:02}Z"),
            updated_at: format!("2026-06-01T00:00:{id:02}Z"),
            deleted_at: deleted.then(|| "2026-06-02T00:00:00Z".to_string()),
        }
    }

    fn seeded_agent_summary_state() -> AgentHttpState {
        use crate::domain::AgentBusinessStatus::{Active, Archived, Draft};

        let repository = InMemoryAgentRepository::new();
        for record in [
            summary_agent_record(
                1,
                "agent.alpha-local",
                100001,
                0,
                Active,
                Some("local-execution"),
                Some("cat-a"),
                &["org_finance"],
                false,
            ),
            summary_agent_record(
                2,
                "agent.alpha-conv",
                100001,
                0,
                Active,
                None,
                Some("cat-a"),
                &[],
                false,
            ),
            summary_agent_record(
                3,
                "agent.beta-archived-local",
                100001,
                0,
                Archived,
                Some("local-execution"),
                Some("cat-a"),
                &[],
                false,
            ),
            summary_agent_record(
                4,
                "agent.beta-draft",
                100001,
                0,
                Draft,
                None,
                Some("cat-b"),
                &[],
                false,
            ),
            summary_agent_record(
                5,
                "agent.alpha-deleted",
                100001,
                0,
                Active,
                Some("local-execution"),
                Some("cat-a"),
                &[],
                true,
            ),
            summary_agent_record(
                6,
                "agent.alpha-other-org",
                100001,
                42,
                Active,
                Some("local-execution"),
                Some("cat-a"),
                &[],
                false,
            ),
            summary_agent_record(
                7,
                "agent.alpha-other-tenant",
                200002,
                0,
                Active,
                Some("local-execution"),
                Some("cat-a"),
                &[],
                false,
            ),
        ] {
            repository.insert(record).expect("seed agent summary row");
        }
        AgentHttpState::new(
            repository,
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        )
    }

    fn assert_agent_summary(
        body: &Value,
        total: &str,
        active: &str,
        local_execution: &str,
        archived: &str,
    ) {
        let data = body["data"]
            .as_object()
            .unwrap_or_else(|| panic!("summary data object: {body}"));
        assert_eq!(
            data.len(),
            4,
            "summary data must have exactly four counters"
        );
        for (key, expected) in [
            ("total", total),
            ("active", active),
            ("localExecution", local_execution),
            ("archived", archived),
        ] {
            let value = data
                .get(key)
                .and_then(Value::as_str)
                .unwrap_or_else(|| panic!("{key} must be a decimal string: {body}"));
            assert!(value.chars().all(|ch| ch.is_ascii_digit()), "{key}={value}");
            assert_eq!(value, expected, "{key} in {body}");
        }
    }

    #[tokio::test]
    async fn backend_agent_summary_aggregates_every_matching_row_across_pages() {
        let app = build_test_router(seeded_agent_summary_state());
        // The page shows one row while the aggregate covers all four rows of
        // the backend list's default scope.
        let page = agent_page_at(&app, "/backend/v3/api/ai/agents?page=1&page_size=1").await;
        assert_eq!(page["data"]["items"].as_array().expect("items").len(), 1);
        assert_eq!(page["data"]["pageInfo"]["totalItems"], "4");

        let cases = [
            ("", ("4", "2", "2", "1")),
            ("category_code=cat-a", ("3", "2", "2", "1")),
            ("category_code=cat-b", ("1", "0", "0", "0")),
            ("status=active", ("2", "2", "1", "0")),
            ("status=archived", ("1", "0", "1", "1")),
            ("q=alpha", ("2", "2", "1", "0")),
            ("role_codes=org_finance", ("4", "2", "2", "1")),
            ("role_codes=org_unknown", ("3", "1", "1", "1")),
            ("include_deleted=true", ("5", "3", "3", "1")),
        ];
        for (filter, (total, active, local_execution, archived)) in cases {
            let summary_uri = if filter.is_empty() {
                "/backend/v3/api/ai/agents/summary".to_string()
            } else {
                format!("/backend/v3/api/ai/agents/summary?{filter}")
            };
            let summary = agent_page_at(&app, &summary_uri).await;
            assert_agent_summary(&summary, total, active, local_execution, archived);

            let list_uri = if filter.is_empty() {
                "/backend/v3/api/ai/agents?page_size=1".to_string()
            } else {
                format!("/backend/v3/api/ai/agents?page_size=1&{filter}")
            };
            let list = agent_page_at(&app, &list_uri).await;
            assert_eq!(
                list["data"]["pageInfo"]["totalItems"], total,
                "summary total must equal the list total for filter {filter:?}"
            );
        }
    }

    #[tokio::test]
    async fn backend_agent_summary_keeps_the_resolved_tenant_and_organization_scope() {
        let state = seeded_agent_summary_state();
        let tenant_app = build_test_router(state.clone());
        let summary = agent_page_at(&tenant_app, "/backend/v3/api/ai/agents/summary").await;
        assert_agent_summary(&summary, "4", "2", "2", "1");

        let organization_app = build_test_router_with_context(
            state.clone(),
            test_agent_context().with_organization_id("42"),
        );
        let summary = agent_page_at(&organization_app, "/backend/v3/api/ai/agents/summary").await;
        assert_agent_summary(&summary, "1", "1", "1", "0");
        let list = agent_page_at(&organization_app, "/backend/v3/api/ai/agents?page_size=1").await;
        assert_eq!(list["data"]["pageInfo"]["totalItems"], "1");

        let other_tenant_app = build_test_router_with_context(
            state,
            AgentRequestContext::new("200002", "100")
                .with_organization_id("0")
                .with_subject_id("100")
                .with_roles(["ai.agents.manage"])
                .with_trace_id("trace-test-fixed")
                .with_request_id("req-test-fixed"),
        );
        let summary = agent_page_at(&other_tenant_app, "/backend/v3/api/ai/agents/summary").await;
        assert_agent_summary(&summary, "1", "1", "1", "0");
    }

    #[tokio::test]
    async fn backend_agent_summary_requires_the_same_read_permission_as_the_list() {
        let state = seeded_agent_summary_state();
        let read_app = build_test_router_with_context(
            state.clone(),
            test_agent_context().with_roles(["ai.agents.read"]),
        );
        let summary = agent_page_at(&read_app, "/backend/v3/api/ai/agents/summary").await;
        assert_agent_summary(&summary, "4", "2", "2", "1");
        let list = agent_page_at(&read_app, "/backend/v3/api/ai/agents?page_size=1").await;
        assert_eq!(list["data"]["pageInfo"]["totalItems"], "4");

        let denied_app = build_test_router_with_context(
            state,
            test_agent_context().with_roles(Vec::<String>::new()),
        );
        let request = Request::builder()
            .method("GET")
            .uri("/backend/v3/api/ai/agents/summary")
            .body(Body::empty())
            .expect("request should be built");
        let response = denied_app
            .oneshot(request)
            .await
            .expect("summary request should be served");
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn backend_organization_session_list_scopes_members_keyword_and_requires_organization_login(
    ) {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            test_policy_provider(),
        );
        let org_context = |owner: &str| {
            AgentRequestContext::new("100001", owner)
                .with_organization_id("77")
                .with_subject_id(owner)
                .with_roles(["ai.agents.manage"])
                .with_trace_id("trace-test-fixed")
                .with_request_id("req-test-fixed")
        };
        let owner_a = build_test_router_with_context(state.clone(), org_context("101"));
        create_app_agent(&owner_a, "agent.org.sessions", "org-sessions").await;

        for (owner, session_id, title, idempotency_key) in [
            ("101", "session.org.alpha", "Alpha planning", "idem-alpha"),
            ("102", "session.org.beta", "Beta billing", "idem-beta"),
        ] {
            let router = build_test_router_with_context(state.clone(), org_context(owner));
            let request = Request::builder()
                .method("POST")
                .uri("/app/v3/api/ai/agents/agent.org.sessions/sessions")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "sessionId": session_id,
                        "title": title,
                        "sessionKind": "assistant",
                        "entrySurface": "pc",
                        "idempotencyKey": idempotency_key,
                        "payloadHash": format!("sha256:{idempotency_key}"),
                        "requestedAt": "2026-06-01T00:00:00Z"
                    })
                    .to_string(),
                ))
                .expect("session create request should be built");
            let response = router
                .oneshot(request)
                .await
                .expect("session create request should be served");
            assert_eq!(response.status(), StatusCode::CREATED);
        }

        let backend = build_test_router_with_context(state.clone(), org_context("999"));
        let get_page = |uri: &str| {
            let app = backend.clone();
            let uri = uri.to_string();
            async move {
                let request = Request::builder()
                    .method("GET")
                    .uri(uri)
                    .body(Body::empty())
                    .expect("organization session list request should be built");
                let response = app
                    .oneshot(request)
                    .await
                    .expect("organization session list request should be served");
                let status = response.status();
                let bytes = to_bytes(response.into_body(), usize::MAX)
                    .await
                    .expect("organization session list body should read");
                let body: Value = serde_json::from_slice(&bytes)
                    .expect("organization session list body should be JSON");
                (status, body)
            }
        };

        let (status, body) = get_page("/backend/v3/api/ai/sessions?page_size=20").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let items = body["data"]["items"]
            .as_array()
            .expect("organization session list items");
        assert_eq!(items.len(), 2);
        assert!(items.iter().any(|item| item["ownerUserId"] == "101"));
        assert!(items.iter().any(|item| item["ownerUserId"] == "102"));

        let (status, body) =
            get_page("/backend/v3/api/ai/sessions?page_size=20&owner_user_id=101").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let items = body["data"]["items"]
            .as_array()
            .expect("member-scoped session list items");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["ownerUserId"], "101");
        assert_eq!(items[0]["sessionId"], "session.org.alpha");

        let (status, body) = get_page("/backend/v3/api/ai/sessions?page_size=20&q=BETA").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let items = body["data"]["items"]
            .as_array()
            .expect("keyword session list items");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["sessionId"], "session.org.beta");
        assert_eq!(items[0]["ownerUserId"], "102");

        let (status, body) =
            get_page("/backend/v3/api/ai/sessions?page_size=20&agent_id=agent.org.sessions").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(
            body["data"]["items"]
                .as_array()
                .expect("agent-filtered session list items")
                .len(),
            2
        );

        let (status, _) = get_page("/backend/v3/api/ai/sessions?page_size=20&agent_id=bad").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        let tenant_context = AgentRequestContext::new("100001", "101")
            .with_organization_id("0")
            .with_subject_id("101")
            .with_roles(["ai.agents.manage"])
            .with_trace_id("trace-test-fixed")
            .with_request_id("req-test-fixed");
        let tenant_router = build_test_router_with_context(state, tenant_context);
        let (status, body) = {
            let request = Request::builder()
                .method("GET")
                .uri("/backend/v3/api/ai/sessions?page_size=20")
                .body(Body::empty())
                .expect("tenant session list request should be built");
            let response = tenant_router
                .oneshot(request)
                .await
                .expect("tenant session list request should be served");
            let status = response.status();
            let bytes = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("tenant session list body should read");
            let body: Value =
                serde_json::from_slice(&bytes).expect("tenant session list body should be JSON");
            (status, body)
        };
        assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
        assert_eq!(body["code"], 40304, "{body}");
    }
}

#[cfg(test)]
mod turn_stream_failure_chunk_tests {
    use super::*;

    #[test]
    fn funding_failure_chunk_follows_the_stream_event_wire_shape() {
        let problem =
            ApiProblem::payment_required("insufficient account balance").with_recharge_action();
        let chunk = turn_stream_failure_chunk(&problem);
        assert!(
            chunk.starts_with(
                "event: error
data: "
            ),
            "frame prefix: {chunk}"
        );
        assert!(
            chunk.ends_with(
                "

"
            ),
            "frame terminator: {chunk}"
        );
        let data = chunk
            .strip_prefix(
                "event: error
data: ",
            )
            .and_then(|rest| {
                rest.strip_suffix(
                    "

",
                )
            })
            .expect("frame body");
        let payload: serde_json::Value = serde_json::from_str(data).expect("json payload");
        assert_eq!(payload["eventType"], "error");
        assert_eq!(payload["problem"]["status"], 402);
        assert_eq!(payload["problem"]["code"], 40201);
        assert_eq!(payload["problem"]["action"]["kind"], "recharge");
    }

    #[test]
    fn generic_failure_chunk_still_carries_the_problem_body() {
        let problem = ApiProblem::internal("boom");
        let chunk = turn_stream_failure_chunk(&problem);
        assert!(chunk.contains("\"eventType\":\"error\""));
        assert!(chunk.contains("\"code\":500") || chunk.contains("\"code\": 500"));
    }
}

/// Router-level contract for the expert catalog's app-facing surface.
///
/// The store's SQL and each handler's helpers are covered separately; this
/// mounts the real combined route tree so the contract the market page consumes
/// — paths, pagination, the response envelope and the editorial profile fields —
/// is proven inside the service rather than inferred from the generated SDK.
#[cfg(test)]
mod expert_catalog_http_tests {
    use std::sync::Arc;

    use axum::body::{to_bytes, Body};
    use axum::http::{Request, StatusCode};
    use axum::Extension;
    use serde_json::Value;
    use tower::ServiceExt;

    use super::context::AgentRequestContext;
    use super::testing::test_web_context;
    use super::{build_combined_routes, AgentHttpState};
    use crate::expert_catalog::{
        ExpertCatalogStore, ExpertCollectionItemRow, ExpertCollectionRow, ExpertDivisionRecord,
        ExpertFeaturedShelfCommand, ExpertFeaturedShelfRecord, ExpertPageFilter, ExpertPageRecord,
        ExpertPersonaRecord, ExpertPublicMarketPublicationRecord, ExpertRecord,
        ExpertSummaryRecord, ExpertTeamMemberRow, ExpertTeamRow, InMemoryExpertCatalogStore,
    };
    use crate::infrastructure::{
        IamGatedPolicyProvider, InMemoryAgentAuditSink, InMemoryAgentRepository,
    };
    use sdkwork_agent_kernel::KernelResult;

    fn store() -> InMemoryExpertCatalogStore {
        InMemoryExpertCatalogStore::new()
            .with_personas(vec![ExpertPersonaRecord {
                id: 1,
                created_at: "2026-11-20T00:00:00.000Z".to_owned(),
                expert_agent_id: "agent.expert.design-ui".to_owned(),
                expert_slug: "design-ui".to_owned(),
                locale: "zh-CN".to_owned(),
                persona_text: "# 界面设计师".to_owned(),
                content_sha256: "0".repeat(64),
            }])
            .with_divisions(vec![
                ExpertDivisionRecord {
                    code: "design".to_owned(),
                    name: "设计".to_owned(),
                    name_en: "Design".to_owned(),
                    sort_order: 10,
                    expert_count: 2,
                },
                ExpertDivisionRecord {
                    code: "engineering".to_owned(),
                    name: "工程".to_owned(),
                    name_en: "Engineering".to_owned(),
                    sort_order: 20,
                    expert_count: 1,
                },
            ])
            .with_experts(vec![
                ExpertRecord {
                    slug: "design-ui".to_owned(),
                    agent_id: "agent.expert.design-ui".to_owned(),
                    name: "界面设计师".to_owned(),
                    name_en: "UI Designer".to_owned(),
                    description: "设计界面与视觉系统".to_owned(),
                    description_en: "Designs interfaces and visual systems".to_owned(),
                    emoji: "🎨".to_owned(),
                    division_code: "design".to_owned(),
                    tags: vec!["界面".to_owned(), "视觉".to_owned()],
                    usage_count: 12_345,
                    badge_code: Some("leader".to_owned()),
                    sort_order: 3,
                    published_at: Some("2026-11-19T16:00:00Z".to_owned()),
                    allowed_role_codes: Vec::new(),
                },
                ExpertRecord {
                    slug: "engineering-api".to_owned(),
                    agent_id: "agent.expert.engineering-api".to_owned(),
                    name: "接口工程师".to_owned(),
                    name_en: "API Engineer".to_owned(),
                    description: "设计并实现接口".to_owned(),
                    description_en: "Designs and implements APIs".to_owned(),
                    emoji: "🧩".to_owned(),
                    division_code: "engineering".to_owned(),
                    tags: Vec::new(),
                    usage_count: 0,
                    badge_code: None,
                    sort_order: 0,
                    published_at: None,
                    allowed_role_codes: Vec::new(),
                },
            ])
            .with_teams(vec![ExpertTeamRow {
                id: 1,
                created_at: "2026-11-20T00:00:00.000Z".to_owned(),
                team_id: "team-product".to_owned(),
                category_code: Some("expert-design".to_owned()),
                avatar_uri: Some("https://cdn.example.test/teams/product.png".to_owned()),
                name: "产品评审团".to_owned(),
                name_en: "Product review team".to_owned(),
                description: "评审产品方案".to_owned(),
                description_en: "Reviews a product plan".to_owned(),
                tags: vec!["产品".to_owned()],
                tags_en: vec!["product".to_owned()],
                goal: "给出评审结论".to_owned(),
                goal_en: "Reach a verdict".to_owned(),
                constraints: "Only review; report gaps instead of editing.".to_owned(),
                delivery_requirements: "一份结论".to_owned(),
                delivery_requirements_en: "One verdict".to_owned(),
                examples: vec!["评审这份方案".to_owned()],
                examples_en: vec!["Review this plan".to_owned()],
                coordinator_mode: "template".to_owned(),
                coordinator_template_id: "product".to_owned(),
                coordinator_prompt: String::new(),
                sort_order: 10,
                allowed_role_codes: Vec::new(),
                members: vec![ExpertTeamMemberRow {
                    expert_agent_id: "agent.expert.design-ui".to_owned(),
                    expert_slug: "design-ui".to_owned(),
                    position: 0,
                    duty: "体验".to_owned(),
                    duty_en: "experience".to_owned(),
                    instructions: "检查流程".to_owned(),
                    instructions_en: "check the flow".to_owned(),
                }],
            }])
            .with_collections(vec![ExpertCollectionRow {
                id: 1,
                created_at: "2026-11-20T00:00:00.000Z".to_owned(),
                uuid: "uuid-collection-ecommerce".to_owned(),
                tenant_id: 100001,
                organization_id: 0,
                collection_code: "collection-ecommerce".to_owned(),
                kind: "collection".to_owned(),
                name: "电商运营".to_owned(),
                name_en: "E-commerce operations".to_owned(),
                description: "精选电商专家".to_owned(),
                description_en: "Curated e-commerce experts".to_owned(),
                cover_key: "ecommerce".to_owned(),
                artwork_url: None,
                visibility: "public".to_owned(),
                allowed_role_codes: Vec::new(),
                version: 1,
                sort_order: 10,
                items: vec![
                    ExpertCollectionItemRow {
                        expert_agent_id: "agent.expert.design-ui".to_owned(),
                        expert_slug: "design-ui".to_owned(),
                        position: 0,
                        label: "中国电商运营专家".to_owned(),
                        label_en: "China e-commerce operator".to_owned(),
                        display_description: None,
                        install_with_collection: true,
                    },
                    ExpertCollectionItemRow {
                        expert_agent_id: "agent.expert.engineering-api".to_owned(),
                        expert_slug: "engineering-api".to_owned(),
                        position: 1,
                        label: "商家宣传页设计师".to_owned(),
                        label_en: "Storefront designer".to_owned(),
                        display_description: None,
                        install_with_collection: true,
                    },
                ],
            }])
    }

    fn router() -> axum::Router {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            IamGatedPolicyProvider::new("policy.agents.test.iam-gated"),
        )
        .with_expert_catalog_store(Arc::new(store()));
        let context = AgentRequestContext::new("100001", "100")
            .with_organization_id("0")
            .with_subject_id("100")
            .with_roles(["ai.agents.manage"])
            .with_trace_id("trace-test-fixed")
            .with_request_id("req-test-fixed");
        build_combined_routes()
            .with_state(state)
            .layer(Extension(context))
            .layer(Extension(test_web_context()))
    }

    /// A catalog whose rows carry role codes, so the app-side filter has
    /// something to hide: one open expert and team, one financed-only pair.
    fn restricted_store() -> InMemoryExpertCatalogStore {
        fn expert(slug: &str, division: &str, roles: &[&str]) -> ExpertRecord {
            ExpertRecord {
                slug: slug.to_owned(),
                agent_id: format!("agent.expert.{slug}"),
                name: slug.to_owned(),
                name_en: slug.to_owned(),
                description: String::new(),
                description_en: String::new(),
                emoji: "🧩".to_owned(),
                division_code: division.to_owned(),
                tags: Vec::new(),
                usage_count: 0,
                badge_code: None,
                sort_order: 0,
                published_at: None,
                allowed_role_codes: roles.iter().map(|role| (*role).to_owned()).collect(),
            }
        }
        fn team(team_id: &str, roles: &[&str]) -> ExpertTeamRow {
            ExpertTeamRow {
                id: 1,
                created_at: "2026-11-20T00:00:00.000Z".to_owned(),
                team_id: team_id.to_owned(),
                category_code: None,
                avatar_uri: None,
                name: team_id.to_owned(),
                name_en: team_id.to_owned(),
                description: String::new(),
                description_en: String::new(),
                tags: Vec::new(),
                tags_en: Vec::new(),
                goal: "goal".to_owned(),
                goal_en: "goal".to_owned(),
                constraints: String::new(),
                delivery_requirements: "delivery".to_owned(),
                delivery_requirements_en: "delivery".to_owned(),
                examples: Vec::new(),
                examples_en: Vec::new(),
                coordinator_mode: "template".to_owned(),
                coordinator_template_id: "general".to_owned(),
                coordinator_prompt: String::new(),
                sort_order: 0,
                allowed_role_codes: roles.iter().map(|role| (*role).to_owned()).collect(),
                members: Vec::new(),
            }
        }
        InMemoryExpertCatalogStore::new()
            .with_role_restriction(true)
            .with_divisions(vec![
                ExpertDivisionRecord {
                    code: "design".to_owned(),
                    name: "设计".to_owned(),
                    name_en: "Design".to_owned(),
                    sort_order: 10,
                    expert_count: 1,
                },
                ExpertDivisionRecord {
                    code: "finance".to_owned(),
                    name: "财务".to_owned(),
                    name_en: "Finance".to_owned(),
                    sort_order: 20,
                    expert_count: 1,
                },
            ])
            .with_experts(vec![
                expert("design-ui", "design", &[]),
                expert("finance-auditor", "finance", &["org_finance"]),
            ])
            .with_teams(vec![
                team("team-open", &[]),
                team("team-finance", &["org_finance"]),
            ])
            .with_collections(vec![ExpertCollectionRow {
                id: 1,
                created_at: "2026-11-20T00:00:00.000Z".to_owned(),
                uuid: "collection-1".to_owned(),
                tenant_id: 100001,
                organization_id: 0,
                collection_code: "collection-mixed".to_owned(),
                kind: "collection".to_owned(),
                name: "混合精选".to_owned(),
                name_en: "Mixed picks".to_owned(),
                description: String::new(),
                description_en: String::new(),
                cover_key: "data".to_owned(),
                artwork_url: None,
                visibility: "public".to_owned(),
                allowed_role_codes: Vec::new(),
                version: 1,
                sort_order: 0,
                items: vec![
                    ExpertCollectionItemRow {
                        expert_agent_id: "agent.expert.design-ui".to_owned(),
                        expert_slug: "design-ui".to_owned(),
                        position: 0,
                        label: "design-ui".to_owned(),
                        label_en: "design-ui".to_owned(),
                        display_description: None,
                        install_with_collection: true,
                    },
                    ExpertCollectionItemRow {
                        expert_agent_id: "agent.expert.finance-auditor".to_owned(),
                        expert_slug: "finance-auditor".to_owned(),
                        position: 1,
                        label: "finance-auditor".to_owned(),
                        label_en: "finance-auditor".to_owned(),
                        display_description: None,
                        install_with_collection: true,
                    },
                ],
            }])
    }

    fn summary_store() -> InMemoryExpertCatalogStore {
        fn expert(slug: &str, division: &str, badge: Option<&str>) -> ExpertRecord {
            ExpertRecord {
                slug: slug.to_owned(),
                agent_id: format!("agent.expert.{slug}"),
                name: slug.to_owned(),
                name_en: slug.to_owned(),
                description: String::new(),
                description_en: String::new(),
                emoji: "馃З".to_owned(),
                division_code: division.to_owned(),
                tags: Vec::new(),
                usage_count: 0,
                badge_code: badge.map(str::to_owned),
                sort_order: 0,
                published_at: None,
                allowed_role_codes: Vec::new(),
            }
        }
        InMemoryExpertCatalogStore::new().with_experts(vec![
            expert("alpha-designer", "design", Some("leader")),
            expert("beta-designer", "design", Some("   ")),
            expert("gamma-engineer", "engineering", Some("")),
            expert("delta-engineer", "engineering", None),
            expert("epsilon-product", "product", Some("rising")),
        ])
    }

    fn assert_expert_summary(body: &Value, total: &str, featured: &str) {
        let data = body["data"]
            .as_object()
            .unwrap_or_else(|| panic!("expert summary data object: {body}"));
        assert_eq!(data.len(), 2, "summary data must have exactly two counters");
        for (key, expected) in [("total", total), ("featured", featured)] {
            let value = data
                .get(key)
                .and_then(Value::as_str)
                .unwrap_or_else(|| panic!("{key} must be a decimal string: {body}"));
            assert!(value.chars().all(|ch| ch.is_ascii_digit()), "{key}={value}");
            assert_eq!(value, expected, "{key} in {body}");
        }
    }

    fn role_router(roles: &[&str], surface: sdkwork_web_core::WebApiSurface) -> axum::Router {
        role_router_with(Arc::new(restricted_store()), roles, surface)
    }

    fn role_scoped_collection_store() -> InMemoryExpertCatalogStore {
        let collection = |id: i64,
                          code: &str,
                          own_roles: &[&str],
                          members: &[(&str, &str)]|
         -> ExpertCollectionRow {
            ExpertCollectionRow {
                id,
                created_at: "2026-11-20T00:00:00.000Z".to_owned(),
                uuid: format!("uuid-{code}"),
                tenant_id: 100001,
                organization_id: 0,
                collection_code: code.to_owned(),
                kind: "collection".to_owned(),
                name: code.to_owned(),
                name_en: code.to_owned(),
                description: String::new(),
                description_en: String::new(),
                cover_key: code.to_owned(),
                artwork_url: None,
                visibility: "public".to_owned(),
                allowed_role_codes: own_roles.iter().map(|role| (*role).to_owned()).collect(),
                version: 1,
                sort_order: 0,
                items: members
                    .iter()
                    .enumerate()
                    .map(|(position, (slug, agent_id))| ExpertCollectionItemRow {
                        expert_agent_id: (*agent_id).to_owned(),
                        expert_slug: (*slug).to_owned(),
                        position: position as i32,
                        label: (*slug).to_owned(),
                        label_en: (*slug).to_owned(),
                        display_description: None,
                        install_with_collection: true,
                    })
                    .collect(),
            }
        };
        restricted_store().with_collections(vec![
            collection(
                1,
                "collection-open",
                &[],
                &[
                    ("design-ui", "agent.expert.design-ui"),
                    ("finance-auditor", "agent.expert.finance-auditor"),
                ],
            ),
            collection(
                2,
                "collection-admin",
                &["org_admin"],
                &[("design-ui", "agent.expert.design-ui")],
            ),
        ])
    }

    /// A router over a store the caller owns, so a write test can observe the
    /// same state through the admin and app surfaces.
    fn role_router_with(
        store: Arc<InMemoryExpertCatalogStore>,
        roles: &[&str],
        surface: sdkwork_web_core::WebApiSurface,
    ) -> axum::Router {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            IamGatedPolicyProvider::new("policy.agents.test.iam-gated"),
        )
        .with_expert_catalog_store(store);
        let context = AgentRequestContext::new("100001", "100")
            .with_organization_id("0")
            .with_subject_id("100")
            .with_roles(["ai.agents.read", "ai.agents.manage"])
            .with_viewer_role_codes(roles.iter().map(|role| (*role).to_owned()))
            .with_trace_id("trace-test-fixed")
            .with_request_id("req-test-fixed");
        let mut web = test_web_context();
        web.api_surface = surface;
        build_combined_routes()
            .with_state(state)
            .layer(Extension(context))
            .layer(Extension(web))
    }

    #[tokio::test]
    async fn backend_assigns_team_roles_and_the_app_market_hides_the_team() {
        let store = Arc::new(restricted_store());
        let backend = role_router_with(
            store.clone(),
            &[],
            sdkwork_web_core::WebApiSurface::BackendApi,
        );
        // `team-open` started unrestricted; assigning one code restricts it.
        let (status, body) = send_json(
            &backend,
            "PUT",
            "/backend/v3/api/ai/expert_teams/team-open/roles",
            Some(serde_json::json!({ "allowedRoleCodes": ["org_finance"] })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(
            body["data"]["item"]["allowedRoleCodes"],
            serde_json::json!(["org_finance"])
        );

        // The app surface, whose viewer holds no role, no longer sees it.
        let app = role_router_with(store.clone(), &[], sdkwork_web_core::WebApiSurface::AppApi);
        let (_, teams) = get_json(&app, "/app/v3/api/ai/expert_teams?page=1&page_size=10").await;
        assert!(teams["data"]["items"].as_array().expect("teams").is_empty());

        // Clearing the list makes it visible to every role again.
        let (status, _) = send_json(
            &backend,
            "PUT",
            "/backend/v3/api/ai/expert_teams/team-open/roles",
            Some(serde_json::json!({ "allowedRoleCodes": [] })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let (_, teams) = get_json(&app, "/app/v3/api/ai/expert_teams?page=1&page_size=10").await;
        assert_eq!(teams["data"]["items"].as_array().expect("teams").len(), 1);
    }

    #[tokio::test]
    async fn backend_rejects_invalid_role_codes_and_unknown_teams() {
        let backend = role_router_with(
            Arc::new(restricted_store()),
            &[],
            sdkwork_web_core::WebApiSurface::BackendApi,
        );
        let (status, _) = send_json(
            &backend,
            "PUT",
            "/backend/v3/api/ai/expert_teams/team-open/roles",
            Some(serde_json::json!({ "allowedRoleCodes": ["not a role"] })),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let (status, _) = send_json(
            &backend,
            "PUT",
            "/backend/v3/api/ai/expert_teams/team-missing/roles",
            Some(serde_json::json!({ "allowedRoleCodes": [] })),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    /// One create body the admin console sends: single-language copy plus the
    /// member roster named by catalog slug.
    fn team_create_body(team_id: &str) -> Value {
        serde_json::json!({
            "teamId": team_id,
            "divisionCode": "design",
            "name": "质量保障团",
            "description": "把关发布质量",
            "tags": ["质量"],
            "goal": "给出发布结论",
            "constraints": "只做评审",
            "deliveryRequirements": "一份验收清单",
            "examples": ["评审这份发布"],
            "coordinatorMode": "template",
            "coordinatorTemplateId": "technical",
            "allowedRoleCodes": ["org_finance"],
            "members": [
                { "expertSlug": "design-ui", "duty": "体验评审", "instructions": "检查流程" }
            ]
        })
    }

    #[tokio::test]
    async fn backend_expert_team_avatar_round_trips_keeps_and_clears() {
        let backend = role_router_with(
            Arc::new(restricted_store()),
            &[],
            sdkwork_web_core::WebApiSurface::BackendApi,
        );
        let drive_uri = "drive://spaces/space-1/nodes/team-avatar-1";
        let mut create_body = team_create_body("team-avatar");
        create_body["avatarUri"] = serde_json::json!(drive_uri);
        let (status, created) = send_json(
            &backend,
            "POST",
            "/backend/v3/api/ai/expert_teams",
            Some(create_body.clone()),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{created}");
        assert_eq!(created["data"]["item"]["avatarUri"], drive_uri);
        // The avatar is locale-independent: the English read serves it too.
        let (_, english) = get_json(
            &backend,
            "/backend/v3/api/ai/expert_teams/team-avatar?locale=en-US",
        )
        .await;
        assert_eq!(english["data"]["item"]["avatarUri"], drive_uri);

        // A replacement that omits avatarUri keeps the stored avatar.
        let mut kept_body = create_body.clone();
        kept_body["name"] = serde_json::json!("质量保障团（二版）");
        kept_body.as_object_mut().expect("body").remove("avatarUri");
        let (status, replaced) = send_json(
            &backend,
            "PUT",
            "/backend/v3/api/ai/expert_teams/team-avatar",
            Some(kept_body),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{replaced}");
        assert_eq!(replaced["data"]["item"]["avatarUri"], drive_uri);

        // An explicit replacement swaps the locator.
        let mut swapped_body = create_body.clone();
        swapped_body["avatarUri"] =
            serde_json::json!("https://cdn.example.test/teams/avatar-v2.png");
        let (status, replaced) = send_json(
            &backend,
            "PUT",
            "/backend/v3/api/ai/expert_teams/team-avatar",
            Some(swapped_body),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{replaced}");
        assert_eq!(
            replaced["data"]["item"]["avatarUri"],
            "https://cdn.example.test/teams/avatar-v2.png"
        );

        // An empty avatarUri is the explicit clear: the field returns null.
        let mut cleared_body = create_body.clone();
        cleared_body["avatarUri"] = serde_json::json!("");
        let (status, replaced) = send_json(
            &backend,
            "PUT",
            "/backend/v3/api/ai/expert_teams/team-avatar",
            Some(cleared_body),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{replaced}");
        assert!(replaced["data"]["item"]["avatarUri"].is_null());

        // A non-Drive/non-HTTPS locator is a 400 on create and replace alike.
        let mut invalid_body = create_body.clone();
        invalid_body["avatarUri"] = serde_json::json!("http://cdn.example.test/a.png");
        let (status, body) = send_json(
            &backend,
            "POST",
            "/backend/v3/api/ai/expert_teams",
            Some(invalid_body.clone()),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        let (status, body) = send_json(
            &backend,
            "PUT",
            "/backend/v3/api/ai/expert_teams/team-avatar",
            Some(invalid_body),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    }

    #[tokio::test]
    async fn backend_creates_replaces_and_deletes_an_expert_team() {
        let backend = role_router_with(
            Arc::new(restricted_store()),
            &[],
            sdkwork_web_core::WebApiSurface::BackendApi,
        );
        let (status, created) = send_json(
            &backend,
            "POST",
            "/backend/v3/api/ai/expert_teams",
            Some(team_create_body("team-quality")),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{created}");
        assert_eq!(created["data"]["item"]["teamId"], "team-quality");
        assert_eq!(created["data"]["item"]["divisionCode"], "design");
        assert_eq!(created["data"]["item"]["name"], "质量保障团");
        assert_eq!(
            created["data"]["item"]["coordinatorTemplateId"],
            "technical"
        );
        assert_eq!(
            created["data"]["item"]["allowedRoleCodes"],
            serde_json::json!(["org_finance"])
        );
        // The member's managed-agent id comes from the server's catalog, never
        // from the request.
        assert_eq!(
            created["data"]["item"]["members"][0]["expertAgentId"],
            "agent.expert.design-ui"
        );
        assert_eq!(created["data"]["item"]["members"][0]["duty"], "体验评审");

        // The created team is part of the tenant catalog now.
        let (_, teams) = get_json(
            &backend,
            "/backend/v3/api/ai/expert_teams?page=1&page_size=10",
        )
        .await;
        assert!(teams["data"]["items"]
            .as_array()
            .expect("teams")
            .iter()
            .any(|team| team["teamId"] == "team-quality"));
        // The persisted division is a list filter, still inside the tenant.
        let (_, design_teams) = get_json(
            &backend,
            "/backend/v3/api/ai/expert_teams?page=1&page_size=10&division=design",
        )
        .await;
        assert!(design_teams["data"]["items"]
            .as_array()
            .expect("teams")
            .iter()
            .any(|team| team["teamId"] == "team-quality"));
        let (_, finance_teams) = get_json(
            &backend,
            "/backend/v3/api/ai/expert_teams?page=1&page_size=10&division=finance",
        )
        .await;
        assert!(!finance_teams["data"]["items"]
            .as_array()
            .expect("teams")
            .iter()
            .any(|team| team["teamId"] == "team-quality"));

        // Creating the same business id again is a conflict, not a silent
        // overwrite of the team an operator already curated.
        let (status, _) = send_json(
            &backend,
            "POST",
            "/backend/v3/api/ai/expert_teams",
            Some(team_create_body("team-quality")),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);

        // A full replacement rewrites the copy and the roster.
        let mut replaced_body = team_create_body("team-quality");
        replaced_body["name"] = serde_json::json!("质量保障团（二版）");
        replaced_body["members"] = serde_json::json!([
            { "expertSlug": "finance-auditor", "duty": "成本评审", "instructions": "核算成本" }
        ]);
        let (status, replaced) = send_json(
            &backend,
            "PUT",
            "/backend/v3/api/ai/expert_teams/team-quality",
            Some(replaced_body.clone()),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{replaced}");
        assert_eq!(replaced["data"]["item"]["name"], "质量保障团（二版）");
        assert_eq!(
            replaced["data"]["item"]["members"]
                .as_array()
                .expect("members")
                .len(),
            1
        );
        assert_eq!(
            replaced["data"]["item"]["members"][0]["expertSlug"],
            "finance-auditor"
        );

        // Editing the English copy leaves the stored Chinese copy intact.
        let mut english_body = replaced_body;
        english_body["name"] = serde_json::json!("Quality guild");
        english_body["goal"] = serde_json::json!("Reach a release verdict");
        english_body["members"] = serde_json::json!([
            { "expertSlug": "finance-auditor", "duty": "cost review", "instructions": "check the cost" }
        ]);
        let (status, english) = send_json(
            &backend,
            "PUT",
            "/backend/v3/api/ai/expert_teams/team-quality?locale=en-US",
            Some(english_body),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{english}");
        assert_eq!(english["data"]["item"]["name"], "Quality guild");
        let (_, chinese) = get_json(
            &backend,
            "/backend/v3/api/ai/expert_teams/team-quality?locale=zh-CN",
        )
        .await;
        assert_eq!(chinese["data"]["item"]["name"], "质量保障团（二版）");
        assert_eq!(chinese["data"]["item"]["goal"], "给出发布结论");
        let (_, english_again) = get_json(
            &backend,
            "/backend/v3/api/ai/expert_teams/team-quality?locale=en-US",
        )
        .await;
        assert_eq!(
            english_again["data"]["item"]["goal"],
            "Reach a release verdict"
        );
        assert_eq!(
            english_again["data"]["item"]["members"][0]["duty"],
            "cost review"
        );

        // Deleting the team removes it and its roster.
        let (status, _) = send_json(
            &backend,
            "DELETE",
            "/backend/v3/api/ai/expert_teams/team-quality",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let (status, _) = get_json(&backend, "/backend/v3/api/ai/expert_teams/team-quality").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let (status, _) = send_json(
            &backend,
            "DELETE",
            "/backend/v3/api/ai/expert_teams/team-quality",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn backend_rejects_expert_team_writes_that_break_the_catalog_contract() {
        let backend = role_router_with(
            Arc::new(restricted_store()),
            &[],
            sdkwork_web_core::WebApiSurface::BackendApi,
        );

        // A member the tenant's catalog does not own.
        let mut unknown_member = team_create_body("team-quality");
        unknown_member["members"] = serde_json::json!([
            { "expertSlug": "ghost-expert", "duty": "x", "instructions": "y" }
        ]);
        let (status, body) = send_json(
            &backend,
            "POST",
            "/backend/v3/api/ai/expert_teams",
            Some(unknown_member),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");

        // A division the tenant's catalog does not own cannot classify a team.
        let mut unknown_division = team_create_body("team-quality");
        unknown_division["divisionCode"] = serde_json::json!("ghost-division");
        let (status, body) = send_json(
            &backend,
            "POST",
            "/backend/v3/api/ai/expert_teams",
            Some(unknown_division),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");

        // A create without the business id has nowhere to land.
        let mut missing_id = team_create_body("team-quality");
        missing_id.as_object_mut().expect("object").remove("teamId");
        let (status, _) = send_json(
            &backend,
            "POST",
            "/backend/v3/api/ai/expert_teams",
            Some(missing_id),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        // Column bounds are enforced before the store, so the console gets a
        // validation problem instead of a database error.
        let mut overlong = team_create_body("team-quality");
        overlong["name"] = serde_json::json!("长".repeat(256));
        let (status, _) = send_json(
            &backend,
            "POST",
            "/backend/v3/api/ai/expert_teams",
            Some(overlong),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        // A team needs at least one member.
        let mut empty_roster = team_create_body("team-quality");
        empty_roster["members"] = serde_json::json!([]);
        let (status, _) = send_json(
            &backend,
            "POST",
            "/backend/v3/api/ai/expert_teams",
            Some(empty_roster),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        // The body team id must match the route being replaced.
        let (status, _) = send_json(
            &backend,
            "PUT",
            "/backend/v3/api/ai/expert_teams/team-open",
            Some(team_create_body("team-other")),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        // Replacing a team that does not exist is a 404, never an implicit create.
        let (status, _) = send_json(
            &backend,
            "PUT",
            "/backend/v3/api/ai/expert_teams/team-missing",
            Some(team_create_body("team-missing")),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn app_expert_catalog_hides_rows_the_viewer_may_not_see() {
        let app = role_router(&[], sdkwork_web_core::WebApiSurface::AppApi);
        // Only the open expert, and only the division it belongs to.
        let (status, body) = get_json(&app, "/app/v3/api/ai/experts?page=1&page_size=10").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let items = body["data"]["items"].as_array().expect("experts");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["slug"], "design-ui");
        let (_, divisions) =
            get_json(&app, "/app/v3/api/ai/expert_divisions?page=1&page_size=10").await;
        let rows = divisions["data"]["items"].as_array().expect("divisions");
        // The taxonomy stays complete: a division whose every expert is hidden
        // from this viewer is still a creation target, so it keeps its row and
        // reports the zero visible count instead of disappearing from the list.
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["code"], "design");
        assert_eq!(rows[0]["expertCount"], 1);
        assert_eq!(rows[1]["code"], "finance");
        assert_eq!(rows[1]["expertCount"], 0);
        // Teams: the restricted one is absent, and its detail is a 404.
        let (_, teams) = get_json(&app, "/app/v3/api/ai/expert_teams?page=1&page_size=10").await;
        let rows = teams["data"]["items"].as_array().expect("teams");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["teamId"], "team-open");
        let (hidden, _) = get_json(&app, "/app/v3/api/ai/expert_teams/team-finance").await;
        assert_eq!(hidden, StatusCode::NOT_FOUND);
        // A shelf keeps only the members this viewer can see, and never renders
        // empty, so it stays with one expert.
        let (_, collections) = get_json(
            &app,
            "/app/v3/api/ai/expert_collections?page=1&page_size=10",
        )
        .await;
        let rows = collections["data"]["items"]
            .as_array()
            .expect("collections");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["experts"].as_array().expect("members").len(), 1);
    }

    #[tokio::test]
    async fn app_expert_catalog_serves_rows_whose_roles_the_viewer_holds() {
        let app = role_router(&["org_finance"], sdkwork_web_core::WebApiSurface::AppApi);
        let (_, body) = get_json(&app, "/app/v3/api/ai/experts?page=1&page_size=10").await;
        assert_eq!(body["data"]["items"].as_array().expect("experts").len(), 2);
        let (status, team) = get_json(&app, "/app/v3/api/ai/expert_teams/team-finance").await;
        assert_eq!(status, StatusCode::OK, "{team}");
        let (_, collections) = get_json(
            &app,
            "/app/v3/api/ai/expert_collections?page=1&page_size=10",
        )
        .await;
        let rows = collections["data"]["items"]
            .as_array()
            .expect("collections");
        assert_eq!(rows[0]["experts"].as_array().expect("members").len(), 2);
    }

    #[tokio::test]
    async fn app_expert_collections_require_own_grant_and_member_visibility() {
        let store = Arc::new(role_scoped_collection_store());

        let finance = role_router_with(
            store.clone(),
            &["org_finance"],
            sdkwork_web_core::WebApiSurface::AppApi,
        );
        let (_, body) = get_json(
            &finance,
            "/app/v3/api/ai/expert_collections?page=1&page_size=10",
        )
        .await;
        let rows = body["data"]["items"].as_array().expect("collections");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["collectionCode"], "collection-open");
        assert_eq!(rows[0]["experts"].as_array().expect("members").len(), 2);
        assert_eq!(body["data"]["pageInfo"]["totalItems"], "1");

        let no_roles =
            role_router_with(store.clone(), &[], sdkwork_web_core::WebApiSurface::AppApi);
        let (_, body) = get_json(
            &no_roles,
            "/app/v3/api/ai/expert_collections?page=1&page_size=10",
        )
        .await;
        let rows = body["data"]["items"].as_array().expect("collections");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["collectionCode"], "collection-open");
        let members = rows[0]["experts"].as_array().expect("members");
        assert_eq!(members.len(), 1);
        assert_eq!(members[0]["expertSlug"], "design-ui");

        let admin = role_router_with(
            store.clone(),
            &["org_admin"],
            sdkwork_web_core::WebApiSurface::AppApi,
        );
        let (_, body) = get_json(
            &admin,
            "/app/v3/api/ai/expert_collections?page=1&page_size=10",
        )
        .await;
        let rows = body["data"]["items"].as_array().expect("collections");
        assert_eq!(rows.len(), 2);
        let open = rows
            .iter()
            .find(|row| row["collectionCode"] == "collection-open")
            .expect("open collection");
        assert_eq!(open["experts"].as_array().expect("members").len(), 1);
        let restricted = rows
            .iter()
            .find(|row| row["collectionCode"] == "collection-admin")
            .expect("admin collection");
        assert_eq!(restricted["experts"].as_array().expect("members").len(), 1);

        let backend = role_router_with(
            store.clone(),
            &[],
            sdkwork_web_core::WebApiSurface::BackendApi,
        );
        let (_, body) = get_json(
            &backend,
            "/backend/v3/api/ai/expert_collections?page=1&page_size=10",
        )
        .await;
        let rows = body["data"]["items"].as_array().expect("collections");
        assert_eq!(rows.len(), 2);
        let open = rows
            .iter()
            .find(|row| row["collectionCode"] == "collection-open")
            .expect("open collection");
        assert_eq!(open["experts"].as_array().expect("members").len(), 2);
    }

    #[tokio::test]
    async fn app_featured_shelves_filter_shelf_grant_and_member_grant() {
        let store = Arc::new(role_scoped_collection_store());

        let finance = role_router_with(
            store.clone(),
            &["org_finance"],
            sdkwork_web_core::WebApiSurface::AppApi,
        );
        let (status, body) = get_json(
            &finance,
            "/backend/v3/api/experts/featured_shelves?scope=expert",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let rows = body["data"]["items"].as_array().expect("shelves");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["shelfCode"], "collection-open");
        assert_eq!(rows[0]["items"].as_array().expect("items").len(), 2);
        assert_eq!(body["data"]["pageInfo"]["totalItems"], "1");

        let no_roles =
            role_router_with(store.clone(), &[], sdkwork_web_core::WebApiSurface::AppApi);
        let (_, body) = get_json(
            &no_roles,
            "/backend/v3/api/experts/featured_shelves?scope=expert",
        )
        .await;
        let rows = body["data"]["items"].as_array().expect("shelves");
        assert_eq!(rows.len(), 1);
        let items = rows[0]["items"].as_array().expect("items");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["itemKey"], "agent.expert.design-ui");

        let admin = role_router_with(
            store.clone(),
            &["org_admin"],
            sdkwork_web_core::WebApiSurface::AppApi,
        );
        let (_, body) = get_json(
            &admin,
            "/backend/v3/api/experts/featured_shelves?scope=expert",
        )
        .await;
        let rows = body["data"]["items"].as_array().expect("shelves");
        assert_eq!(rows.len(), 2);
        let open = rows
            .iter()
            .find(|row| row["shelfCode"] == "collection-open")
            .expect("open shelf");
        assert_eq!(open["items"].as_array().expect("items").len(), 1);
        let restricted = rows
            .iter()
            .find(|row| row["shelfCode"] == "collection-admin")
            .expect("admin shelf");
        assert_eq!(restricted["items"].as_array().expect("items").len(), 1);

        let backend = role_router_with(
            store.clone(),
            &[],
            sdkwork_web_core::WebApiSurface::BackendApi,
        );
        let (_, body) = get_json(
            &backend,
            "/backend/v3/api/experts/featured_shelves?scope=expert",
        )
        .await;
        let rows = body["data"]["items"].as_array().expect("shelves");
        assert_eq!(rows.len(), 2);
        let open = rows
            .iter()
            .find(|row| row["shelfCode"] == "collection-open")
            .expect("open shelf");
        assert_eq!(open["items"].as_array().expect("items").len(), 2);
    }

    #[tokio::test]
    async fn backend_expert_mirror_lists_every_row_for_assignment() {
        let backend = role_router(&[], sdkwork_web_core::WebApiSurface::BackendApi);
        let (_, body) = get_json(&backend, "/backend/v3/api/ai/experts?page=1&page_size=10").await;
        assert_eq!(body["data"]["items"].as_array().expect("experts").len(), 2);
        let (status, team) =
            get_json(&backend, "/backend/v3/api/ai/expert_teams/team-finance").await;
        assert_eq!(status, StatusCode::OK, "{team}");
        let (_, divisions) = get_json(
            &backend,
            "/backend/v3/api/ai/expert_divisions?page=1&page_size=10",
        )
        .await;
        assert_eq!(
            divisions["data"]["items"]
                .as_array()
                .expect("divisions")
                .len(),
            2
        );
    }

    /// Test-only catalog store that records the tenant/organization scope every
    /// catalog handler hands to the store. The inner in-memory store ignores
    /// scope, so this wrapper proves the HTTP boundary forwards the verified
    /// request scope consistently; the live PostgreSQL test proves the SQL.
    struct ScopeRecordingExpertStore {
        inner: InMemoryExpertCatalogStore,
        scopes: std::sync::Mutex<Vec<(u64, u64)>>,
        calls: std::sync::Mutex<Vec<(&'static str, u64, u64)>>,
    }

    impl ScopeRecordingExpertStore {
        fn record(&self, method: &'static str, tenant_id: u64, organization_id: u64) {
            self.calls
                .lock()
                .unwrap()
                .push((method, tenant_id, organization_id));
        }
    }

    impl ExpertCatalogStore for ScopeRecordingExpertStore {
        fn role_restriction_enabled(
            &self,
            tenant_id: u64,
            organization_id: u64,
        ) -> KernelResult<bool> {
            self.record("role_restriction_enabled", tenant_id, organization_id);
            self.inner
                .role_restriction_enabled(tenant_id, organization_id)
        }

        fn divisions(
            &self,
            tenant_id: u64,
            organization_id: u64,
        ) -> KernelResult<Vec<ExpertDivisionRecord>> {
            self.record("divisions", tenant_id, organization_id);
            self.inner.divisions(tenant_id, organization_id)
        }

        fn experts(&self, tenant_id: u64, organization_id: u64) -> KernelResult<Vec<ExpertRecord>> {
            self.scopes
                .lock()
                .unwrap()
                .push((tenant_id, organization_id));
            self.record("experts", tenant_id, organization_id);
            self.inner.experts(tenant_id, organization_id)
        }

        fn expert_page(
            &self,
            tenant_id: u64,
            organization_id: u64,
            filter: &ExpertPageFilter,
            page: i64,
            page_size: i64,
        ) -> KernelResult<ExpertPageRecord> {
            self.record("expert_page", tenant_id, organization_id);
            self.inner
                .expert_page(tenant_id, organization_id, filter, page, page_size)
        }

        fn expert_summary(
            &self,
            tenant_id: u64,
            organization_id: u64,
            filter: &ExpertPageFilter,
        ) -> KernelResult<ExpertSummaryRecord> {
            self.scopes
                .lock()
                .unwrap()
                .push((tenant_id, organization_id));
            self.record("expert_summary", tenant_id, organization_id);
            self.inner
                .expert_summary(tenant_id, organization_id, filter)
        }

        fn expert(
            &self,
            tenant_id: u64,
            organization_id: u64,
            slug: &str,
        ) -> KernelResult<Option<ExpertRecord>> {
            self.record("expert", tenant_id, organization_id);
            self.inner.expert(tenant_id, organization_id, slug)
        }

        fn persona(
            &self,
            tenant_id: u64,
            organization_id: u64,
            expert_agent_id: &str,
            locale: &str,
        ) -> KernelResult<Option<ExpertPersonaRecord>> {
            self.record("persona", tenant_id, organization_id);
            self.inner
                .persona(tenant_id, organization_id, expert_agent_id, locale)
        }

        fn personas(
            &self,
            tenant_id: u64,
            organization_id: u64,
            locale: &str,
        ) -> KernelResult<Vec<ExpertPersonaRecord>> {
            self.record("personas", tenant_id, organization_id);
            self.inner.personas(tenant_id, organization_id, locale)
        }

        fn teams(&self, tenant_id: u64, organization_id: u64) -> KernelResult<Vec<ExpertTeamRow>> {
            self.record("teams", tenant_id, organization_id);
            self.inner.teams(tenant_id, organization_id)
        }

        fn team(
            &self,
            tenant_id: u64,
            organization_id: u64,
            team_id: &str,
        ) -> KernelResult<Option<ExpertTeamRow>> {
            self.record("team", tenant_id, organization_id);
            self.inner.team(tenant_id, organization_id, team_id)
        }

        fn set_team_role_codes(
            &self,
            tenant_id: u64,
            organization_id: u64,
            team_id: &str,
            role_codes: &[String],
        ) -> KernelResult<bool> {
            self.record("set_team_role_codes", tenant_id, organization_id);
            self.inner
                .set_team_role_codes(tenant_id, organization_id, team_id, role_codes)
        }

        fn insert_team(
            &self,
            tenant_id: u64,
            organization_id: u64,
            operator_id: u64,
            team: &ExpertTeamRow,
        ) -> KernelResult<()> {
            self.record("insert_team", tenant_id, organization_id);
            self.inner
                .insert_team(tenant_id, organization_id, operator_id, team)
        }

        fn replace_team(
            &self,
            tenant_id: u64,
            organization_id: u64,
            operator_id: u64,
            team: &ExpertTeamRow,
        ) -> KernelResult<bool> {
            self.record("replace_team", tenant_id, organization_id);
            self.inner
                .replace_team(tenant_id, organization_id, operator_id, team)
        }

        fn delete_team(
            &self,
            tenant_id: u64,
            organization_id: u64,
            operator_id: u64,
            team_id: &str,
        ) -> KernelResult<bool> {
            self.record("delete_team", tenant_id, organization_id);
            self.inner
                .delete_team(tenant_id, organization_id, operator_id, team_id)
        }

        fn collections(
            &self,
            tenant_id: u64,
            organization_id: u64,
        ) -> KernelResult<Vec<ExpertCollectionRow>> {
            self.record("collections", tenant_id, organization_id);
            self.inner.collections(tenant_id, organization_id)
        }

        fn collection(
            &self,
            tenant_id: u64,
            organization_id: u64,
            collection_code: &str,
        ) -> KernelResult<Option<ExpertCollectionRow>> {
            self.record("collection", tenant_id, organization_id);
            self.inner
                .collection(tenant_id, organization_id, collection_code)
        }

        fn featured_shelves(
            &self,
            tenant_id: u64,
            organization_id: u64,
        ) -> KernelResult<Vec<ExpertFeaturedShelfRecord>> {
            self.record("featured_shelves", tenant_id, organization_id);
            self.inner.featured_shelves(tenant_id, organization_id)
        }

        fn upsert_featured_shelf(
            &self,
            tenant_id: u64,
            organization_id: u64,
            operator_id: u64,
            command: &ExpertFeaturedShelfCommand,
        ) -> KernelResult<ExpertFeaturedShelfRecord> {
            self.record("upsert_featured_shelf", tenant_id, organization_id);
            self.inner
                .upsert_featured_shelf(tenant_id, organization_id, operator_id, command)
        }

        fn delete_featured_shelf(
            &self,
            tenant_id: u64,
            organization_id: u64,
            shelf_code: &str,
        ) -> KernelResult<()> {
            self.record("delete_featured_shelf", tenant_id, organization_id);
            self.inner
                .delete_featured_shelf(tenant_id, organization_id, shelf_code)
        }

        fn import_public_expert(
            &self,
            tenant_id: u64,
            organization_id: u64,
            operator_id: u64,
            source_slug: &str,
        ) -> KernelResult<ExpertRecord> {
            self.record("import_public_expert", tenant_id, organization_id);
            self.inner
                .import_public_expert(tenant_id, organization_id, operator_id, source_slug)
        }

        fn publish_public_expert(
            &self,
            tenant_id: u64,
            organization_id: u64,
            operator_id: u64,
            source_slug: &str,
        ) -> KernelResult<ExpertPublicMarketPublicationRecord> {
            self.record("publish_public_expert", tenant_id, organization_id);
            self.inner
                .publish_public_expert(tenant_id, organization_id, operator_id, source_slug)
        }

        fn unpublish_public_expert(
            &self,
            tenant_id: u64,
            organization_id: u64,
            source_slug: &str,
        ) -> KernelResult<()> {
            self.record("unpublish_public_expert", tenant_id, organization_id);
            self.inner
                .unpublish_public_expert(tenant_id, organization_id, source_slug)
        }

        fn public_expert_publications(
            &self,
            tenant_id: u64,
            organization_id: u64,
        ) -> KernelResult<Vec<ExpertPublicMarketPublicationRecord>> {
            self.record("public_expert_publications", tenant_id, organization_id);
            self.inner
                .public_expert_publications(tenant_id, organization_id)
        }
    }

    #[tokio::test]
    async fn backend_expert_summary_passes_the_resolved_tenant_and_organization_scope() {
        let store = Arc::new(ScopeRecordingExpertStore {
            inner: summary_store(),
            scopes: std::sync::Mutex::new(Vec::new()),
            calls: std::sync::Mutex::new(Vec::new()),
        });
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            IamGatedPolicyProvider::new("policy.agents.test.iam-gated"),
        )
        .with_expert_catalog_store(store.clone());
        let context = AgentRequestContext::new("300301", "100")
            .with_organization_id("77")
            .with_subject_id("100")
            .with_roles(["ai.agents.read"])
            .with_trace_id("trace-test-fixed")
            .with_request_id("req-test-fixed");
        let mut web = test_web_context();
        web.api_surface = sdkwork_web_core::WebApiSurface::BackendApi;
        let app = build_combined_routes()
            .with_state(state)
            .layer(Extension(context))
            .layer(Extension(web));

        let (status, body) =
            get_json(&app, "/backend/v3/api/ai/experts/summary?division=design").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_expert_summary(&body, "2", "1");
        let (status, body) = get_json(&app, "/backend/v3/api/ai/experts/summary?q=designer").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_expert_summary(&body, "2", "1");
        assert_eq!(
            store.scopes.lock().unwrap().as_slice(),
            [(300301_u64, 77_u64), (300301, 77)],
            "both the aggregate and keyword read must bind the resolved tenant/organization scope"
        );
    }

    #[tokio::test]
    async fn expert_catalog_capabilities_forward_the_verified_scope_in_both_login_modes() {
        for (organization_id, expected_organization) in [("0", 0_u64), ("77", 77_u64)] {
            let store = Arc::new(ScopeRecordingExpertStore {
                inner: store(),
                scopes: std::sync::Mutex::new(Vec::new()),
                calls: std::sync::Mutex::new(Vec::new()),
            });
            let state = AgentHttpState::new(
                InMemoryAgentRepository::new(),
                InMemoryAgentAuditSink::default(),
                IamGatedPolicyProvider::new("policy.agents.test.iam-gated"),
            )
            .with_expert_catalog_store(store.clone());
            let context = AgentRequestContext::new("300301", "100")
                .with_organization_id(organization_id)
                .with_subject_id("100")
                .with_roles(["ai.agents.read", "ai.agents.manage"])
                .with_trace_id("trace-test-fixed")
                .with_request_id("req-test-fixed");
            let mut web = test_web_context();
            web.api_surface = sdkwork_web_core::WebApiSurface::BackendApi;
            let app = build_combined_routes()
                .with_state(state)
                .layer(Extension(context))
                .layer(Extension(web));

            for uri in [
                "/backend/v3/api/ai/expert_divisions?page=1&page_size=10",
                "/backend/v3/api/ai/experts?page=1&page_size=10",
                "/backend/v3/api/ai/experts/summary",
                "/backend/v3/api/ai/experts/design-ui?locale=zh-CN",
                "/backend/v3/api/ai/expert_teams?page=1&page_size=10",
                "/backend/v3/api/ai/expert_teams/team-product?locale=zh-CN",
                "/backend/v3/api/ai/expert_personas?page=1&page_size=10&locale=zh-CN",
                "/backend/v3/api/ai/expert_collections?page=1&page_size=10",
                "/backend/v3/api/experts/featured_shelves?scope=expert",
                "/backend/v3/api/ai/agents/visibility_policy",
            ] {
                let (status, body) = get_json(&app, uri).await;
                assert_eq!(status, StatusCode::OK, "{organization_id} {uri}: {body}");
            }

            let expected_restriction = expected_organization == 77;
            let (status, body) = send_json(
                &app,
                "PUT",
                "/backend/v3/api/ai/agents/visibility_policy",
                Some(serde_json::json!({
                    "roleRestrictionEnabled": expected_restriction,
                    "expectedVersion": "1"
                })),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{organization_id}: {body}");
            let (status, body) =
                get_json(&app, "/backend/v3/api/ai/agents/visibility_policy").await;
            assert_eq!(status, StatusCode::OK, "{organization_id}: {body}");
            assert_eq!(
                body["data"]["item"]["roleRestrictionEnabled"],
                serde_json::Value::Bool(expected_restriction)
            );

            let (status, body) = send_json(
                &app,
                "PUT",
                "/backend/v3/api/ai/expert_teams/team-product/roles",
                Some(serde_json::json!({ "allowedRoleCodes": ["org_finance"] })),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{organization_id}: {body}");

            let team_id = format!("team-scope-{organization_id}");
            let team_body = team_create_body(&team_id);
            let (status, body) = send_json(
                &app,
                "POST",
                "/backend/v3/api/ai/expert_teams",
                Some(team_body.clone()),
            )
            .await;
            assert_eq!(status, StatusCode::CREATED, "{organization_id}: {body}");
            let (status, body) = send_json(
                &app,
                "PUT",
                &format!("/backend/v3/api/ai/expert_teams/{team_id}"),
                Some(team_body),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{organization_id}: {body}");
            let (status, body) = send_json(
                &app,
                "DELETE",
                &format!("/backend/v3/api/ai/expert_teams/{team_id}"),
                None,
            )
            .await;
            assert_eq!(status, StatusCode::NO_CONTENT, "{organization_id}: {body}");

            let shelf_body = featured_command("collection", &[("agent.expert.design-ui", 0)]);
            let (status, body) = send_json(
                &app,
                "PUT",
                "/backend/v3/api/experts/featured_shelves/expert/collection-ecommerce",
                Some(shelf_body),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{organization_id}: {body}");
            let (status, body) = send_json(
                &app,
                "DELETE",
                "/backend/v3/api/experts/featured_shelves/expert/collection-ecommerce",
                None,
            )
            .await;
            assert_eq!(status, StatusCode::NO_CONTENT, "{organization_id}: {body}");

            let calls = store.calls.lock().unwrap();
            for method in [
                "divisions",
                "experts",
                "expert_page",
                "expert_summary",
                "expert",
                "persona",
                "teams",
                "team",
                "set_team_role_codes",
                "insert_team",
                "replace_team",
                "delete_team",
                "personas",
                "collections",
                "featured_shelves",
                "upsert_featured_shelf",
                "delete_featured_shelf",
            ] {
                assert!(
                    calls.iter().any(|(recorded, _, _)| *recorded == method),
                    "scope regression did not exercise {method} for organization {organization_id}"
                );
            }
            assert!(
                calls
                    .iter()
                    .all(|(_, tenant_id, org_id)| *tenant_id == 300301
                        && *org_id == expected_organization),
                "every expert capability must bind the verified tenant and organization: {calls:?}"
            );
        }
    }

    #[tokio::test]
    async fn backend_expert_summary_aggregates_every_filtered_expert_across_pages() {
        let backend = role_router_with(
            Arc::new(summary_store()),
            &[],
            sdkwork_web_core::WebApiSurface::BackendApi,
        );
        // One row on the page, five rows in the aggregate: the counters never
        // come from the requested page window.
        let (_, page) = get_json(&backend, "/backend/v3/api/ai/experts?page=1&page_size=1").await;
        assert_eq!(page["data"]["items"].as_array().expect("experts").len(), 1);
        assert_eq!(page["data"]["pageInfo"]["totalItems"], "5");

        let cases = [
            ("", ("5", "2")),
            ("division=design", ("2", "1")),
            ("division=expert-design", ("2", "1")),
            ("division=engineering", ("2", "0")),
            ("q=designer", ("2", "1")),
            ("q=engineer", ("2", "0")),
            ("q=epsilon", ("1", "1")),
            ("q=missing", ("0", "0")),
            ("division=design&q=alpha", ("1", "1")),
        ];
        for (filter, (total, featured)) in cases {
            let summary_uri = if filter.is_empty() {
                "/backend/v3/api/ai/experts/summary".to_string()
            } else {
                format!("/backend/v3/api/ai/experts/summary?{filter}")
            };
            let (status, body) = get_json(&backend, &summary_uri).await;
            assert_eq!(status, StatusCode::OK, "{body}");
            assert_expert_summary(&body, total, featured);

            let list_uri = if filter.is_empty() {
                "/backend/v3/api/ai/experts?page=1&page_size=1".to_string()
            } else {
                format!("/backend/v3/api/ai/experts?page=1&page_size=1&{filter}")
            };
            let (list_status, list) = get_json(&backend, &list_uri).await;
            assert_eq!(list_status, StatusCode::OK, "{list}");
            assert_eq!(
                list["data"]["pageInfo"]["totalItems"], total,
                "summary total must equal the list total for filter {filter:?}"
            );
        }
    }

    #[tokio::test]
    async fn app_expert_catalog_serves_every_row_when_the_tenant_allows_it() {
        // The switch off means role codes are inert, matching the agent catalog.
        let mut store = restricted_store();
        store = store.with_role_restriction(false);
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            IamGatedPolicyProvider::new("policy.agents.test.iam-gated"),
        )
        .with_expert_catalog_store(Arc::new(store));
        let context = AgentRequestContext::new("100001", "100")
            .with_organization_id("0")
            .with_subject_id("100")
            .with_roles(Vec::<String>::new())
            .with_trace_id("trace-test-fixed")
            .with_request_id("req-test-fixed");
        let app = build_combined_routes()
            .with_state(state)
            .layer(Extension(context))
            .layer(Extension(test_web_context()));
        let (_, body) = get_json(&app, "/app/v3/api/ai/experts?page=1&page_size=10").await;
        assert_eq!(body["data"]["items"].as_array().expect("experts").len(), 2);
    }

    async fn get_json(app: &axum::Router, uri: &str) -> (StatusCode, Value) {
        let request = Request::builder()
            .method("GET")
            .uri(uri)
            .body(Body::empty())
            .expect("request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("request should be served");
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("response body should read");
        let body = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).expect("response body should be json")
        };
        (status, body)
    }

    async fn send_json(
        app: &axum::Router,
        method: &str,
        uri: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut builder = Request::builder().method(method).uri(uri);
        if body.is_some() {
            builder = builder.header("content-type", "application/json");
        }
        let request = builder
            .body(match body {
                Some(value) => Body::from(value.to_string()),
                None => Body::empty(),
            })
            .expect("request should be built");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("request should be served");
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("response body should read");
        let body = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).expect("response body should be json")
        };
        (status, body)
    }

    fn featured_command(kind: &str, members: &[(&str, i32)]) -> Value {
        serde_json::json!({
            "scope": "expert",
            "shelfCode": "collection-ecommerce",
            "kind": kind,
            "title": "电商运营",
            "description": "精选电商运营专家。",
            "titleLocales": {
                "zh-CN": "电商运营",
                "en-US": "E-commerce operations"
            },
            "descriptionLocales": {
                "zh-CN": "精选电商运营专家。",
                "en-US": "Curated e-commerce experts"
            },
            "artworkUrl": "ecommerce",
            "sortOrder": 10,
            "visibility": "public",
            "allowedRoleCodes": [],
            "members": members.iter().map(|(key, sort_order)| serde_json::json!({
                "itemKey": key,
                "sortOrder": sort_order,
                "installWithCollection": true,
                "displayName": format!("{key} card"),
                "displayDescription": "curated copy"
            })).collect::<Vec<_>>()
        })
    }

    #[tokio::test]
    async fn serves_and_replaces_the_expert_featured_shelf() {
        let app = router();
        let (status, body) = get_json(
            &app,
            "/backend/v3/api/experts/featured_shelves?scope=expert",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let shelf = &body["data"]["items"][0];
        assert_eq!(shelf["scope"], "expert");
        assert_eq!(shelf["kind"], "collection");
        assert_eq!(shelf["shelfCode"], "collection-ecommerce");
        assert_eq!(shelf["version"], "1");

        // An item shelf with two members is rejected before storage.
        let (status, body) = send_json(
            &app,
            "PUT",
            "/backend/v3/api/experts/featured_shelves/expert/collection-ecommerce",
            Some(featured_command(
                "item",
                &[
                    ("agent.expert.design-ui", 0),
                    ("agent.expert.engineering-api", 10),
                ],
            )),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");

        let (status, body) = send_json(
            &app,
            "PUT",
            "/backend/v3/api/experts/featured_shelves/expert/collection-ecommerce",
            Some(featured_command(
                "collection",
                &[
                    ("agent.expert.engineering-api", 10),
                    ("agent.expert.design-ui", 0),
                ],
            )),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let item = &body["data"]["item"];
        assert_eq!(
            item["items"]
                .as_array()
                .expect("members")
                .iter()
                .map(|member| member["itemKey"].as_str().unwrap_or_default())
                .collect::<Vec<_>>(),
            vec!["agent.expert.design-ui", "agent.expert.engineering-api"]
        );
        assert_eq!(
            item["items"][0]["displayName"],
            "agent.expert.design-ui card"
        );
        assert_eq!(item["items"][0]["displayDescription"], "curated copy");
        assert_eq!(item["version"], "2");

        let (status, body) = send_json(
            &app,
            "DELETE",
            "/backend/v3/api/experts/featured_shelves/expert/collection-ecommerce",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
        let (_, body) = get_json(
            &app,
            "/backend/v3/api/experts/featured_shelves?scope=expert",
        )
        .await;
        assert!(body["data"]["items"].as_array().expect("items").is_empty());
    }

    #[tokio::test]
    async fn serves_experts_with_the_market_profile_fields() {
        let (status, body) =
            get_json(&router(), "/app/v3/api/ai/experts?page=1&page_size=10").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let items = body["data"]["items"]
            .as_array()
            .expect("the list envelope carries items");
        assert_eq!(items.len(), 2);
        let first = &items[0];
        assert_eq!(first["slug"], "design-ui");
        assert_eq!(first["agentId"], "agent.expert.design-ui");
        assert_eq!(first["name"], "界面设计师");
        assert_eq!(first["nameEn"], "UI Designer");
        assert_eq!(first["description"], "设计界面与视觉系统");
        assert_eq!(
            first["descriptionEn"],
            "Designs interfaces and visual systems"
        );
        assert_eq!(first["divisionCode"], "design");
        assert_eq!(first["tags"], serde_json::json!(["界面", "视觉"]));
        // The editorial profile the market cards render.
        assert_eq!(first["usageCount"], 12_345);
        assert_eq!(first["badgeCode"], "leader");
        assert_eq!(first["sortOrder"], 3);
        assert_eq!(first["publishedAt"], "2026-11-19T16:00:00Z");
        // An expert without a profile row still serves neutral values.
        let second = &items[1];
        assert_eq!(second["usageCount"], 0);
        assert!(second["badgeCode"].is_null());
        assert!(second["publishedAt"].is_null());
    }

    #[tokio::test]
    async fn serves_the_exact_page_metadata_of_one_catalog_page() {
        // The catalog page is selected by the store, which also returns the
        // exact filtered total; the handler must keep the standard offset
        // envelope from those two values.
        let (status, body) = get_json(&router(), "/app/v3/api/ai/experts?page=2&page_size=1").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let items = body["data"]["items"].as_array().expect("experts");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["slug"], "engineering-api");
        let page_info = &body["data"]["pageInfo"];
        assert_eq!(page_info["page"], 2);
        assert_eq!(page_info["pageSize"], 1);
        assert_eq!(page_info["totalItems"], "2");
        assert_eq!(page_info["totalPages"], 2);
        assert_eq!(page_info["hasMore"], false);
    }

    #[tokio::test]
    async fn serves_divisions_with_counts() {
        let (status, body) = get_json(
            &router(),
            "/app/v3/api/ai/expert_divisions?page=1&page_size=10",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let items = body["data"]["items"].as_array().expect("divisions");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0]["code"], "design");
        assert_eq!(items[0]["name"], "设计");
        assert_eq!(items[0]["nameEn"], "Design");
        // The taxonomy statement already counts the published experts per
        // division, so an unrestricted viewer is served that count directly
        // (the fixture deliberately disagrees with its expert rows to prove the
        // handler no longer recomputes from the full catalog). The restricted
        // path recomputes and is covered by the role tests.
        assert_eq!(items[0]["expertCount"], 2);
    }

    #[tokio::test]
    async fn serves_collections_with_ordered_localized_members() {
        let (status, body) = get_json(
            &router(),
            "/app/v3/api/ai/expert_collections?page=1&page_size=10&locale=en-US",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let item = &body["data"]["items"][0];
        assert_eq!(item["collectionCode"], "collection-ecommerce");
        assert_eq!(item["name"], "E-commerce operations");
        assert_eq!(item["coverKey"], "ecommerce");
        let experts = item["experts"].as_array().expect("collection members");
        assert_eq!(experts.len(), 2);
        // Members keep their position order and localize their label.
        assert_eq!(experts[0]["expertSlug"], "design-ui");
        assert_eq!(experts[0]["label"], "China e-commerce operator");
        assert_eq!(experts[1]["expertSlug"], "engineering-api");
    }

    #[tokio::test]
    async fn serves_teams_with_members() {
        let (status, body) =
            get_json(&router(), "/app/v3/api/ai/expert_teams?page=1&page_size=10").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let item = &body["data"]["items"][0];
        assert_eq!(item["teamId"], "team-product");
        assert_eq!(item["divisionCode"], "design");
        assert_eq!(item["name"], "产品评审团");
        assert_eq!(item["coordinatorMode"], "template");
        let members = item["members"].as_array().expect("team members");
        assert_eq!(members.len(), 1);
        assert_eq!(members[0]["expertSlug"], "design-ui");
        assert_eq!(members[0]["duty"], "体验");
        // The runtime prompt and the team dialog both render the shared
        // constraints and the delivery requirement, so the payload carries them.
        assert_eq!(
            item["constraints"],
            "Only review; report gaps instead of editing."
        );
        assert_eq!(item["deliveryRequirements"], "一份结论");
        // A template coordinator carries no prompt of its own; the package
        // resolves the text from the template id.
        assert_eq!(item["coordinatorPrompt"], "");
    }

    #[tokio::test]
    async fn filters_by_division_and_reports_missing_experts() {
        let (status, body) = get_json(
            &router(),
            "/app/v3/api/ai/experts?page=1&page_size=10&division=engineering",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let items = body["data"]["items"].as_array().expect("filtered items");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["slug"], "engineering-api");

        let (status, _) = get_json(&router(), "/app/v3/api/ai/experts/not-a-real-expert").await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        // The documented `expert-<division>` spelling filters the same expert rows
        // the bare code does, so a consumer can pass a division record's own code.
        let (status, body) = get_json(
            &router(),
            "/app/v3/api/ai/experts?page=1&page_size=10&division=expert-engineering",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let items = body["data"]["items"]
            .as_array()
            .expect("prefixed division items");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["slug"], "engineering-api");
    }

    /// The backend-admin surface mounts the same handlers, so every catalog read
    /// must answer with the app payload byte for byte. This proves the
    /// administration console consumes the real catalog instead of a second
    /// implementation that could drift from the market page.
    #[tokio::test]
    async fn serves_the_same_expert_catalog_on_the_backend_admin_surface() {
        let (_, detail) = get_json(&router(), "/app/v3/api/ai/experts/design-ui").await;
        assert_eq!(detail["data"]["item"]["name"], "界面设计师");
        assert_eq!(detail["data"]["item"]["nameEn"], "UI Designer");
        assert_eq!(
            detail["data"]["item"]["descriptionEn"],
            "Designs interfaces and visual systems"
        );
        for (app_uri, backend_uri) in [
            (
                "/app/v3/api/ai/expert_divisions?page=1&page_size=10",
                "/backend/v3/api/ai/expert_divisions?page=1&page_size=10",
            ),
            (
                "/app/v3/api/ai/experts?page=1&page_size=10",
                "/backend/v3/api/ai/experts?page=1&page_size=10",
            ),
            (
                "/app/v3/api/ai/experts/design-ui",
                "/backend/v3/api/ai/experts/design-ui",
            ),
            (
                "/app/v3/api/ai/expert_teams?page=1&page_size=10",
                "/backend/v3/api/ai/expert_teams?page=1&page_size=10",
            ),
            (
                "/app/v3/api/ai/expert_teams/team-product",
                "/backend/v3/api/ai/expert_teams/team-product",
            ),
            (
                "/app/v3/api/ai/expert_personas?page=1&page_size=10&locale=zh-CN",
                "/backend/v3/api/ai/expert_personas?page=1&page_size=10&locale=zh-CN",
            ),
            (
                "/app/v3/api/ai/expert_collections?page=1&page_size=10",
                "/backend/v3/api/ai/expert_collections?page=1&page_size=10",
            ),
        ] {
            let (app_status, app_body) = get_json(&router(), app_uri).await;
            let (backend_status, backend_body) = get_json(&router(), backend_uri).await;
            assert_eq!(app_status, StatusCode::OK, "{app_uri}: {app_body}");
            assert_eq!(
                backend_status,
                StatusCode::OK,
                "{backend_uri}: {backend_body}"
            );
            assert_eq!(
                backend_body, app_body,
                "{backend_uri} must reuse the app expert catalog query"
            );
        }
    }

    fn public_market_router(
        expert_store: Arc<InMemoryExpertCatalogStore>,
        category_store: Arc<crate::agent_category::InMemoryAgentCategoryStore>,
        organization_id: &str,
    ) -> axum::Router {
        let state = AgentHttpState::new(
            InMemoryAgentRepository::new(),
            InMemoryAgentAuditSink::default(),
            IamGatedPolicyProvider::new("policy.agents.test.iam-gated"),
        )
        .with_expert_catalog_store(expert_store)
        .with_agent_category_store(category_store);
        let context = AgentRequestContext::new("100001", "100")
            .with_organization_id(organization_id)
            .with_subject_id("100")
            .with_roles(["ai.agents.read", "ai.agents.manage"])
            .with_trace_id("trace-test-fixed")
            .with_request_id("req-test-fixed");
        let mut web = test_web_context();
        web.api_surface = sdkwork_web_core::WebApiSurface::BackendApi;
        build_combined_routes()
            .with_state(state)
            .layer(Extension(context))
            .layer(Extension(web))
    }

    #[tokio::test]
    async fn tenant_login_cannot_import_public_market_records() {
        let backend = public_market_router(
            Arc::new(store()),
            Arc::new(crate::agent_category::InMemoryAgentCategoryStore::new()),
            "0",
        );
        for uri in [
            "/backend/v3/api/ai/experts/public/design-ui/import",
            "/backend/v3/api/ai/agent_categories/public/expert-design/import",
            "/backend/v3/api/experts/featured_shelves/public/collection-ecommerce/import",
        ] {
            let (status, body) = send_json(&backend, "POST", uri, None).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{uri}: {body}");
            assert_eq!(body["code"], 40304, "{uri}: {body}");
        }
    }

    #[tokio::test]
    async fn organization_imports_public_experts_categories_and_shelves() {
        use crate::agent_category::{
            AgentCategoryStatus, AgentCategoryStore, InMemoryAgentCategoryStore,
            ValidatedAgentCategoryCommand,
        };
        let category_store = Arc::new(InMemoryAgentCategoryStore::new());
        let public_category =
            |code: &str, name: &str, parent_id: Option<i64>| ValidatedAgentCategoryCommand {
                category_code: code.to_owned(),
                name: name.to_owned(),
                description: None,
                parent_id,
                sort_order: 0,
                icon_ref: Some("Users".to_owned()),
                tags: Vec::new(),
                attributes: std::collections::BTreeMap::new(),
                status: Some(AgentCategoryStatus::Active),
                expected_version: None,
            };
        let parent = category_store
            .upsert(
                100001,
                0,
                100,
                &public_category("expert-education", "Education", None),
            )
            .expect("public parent");
        category_store
            .upsert(
                100001,
                0,
                100,
                &public_category("expert-education_k12", "K-12", Some(parent.id)),
            )
            .expect("public child");
        let expert_store = Arc::new(store());
        let backend = public_market_router(expert_store, category_store, "77");

        let (status, body) = get_json(
            &backend,
            "/backend/v3/api/ai/experts/public?page=1&page_size=10",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(
            body["data"]["items"]
                .as_array()
                .expect("public experts")
                .len(),
            2
        );

        let (status, body) = send_json(
            &backend,
            "POST",
            "/backend/v3/api/ai/experts/public/design-ui/import",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["item"]["slug"], "design-ui-org-77");
        assert_eq!(
            body["data"]["item"]["agentId"],
            "agent.expert.design-ui-org-77"
        );
        let (status, _) = send_json(
            &backend,
            "POST",
            "/backend/v3/api/ai/experts/public/design-ui/import",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        let (status, detail) = get_json(
            &backend,
            "/backend/v3/api/ai/experts/design-ui-org-77?locale=zh-CN",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{detail}");
        assert_eq!(
            detail["data"]["item"]["agentId"],
            "agent.expert.design-ui-org-77"
        );

        let (status, body) = get_json(
            &backend,
            "/backend/v3/api/ai/agent_categories/public?page=1&page_size=10",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(
            body["data"]["items"]
                .as_array()
                .expect("public categories")
                .len(),
            2
        );
        let (status, body) = send_json(
            &backend,
            "POST",
            "/backend/v3/api/ai/agent_categories/public/expert-education_k12/import",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["item"]["categoryCode"], "expert-education_k12");
        assert_ne!(body["data"]["item"]["parentId"], parent.id.to_string());
        let (status, _) = send_json(
            &backend,
            "POST",
            "/backend/v3/api/ai/agent_categories/public/expert-education_k12/import",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);

        let (status, body) = get_json(
            &backend,
            "/backend/v3/api/experts/featured_shelves/public?scope=expert&page=1&page_size=10",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(
            body["data"]["items"]
                .as_array()
                .expect("public shelves")
                .len(),
            1
        );
        let (status, body) = send_json(
            &backend,
            "POST",
            "/backend/v3/api/experts/featured_shelves/public/collection-ecommerce/import",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let items = body["data"]["item"]["items"]
            .as_array()
            .expect("shelf items");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0]["itemKey"], "agent.expert.design-ui-org-77");
        assert_eq!(items[1]["itemKey"], "agent.expert.engineering-api-org-77");
        let (status, _) = send_json(
            &backend,
            "POST",
            "/backend/v3/api/experts/featured_shelves/public/collection-ecommerce/import",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
    }
}
