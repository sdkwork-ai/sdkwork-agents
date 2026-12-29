//! Automation service operations and storage contract. The same trait is
//! implemented by the bounded in-memory store used by tests and by the
//! PostgreSQL store in `sdkwork-intelligence-agents-service`.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use chrono::{DateTime, Utc};
use sdkwork_utils_rust::{format_datetime, now as current_time, sha256_hash, uuid};
use serde_json::Value;

use crate::client::{
    decode_client_schedule_unit, default_reserved_session_id, encode_client_schedule_unit,
    ScheduleCreateSpec, ScheduleDeliveryRecord, ScheduleDestination, ScheduleStatus,
    ScheduleStoredTarget, ScheduleTask,
};
use crate::error::AutomationError;
use crate::model::{
    automation_payload_hash, plan_materialization, AutomationListQuery, AutomationRunAttemptRecord,
    AutomationRunAttemptStatus, AutomationRunClaim, AutomationRunDelivered, AutomationRunLease,
    AutomationRunRecord, AutomationRunStatus, AutomationSchedulingPolicy, AutomationTaskPage,
    AutomationTaskRecord, AutomationTaskSource, AutomationTriggerKind, ClaimAutomationRunsRequest,
    EndedReason, MaterializeAutomationRequest, OverlapPolicy,
};
use crate::schedule::{format_instant, parse_instant, TimingInput};

const DELETE_SOFT_RETENTION_DAYS: i64 = 30;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutomationCreateSpecRequest {
    pub workspace_id: Option<String>,
    pub cwd: Option<String>,
    pub agent_preset: Option<String>,
}

