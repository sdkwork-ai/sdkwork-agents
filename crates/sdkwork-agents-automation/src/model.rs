//! Cloud automation aggregate that wraps the client-compatible schedule task
//! with scheduling policy, execution runs, attempts, and lease state.

use crate::client::{
    ScheduleStatus, ScheduleStoredTarget, ScheduleTask,
};
use crate::error::AutomationError;
use crate::schedule::{format_instant, parse_instant, ScheduleRecord, TimingKind};

pub const DEFAULT_MATERIALIZE_BATCH_SIZE: usize = 100;
pub const MAX_MATERIALIZE_BATCH_SIZE: usize = 1_000;
pub const DEFAULT_CLAIM_BATCH_SIZE: usize = 32;
pub const MAX_CLAIM_BATCH_SIZE: usize = 256;
pub const DEFAULT_RUN_LEASE_SECONDS: u32 = 60;
pub const MAX_RUN_LEASE_SECONDS: u32 = 300;
pub const DEFAULT_MAX_ATTEMPTS: u16 = 3;
pub const MAX_ATTEMPTS: u16 = 20;
pub const DEFAULT_TIMEOUT_SECONDS: u32 = 900;
pub const MAX_TIMEOUT_SECONDS: u32 = 86_400;
pub const MAX_CATCH_UP_RUNS: usize = 100;
pub const MISFIRE_GRACE_SECONDS: i64 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MisfirePolicy {
    Skip,
    FireOnce,
    CatchUp,
}

