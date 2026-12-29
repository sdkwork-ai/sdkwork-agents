//! Client-compatible Automation scheduling domain for SDKWork Agents.
//!
//! The module owns three concerns:
//! - `schedule`: validation and occurrence evaluation for all seven client
//!   timing kinds (`after`, `at`, `every`, `daily`, `weekly`, `cron`, `rrule`);
//! - `client`: exact storage compatibility with the `sdkwork-birdcoder2`
//!   `schedule` domain (JSON unit, SQLite `u_schedule_tasks` rows, v1-v3
//!   defaults and target/history normalization);
//! - `model` / `service`: the cloud automation aggregate, materialization and
//!   lease/fencing run lifecycle, and a reference in-memory store.
//!
//! Persistence for production lives in `sdkwork-intelligence-agents-service`
//! under the same `AutomationStore` contract.

pub mod client;
pub mod error;
pub mod model;
pub mod schedule;
pub mod service;

pub use client::{
    decode_client_schedule_unit, decode_client_sqlite_task_row, decode_schedule_task as decode_client_schedule_task,
    encode_client_schedule_unit, encode_client_sqlite_task_value, ScheduleCreateSpec,
    ScheduleDeliveryHistory, ScheduleDeliveryReceipt, ScheduleDeliveryRecord,
    ScheduleDestination, ScheduleStatus, ScheduleStoredTarget, ScheduleTask,
    CLIENT_SCHEDULE_COMPATIBLE_VERSIONS, CLIENT_SCHEDULE_DOMAIN_NAME,
    CLIENT_SCHEDULE_DOMAIN_VERSION,
};
pub use error::AutomationError;
pub use model::{
    automation_payload_hash, plan_materialization, AutomationListQuery, AutomationRunAttemptRecord,
    AutomationRunAttemptStatus, AutomationRunClaim, AutomationRunDelivered, AutomationRunLease,
    AutomationRunRecord, AutomationRunStatus, AutomationSchedulingPolicy, AutomationTaskPage,
    AutomationTaskRecord, AutomationTaskSource, AutomationTriggerKind, ClaimAutomationRunsRequest,
    EndedReason, MaterializeAutomationRequest, MisfirePolicy, OverlapPolicy,
};
pub use schedule::{
    format_instant, parse_instant, CronInput, DailyInput, LocalAtInput, ScheduleRecord,
    TimingInput, TimingKind, WeeklyInput,
};
pub use service::{
    AutomationCreateSpecRequest, AutomationService, AutomationStore, AutomationTargetRequest,
    CreateAutomationCommand, DeleteAutomationCommand, FailAutomationRunRequest,
    ImportAutomationResult, InMemoryAutomationStore, RunFailureDisposition,
    UpdateAutomationCommand, UpdateAutomationPatch,
};