impl AutomationCreateSpecRequest {
    fn into_spec(self) -> Result<ScheduleCreateSpec, AutomationError> {
        if self.workspace_id.is_some() && self.cwd.is_some() {
            return Err(AutomationError::validation(
                "workspaceId and cwd cannot both be set",
            ));
        }
        let destination = match (self.workspace_id, self.cwd) {
            (Some(workspace_id), _) => {
                if workspace_id.trim().is_empty() {
                    return Err(AutomationError::validation("workspaceId must not be empty"));
                }
                ScheduleDestination::Workspace { workspace_id }
            }
            (None, Some(cwd)) => {
                if cwd.trim().is_empty() {
                    return Err(AutomationError::validation("cwd must not be empty"));
                }
                ScheduleDestination::Directory { cwd }
            }
            (None, None) => ScheduleDestination::Default,
        };
        if self.agent_preset.as_deref().is_some_and(|value| value.trim().is_empty()) {
            return Err(AutomationError::validation("agentPreset must not be empty"));
        }
        Ok(ScheduleCreateSpec {
            destination,
            agent_preset: self.agent_preset,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AutomationTargetRequest {
    Session { session_id: String },
    NewOnce { create: Option<AutomationCreateSpecRequest> },
    New { create: Option<AutomationCreateSpecRequest> },
}

impl AutomationTargetRequest {
    fn into_stored_target(
        self,
        task_id: &str,
    ) -> Result<ScheduleStoredTarget, AutomationError> {
        match self {
            Self::Session { session_id } => {
                if session_id.trim().is_empty() {
                    return Err(AutomationError::validation("sessionId must not be empty"));
                }
                Ok(ScheduleStoredTarget::Session { session_id })
            }
            Self::NewOnce { create } => {
                let create = match create {
                    Some(create) => create.into_spec()?,
                    None => ScheduleCreateSpec {
                        destination: ScheduleDestination::Default,
                        agent_preset: None,
                    },
                };
                Ok(ScheduleStoredTarget::NewOnce {
                    session_id: default_reserved_session_id(task_id),
                    create,
                })
            }
            Self::New { create } => {
                let create = match create {
                    Some(create) => create.into_spec()?,
                    None => ScheduleCreateSpec {
                        destination: ScheduleDestination::Default,
                        agent_preset: None,
                    },
                };
                Ok(ScheduleStoredTarget::New { create })
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateAutomationCommand {
    pub tenant_id: u64,
    pub organization_id: u64,
    pub agent_id: String,
    pub owner_user_id: u64,
    pub automation_id: String,
    pub title: String,
    pub prompt: String,
    pub timing: TimingInput,
    pub target: Option<AutomationTargetRequest>,
    pub policy: AutomationSchedulingPolicy,
    pub requested_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UpdateAutomationPatch {
    pub title: Option<String>,
    pub prompt: Option<String>,
    pub timing: Option<TimingInput>,
    pub target: Option<AutomationTargetRequest>,
    pub active: Option<bool>,
    pub policy: Option<AutomationSchedulingPolicy>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateAutomationCommand {
    pub tenant_id: u64,
    pub organization_id: u64,
    pub automation_id: String,
    pub patch: UpdateAutomationPatch,
    pub expected_version: Option<u64>,
    pub expected_updated_at: Option<String>,
    pub requested_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteAutomationCommand {
    pub tenant_id: u64,
    pub organization_id: u64,
    pub automation_id: String,
    pub expected_version: Option<u64>,
    pub expected_updated_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportAutomationResult {
    pub source_version: u32,
    pub imported: Vec<AutomationTaskRecord>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunFailureDisposition {
    Retry,
    Reconcile,
    Terminal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailAutomationRunRequest {
    pub lease: AutomationRunLease,
    pub disposition: RunFailureDisposition,
    pub error_code: String,
    pub failure_class: String,
    pub retry_at: Option<String>,
    pub failed_at: String,
}

pub trait AutomationStore: Send + Sync {
    fn get_task(
        &self,
        tenant_id: u64,
        organization_id: u64,
        automation_id: &str,
    ) -> Result<Option<AutomationTaskRecord>, AutomationError>;

    fn list_tasks(
        &self,
        query: &AutomationListQuery,
    ) -> Result<AutomationTaskPage, AutomationError>;

    fn insert_task(
        &self,
        task: AutomationTaskRecord,
    ) -> Result<AutomationTaskRecord, AutomationError>;

    fn update_task(
        &self,
        task: AutomationTaskRecord,
        expected_version: u64,
    ) -> Result<AutomationTaskRecord, AutomationError>;

    fn delete_task(
        &self,
        tenant_id: u64,
        organization_id: u64,
        automation_id: &str,
        expected_version: Option<u64>,
    ) -> Result<AutomationTaskRecord, AutomationError>;

    fn materialize_due(
        &self,
        request: &MaterializeAutomationRequest,
    ) -> Result<Vec<AutomationRunRecord>, AutomationError>;

    fn claim_runs(
        &self,
        request: &ClaimAutomationRunsRequest,
    ) -> Result<Vec<AutomationRunClaim>, AutomationError>;

    fn get_run(
        &self,
        tenant_id: u64,
        organization_id: u64,
        run_id: &str,
    ) -> Result<Option<AutomationRunRecord>, AutomationError>;

    fn list_runs(
        &self,
        tenant_id: u64,
        organization_id: u64,
        automation_id: &str,
        limit: usize,
    ) -> Result<Vec<AutomationRunRecord>, AutomationError>;

    fn create_manual_run(
        &self,
        task: &AutomationTaskRecord,
        run_id: &str,
        idempotency_key: &str,
        requested_at: &str,
    ) -> Result<AutomationRunRecord, AutomationError>;

    fn mark_run_running(
        &self,
        lease: &AutomationRunLease,
        started_at: &str,
    ) -> Result<AutomationRunRecord, AutomationError>;

    fn complete_run(
        &self,
        lease: &AutomationRunLease,
        delivered: &AutomationRunDelivered,
        completed_at: &str,
    ) -> Result<AutomationRunRecord, AutomationError>;

    fn fail_run(
        &self,
        request: &FailAutomationRunRequest,
    ) -> Result<AutomationRunRecord, AutomationError>;

    fn recover_expired_leases(
        &self,
        now: &str,
        limit: usize,
    ) -> Result<u64, AutomationError>;
}

pub struct AutomationService<S: AutomationStore> {
    store: S,
}

impl<S: AutomationStore> AutomationService<S> {
    pub fn new(store: S) -> Self {
        Self { store }
    }

    pub fn store(&self) -> &S {
        &self.store
    }

    pub fn create_task(
        &self,
        command: CreateAutomationCommand,
    ) -> Result<AutomationTaskRecord, AutomationError> {
        command.policy.validate()?;
        let accepted_at = parse_instant(&command.requested_at)?;
        let automation_id = command.automation_id.trim().to_string();
        if automation_id.is_empty() || automation_id.len() > 128 {
            return Err(AutomationError::validation(
                "automationId must be a non-empty string of at most 128 bytes",
            ));
        }
        let record = command.timing.into_record(
            automation_id.clone(),
            command.title,
            command.prompt,
            accepted_at,
        )?;
        let target = match command.target {
            Some(target) => target.into_stored_target(&automation_id)?,
            None => ScheduleStoredTarget::NewOnce {
                session_id: default_reserved_session_id(&automation_id),
                create: ScheduleCreateSpec {
                    destination: ScheduleDestination::Default,
                    agent_preset: None,
                },
            },
        };
        let involved_session_ids = match &target {
            ScheduleStoredTarget::New { .. } => Vec::new(),
            ScheduleStoredTarget::Session { session_id }
            | ScheduleStoredTarget::NewOnce { session_id, .. } => vec![session_id.clone()],
        };
        let next_fire_at = Some(record.scheduled_at().to_string());
        let task = ScheduleTask {
            record,
            target,
            involved_session_ids,
            status: ScheduleStatus::Active,
            created_at: Some(command.requested_at.clone()),
            updated_at: Some(command.requested_at.clone()),
            last_delivery: None,
            delivery_history: crate::client::ScheduleDeliveryHistory {
                records: Vec::new(),
                earlier_records_unavailable: false,
                earlier_records_pruned: false,
            },
            pending_delivery: None,
        };
        let task_record = AutomationTaskRecord {
            id: 0,
            uuid: uuid(),
            tenant_id: command.tenant_id,
            organization_id: command.organization_id,
            automation_id,
            agent_id: command.agent_id,
            owner_user_id: command.owner_user_id,
            task,
            policy: command.policy,
            source: AutomationTaskSource::Cloud,
            source_version: 3,
            generation: 1,
            version: 0,
            next_fire_at,
            ended_reason: EndedReason::None,
            created_at: command.requested_at.clone(),
            updated_at: command.requested_at,
            ended_at: None,
            retention_until: None,
        };
        task_record.validate()?;
        self.store.insert_task(task_record)
    }

    pub fn get_task(
        &self,
        tenant_id: u64,
        organization_id: u64,
        automation_id: &str,
    ) -> Result<AutomationTaskRecord, AutomationError> {
        self.store
            .get_task(tenant_id, organization_id, automation_id)?
            .ok_or_else(|| {
                AutomationError::not_found(format!(
                    "automation task `{automation_id}` was not found"
                ))
            })
    }

    pub fn list_tasks(
        &self,
        query: &AutomationListQuery,
    ) -> Result<AutomationTaskPage, AutomationError> {
        self.store.list_tasks(query)
    }

    pub fn update_task(
        &self,
        command: UpdateAutomationCommand,
    ) -> Result<AutomationTaskRecord, AutomationError> {
        let accepted_at = parse_instant(&command.requested_at)?;
        let current = self.get_task(
            command.tenant_id,
            command.organization_id,
            &command.automation_id,
        )?;
        if let Some(expected_updated_at) = &command.expected_updated_at {
            if current.updated_at != *expected_updated_at {
                return Err(AutomationError::conflict(
                    "automation was updated after the editor read it",
                ));
            }
        }
        if let Some(expected_version) = command.expected_version {
            if current.version != expected_version {
                return Err(AutomationError::conflict(
                    "automation version changed before the update was applied",
                ));
            }
        }
        let patch = command.patch;
        let mut updated = current.clone();
        let title = patch
            .title
            .clone()
            .unwrap_or_else(|| current.task.record.title().to_string());
        let prompt = patch
            .prompt
            .clone()
            .unwrap_or_else(|| current.task.record.prompt().to_string());
        let timing_changed = patch.timing.is_some();
        let mut record = match patch.timing {
            Some(timing) => timing.into_record(
                current.automation_id.clone(),
                title,
                prompt,
                accepted_at,
            )?,
            None => {
                if patch.title.is_some() || patch.prompt.is_some() {
                    current
                        .task
                        .record
                        .with_title_prompt(title, prompt)?
                } else {
                    current.task.record.clone()
                }
            }
        };
        let mut target_changed = false;
        if let Some(target) = patch.target {
            let new_target = target.into_stored_target(&current.automation_id)?;
            if new_target != current.task.target {
                updated.task.target = new_target;
                target_changed = true;
            }
        }
        if let Some(policy) = patch.policy {
            policy.validate()?;
            updated.policy = policy;
        }
        // Resolve explicit activity transitions against the requested patch.
        match patch.active {
            Some(false) => {
                if current.task.status == ScheduleStatus::Active {
                    updated.task.status = ScheduleStatus::Paused;
                    updated.next_fire_at = None;
                } else if current.task.status == ScheduleStatus::Paused {
                    updated.task.status = ScheduleStatus::Paused;
                } else {
                    return Err(AutomationError::conflict(
                        "an ended automation cannot be paused",
                    ));
                }
                if !timing_changed && !target_changed {
                    if patch.title.is_some() || patch.prompt.is_some() {
                        updated.task.record = record;
                    }
                } else {
                    updated.task.record = record;
                }
            }
            Some(true) => {
                if current.task.status == ScheduleStatus::Active {
                    updated.task.record = record;
                    if timing_changed || target_changed {
                        updated.next_fire_at = Some(updated.task.record.scheduled_at().to_string());
                    }
                } else {
                    // Resume: the stored rule supplies the first strictly future occurrence;
                    // a delivered one-shot without new timing cannot be resumed.
                    let resumed_record = if timing_changed {
                        record
                    } else {
                        match record.next_after(accepted_at)? {
                            Some(next) => record.with_scheduled_at(format_instant(next)),
                            None => {
                                return Err(AutomationError::validation(
                                    "a delivered one-shot requires new future timing to resume",
                                ))
                            }
                        }
                    };
                    record = resumed_record;
                    updated.task.record = record;
                    updated.task.status = ScheduleStatus::Active;
                    updated.task.status = ScheduleStatus::Active;
                    updated.ended_reason = EndedReason::None;
                    updated.ended_at = None;
                    updated.next_fire_at = Some(updated.task.record.scheduled_at().to_string());
                    updated.generation = updated.generation.saturating_add(1);
                }
            }
            None => {
                updated.task.record = record;
                if timing_changed || target_changed {
                    updated.generation = updated.generation.saturating_add(1);
                    if updated.task.status == ScheduleStatus::Active {
                        updated.next_fire_at =
                            Some(updated.task.record.scheduled_at().to_string());
                    }
                }
            }
        }
        if timing_changed {
            updated.generation = updated.generation.saturating_add(1);
        }
        if updated.task.target != current.task.target {
            updated.task.involved_session_ids = match &updated.task.target {
                ScheduleStoredTarget::New { .. } => Vec::new(),
                ScheduleStoredTarget::Session { session_id }
                | ScheduleStoredTarget::NewOnce { session_id, .. } => {
                    if current.task.involved_session_ids.contains(session_id) {
                        current.task.involved_session_ids.clone()
                    } else {
                        vec![session_id.clone()]
                    }
                }
            };
        }
        updated.updated_at = command.requested_at.clone();
        if updated.task.status == ScheduleStatus::Active {
            updated.task.updated_at = Some(command.requested_at.clone());
        } else if updated.task.status == ScheduleStatus::Paused {
            updated.task.updated_at = Some(command.requested_at.clone());
        }
        updated.version = current.version.saturating_add(1);
        updated.validate()?;
        self.store.update_task(updated, current.version)
    }

    pub fn delete_task(
        &self,
        command: DeleteAutomationCommand,
    ) -> Result<AutomationTaskRecord, AutomationError> {
        let current = self.get_task(
            command.tenant_id,
            command.organization_id,
            &command.automation_id,
        )?;
        if let Some(expected_updated_at) = &command.expected_updated_at {
            if current.updated_at != *expected_updated_at {
                return Err(AutomationError::conflict(
                    "automation was updated after the editor read it",
                ));
            }
        }
        if let Some(expected_version) = command.expected_version {
            if current.version != expected_version {
                return Err(AutomationError::conflict(
                    "automation version changed before the delete was applied",
                ));
            }
        }
        self.store.delete_task(
            command.tenant_id,
            command.organization_id,
            &command.automation_id,
            Some(current.version),
        )
    }

    pub fn run_now(
        &self,
        tenant_id: u64,
        organization_id: u64,
        automation_id: &str,
        idempotency_key: &str,
        requested_at: &str,
    ) -> Result<AutomationRunRecord, AutomationError> {
        if idempotency_key.trim().is_empty() || idempotency_key.len() > 128 {
            return Err(AutomationError::validation(
                "idempotencyKey must be a non-empty string of at most 128 bytes",
            ));
        }
        let task = self.get_task(tenant_id, organization_id, automation_id)?;
        if task.task.status != ScheduleStatus::Active {
            return Err(AutomationError::conflict(
                "only an active automation can be run manually",
            ));
        }
        let run_id = format!("arun_{}", uuid());
        self.store
            .create_manual_run(&task, &run_id, idempotency_key, requested_at)
    }

    pub fn materialize_due(
        &self,
        now: &str,
        limit: usize,
    ) -> Result<Vec<AutomationRunRecord>, AutomationError> {
        self.store
            .materialize_due(&MaterializeAutomationRequest::bounded(now, limit))
    }

    pub fn claim_runs(
        &self,
        worker_id: &str,
        now: &str,
        lease_seconds: u32,
        limit: usize,
    ) -> Result<Vec<AutomationRunClaim>, AutomationError> {
        self.store.claim_runs(&ClaimAutomationRunsRequest::bounded(
            worker_id,
            now,
            lease_seconds,
            limit,
        ))
    }

    pub fn get_run(
        &self,
        tenant_id: u64,
        organization_id: u64,
        run_id: &str,
    ) -> Result<AutomationRunRecord, AutomationError> {
        self.store
            .get_run(tenant_id, organization_id, run_id)?
            .ok_or_else(|| AutomationError::not_found(format!("automation run `{run_id}` was not found")))
    }

    pub fn list_runs(
        &self,
        tenant_id: u64,
        organization_id: u64,
        automation_id: &str,
        limit: usize,
    ) -> Result<Vec<AutomationRunRecord>, AutomationError> {
        self.store
            .list_runs(tenant_id, organization_id, automation_id, limit.clamp(1, 500))
    }

    pub fn mark_run_running(
        &self,
        lease: &AutomationRunLease,
        started_at: &str,
    ) -> Result<AutomationRunRecord, AutomationError> {
        self.store.mark_run_running(lease, started_at)
    }

    pub fn complete_run(
        &self,
        lease: &AutomationRunLease,
        delivered: &AutomationRunDelivered,
        completed_at: &str,
    ) -> Result<AutomationRunRecord, AutomationError> {
        if delivered.target_session_id.trim().is_empty() {
            return Err(AutomationError::validation(
                "completed delivery requires targetSessionId",
            ));
        }
        if delivered.message_id.trim().is_empty() {
            return Err(AutomationError::validation(
                "completed delivery requires messageId",
            ));
        }
        parse_instant(&delivered.scheduled_at)?;
        parse_instant(&delivered.delivered_at)?;
        parse_instant(completed_at)?;
        self.store.complete_run(lease, delivered, completed_at)
    }

    pub fn fail_run(
        &self,
        request: &FailAutomationRunRequest,
    ) -> Result<AutomationRunRecord, AutomationError> {
        parse_instant(&request.failed_at)?;
        if let Some(retry_at) = &request.retry_at {
            parse_instant(retry_at)?;
        }
        self.store.fail_run(request)
    }

    pub fn recover_expired_leases(
        &self,
        now: &str,
        limit: usize,
    ) -> Result<u64, AutomationError> {
        self.store.recover_expired_leases(now, limit.clamp(1, 1_000))
    }

    /// Import a client `schedule` storage unit (JSON envelope or SQLite row
    /// dump converted to the same envelope) into cloud scheduling.
    pub fn import_client_unit(
        &self,
        tenant_id: u64,
        organization_id: u64,
        agent_id: &str,
        owner_user_id: u64,
        policy: AutomationSchedulingPolicy,
        unit_value: &Value,
        imported_at: &str,
    ) -> Result<ImportAutomationResult, AutomationError> {
        policy.validate()?;
        parse_instant(imported_at)?;
        let unit = decode_client_schedule_unit(unit_value)?;
        let mut imported = Vec::new();
        for task in unit.tasks {
            let automation_id = task.record.id().to_string();
            let ended_reason = match task.status {
                ScheduleStatus::Ended => EndedReason::Completed,
                _ => EndedReason::None,
            };
            let ended_at = task.status == ScheduleStatus::Ended;
            let next_fire_at = match task.status {
                ScheduleStatus::Active => Some(task.record.scheduled_at().to_string()),
                _ => None,
            };
            let existing = self
                .store
                .get_task(tenant_id, organization_id, &automation_id)?;
            let mut record = AutomationTaskRecord {
                id: existing.as_ref().map_or(0, |current| current.id),
                uuid: existing
                    .as_ref()
                    .map_or_else(uuid, |current| current.uuid.clone()),
                tenant_id,
                organization_id,
                automation_id: automation_id.clone(),
                agent_id: agent_id.to_string(),
                owner_user_id,
                task: task.clone(),
                policy: policy.clone(),
                source: AutomationTaskSource::ClientImport,
                source_version: unit.source_version,
                generation: existing
                    .as_ref()
                    .map_or(1, |current| current.generation.saturating_add(1)),
                version: existing.as_ref().map_or(0, |current| current.version),
                next_fire_at,
                ended_reason,
                created_at: task.created_at.clone().unwrap_or_else(|| imported_at.to_string()),
                updated_at: imported_at.to_string(),
                ended_at: ended_at.then(|| {
                    task.updated_at.clone().unwrap_or_else(|| imported_at.to_string())
                }),
                retention_until: existing
                    .as_ref()
                    .and_then(|current| current.retention_until.clone()),
            };
            if record.task.status == ScheduleStatus::Ended && record.ended_at.is_none() {
                record.ended_at = Some(imported_at.to_string());
            }
            if let Some(current) = &existing {
                if current.version == record.version {
                    record.version = current.version.saturating_add(1);
                }
            } else {
                record.version = 1;
            }
            // Client task timestamps remain authoritative in the embedded value;
            // the cloud aggregate records its own updatedAt for optimistic edits.
            record.task.updated_at = Some(imported_at.to_string());
            record.validate()?;
            let stored = match existing {
                Some(current) => self.store.update_task(record, current.version)?,
                None => self.store.insert_task(record)?,
            };
            imported.push(stored);
        }
        Ok(ImportAutomationResult {
            source_version: unit.source_version,
            imported,
        })
    }

    /// Export scoped automation tasks as a client-compatible v3 schedule unit.
    pub fn export_client_unit(
        &self,
        tenant_id: u64,
        organization_id: u64,
        limit: usize,
    ) -> Result<Value, AutomationError> {
        let page = self.store.list_tasks(&AutomationListQuery {
            tenant_id,
            organization_id,
            agent_id: None,
            owner_user_id: None,
            status: None,
            limit: limit.clamp(1, 1_000),
            offset: 0,
        })?;
        encode_client_schedule_unit(
            &page
                .items
                .into_iter()
                .map(|record| record.task)
                .collect::<Vec<_>>(),
        )
    }
}

// ---------------------------------------------------------------------------
// In-memory reference store
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct InMemoryState {
    next_id: u64,
    tasks: BTreeMap<(u64, u64, String), AutomationTaskRecord>,
    runs: BTreeMap<(u64, u64, String), AutomationRunRecord>,
    attempts: BTreeMap<(u64, u64, String), AutomationRunAttemptRecord>,
    next_attempt_no: BTreeMap<(u64, u64, String), u16>,
}

/// Bounded in-memory automation store used by contract tests and local
/// development fallback. It mirrors the PostgreSQL store semantics:
/// optimistic concurrency, occurrence uniqueness, lease fencing, and delivery
/// receipt/history commits.
#[derive(Debug)]
pub struct InMemoryAutomationStore {
    state: Mutex<InMemoryState>,
}

impl Default for InMemoryAutomationStore {
    fn default() -> Self {
        Self::new()
    }
}

impl InMemoryAutomationStore {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(InMemoryState {
                next_id: 1,
                tasks: BTreeMap::new(),
                runs: BTreeMap::new(),
                attempts: BTreeMap::new(),
                next_attempt_no: BTreeMap::new(),
            }),
        }
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, InMemoryState>, AutomationError> {
        self.state
            .lock()
            .map_err(|_| AutomationError::store("automation store lock poisoned"))
    }
}

fn now_instant() -> String {
    format_datetime(current_time(), None)
}

impl AutomationStore for InMemoryAutomationStore {
    fn get_task(
        &self,
        tenant_id: u64,
        organization_id: u64,
        automation_id: &str,
    ) -> Result<Option<AutomationTaskRecord>, AutomationError> {
        let state = self.lock()?;
        Ok(state
            .tasks
            .get(&(tenant_id, organization_id, automation_id.to_string()))
            .cloned())
    }

    fn list_tasks(
        &self,
        query: &AutomationListQuery,
    ) -> Result<AutomationTaskPage, AutomationError> {
        let state = self.lock()?;
        let mut items: Vec<AutomationTaskRecord> = state
            .tasks
            .values()
            .filter(|task| {
                task.tenant_id == query.tenant_id
                    && task.organization_id == query.organization_id
                    && query
                        .agent_id
                        .as_ref()
                        .map_or(true, |agent_id| task.agent_id == *agent_id)
                    && query
                        .owner_user_id
                        .map_or(true, |owner| task.owner_user_id == owner)
                    && query
                        .status
                        .map_or(true, |status| task.task.status == status)
            })
            .cloned()
            .collect();
        items.sort_by(|left, right| {
            right
                .updated_at
                .cmp(&left.updated_at)
                .then_with(|| right.id.cmp(&left.id))
        });
        let total = items.len() as u64;
        let items = items
            .into_iter()
            .skip(query.offset)
            .take(query.limit)
            .collect();
        Ok(AutomationTaskPage { items, total })
    }

    fn insert_task(
        &self,
        mut task: AutomationTaskRecord,
    ) -> Result<AutomationTaskRecord, AutomationError> {
        task.validate()?;
        let mut state = self.lock()?;
        let key = (
            task.tenant_id,
            task.organization_id,
            task.automation_id.clone(),
        );
        if state.tasks.contains_key(&key) {
            return Err(AutomationError::conflict(
                "automation task already exists in this scope",
            ));
        }
        let id = state.next_id;
        state.next_id += 1;
        task.id = id;
        if task.uuid.trim().is_empty() {
            task.uuid = uuid();
        }
        state.tasks.insert(key, task.clone());
        Ok(task)
    }

    fn update_task(
        &self,
        task: AutomationTaskRecord,
        expected_version: u64,
    ) -> Result<AutomationTaskRecord, AutomationError> {
        task.validate()?;
        let mut state = self.lock()?;
        let key = (
            task.tenant_id,
            task.organization_id,
            task.automation_id.clone(),
        );
        let current = state
            .tasks
            .get(&key)
            .ok_or_else(|| AutomationError::not_found("automation task was not found"))?;
        if current.version != expected_version {
            return Err(AutomationError::conflict(
                "automation task version mismatch",
            ));
        }
        state.tasks.insert(key, task.clone());
        Ok(task)
    }

    fn delete_task(
        &self,
        tenant_id: u64,
        organization_id: u64,
        automation_id: &str,
        expected_version: Option<u64>,
    ) -> Result<AutomationTaskRecord, AutomationError> {
        let mut state = self.lock()?;
        let key = (tenant_id, organization_id, automation_id.to_string());
        let current = state
            .tasks
            .get(&key)
            .cloned()
            .ok_or_else(|| AutomationError::not_found("automation task was not found"))?;
        if expected_version.is_some_and(|version| version != current.version) {
            return Err(AutomationError::conflict(
                "automation task version mismatch",
            ));
        }
        state.tasks.remove(&key);
        let run_keys: Vec<(u64, u64, String)> = state
            .runs
            .iter()
            .filter(|((run_tenant, run_org, _), run)| {
                *run_tenant == tenant_id
                    && *run_org == organization_id
                    && run.automation_id == automation_id
            })
            .map(|(key, _)| key.clone())
            .collect();
        for run_key in run_keys {
            if let Some(run) = state.runs.get(&run_key) {
                let run_id = run.run_id.clone();
                state.runs.remove(&run_key);
                state
                    .attempts
                    .retain(|_, attempt| attempt.run_id != run_id);
            }
        }
        let _ = DELETE_SOFT_RETENTION_DAYS;
        let _ = now_instant();
        Ok(current)
    }

    fn materialize_due(
        &self,
        request: &MaterializeAutomationRequest,
    ) -> Result<Vec<AutomationRunRecord>, AutomationError> {
        parse_instant(&request.now)?;
        let mut state = self.lock()?;
        let mut due_keys: Vec<((u64, u64, String), String, i16, u64)> = state
            .tasks
            .iter()
            .filter_map(|(key, task)| {
                if task.task.status != ScheduleStatus::Active {
                    return None;
                }
                let next_fire_at = task.next_fire_at.as_ref()?;
                if next_fire_at <= &request.now {
                    Some((key.clone(), next_fire_at.clone(), task.policy.priority, task.id))
                } else {
                    None
                }
            })
            .collect();
        due_keys.sort_by(|left, right| {
            left.1
                .cmp(&right.1)
                .then_with(|| right.2.cmp(&left.2))
                .then_with(|| left.3.cmp(&right.3))
        });
        let mut created = Vec::new();
        for (key, _next_fire_at, _priority, _id) in due_keys {
            if created.len() >= request.limit {
                break;
            }
            let Some(current) = state.tasks.get(&key).cloned() else {
                continue;
            };
            let active_runs = state
                .runs
                .values()
                .filter(|run| {
                    run.tenant_id == current.tenant_id
                        && run.organization_id == current.organization_id
                        && run.automation_id == current.automation_id
                        && !run.status.is_terminal()
                })
                .count();
            let overlap_blocked = match current.policy.overlap_policy {
                OverlapPolicy::Skip => active_runs >= 1,
                OverlapPolicy::Queue => active_runs >= usize::from(current.policy.max_concurrent_runs),
            };
            let remaining = request.limit.saturating_sub(created.len());
            let plan = plan_materialization(&current, &request.now, remaining, overlap_blocked)?;
            let mut updated = current.clone();
            let emitted = !plan.occurrences.is_empty();
            if let Some(next_record) = plan.next_record.clone() {
                updated.task.record = next_record;
                if updated.task.status == ScheduleStatus::Active {
                    updated.next_fire_at = Some(updated.task.record.scheduled_at().to_string());
                }
            } else if emitted {
                // Keep the final committed occurrence until the run delivers.
                updated.next_fire_at = None;
            } else {
                updated.next_fire_at = None;
                if plan.status == ScheduleStatus::Active
                    && plan.ended_reason == EndedReason::Completed
                {
                    updated.task.status = ScheduleStatus::Ended;
                    updated.ended_reason = EndedReason::Completed;
                    updated.ended_at = plan.ended_at.clone();
                } else {
                    updated.task.status = plan.status;
                    updated.ended_reason = plan.ended_reason;
                    updated.ended_at = plan.ended_at.clone();
                }
            }
            if !emitted && updated.task.status == ScheduleStatus::Active && plan.next_record.is_some()
            {
                // Overlap/skip advanced the cursor without an occurrence.
            }
            updated.updated_at = request.now.clone();
            updated.version = current.version.saturating_add(1);
            if updated.task.status == ScheduleStatus::Ended {
                updated.task.record = updated.task.record.clone();
            }
            updated.validate()?;
            for occurrence in &plan.occurrences {
                let duplicate = state.runs.values().any(|run| {
                    run.tenant_id == current.tenant_id
                        && run.organization_id == current.organization_id
                        && run.automation_id == current.automation_id
                        && run.schedule_generation == current.generation
                        && run.scheduled_for == *occurrence
                        && run.trigger_kind == AutomationTriggerKind::Scheduled
                });
                if duplicate {
                    continue;
                }
                let run_id = format!("arun_{}", uuid());
                let mut run = build_run(
                    &state,
                    &current,
                    &run_id,
                    AutomationTriggerKind::Scheduled,
                    occurrence,
                    &current.automation_id,
                    &current.task.record.prompt().to_string(),
                    &request.now,
                    AutomationRunStatus::Pending,
                )?;
                run.id = state.next_id;
                state.next_id += 1;
                state.runs.insert(
                    (run.tenant_id, run.organization_id, run.run_id.clone()),
                    run.clone(),
                );
                created.push(run);
            }
            state.tasks.insert(key, updated);
        }
        Ok(created)
    }

    fn claim_runs(
        &self,
        request: &ClaimAutomationRunsRequest,
    ) -> Result<Vec<AutomationRunClaim>, AutomationError> {
        parse_instant(&request.now)?;
        let mut state = self.lock()?;
        parse_instant(&request.now)?;
        let mut eligible: Vec<((u64, u64, String), String, String)> = state
            .runs
            .iter()
            .filter_map(|(key, run)| {
                (run.status == AutomationRunStatus::Pending && run.available_at <= request.now)
                    .then(|| (key.clone(), run.available_at.clone(), run.scheduled_for.clone()))
            })
            .collect();
        eligible.sort_by(|left, right| {
            left.1
                .cmp(&right.1)
                .then_with(|| left.2.cmp(&right.2))
                .then_with(|| left.0.cmp(&right.0))
        });
        let mut claims = Vec::new();
        for (key, _, _) in eligible {
            if claims.len() >= request.limit {
                break;
            }
            let Some(current) = state.runs.get(&key).cloned() else {
                continue;
            };
            if current.status != AutomationRunStatus::Pending {
                continue;
            }
            let Some(task) = state
                .tasks
                .get(&(
                    current.tenant_id,
                    current.organization_id,
                    current.automation_id.clone(),
                ))
                .cloned()
            else {
                continue;
            };
            let token = format!("lease_{}", uuid());
            let token_hash = sha256_hash(token.as_bytes());
            let lease_expires_at = parse_instant(&request.now)?
                .checked_add_signed(chrono::Duration::seconds(i64::from(request.lease_seconds)))
                .ok_or_else(|| AutomationError::validation("lease expiry overflow"))?;
            let lease_expires_at = format_instant(lease_expires_at);
            let fencing_token = current.fencing_token.saturating_add(1);
            let attempt_no = state
                .next_attempt_no
                .get(&key)
                .copied()
                .unwrap_or(0)
                .saturating_add(1);
            state.next_attempt_no.insert(key.clone(), attempt_no);
            let attempt_id = format!("aatt_{}", uuid());
            let attempt = AutomationRunAttemptRecord {
                id: state.next_id,
                uuid: uuid(),
                attempt_id: attempt_id.clone(),
                tenant_id: current.tenant_id,
                organization_id: current.organization_id,
                run_id: current.run_id.clone(),
                attempt_no,
                worker_id: request.worker_id.clone(),
                status: AutomationRunAttemptStatus::Claimed,
                lease_token_hash: token_hash.clone(),
                fencing_token,
                failure_class: None,
                error_code: None,
                error_detail: None,
                created_at: request.now.clone(),
                updated_at: request.now.clone(),
                started_at: None,
                heartbeat_at: None,
                finished_at: None,
                retention_until: None,
            };
            state.next_id += 1;
            let mut updated = current.clone();
            updated.status = AutomationRunStatus::Claimed;
            updated.lease_owner = Some(request.worker_id.clone());
            updated.lease_token_hash = Some(token_hash);
            updated.lease_expires_at = Some(lease_expires_at);
            updated.fencing_token = fencing_token;
            updated.attempt_count = updated.attempt_count.saturating_add(1);
            updated.max_attempts = task.policy.max_attempts;
            updated.claimed_at = Some(request.now.clone());
            updated.updated_at = request.now.clone();
            updated.version = updated.version.saturating_add(1);
            // Resolve the delivery target session identity at claim time.
            let target_session_id = match &task.task.target {
                ScheduleStoredTarget::Session { session_id }
                | ScheduleStoredTarget::NewOnce { session_id, .. } => session_id.clone(),
                ScheduleStoredTarget::New { .. } => {
                    match task
                        .task
                        .pending_delivery
                        .as_ref()
                        .map(|pending| pending.target_session_id.clone())
                    {
                        Some(session_id) => session_id,
                        None => {
                            let session_id = format!("session-auto-{}", uuid());
                            let mut task_update = task.clone();
                            task_update.task.pending_delivery =
                                Some(crate::client::PendingDelivery {
                                    target_session_id: session_id.clone(),
                                });
                            task_update.updated_at = request.now.clone();
                            task_update.version = task.version.saturating_add(1);
                            state.tasks.insert(
                                (
                                    task_update.tenant_id,
                                    task_update.organization_id,
                                    task_update.automation_id.clone(),
                                ),
                                task_update,
                            );
                            session_id
                        }
                    }
                }
            };
            updated.target_session_id = Some(target_session_id);
            let lease = AutomationRunLease {
                tenant_id: current.tenant_id,
                organization_id: current.organization_id,
                run_id: current.run_id.clone(),
                attempt_id: attempt_id.clone(),
                worker_id: request.worker_id.clone(),
                lease_token: token,
                fencing_token,
            };
            state.runs.insert(key, updated.clone());
            state
                .attempts
                .insert(
                    (updated.tenant_id, updated.organization_id, attempt_id),
                    attempt.clone(),
                );
            attempts_push(&mut claims, updated, attempt, lease);
        }
        Ok(claims)
    }

    fn get_run(
        &self,
        tenant_id: u64,
        organization_id: u64,
        run_id: &str,
    ) -> Result<Option<AutomationRunRecord>, AutomationError> {
        let state = self.lock()?;
        Ok(state
            .runs
            .get(&(tenant_id, organization_id, run_id.to_string()))
            .cloned())
    }

    fn list_runs(
        &self,
        tenant_id: u64,
        organization_id: u64,
        automation_id: &str,
        limit: usize,
    ) -> Result<Vec<AutomationRunRecord>, AutomationError> {
        let state = self.lock()?;
        let mut runs: Vec<AutomationRunRecord> = state
            .runs
            .values()
            .filter(|run| {
                run.tenant_id == tenant_id
                    && run.organization_id == organization_id
                    && run.automation_id == automation_id
            })
            .cloned()
            .collect();
        runs.sort_by(|left, right| {
            right
                .scheduled_for
                .cmp(&left.scheduled_for)
                .then_with(|| right.id.cmp(&left.id))
        });
        runs.truncate(limit);
        Ok(runs)
    }

    fn create_manual_run(
        &self,
        task: &AutomationTaskRecord,
        run_id: &str,
        idempotency_key: &str,
        requested_at: &str,
    ) -> Result<AutomationRunRecord, AutomationError> {
        let mut state = self.lock()?;
        if let Some(existing) = state.runs.values().find(|run| {
            run.tenant_id == task.tenant_id
                && run.organization_id == task.organization_id
                && run.owner_user_id == task.owner_user_id
                && run.idempotency_key == idempotency_key
        }) {
            return Ok(existing.clone());
        }
        let prompt = task.task.record.prompt().to_string();
        let run = build_run(
            &state,
            task,
            run_id,
            AutomationTriggerKind::Manual,
            requested_at,
            idempotency_key,
            &prompt,
            requested_at,
            AutomationRunStatus::Pending,
        )?;
        state.next_id += 1;
        state
            .runs
            .insert((run.tenant_id, run.organization_id, run.run_id.clone()), run.clone());
        Ok(run)
    }

    fn mark_run_running(
        &self,
        lease: &AutomationRunLease,
        started_at: &str,
    ) -> Result<AutomationRunRecord, AutomationError> {
        let mut state = self.lock()?;
        let key = (lease.tenant_id, lease.organization_id, lease.run_id.clone());
        let current = state
            .runs
            .get(&key)
            .cloned()
            .ok_or_else(|| AutomationError::not_found("automation run was not found"))?;
        verify_lease(&current, lease, started_at)?;
        if current.status != AutomationRunStatus::Claimed {
            return Err(AutomationError::conflict(
                "automation run is not in a claimable running transition",
            ));
        }
        let mut updated = current;
        updated.status = AutomationRunStatus::Running;
        updated.started_at = Some(started_at.to_string());
        updated.updated_at = started_at.to_string();
        updated.version = updated.version.saturating_add(1);
        state.runs.insert(key, updated.clone());
        update_attempt_status(
            &mut state,
            lease,
            AutomationRunAttemptStatus::Running,
            started_at,
            None,
        );
        Ok(updated)
    }

    fn complete_run(
        &self,
        lease: &AutomationRunLease,
        delivered: &AutomationRunDelivered,
        completed_at: &str,
    ) -> Result<AutomationRunRecord, AutomationError> {
        let mut state = self.lock()?;
        let key = (lease.tenant_id, lease.organization_id, lease.run_id.clone());
        let current = state
            .runs
            .get(&key)
            .cloned()
            .ok_or_else(|| AutomationError::not_found("automation run was not found"))?;
        verify_lease(&current, lease, completed_at)?;
        if !matches!(
            current.status,
            AutomationRunStatus::Claimed | AutomationRunStatus::Running
        ) {
            return Err(AutomationError::conflict(
                "automation run is not in an active lease state",
            ));
        }
        let task_key = (
            current.tenant_id,
            current.organization_id,
            current.automation_id.clone(),
        );
        let Some(task) = state.tasks.get(&task_key).cloned() else {
            return Err(AutomationError::not_found("automation task was not found"));
        };
        let mut updated_task = task.clone();
        let receipt = ScheduleDeliveryRecord {
            scheduled_at: delivered.scheduled_at.clone(),
            delivered_at: delivered.delivered_at.clone(),
            message_id: delivered.message_id.clone(),
            target_session_id: Some(delivered.target_session_id.clone()),
            prompt: Some(current.prompt_snapshot.clone()),
        };
        let next_record = if updated_task.task.status == ScheduleStatus::Active {
            None
        } else {
            None
        };
        updated_task
            .task
            .append_delivery(receipt, next_record, Some(completed_at.to_string()))?;
        if let ScheduleStoredTarget::NewOnce { session_id, .. } = &updated_task.task.target {
            if *session_id == delivered.target_session_id {
                updated_task.task.target = ScheduleStoredTarget::Session {
                    session_id: session_id.clone(),
                };
            }
        }
        if updated_task.next_fire_at.is_none() && updated_task.task.status == ScheduleStatus::Active
        {
            updated_task.task.status = ScheduleStatus::Ended;
            updated_task.ended_reason = EndedReason::Completed;
            updated_task.ended_at = Some(completed_at.to_string());
        }
        updated_task.updated_at = completed_at.to_string();
        updated_task.version = updated_task.version.saturating_add(1);
        updated_task.validate()?;
        state.tasks.insert(task_key, updated_task);

        let mut updated_run = current.clone();
        updated_run.status = AutomationRunStatus::Succeeded;
        updated_run.target_session_id = Some(delivered.target_session_id.clone());
        updated_run.delivery_message_id = Some(delivered.message_id.clone());
        updated_run.finished_at = Some(completed_at.to_string());
        updated_run.updated_at = completed_at.to_string();
        updated_run.lease_owner = None;
        updated_run.lease_token_hash = None;
        updated_run.lease_expires_at = None;
        updated_run.version = updated_run.version.saturating_add(1);
        state.runs.insert(key, updated_run.clone());
        update_attempt_status(
            &mut state,
            lease,
            AutomationRunAttemptStatus::Succeeded,
            completed_at,
            None,
        );
        Ok(updated_run)
    }

    fn fail_run(
        &self,
        request: &FailAutomationRunRequest,
    ) -> Result<AutomationRunRecord, AutomationError> {
        let mut state = self.lock()?;
        let lease = &request.lease;
        let key = (lease.tenant_id, lease.organization_id, lease.run_id.clone());
        let current = state
            .runs
            .get(&key)
            .cloned()
            .ok_or_else(|| AutomationError::not_found("automation run was not found"))?;
        verify_lease(&current, lease, &request.failed_at)?;
        let mut updated = current.clone();
        let exhausted = updated.attempt_count >= updated.max_attempts;
        let retry_allowed = matches!(request.disposition, RunFailureDisposition::Retry)
            && !exhausted
            && request.retry_at.is_some();
        updated.failure_class = Some(request.failure_class.clone());
        updated.error_code = Some(request.error_code.clone());
        updated.updated_at = request.failed_at.clone();
        updated.lease_owner = None;
        updated.lease_token_hash = None;
        updated.lease_expires_at = None;
        if retry_allowed {
            updated.status = AutomationRunStatus::Pending;
            updated.available_at = request.retry_at.clone().unwrap_or_else(|| request.failed_at.clone());
        } else if request.disposition == RunFailureDisposition::Reconcile {
            updated.status = AutomationRunStatus::Reconciling;
            updated.finished_at = None;
        } else if exhausted && request.disposition == RunFailureDisposition::Retry {
            updated.status = AutomationRunStatus::DeadLetter;
            updated.finished_at = Some(request.failed_at.clone());
        } else {
            updated.status = AutomationRunStatus::Failed;
            updated.finished_at = Some(request.failed_at.clone());
        }
        updated.version = updated.version.saturating_add(1);
        state.runs.insert(key, updated.clone());
        update_attempt_status(
            &mut state,
            lease,
            AutomationRunAttemptStatus::Failed,
            &request.failed_at,
            Some((request.failure_class.clone(), request.error_code.clone())),
        );
        Ok(updated)
    }

    fn recover_expired_leases(
        &self,
        now: &str,
        limit: usize,
    ) -> Result<u64, AutomationError> {
        parse_instant(now)?;
        let mut state = self.lock()?;
        let mut expired: Vec<(u64, u64, String)> = state
            .runs
            .iter()
            .filter_map(|(key, run)| {
                (matches!(
                    run.status,
                    AutomationRunStatus::Claimed | AutomationRunStatus::Running
                ) && run
                    .lease_expires_at
                    .as_ref()
                    .is_some_and(|expires| expires.as_str() < now))
                    .then(|| key.clone())
            })
            .take(limit)
            .collect();
        expired.sort();
        let mut recovered = 0_u64;
        for key in expired {
            let Some(current) = state.runs.get(&key).cloned() else {
                continue;
            };
            let mut updated = current.clone();
            let exhausted = updated.attempt_count >= updated.max_attempts;
            updated.status = if exhausted {
                AutomationRunStatus::DeadLetter
            } else {
                AutomationRunStatus::Pending
            };
            updated.available_at = now.to_string();
            updated.lease_owner = None;
            updated.lease_token_hash = None;
            updated.lease_expires_at = None;
            if exhausted {
                updated.finished_at = Some(now.to_string());
            }
            updated.failure_class = Some("lease_expired".to_string());
            updated.error_code = Some("lease_expired".to_string());
            updated.updated_at = now.to_string();
            updated.version = updated.version.saturating_add(1);
            if let Some(attempt_id) = state
                .attempts
                .values()
                .filter(|attempt| {
                    attempt.tenant_id == updated.tenant_id
                        && attempt.organization_id == updated.organization_id
                        && attempt.run_id == updated.run_id
                        && matches!(
                            attempt.status,
                            AutomationRunAttemptStatus::Claimed | AutomationRunAttemptStatus::Running
                        )
                })
                .max_by_key(|attempt| attempt.attempt_no)
                .map(|attempt| attempt.attempt_id.clone())
            {
                if let Some(attempt) = state.attempts.get_mut(&(
                    updated.tenant_id,
                    updated.organization_id,
                    attempt_id,
                )) {
                    attempt.status = AutomationRunAttemptStatus::LeaseExpired;
                    attempt.finished_at = Some(now.to_string());
                    attempt.updated_at = now.to_string();
                    attempt.failure_class = Some("lease_expired".to_string());
                    attempt.error_code = Some("lease_expired".to_string());
                }
            }
            state.runs.insert(key, updated);
            recovered += 1;
        }
        Ok(recovered)
    }
}

fn attempts_push(
    claims: &mut Vec<AutomationRunClaim>,
    run: AutomationRunRecord,
    attempt: AutomationRunAttemptRecord,
    lease: AutomationRunLease,
) {
    claims.push(AutomationRunClaim {
        run,
        attempt,
        lease,
    });
}

#[allow(clippy::too_many_arguments)]
fn build_run(
    state: &InMemoryState,
    task: &AutomationTaskRecord,
    run_id: &str,
    trigger_kind: AutomationTriggerKind,
    scheduled_for: &str,
    idempotency_seed: &str,
    prompt_snapshot: &str,
    now: &str,
    status: AutomationRunStatus,
) -> Result<AutomationRunRecord, AutomationError> {
    let idempotency_key = if trigger_kind == AutomationTriggerKind::Scheduled {
        format!("automation:{}:{}:{}", task.automation_id, task.generation, scheduled_for)
    } else {
        idempotency_seed.to_string()
    };
    let payload_hash = automation_payload_hash(
        &task.automation_id,
        task.generation,
        scheduled_for,
        prompt_snapshot,
    );
    Ok(AutomationRunRecord {
        id: state.next_id,
        uuid: uuid(),
        run_id: run_id.to_string(),
        tenant_id: task.tenant_id,
        organization_id: task.organization_id,
        automation_id: task.automation_id.clone(),
        agent_id: task.agent_id.clone(),
        owner_user_id: task.owner_user_id,
        trigger_kind,
        schedule_generation: task.generation,
        scheduled_for: scheduled_for.to_string(),
        status,
        idempotency_key,
        payload_hash,
        prompt_snapshot: prompt_snapshot.to_string(),
        target_session_id: None,
        delivery_message_id: None,
        attempt_count: 0,
        max_attempts: task.policy.max_attempts,
        available_at: now.to_string(),
        lease_owner: None,
        lease_token_hash: None,
        lease_expires_at: None,
        fencing_token: 0,
        timeout_at: None,
        failure_class: None,
        error_code: None,
        error_detail: None,
        version: 0,
        created_at: now.to_string(),
        updated_at: now.to_string(),
        claimed_at: None,
        started_at: None,
        finished_at: None,
        cancelled_at: None,
        retention_until: None,
    })
}

fn verify_lease(
    run: &AutomationRunRecord,
    lease: &AutomationRunLease,
    _now: &str,
) -> Result<(), AutomationError> {
    if run.status != AutomationRunStatus::Claimed && run.status != AutomationRunStatus::Running {
        return Err(AutomationError::conflict(
            "automation run is not in a leasable state",
        ));
    }
    if run.lease_owner.as_deref() != Some(lease.worker_id.as_str())
        || run.fencing_token != lease.fencing_token
        || run.lease_token_hash.as_deref() != Some(sha256_hash(lease.lease_token.as_bytes()).as_str())
    {
        return Err(AutomationError::conflict(
            "automation run lease is stale or fenced",
        ));
    }
    if let Some(expires) = &run.lease_expires_at {
        if expires.as_str() <= _now {
            return Err(AutomationError::conflict("automation run lease expired"));
        }
    }
    Ok(())
}

fn update_attempt_status(
    state: &mut InMemoryState,
    lease: &AutomationRunLease,
    status: AutomationRunAttemptStatus,
    at: &str,
    error: Option<(String, String)>,
) {
    if let Some(attempt) = state.attempts.get_mut(&(
        lease.tenant_id,
        lease.organization_id,
        lease.attempt_id.clone(),
    )) {
        attempt.status = status;
        attempt.updated_at = at.to_string();
        if status == AutomationRunAttemptStatus::Running {
            attempt.started_at = Some(at.to_string());
            attempt.heartbeat_at = Some(at.to_string());
        }
        if matches!(
            status,
            AutomationRunAttemptStatus::Succeeded
                | AutomationRunAttemptStatus::Failed
                | AutomationRunAttemptStatus::LeaseExpired
                | AutomationRunAttemptStatus::Cancelled
        ) {
            attempt.finished_at = Some(at.to_string());
        }
        if let Some((failure_class, error_code)) = error {
            attempt.failure_class = Some(failure_class);
            attempt.error_code = Some(error_code);
        }
    }
}

/// Resolve raw schedule task id set helper used by tests and validation.
pub fn task_record_ids(tasks: &[AutomationTaskRecord]) -> BTreeSet<String> {
    tasks.iter().map(|task| task.automation_id.clone()).collect()
}

/// Convenience constructor for an active cloud record in tests.
pub fn new_test_service() -> AutomationService<InMemoryAutomationStore> {
    AutomationService::new(InMemoryAutomationStore::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::AutomationSchedulingPolicy;
    use crate::schedule::{CronInput, TimingInput};
    use chrono::Duration;

    fn t(value: &str) -> String {
        value.to_string()
    }

    fn create_command(id: &str, accepted_at: &str) -> CreateAutomationCommand {
        CreateAutomationCommand {
            tenant_id: 1,
            organization_id: 2,
            agent_id: "agent-news".to_string(),
            owner_user_id: 7,
            automation_id: id.to_string(),
            title: "Daily news".to_string(),
            prompt: "Publish today's news".to_string(),
            timing: TimingInput::Cron {
                cron: CronInput {
                    expression: "0 9 * * 1-5".to_string(),
                    time_zone: "Asia/Shanghai".to_string(),
                },
            },
            target: Some(AutomationTargetRequest::Session {
                session_id: "session-news".to_string(),
            }),
            policy: AutomationSchedulingPolicy::default(),
            requested_at: t(accepted_at),
        }
    }

    #[test]
    fn creates_client_compatible_task_and_cloud_cursor() {
        let service = new_test_service();
        let task = service
            .create_task(create_command("daily-news", "2026-07-31T00:00:00.000Z"))
            .expect("task");
        assert_eq!(task.automation_id, "daily-news");
        assert_eq!(task.task.record.scheduled_at(), "2026-07-31T01:00:00.000Z");
        assert_eq!(task.next_fire_at.as_deref(), Some("2026-07-31T01:00:00.000Z"));
        assert_eq!(task.task.target, ScheduleStoredTarget::Session { session_id: "session-news".to_string() });
        let catalog = task.task.to_catalog_value().expect("catalog");
        assert_eq!(catalog["kind"], "cron");
        assert_eq!(catalog["target"]["kind"], "session");
    }

    #[test]
    fn materializes_due_occurrence_claims_and_completes_with_receipt() {
        let service = new_test_service();
        let task = service
            .create_task(create_command("daily-news", "2026-07-31T00:00:00.000Z"))
            .expect("task");
        assert_eq!(task.next_fire_at.as_deref(), Some("2026-07-31T01:00:00.000Z"));
        let runs = service
            .materialize_due("2026-07-31T01:00:30.000Z", 10)
            .expect("materialize");
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].scheduled_for, "2026-07-31T01:00:00.000Z");
        let after = service
            .get_task(1, 2, "daily-news")
            .expect("task after materialize");
        // The cloud cursor advances the committed occurrence to the next
        // weekday occurrence (Monday 2026-08-03 01:00Z), while the run keeps
        // the delivered occurrence's scheduled_for separately.
        assert_eq!(after.task.record.scheduled_at(), "2026-08-03T01:00:00.000Z");
        assert_eq!(after.next_fire_at.as_deref(), Some("2026-08-03T01:00:00.000Z"));
        // Repeated materialization at the same time is idempotent.
        assert!(service
            .materialize_due("2026-07-31T01:00:30.000Z", 10)
            .expect("second materialize")
            .is_empty());

        let claims = service
            .claim_runs("worker-1", "2026-07-31T01:00:31.000Z", 60, 10)
            .expect("claim");
        assert_eq!(claims.len(), 1);
        let claim = &claims[0];
        assert_eq!(claim.run.status, AutomationRunStatus::Claimed);
        assert_eq!(claim.run.target_session_id.as_deref(), Some("session-news"));
        let running = service
            .mark_run_running(&claim.lease, "2026-07-31T01:00:32.000Z")
            .expect("running");
        assert_eq!(running.status, AutomationRunStatus::Running);
        let completed = service
            .complete_run(
                &claim.lease,
                &AutomationRunDelivered {
                    target_session_id: "session-news".to_string(),
                    message_id: "msg-1".to_string(),
                    delivered_at: "2026-07-31T01:00:33.000Z".to_string(),
                    scheduled_at: "2026-07-31T01:00:00.000Z".to_string(),
                },
                "2026-07-31T01:00:33.000Z",
            )
            .expect("complete");
        assert_eq!(completed.status, AutomationRunStatus::Succeeded);
        let delivered = service.get_task(1, 2, "daily-news").expect("task");
        assert_eq!(delivered.task.last_delivery.as_ref().map(|value| value.message_id.as_str()), Some("msg-1"));
        assert_eq!(delivered.task.delivery_history.records.len(), 1);
        assert_eq!(
            delivered.task.delivery_history.records[0].prompt.as_deref(),
            Some("Publish today's news")
        );
        assert_eq!(delivered.task.delivery_history.records[0].scheduled_at, "2026-07-31T01:00:00.000Z");
    }

    #[test]
    fn stale_lease_cannot_complete_after_recovery() {
        let service = new_test_service();
        service
            .create_task(create_command("daily-news", "2026-07-31T00:00:00.000Z"))
            .expect("task");
        service
            .materialize_due("2026-07-31T01:00:30.000Z", 10)
            .expect("materialize");
        let claims = service
            .claim_runs("worker-1", "2026-07-31T01:00:31.000Z", 30, 10)
            .expect("claim");
        let lease = &claims[0].lease;
        let recovered = service
            .recover_expired_leases("2026-07-31T01:02:10.000Z", 10)
            .expect("recover");
        assert_eq!(recovered, 1);
        let expired = service
            .get_run(1, 2, &lease.run_id)
            .expect("run");
        assert_eq!(expired.status, AutomationRunStatus::Pending);
        let error = service
            .complete_run(
                lease,
                &AutomationRunDelivered {
                    target_session_id: "session-news".to_string(),
                    message_id: "msg-stale".to_string(),
                    delivered_at: "2026-07-31T01:02:11.000Z".to_string(),
                    scheduled_at: "2026-07-31T01:00:00.000Z".to_string(),
                },
                "2026-07-31T01:02:11.000Z",
            )
            .expect_err("stale completion must fail");
        assert_eq!(error.code(), "automation_conflict");
        let next_claims = service
            .claim_runs("worker-2", "2026-07-31T01:02:12.000Z", 60, 10)
            .expect("reclaim");
        assert_eq!(next_claims.len(), 1);
        assert!(next_claims[0].lease.fencing_token > lease.fencing_token);
    }

    #[test]
    fn one_shot_ends_after_delivery_and_ignores_second_materialization() {
        let service = new_test_service();
        let command = CreateAutomationCommand {
            timing: TimingInput::After { after_seconds: 60 },
            ..create_command("one-shot", "2026-07-31T00:00:00.000Z")
        };
        service.create_task(command).expect("task");
        let runs = service
            .materialize_due("2026-07-31T00:01:00.000Z", 10)
            .expect("materialize");
        assert_eq!(runs.len(), 1);
        assert!(service
            .materialize_due("2026-07-31T00:01:05.000Z", 10)
            .expect("second")
            .is_empty());
        let claims = service
            .claim_runs("worker", "2026-07-31T00:01:01.000Z", 60, 10)
            .expect("claim");
        service
            .complete_run(
                &claims[0].lease,
                &AutomationRunDelivered {
                    target_session_id: "session-news".to_string(),
                    message_id: "msg-one".to_string(),
                    delivered_at: "2026-07-31T00:01:02.000Z".to_string(),
                    scheduled_at: "2026-07-31T00:01:00.000Z".to_string(),
                },
                "2026-07-31T00:01:02.000Z",
            )
            .expect("complete");
        let task = service.get_task(1, 2, "one-shot").expect("task");
        assert_eq!(task.task.status, ScheduleStatus::Ended);
        assert_eq!(task.ended_reason, EndedReason::Completed);
        assert!(task.next_fire_at.is_none());
    }

    #[test]
    fn pause_resume_and_optimistic_conflict_follow_client_rules() {
        let service = new_test_service();
        service
            .create_task(create_command("daily-news", "2026-07-31T00:00:00.000Z"))
            .expect("task");
        let paused = service
            .update_task(UpdateAutomationCommand {
                tenant_id: 1,
                organization_id: 2,
                automation_id: "daily-news".to_string(),
                patch: UpdateAutomationPatch {
                    active: Some(false),
                    ..Default::default()
                },
                expected_version: Some(0),
                expected_updated_at: None,
                requested_at: t("2026-07-31T02:00:00.000Z"),
            })
            .expect("pause");
        assert_eq!(paused.task.status, ScheduleStatus::Paused);
        assert!(paused.next_fire_at.is_none());
        let conflict = service
            .update_task(UpdateAutomationCommand {
                tenant_id: 1,
                organization_id: 2,
                automation_id: "daily-news".to_string(),
                patch: UpdateAutomationPatch {
                    active: Some(true),
                    ..Default::default()
                },
                expected_version: Some(0),
                expected_updated_at: None,
                requested_at: t("2026-07-31T02:01:00.000Z"),
            })
            .expect_err("stale version");
        assert_eq!(conflict.code(), "automation_conflict");
        let resumed = service
            .update_task(UpdateAutomationCommand {
                tenant_id: 1,
                organization_id: 2,
                automation_id: "daily-news".to_string(),
                patch: UpdateAutomationPatch {
                    active: Some(true),
                    ..Default::default()
                },
                expected_version: Some(paused.version),
                expected_updated_at: None,
                requested_at: t("2026-07-31T02:01:00.000Z"),
            })
            .expect("resume");
        assert_eq!(resumed.task.status, ScheduleStatus::Active);
        // Next weekday occurrence at 09:00 Shanghai is 2026-07-31T01:00Z; with
        // accepted_at at 02:01Z it is already Friday 10:01+8 past, so Monday.
        assert_eq!(resumed.task.record.scheduled_at(), "2026-08-03T01:00:00.000Z");
        assert_eq!(resumed.next_fire_at.as_deref(), Some("2026-08-03T01:00:00.000Z"));
    }

    #[test]
    fn imports_and_exports_client_schedule_unit_with_all_seven_timing_kinds() {
        let unit = serde_json::json!({
            "unit": { "name": "schedule", "version": 3 },
            "global": null,
            "tables": { "tasks": {
                "t-after": { "record": { "id": "t-after", "kind": "after", "title": "A", "prompt": "P", "afterSeconds": 60, "scheduledAt": "2099-01-01T00:01:00.000Z" }, "target": { "kind": "session", "sessionId": "s1" } },
                "t-at": { "record": { "id": "t-at", "kind": "at", "title": "A", "prompt": "P", "scheduledAt": "2099-01-01T00:00:00.000Z" } },
                "t-every": { "record": { "id": "t-every", "kind": "every", "title": "A", "prompt": "P", "everySeconds": 60, "scheduledAt": "2099-01-01T00:00:00.000Z" } },
                "t-daily": { "record": { "id": "t-daily", "kind": "daily", "title": "A", "prompt": "P", "time": "09:00:00.000", "timeZone": "Asia/Shanghai", "scheduledAt": "2099-01-01T01:00:00.000Z" } },
                "t-weekly": { "record": { "id": "t-weekly", "kind": "weekly", "title": "A", "prompt": "P", "time": "09:00:00.000", "timeZone": "Asia/Shanghai", "weekdays": [1,3,5], "scheduledAt": "2099-01-01T01:00:00.000Z" } },
                "t-cron": { "record": { "id": "t-cron", "kind": "cron", "title": "A", "prompt": "P", "expression": "0 9 * * 1-5", "timeZone": "Asia/Shanghai", "scheduledAt": "2099-01-01T01:00:00.000Z" } },
                "t-rrule": { "record": { "id": "t-rrule", "kind": "rrule", "title": "A", "prompt": "P", "rrule": "DTSTART;TZID=Asia/Shanghai:20990101T090000\nRRULE:FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR", "scheduledAt": "2099-01-01T01:00:00.000Z" } }
            } }
        });
        let service = new_test_service();
        let imported = service
            .import_client_unit(
                1,
                2,
                "agent-news",
                7,
                AutomationSchedulingPolicy::default(),
                &unit,
                "2098-12-31T00:00:00.000Z",
            )
            .expect("import");
        assert_eq!(imported.imported.len(), 7);
        let exported = service.export_client_unit(1, 2, 100).expect("export");
        assert_eq!(exported["unit"]["version"], 3);
        assert_eq!(exported["tables"]["tasks"].as_object().map(|tasks| tasks.len()), Some(7));
        let decoded = crate::client::decode_client_schedule_unit(&exported).expect("decode");
        assert_eq!(decoded.tasks.len(), 7);
        // Imported active tasks materialize like cloud-created ones.
        let runs = service
            .materialize_due("2099-01-01T01:00:05.000Z", 100)
            .expect("materialize");
        assert!(runs.len() >= 5);
    }

    #[test]
    fn run_now_is_idempotent_by_key() {
        let service = new_test_service();
        service
            .create_task(create_command("daily-news", "2026-07-31T00:00:00.000Z"))
            .expect("task");
        let first = service
            .run_now(1, 2, "daily-news", "manual-key-1", "2026-07-31T03:00:00.000Z")
            .expect("run");
        let second = service
            .run_now(1, 2, "daily-news", "manual-key-1", "2026-07-31T03:00:01.000Z")
            .expect("run");
        assert_eq!(first.run_id, second.run_id);
        assert_eq!(first.trigger_kind, AutomationTriggerKind::Manual);
    }

    #[test]
    fn retry_and_dead_letter_transitions_are_bounded() {
        let service = new_test_service();
        let mut command = create_command("daily-news", "2026-07-31T00:00:00.000Z");
        command.policy.max_attempts = 2;
        service.create_task(command).expect("task");
        service
            .materialize_due("2026-07-31T01:00:30.000Z", 10)
            .expect("materialize");
        let claims = service
            .claim_runs("worker", "2026-07-31T01:00:31.000Z", 60, 10)
            .expect("claim");
        let lease = &claims[0].lease;
        service
            .mark_run_running(lease, "2026-07-31T01:00:32.000Z")
            .expect("running");
        let retried = service
            .fail_run(&FailAutomationRunRequest {
                lease: lease.clone(),
                disposition: RunFailureDisposition::Retry,
                error_code: "provider_unavailable".to_string(),
                failure_class: "provider_unavailable".to_string(),
                retry_at: Some(t("2026-07-31T01:00:42.000Z")),
                failed_at: t("2026-07-31T01:00:33.000Z"),
            })
            .expect("fail retry");
        assert_eq!(retried.status, AutomationRunStatus::Pending);
        let claims = service
            .claim_runs("worker-2", "2026-07-31T01:00:45.000Z", 60, 10)
            .expect("reclaim");
        assert_eq!(claims.len(), 1);
        assert_eq!(claims[0].attempt.attempt_no, 2);
        let failed = service
            .fail_run(&FailAutomationRunRequest {
                lease: claims[0].lease.clone(),
                disposition: RunFailureDisposition::Retry,
                error_code: "provider_unavailable".to_string(),
                failure_class: "provider_unavailable".to_string(),
                retry_at: Some(t("2026-07-31T01:02:00.000Z")),
                failed_at: t("2026-07-31T01:00:46.000Z"),
            })
            .expect("fail terminal");
        assert_eq!(failed.status, AutomationRunStatus::DeadLetter);
        assert_eq!(failed.attempt_count, 2);
    }

    #[test]
    fn new_once_reserves_session_and_reuses_it_after_first_delivery() {
        let service = new_test_service();
        let command = CreateAutomationCommand {
            target: Some(AutomationTargetRequest::NewOnce { create: None }),
            ..create_command("cloud-daily", "2026-07-31T00:00:00.000Z")
        };
        let task = service.create_task(command).expect("task");
        let expected_session = match &task.task.target {
            ScheduleStoredTarget::NewOnce { session_id, .. } => session_id.clone(),
            other => panic!("unexpected target: {other:?}"),
        };
        service
            .materialize_due("2026-07-31T01:00:30.000Z", 10)
            .expect("materialize");
        let claims = service
            .claim_runs("worker", "2026-07-31T01:00:31.000Z", 60, 10)
            .expect("claim");
        assert_eq!(claims[0].run.target_session_id.as_deref(), Some(expected_session.as_str()));
        service
            .complete_run(
                &claims[0].lease,
                &AutomationRunDelivered {
                    target_session_id: expected_session.clone(),
                    message_id: "msg-new-once".to_string(),
                    delivered_at: "2026-07-31T01:00:32.000Z".to_string(),
                    scheduled_at: "2026-07-31T01:00:00.000Z".to_string(),
                },
                "2026-07-31T01:00:32.000Z",
            )
            .expect("complete");
        let updated = service.get_task(1, 2, "cloud-daily").expect("task");
        assert_eq!(
            updated.task.target,
            ScheduleStoredTarget::Session {
                session_id: expected_session
            }
        );
    }

    #[test]
    fn delete_requires_matching_version() {
        let service = new_test_service();
        service
            .create_task(create_command("daily-news", "2026-07-31T00:00:00.000Z"))
            .expect("task");
        let error = service
            .delete_task(DeleteAutomationCommand {
                tenant_id: 1,
                organization_id: 2,
                automation_id: "daily-news".to_string(),
                expected_version: Some(99),
                expected_updated_at: None,
            })
            .expect_err("conflict");
        assert_eq!(error.code(), "automation_conflict");
        service
            .delete_task(DeleteAutomationCommand {
                tenant_id: 1,
                organization_id: 2,
                automation_id: "daily-news".to_string(),
                expected_version: Some(0),
                expected_updated_at: None,
            })
            .expect("delete");
        assert!(service.get_task(1, 2, "daily-news").is_err());
    }

    #[test]
    fn next_after_addition_seconds_sanity() {
        let instant = parse_instant("2026-07-31T00:00:00.000Z").expect("instant");
        let next = instant + Duration::seconds(60);
        assert_eq!(format_instant(next), "2026-07-31T00:01:00.000Z");
        let _ = DateTime::<Utc>::from_timestamp(0, 0);
    }
}