impl MisfirePolicy {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Skip => "skip",
            Self::FireOnce => "fire_once",
            Self::CatchUp => "catch_up",
        }
    }

    pub fn from_code(value: &str) -> Option<Self> {
        match value {
            "skip" => Some(Self::Skip),
            "fire_once" => Some(Self::FireOnce),
            "catch_up" => Some(Self::CatchUp),
            _ => None,
        }
    }

    pub fn as_db_code(self) -> i16 {
        match self {
            Self::Skip => 0,
            Self::FireOnce => 1,
            Self::CatchUp => 2,
        }
    }

    pub fn from_db_code(value: i16) -> Option<Self> {
        match value {
            0 => Some(Self::Skip),
            1 => Some(Self::FireOnce),
            2 => Some(Self::CatchUp),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlapPolicy {
    Skip,
    Queue,
}

impl OverlapPolicy {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Skip => "skip",
            Self::Queue => "queue",
        }
    }

    pub fn from_code(value: &str) -> Option<Self> {
        match value {
            "skip" => Some(Self::Skip),
            "queue" => Some(Self::Queue),
            _ => None,
        }
    }

    pub fn as_db_code(self) -> i16 {
        match self {
            Self::Skip => 0,
            Self::Queue => 1,
        }
    }

    pub fn from_db_code(value: i16) -> Option<Self> {
        match value {
            0 => Some(Self::Skip),
            1 => Some(Self::Queue),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutomationTaskSource {
    Cloud,
    ClientImport,
}

impl AutomationTaskSource {
    pub fn as_db_code(self) -> i16 {
        match self {
            Self::Cloud => 0,
            Self::ClientImport => 1,
        }
    }

    pub fn from_db_code(value: i16) -> Option<Self> {
        match value {
            0 => Some(Self::Cloud),
            1 => Some(Self::ClientImport),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndedReason {
    None,
    Completed,
    Cancelled,
}

impl EndedReason {
    pub fn as_db_code(self) -> i16 {
        match self {
            Self::None => 0,
            Self::Completed => 1,
            Self::Cancelled => 2,
        }
    }

    pub fn from_db_code(value: i16) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::Completed),
            2 => Some(Self::Cancelled),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutomationSchedulingPolicy {
    pub misfire_policy: MisfirePolicy,
    pub overlap_policy: OverlapPolicy,
    pub max_concurrent_runs: u16,
    pub max_catch_up_runs: u16,
    pub max_attempts: u16,
    pub timeout_seconds: u32,
    pub priority: i16,
}

impl Default for AutomationSchedulingPolicy {
    fn default() -> Self {
        Self {
            misfire_policy: MisfirePolicy::FireOnce,
            overlap_policy: OverlapPolicy::Skip,
            max_concurrent_runs: 1,
            max_catch_up_runs: 1,
            max_attempts: DEFAULT_MAX_ATTEMPTS,
            timeout_seconds: DEFAULT_TIMEOUT_SECONDS,
            priority: 0,
        }
    }
}

impl AutomationSchedulingPolicy {
    pub fn validate(&self) -> Result<(), AutomationError> {
        if !(1..=32).contains(&self.max_concurrent_runs) {
            return Err(AutomationError::validation(
                "maxConcurrentRuns must be between 1 and 32",
            ));
        }
        if !(1..=MAX_CATCH_UP_RUNS as u16).contains(&self.max_catch_up_runs) {
            return Err(AutomationError::validation(
                "maxCatchUpRuns must be between 1 and 100",
            ));
        }
        if !(1..=MAX_ATTEMPTS).contains(&self.max_attempts) {
            return Err(AutomationError::validation(
                "maxAttempts must be between 1 and 20",
            ));
        }
        if !(1..=MAX_TIMEOUT_SECONDS).contains(&self.timeout_seconds) {
            return Err(AutomationError::validation(
                "timeoutSeconds must be between 1 and 86400",
            ));
        }
        if !(-100..=100).contains(&self.priority) {
            return Err(AutomationError::validation(
                "priority must be between -100 and 100",
            ));
        }
        Ok(())
    }
}

/// Persisted cloud automation task. The `task` field is the authoritative
/// client-compatible schedule value (record, target, status, delivery
/// history); the remaining fields are cloud scheduling metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutomationTaskRecord {
    pub id: u64,
    pub uuid: String,
    pub tenant_id: u64,
    pub organization_id: u64,
    pub automation_id: String,
    pub agent_id: String,
    pub owner_user_id: u64,
    pub task: ScheduleTask,
    pub policy: AutomationSchedulingPolicy,
    pub source: AutomationTaskSource,
    pub source_version: u32,
    pub generation: u64,
    pub version: u64,
    pub next_fire_at: Option<String>,
    pub ended_reason: EndedReason,
    pub created_at: String,
    pub updated_at: String,
    pub ended_at: Option<String>,
    pub retention_until: Option<String>,
}

impl AutomationTaskRecord {
    pub fn validate(&self) -> Result<(), AutomationError> {
        if self.automation_id.trim().is_empty() || self.automation_id.len() > 128 {
            return Err(AutomationError::validation(
                "automationId must be a non-empty string of at most 128 bytes",
            ));
        }
        if self.automation_id != self.task.record.id() {
            return Err(AutomationError::validation(
                "automationId must equal the client schedule record id",
            ));
        }
        if self.agent_id.trim().is_empty() {
            return Err(AutomationError::validation("agentId must not be empty"));
        }
        self.policy.validate()?;
        self.task.validate()?;
        parse_instant(&self.created_at)?;
        parse_instant(&self.updated_at)?;
        if let Some(next_fire_at) = &self.next_fire_at {
            parse_instant(next_fire_at)?;
        }
        if let Some(ended_at) = &self.ended_at {
            parse_instant(ended_at)?;
        }
        if let Some(retention_until) = &self.retention_until {
            parse_instant(retention_until)?;
        }
        match self.task.status {
            ScheduleStatus::Active => {
                if self.ended_at.is_some() || self.ended_reason != EndedReason::None {
                    return Err(AutomationError::validation(
                        "an active automation must not carry ended state",
                    ));
                }
            }
            ScheduleStatus::Paused => {
                if self.next_fire_at.is_some() {
                    return Err(AutomationError::validation(
                        "a paused automation must have no next fire time",
                    ));
                }
                if self.ended_at.is_some() || self.ended_reason != EndedReason::None {
                    return Err(AutomationError::validation(
                        "a paused automation must not carry ended state",
                    ));
                }
            }
            ScheduleStatus::Ended => {
                if self.next_fire_at.is_some() {
                    return Err(AutomationError::validation(
                        "an ended automation must have no next fire time",
                    ));
                }
                if self.ended_at.is_none() {
                    return Err(AutomationError::validation(
                        "an ended automation requires endedAt",
                    ));
                }
            }
        }
        Ok(())
    }

    pub fn is_recurring(&self) -> bool {
        !matches!(
            self.task.record.kind(),
            TimingKind::After | TimingKind::At
        )
    }

    pub fn record(&self) -> &ScheduleRecord {
        &self.task.record
    }

    pub fn target(&self) -> &ScheduleStoredTarget {
        &self.task.target
    }

    pub fn mark_paused(&mut self, now: String) {
        self.task.status = ScheduleStatus::Paused;
        self.next_fire_at = None;
        self.updated_at = now;
        self.version = self.version.saturating_add(1);
    }

    pub fn mark_cancelled(&mut self, now: String) {
        self.task.status = ScheduleStatus::Ended;
        self.next_fire_at = None;
        self.ended_reason = EndedReason::Cancelled;
        self.ended_at = Some(now.clone());
        self.updated_at = now;
        self.version = self.version.saturating_add(1);
        self.generation = self.generation.saturating_add(1);
    }

    pub fn mark_completed(&mut self, now: String) {
        self.task.status = ScheduleStatus::Ended;
        self.next_fire_at = None;
        self.ended_reason = EndedReason::Completed;
        self.ended_at = Some(now.clone());
        self.updated_at = now;
        self.version = self.version.saturating_add(1);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutomationTriggerKind {
    Scheduled,
    Manual,
    Source,
    BusinessRetry,
}

impl AutomationTriggerKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Scheduled => "scheduled",
            Self::Manual => "manual",
            Self::Source => "source",
            Self::BusinessRetry => "business_retry",
        }
    }

    pub fn as_db_code(self) -> i16 {
        match self {
            Self::Scheduled => 0,
            Self::Manual => 1,
            Self::Source => 2,
            Self::BusinessRetry => 3,
        }
    }

    pub fn from_db_code(value: i16) -> Option<Self> {
        match value {
            0 => Some(Self::Scheduled),
            1 => Some(Self::Manual),
            2 => Some(Self::Source),
            3 => Some(Self::BusinessRetry),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutomationRunStatus {
    Pending,
    Claimed,
    Running,
    Succeeded,
    Failed,
    Cancelled,
    Reconciling,
    DeadLetter,
}

impl AutomationRunStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Claimed => "claimed",
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Reconciling => "reconciling",
            Self::DeadLetter => "dead_letter",
        }
    }

    pub fn as_db_code(self) -> i16 {
        match self {
            Self::Pending => 0,
            Self::Claimed => 1,
            Self::Running => 2,
            Self::Succeeded => 3,
            Self::Failed => 4,
            Self::Cancelled => 5,
            Self::Reconciling => 6,
            Self::DeadLetter => 7,
        }
    }

    pub fn from_db_code(value: i16) -> Option<Self> {
        match value {
            0 => Some(Self::Pending),
            1 => Some(Self::Claimed),
            2 => Some(Self::Running),
            3 => Some(Self::Succeeded),
            4 => Some(Self::Failed),
            5 => Some(Self::Cancelled),
            6 => Some(Self::Reconciling),
            7 => Some(Self::DeadLetter),
            _ => None,
        }
    }

    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Succeeded | Self::Failed | Self::Cancelled | Self::DeadLetter
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutomationRunAttemptStatus {
    Claimed,
    Running,
    Succeeded,
    Failed,
    LeaseExpired,
    Cancelled,
}

impl AutomationRunAttemptStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Claimed => "claimed",
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::LeaseExpired => "lease_expired",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn as_db_code(self) -> i16 {
        match self {
            Self::Claimed => 0,
            Self::Running => 1,
            Self::Succeeded => 2,
            Self::Failed => 3,
            Self::LeaseExpired => 4,
            Self::Cancelled => 5,
        }
    }

    pub fn from_db_code(value: i16) -> Option<Self> {
        match value {
            0 => Some(Self::Claimed),
            1 => Some(Self::Running),
            2 => Some(Self::Succeeded),
            3 => Some(Self::Failed),
            4 => Some(Self::LeaseExpired),
            5 => Some(Self::Cancelled),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutomationRunRecord {
    pub id: u64,
    pub uuid: String,
    pub run_id: String,
    pub tenant_id: u64,
    pub organization_id: u64,
    pub automation_id: String,
    pub agent_id: String,
    pub owner_user_id: u64,
    pub trigger_kind: AutomationTriggerKind,
    pub schedule_generation: u64,
    pub scheduled_for: String,
    pub status: AutomationRunStatus,
    pub idempotency_key: String,
    pub payload_hash: String,
    pub prompt_snapshot: String,
    pub target_session_id: Option<String>,
    pub delivery_message_id: Option<String>,
    pub attempt_count: u16,
    pub max_attempts: u16,
    pub available_at: String,
    pub lease_owner: Option<String>,
    pub lease_token_hash: Option<String>,
    pub lease_expires_at: Option<String>,
    pub fencing_token: u64,
    pub timeout_at: Option<String>,
    pub failure_class: Option<String>,
    pub error_code: Option<String>,
    pub error_detail: Option<String>,
    pub version: u64,
    pub created_at: String,
    pub updated_at: String,
    pub claimed_at: Option<String>,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
    pub cancelled_at: Option<String>,
    pub retention_until: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutomationRunAttemptRecord {
    pub id: u64,
    pub uuid: String,
    pub attempt_id: String,
    pub tenant_id: u64,
    pub organization_id: u64,
    pub run_id: String,
    pub attempt_no: u16,
    pub worker_id: String,
    pub status: AutomationRunAttemptStatus,
    pub lease_token_hash: String,
    pub fencing_token: u64,
    pub failure_class: Option<String>,
    pub error_code: Option<String>,
    pub error_detail: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub started_at: Option<String>,
    pub heartbeat_at: Option<String>,
    pub finished_at: Option<String>,
    pub retention_until: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutomationRunLease {
    pub tenant_id: u64,
    pub organization_id: u64,
    pub run_id: String,
    pub attempt_id: String,
    pub worker_id: String,
    pub lease_token: String,
    pub fencing_token: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutomationRunClaim {
    pub run: AutomationRunRecord,
    pub attempt: AutomationRunAttemptRecord,
    pub lease: AutomationRunLease,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutomationRunDelivered {
    pub target_session_id: String,
    pub message_id: String,
    pub delivered_at: String,
    pub scheduled_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutomationTaskPage {
    pub items: Vec<AutomationTaskRecord>,
    pub total: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutomationListQuery {
    pub tenant_id: u64,
    pub organization_id: u64,
    pub agent_id: Option<String>,
    pub owner_user_id: Option<u64>,
    pub status: Option<ScheduleStatus>,
    pub limit: usize,
    pub offset: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterializeAutomationRequest {
    pub now: String,
    pub limit: usize,
}

impl MaterializeAutomationRequest {
    pub fn bounded(now: impl Into<String>, limit: usize) -> Self {
        Self {
            now: now.into(),
            limit: limit.clamp(1, MAX_MATERIALIZE_BATCH_SIZE),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimAutomationRunsRequest {
    pub worker_id: String,
    pub now: String,
    pub lease_seconds: u32,
    pub limit: usize,
}

impl ClaimAutomationRunsRequest {
    pub fn bounded(
        worker_id: impl Into<String>,
        now: impl Into<String>,
        lease_seconds: u32,
        limit: usize,
    ) -> Self {
        Self {
            worker_id: worker_id.into(),
            now: now.into(),
            lease_seconds: lease_seconds.clamp(1, MAX_RUN_LEASE_SECONDS),
            limit: limit.clamp(1, MAX_CLAIM_BATCH_SIZE),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterializationPlan {
    pub occurrences: Vec<String>,
    pub next_record: Option<ScheduleRecord>,
    pub status: ScheduleStatus,
    pub ended_reason: EndedReason,
    pub ended_at: Option<String>,
}

/// Plan due occurrences for one active automation at `now`.
///
/// One-shot `after`/`at` tasks keep their committed occurrence until the run
/// completes; recurring tasks advance their committed occurrence cursor during
/// materialization. `FireOnce` matches the client latest-only catch-up rule.
pub fn plan_materialization(
    task: &AutomationTaskRecord,
    now: &str,
    occurrence_limit: usize,
    overlap_blocked: bool,
) -> Result<MaterializationPlan, AutomationError> {
    task.validate()?;
    let now_at = parse_instant(now)?;
    if task.task.status != ScheduleStatus::Active {
        return Ok(MaterializationPlan {
            occurrences: Vec::new(),
            next_record: None,
            status: task.task.status,
            ended_reason: task.ended_reason,
            ended_at: task.ended_at.clone(),
        });
    }
    let Some(next_fire_at) = &task.next_fire_at else {
        return Ok(MaterializationPlan {
            occurrences: Vec::new(),
            next_record: None,
            status: task.task.status,
            ended_reason: task.ended_reason,
            ended_at: task.ended_at.clone(),
        });
    };
    let due_at = parse_instant(next_fire_at)?;
    if due_at > now_at {
        return Ok(MaterializationPlan {
            occurrences: Vec::new(),
            next_record: None,
            status: task.task.status,
            ended_reason: task.ended_reason,
            ended_at: task.ended_at.clone(),
        });
    }
    let recurring = task.is_recurring();
    let record = &task.task.record;
    if overlap_blocked {
        let next = record.next_after(now_at)?;
        return match next {
            Some(next) => Ok(MaterializationPlan {
                occurrences: Vec::new(),
                next_record: Some(record.with_scheduled_at(format_instant(next))),
                status: ScheduleStatus::Active,
                ended_reason: EndedReason::None,
                ended_at: None,
            }),
            None => Ok(MaterializationPlan {
                occurrences: Vec::new(),
                next_record: None,
                status: ScheduleStatus::Active,
                ended_reason: EndedReason::Completed,
                ended_at: Some(now.to_string()),
            }),
        };
    }
    if !recurring {
        let skip = task.policy.misfire_policy == MisfirePolicy::Skip
            && (now_at - due_at).num_seconds() > MISFIRE_GRACE_SECONDS;
        if skip {
            return Ok(MaterializationPlan {
                occurrences: Vec::new(),
                next_record: None,
                status: ScheduleStatus::Active,
                ended_reason: EndedReason::Completed,
                ended_at: Some(now.to_string()),
            });
        }
        return Ok(MaterializationPlan {
            occurrences: vec![format_instant(due_at)],
            next_record: None,
            status: ScheduleStatus::Active,
            ended_reason: EndedReason::Completed,
            ended_at: Some(now.to_string()),
        });
    }
    let next_future = record.next_after(now_at)?;
    match task.policy.misfire_policy {
        MisfirePolicy::Skip if (now_at - due_at).num_seconds() > MISFIRE_GRACE_SECONDS => {
            Ok(MaterializationPlan {
                occurrences: Vec::new(),
                next_record: next_future.map(|next| record.with_scheduled_at(format_instant(next))),
                status: ScheduleStatus::Active,
                ended_reason: if next_future.is_none() {
                    EndedReason::Completed
                } else {
                    EndedReason::None
                },
                ended_at: next_future.is_none().then(|| now.to_string()),
            })
        }
        MisfirePolicy::Skip | MisfirePolicy::FireOnce => {
            let latest = record.latest_due_at_or_before(now_at)?;
            let occurrences = latest
                .map(|instant| vec![format_instant(instant)])
                .unwrap_or_else(|| vec![format_instant(due_at)]);
            Ok(MaterializationPlan {
                occurrences,
                next_record: next_future.map(|next| record.with_scheduled_at(format_instant(next))),
                status: ScheduleStatus::Active,
                ended_reason: if next_future.is_none() {
                    EndedReason::Completed
                } else {
                    EndedReason::None
                },
                ended_at: next_future.is_none().then(|| now.to_string()),
            })
        }
        MisfirePolicy::CatchUp => {
            let limit = occurrence_limit
                .max(1)
                .min(usize::from(task.policy.max_catch_up_runs).max(1));
            let mut occurrences = Vec::new();
            let mut cursor = due_at;
            for _ in 0..limit {
                if cursor > now_at {
                    break;
                }
                occurrences.push(format_instant(cursor));
                match record.next_after(cursor)? {
                    Some(next) => cursor = next,
                    None => break,
                }
            }
            let next_record = next_future.map(|next| record.with_scheduled_at(format_instant(next)));
            Ok(MaterializationPlan {
                occurrences,
                next_record,
                status: ScheduleStatus::Active,
                ended_reason: if next_future.is_none() {
                    EndedReason::Completed
                } else {
                    EndedReason::None
                },
                ended_at: next_future.is_none().then(|| now.to_string()),
            })
        }
    }
}

pub fn automation_payload_hash(
    automation_id: &str,
    generation: u64,
    scheduled_for: &str,
    prompt: &str,
) -> String {
    sdkwork_utils_rust::sha256_hash(
        serde_json::json!({
            "automationId": automation_id,
            "generation": generation.to_string(),
            "scheduledFor": scheduled_for,
            "prompt": prompt,
        })
        .to_string()
        .as_bytes(),
    )
}

pub fn instant_plus_seconds(instant: &str, seconds: i64) -> Result<String, AutomationError> {
    let parsed = parse_instant(instant)?;
    let Some(candidate) = parsed.checked_add_signed(chrono::Duration::try_seconds(seconds).unwrap_or_default()) else {
        return Err(AutomationError::validation("timestamp overflow"));
    };
    Ok(format_instant(candidate))
}
