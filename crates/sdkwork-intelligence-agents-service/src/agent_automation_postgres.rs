//! PostgreSQL-backed store for the SDKWork Agents automation domain.
//!
//! Tables: `ai_agent_automation_task`, `ai_agent_automation_run`,
//! `ai_agent_automation_run_attempt` (migration `0048_agent_automation`).
//! The `client_task_json` column preserves the complete sdkwork-birdcoder2
//! client `schedule` v3 task shape; typed columns are projection columns used
//! by cloud scheduling and constraints.

use sdkwork_agents_automation::{
    decode_client_schedule_task as decode_schedule_task, AutomationError, AutomationListQuery,
    AutomationRunAttemptRecord, AutomationRunAttemptStatus, AutomationRunClaim,
    AutomationRunDelivered, AutomationRunLease, AutomationRunRecord, AutomationRunStatus,
    AutomationSchedulingPolicy, AutomationStore, AutomationTaskPage, AutomationTaskRecord,
    AutomationTaskSource, AutomationTriggerKind, ClaimAutomationRunsRequest, EndedReason,
    FailAutomationRunRequest, MaterializeAutomationRequest, MisfirePolicy, OverlapPolicy,
    RunFailureDisposition, ScheduleStatus, ScheduleStoredTarget,
};
use sdkwork_agent_kernel::KernelResult;
use sqlx::postgres::PgRow;
use sqlx::{Postgres, Row, Transaction};

use crate::id::{AgentBusinessIdGenerator, AgentIdGenerator};
use crate::postgres_sync_pool::BlockingPostgresPool;

const TASK_COLUMNS: &str = "\
id, uuid, tenant_id, organization_id, automation_id, agent_id, owner_user_id, \
client_task_json, misfire_policy, overlap_policy, max_concurrent_runs, max_catch_up_runs, \
max_attempts, timeout_seconds, priority, source_kind, client_unit_version, generation, version, \
to_char(next_fire_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS next_fire_at, \
ended_reason, \
to_char(ended_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS ended_at, \
to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS created_at, \
to_char(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS updated_at, \
to_char(retention_until AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS retention_until";

const RUN_COLUMNS: &str = "\
id, uuid, run_id, tenant_id, organization_id, automation_id, agent_id, owner_user_id, \
trigger_kind, schedule_generation, \
to_char(scheduled_for AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS scheduled_for, \
status, idempotency_key, payload_hash, prompt_snapshot, target_session_id, delivery_message_id, \
attempt_count, max_attempts, \
to_char(available_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS available_at, \
lease_owner, lease_token_hash, \
to_char(lease_expires_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS lease_expires_at, \
fencing_token, \
to_char(timeout_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS timeout_at, \
failure_class, error_code, error_detail, version, \
to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS created_at, \
to_char(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS updated_at, \
to_char(claimed_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS claimed_at, \
to_char(started_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS started_at, \
to_char(finished_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS finished_at, \
to_char(cancelled_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS cancelled_at, \
to_char(retention_until AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS retention_until";

const ATTEMPT_COLUMNS: &str = "\
id, uuid, attempt_id, tenant_id, organization_id, run_id, attempt_no, worker_id, status, \
lease_token_hash, fencing_token, failure_class, error_code, error_detail, \
to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS created_at, \
to_char(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS updated_at, \
to_char(started_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS started_at, \
to_char(heartbeat_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS heartbeat_at, \
to_char(finished_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS finished_at, \
to_char(retention_until AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS retention_until";

const INSERT_TASK_SQL: &str = "\
INSERT INTO ai_agent_automation_task (\
id, uuid, tenant_id, organization_id, automation_id, agent_id, owner_user_id, \
timing_kind, title, prompt, scheduled_at, after_seconds, every_seconds, local_time, timezone, \
weekdays_json, cron_expression, rrule, target_kind, target_session_id, target_create_json, \
involved_session_ids_json, pending_delivery_json, last_delivery_json, delivery_history_json, \
client_task_json, status, ended_reason, generation, version, next_fire_at, misfire_policy, \
overlap_policy, max_concurrent_runs, max_catch_up_runs, max_attempts, timeout_seconds, priority, \
client_unit_version, source_kind, created_at, updated_at, ended_at, retention_until) \
VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11::timestamptz,$12,$13,$14,$15,$16::jsonb,$17,$18,\
$19,$20,$21::jsonb,$22::jsonb,$23::jsonb,$24::jsonb,$25::jsonb,$26::jsonb,$27,$28,$29,$30,\
$31::timestamptz,$32,$33,$34,$35,$36,$37,$38,$39,$40,$41::timestamptz,$42::timestamptz,\
$43::timestamptz,$44::timestamptz) RETURNING ";

const UPDATE_TASK_SQL: &str = "\
UPDATE ai_agent_automation_task SET \
agent_id=$1, owner_user_id=$2, timing_kind=$3, title=$4, prompt=$5, scheduled_at=$6::timestamptz, \
after_seconds=$7, every_seconds=$8, local_time=$9, timezone=$10, weekdays_json=$11::jsonb, \
cron_expression=$12, rrule=$13, target_kind=$14, target_session_id=$15, \
target_create_json=$16::jsonb, involved_session_ids_json=$17::jsonb, \
pending_delivery_json=$18::jsonb, last_delivery_json=$19::jsonb, delivery_history_json=$20::jsonb, \
client_task_json=$21::jsonb, status=$22, ended_reason=$23, generation=$24, version=$25, \
next_fire_at=$26::timestamptz, misfire_policy=$27, overlap_policy=$28, max_concurrent_runs=$29, \
max_catch_up_runs=$30, max_attempts=$31, timeout_seconds=$32, priority=$33, \
client_unit_version=$34, source_kind=$35, created_at=$36::timestamptz, \
updated_at=$37::timestamptz, ended_at=$38::timestamptz, retention_until=$39::timestamptz \
WHERE tenant_id=$40 AND organization_id=$41 AND automation_id=$42 AND version=$43 RETURNING ";

const INSERT_RUN_SQL: &str = "\
INSERT INTO ai_agent_automation_run (\
id, uuid, tenant_id, organization_id, run_id, automation_id, agent_id, owner_user_id, \
trigger_kind, schedule_generation, scheduled_for, status, idempotency_key, payload_hash, \
prompt_snapshot, target_session_id, delivery_message_id, attempt_count, max_attempts, \
available_at, lease_owner, lease_token_hash, lease_expires_at, fencing_token, timeout_at, \
failure_class, error_code, error_detail, version, created_at, updated_at, claimed_at, \
started_at, finished_at, cancelled_at, retention_until) \
VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11::timestamptz,$12,$13,$14,$15,$16,$17,$18,$19,\
$20::timestamptz,$21,$22,$23::timestamptz,$24,$25::timestamptz,$26,$27,$28,$29,$30::timestamptz,\
$31::timestamptz,$32::timestamptz,$33::timestamptz,$34::timestamptz,$35::timestamptz,\
$36::timestamptz) RETURNING ";

const INSERT_ATTEMPT_SQL: &str = "\
INSERT INTO ai_agent_automation_run_attempt (\
id, uuid, attempt_id, tenant_id, organization_id, run_id, attempt_no, worker_id, status, \
lease_token_hash, fencing_token, failure_class, error_code, error_detail, created_at, \
updated_at, started_at, heartbeat_at, finished_at, retention_until) \
VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15::timestamptz,$16::timestamptz,\
$17::timestamptz,$18::timestamptz,$19::timestamptz,$20::timestamptz) RETURNING ";

#[derive(Debug, Clone)]
struct TaskColumns {
    timing_kind: i16,
    title: String,
    prompt: String,
    scheduled_at: String,
    after_seconds: Option<i64>,
    every_seconds: Option<i64>,
    local_time: Option<String>,
    timezone: Option<String>,
    weekdays_json: Option<serde_json::Value>,
    cron_expression: Option<String>,
    rrule: Option<String>,
    target_kind: i16,
    target_session_id: Option<String>,
    target_create_json: serde_json::Value,
    involved_session_ids_json: serde_json::Value,
    pending_delivery_json: Option<serde_json::Value>,
    last_delivery_json: Option<serde_json::Value>,
    delivery_history_json: serde_json::Value,
    client_task_json: serde_json::Value,
}

fn store_error(context: &str, error: impl std::fmt::Display) -> AutomationError {
    AutomationError::store(format!("{context}: {error}"))
}

fn map_kernel(error: impl std::fmt::Display) -> AutomationError {
    AutomationError::store(error.to_string())
}

fn decode_u64(row: &PgRow, column: &str) -> Result<u64, AutomationError> {
    let value: i64 = row
        .try_get(column)
        .map_err(|error| store_error("decode automation id", error))?;
    u64::try_from(value).map_err(|_| AutomationError::store(format!("stored {column} is negative")))
}

fn task_columns(task: &AutomationTaskRecord) -> Result<TaskColumns, AutomationError> {
    let stored = task.task.to_stored_value()?;
    let record = &task.task.record;
    let (after_seconds, every_seconds, local_time, timezone, weekdays_json, cron_expression, rrule) =
        match record {
            sdkwork_agents_automation::ScheduleRecord::After { after_seconds, .. } => (
                i64::try_from(*after_seconds).ok(),
                None,
                None,
                None,
                None,
                None,
                None,
            ),
            sdkwork_agents_automation::ScheduleRecord::At { scheduled_at, .. } => {
                let _ = scheduled_at;
                (None, None, None, None, None, None, None)
            }
            sdkwork_agents_automation::ScheduleRecord::Every { every_seconds, .. } => {
                (None, i64::try_from(*every_seconds).ok(), None, None, None, None, None)
            }
            sdkwork_agents_automation::ScheduleRecord::Daily {
                time, time_zone, ..
            } => (
                None,
                None,
                Some(time.clone()),
                Some(time_zone.clone()),
                None,
                None,
                None,
            ),
            sdkwork_agents_automation::ScheduleRecord::Weekly {
                time,
                time_zone,
                weekdays,
                ..
            } => (
                None,
                None,
                Some(time.clone()),
                Some(time_zone.clone()),
                Some(serde_json::to_value(weekdays).map_err(|error| store_error("encode weekdays", error))?),
                None,
                None,
            ),
            sdkwork_agents_automation::ScheduleRecord::Cron {
                expression,
                time_zone,
                ..
            } => (
                None,
                None,
                None,
                Some(time_zone.clone()),
                None,
                Some(expression.clone()),
                None,
            ),
            sdkwork_agents_automation::ScheduleRecord::Rrule { rrule, .. } => {
                (None, None, None, None, None, None, Some(rrule.clone()))
            }
        };
    let (target_kind, target_session_id, target_create_json) = match &task.task.target {
        ScheduleStoredTarget::Session { session_id } => (
            0_i16,
            Some(session_id.clone()),
            serde_json::json!({}),
        ),
        ScheduleStoredTarget::NewOnce { session_id, create } => (
            1_i16,
            Some(session_id.clone()),
            serde_json::to_value(create).unwrap_or_else(|_| serde_json::json!({})),
        ),
        ScheduleStoredTarget::New { create } => (
            2_i16,
            None,
            serde_json::to_value(create).unwrap_or_else(|_| serde_json::json!({})),
        ),
    };
    Ok(TaskColumns {
        timing_kind: record.kind().as_db_code(),
        title: record.title().to_string(),
        prompt: record.prompt().to_string(),
        scheduled_at: record.scheduled_at().to_string(),
        after_seconds,
        every_seconds,
        local_time,
        timezone,
        weekdays_json,
        cron_expression,
        rrule,
        target_kind,
        target_session_id,
        target_create_json,
        involved_session_ids_json: serde_json::to_value(&task.task.involved_session_ids)
            .map_err(|error| store_error("encode involved sessions", error))?,
        pending_delivery_json: task
            .task
            .pending_delivery
            .as_ref()
            .map(|pending| serde_json::json!({ "targetSessionId": pending.target_session_id })),
        last_delivery_json: task
            .task
            .last_delivery
            .as_ref()
            .map(serde_json::to_value)
            .transpose()
            .map_err(|error| store_error("encode last delivery", error))?,
        delivery_history_json: serde_json::to_value(&task.task.delivery_history)
            .map_err(|error| store_error("encode delivery history", error))?,
        client_task_json: stored,
    })
}

fn row_to_task(row: &PgRow) -> Result<AutomationTaskRecord, AutomationError> {
    let client_task_json: serde_json::Value = row
        .try_get("client_task_json")
        .map_err(|error| store_error("decode client_task_json", error))?;
    let task = decode_schedule_task(&client_task_json)?;
    let misfire_code: i16 = row
        .try_get("misfire_policy")
        .map_err(|error| store_error("decode misfire_policy", error))?;
    let overlap_code: i16 = row
        .try_get("overlap_policy")
        .map_err(|error| store_error("decode overlap_policy", error))?;
    let source_code: i16 = row
        .try_get("source_kind")
        .map_err(|error| store_error("decode source_kind", error))?;
    let ended_reason_code: i16 = row
        .try_get("ended_reason")
        .map_err(|error| store_error("decode ended_reason", error))?;
    let source_version: i16 = row
        .try_get("client_unit_version")
        .map_err(|error| store_error("decode client_unit_version", error))?;
    Ok(AutomationTaskRecord {
        id: decode_u64(row, "id")?,
        uuid: row.try_get("uuid").map_err(|error| store_error("decode uuid", error))?,
        tenant_id: decode_u64(row, "tenant_id")?,
        organization_id: decode_u64(row, "organization_id")?,
        automation_id: row
            .try_get("automation_id")
            .map_err(|error| store_error("decode automation_id", error))?,
        agent_id: row
            .try_get("agent_id")
            .map_err(|error| store_error("decode agent_id", error))?,
        owner_user_id: decode_u64(row, "owner_user_id")?,
        task,
        policy: AutomationSchedulingPolicy {
            misfire_policy: MisfirePolicy::from_db_code(misfire_code)
                .ok_or_else(|| AutomationError::store("stored misfire_policy is invalid"))?,
            overlap_policy: OverlapPolicy::from_db_code(overlap_code)
                .ok_or_else(|| AutomationError::store("stored overlap_policy is invalid"))?,
            max_concurrent_runs: u16::try_from(
                row.try_get::<i16, _>("max_concurrent_runs")
                    .map_err(|error| store_error("decode max_concurrent_runs", error))?,
            )
            .map_err(|_| AutomationError::store("stored max_concurrent_runs is invalid"))?,
            max_catch_up_runs: u16::try_from(
                row.try_get::<i16, _>("max_catch_up_runs")
                    .map_err(|error| store_error("decode max_catch_up_runs", error))?,
            )
            .map_err(|_| AutomationError::store("stored max_catch_up_runs is invalid"))?,
            max_attempts: u16::try_from(
                row.try_get::<i16, _>("max_attempts")
                    .map_err(|error| store_error("decode max_attempts", error))?,
            )
            .map_err(|_| AutomationError::store("stored max_attempts is invalid"))?,
            timeout_seconds: u32::try_from(
                row.try_get::<i32, _>("timeout_seconds")
                    .map_err(|error| store_error("decode timeout_seconds", error))?,
            )
            .map_err(|_| AutomationError::store("stored timeout_seconds is invalid"))?,
            priority: row
                .try_get("priority")
                .map_err(|error| store_error("decode priority", error))?,
        },
        source: AutomationTaskSource::from_db_code(source_code)
            .ok_or_else(|| AutomationError::store("stored source_kind is invalid"))?,
        source_version: u32::try_from(source_version)
            .map_err(|_| AutomationError::store("stored client_unit_version is invalid"))?,
        generation: u64::try_from(
            row.try_get::<i64, _>("generation")
                .map_err(|error| store_error("decode generation", error))?,
        )
        .map_err(|_| AutomationError::store("stored generation is invalid"))?,
        version: u64::try_from(
            row.try_get::<i64, _>("version")
                .map_err(|error| store_error("decode version", error))?,
        )
        .map_err(|_| AutomationError::store("stored version is invalid"))?,
        next_fire_at: row
            .try_get("next_fire_at")
            .map_err(|error| store_error("decode next_fire_at", error))?,
        ended_reason: EndedReason::from_db_code(ended_reason_code)
            .ok_or_else(|| AutomationError::store("stored ended_reason is invalid"))?,
        created_at: row
            .try_get("created_at")
            .map_err(|error| store_error("decode created_at", error))?,
        updated_at: row
            .try_get("updated_at")
            .map_err(|error| store_error("decode updated_at", error))?,
        ended_at: row
            .try_get("ended_at")
            .map_err(|error| store_error("decode ended_at", error))?,
        retention_until: row
            .try_get("retention_until")
            .map_err(|error| store_error("decode retention_until", error))?,
    })
}

fn row_to_run(row: &PgRow) -> Result<AutomationRunRecord, AutomationError> {
    let trigger_code: i16 = row
        .try_get("trigger_kind")
        .map_err(|error| store_error("decode trigger_kind", error))?;
    let status_code: i16 = row
        .try_get("status")
        .map_err(|error| store_error("decode run status", error))?;
    Ok(AutomationRunRecord {
        id: decode_u64(row, "id")?,
        uuid: row.try_get("uuid").map_err(|error| store_error("decode run uuid", error))?,
        run_id: row.try_get("run_id").map_err(|error| store_error("decode run_id", error))?,
        tenant_id: decode_u64(row, "tenant_id")?,
        organization_id: decode_u64(row, "organization_id")?,
        automation_id: row
            .try_get("automation_id")
            .map_err(|error| store_error("decode run automation", error))?,
        agent_id: row.try_get("agent_id").map_err(|error| store_error("decode run agent", error))?,
        owner_user_id: decode_u64(row, "owner_user_id")?,
        trigger_kind: AutomationTriggerKind::from_db_code(trigger_code)
            .ok_or_else(|| AutomationError::store("stored trigger_kind is invalid"))?,
        schedule_generation: u64::try_from(
            row.try_get::<i64, _>("schedule_generation")
                .map_err(|error| store_error("decode schedule_generation", error))?,
        )
        .map_err(|_| AutomationError::store("stored schedule_generation is invalid"))?,
        scheduled_for: row
            .try_get("scheduled_for")
            .map_err(|error| store_error("decode scheduled_for", error))?,
        status: AutomationRunStatus::from_db_code(status_code)
            .ok_or_else(|| AutomationError::store("stored run status is invalid"))?,
        idempotency_key: row
            .try_get("idempotency_key")
            .map_err(|error| store_error("decode idempotency_key", error))?,
        payload_hash: row
            .try_get("payload_hash")
            .map_err(|error| store_error("decode payload_hash", error))?,
        prompt_snapshot: row
            .try_get("prompt_snapshot")
            .map_err(|error| store_error("decode prompt_snapshot", error))?,
        target_session_id: row
            .try_get("target_session_id")
            .map_err(|error| store_error("decode target_session_id", error))?,
        delivery_message_id: row
            .try_get("delivery_message_id")
            .map_err(|error| store_error("decode delivery_message_id", error))?,
        attempt_count: u16::try_from(
            row.try_get::<i16, _>("attempt_count")
                .map_err(|error| store_error("decode attempt_count", error))?,
        )
        .map_err(|_| AutomationError::store("stored attempt_count is invalid"))?,
        max_attempts: u16::try_from(
            row.try_get::<i16, _>("max_attempts")
                .map_err(|error| store_error("decode max_attempts", error))?,
        )
        .map_err(|_| AutomationError::store("stored max_attempts is invalid"))?,
        available_at: row
            .try_get("available_at")
            .map_err(|error| store_error("decode available_at", error))?,
        lease_owner: row
            .try_get("lease_owner")
            .map_err(|error| store_error("decode lease_owner", error))?,
        lease_token_hash: row
            .try_get("lease_token_hash")
            .map_err(|error| store_error("decode lease_token_hash", error))?,
        lease_expires_at: row
            .try_get("lease_expires_at")
            .map_err(|error| store_error("decode lease_expires_at", error))?,
        fencing_token: u64::try_from(
            row.try_get::<i64, _>("fencing_token")
                .map_err(|error| store_error("decode fencing_token", error))?,
        )
        .map_err(|_| AutomationError::store("stored fencing_token is invalid"))?,
        timeout_at: row
            .try_get("timeout_at")
            .map_err(|error| store_error("decode timeout_at", error))?,
        failure_class: row
            .try_get("failure_class")
            .map_err(|error| store_error("decode failure_class", error))?,
        error_code: row
            .try_get("error_code")
            .map_err(|error| store_error("decode error_code", error))?,
        error_detail: row
            .try_get("error_detail")
            .map_err(|error| store_error("decode error_detail", error))?,
        version: u64::try_from(
            row.try_get::<i64, _>("version")
                .map_err(|error| store_error("decode run version", error))?,
        )
        .map_err(|_| AutomationError::store("stored run version is invalid"))?,
        created_at: row
            .try_get("created_at")
            .map_err(|error| store_error("decode run created_at", error))?,
        updated_at: row
            .try_get("updated_at")
            .map_err(|error| store_error("decode run updated_at", error))?,
        claimed_at: row
            .try_get("claimed_at")
            .map_err(|error| store_error("decode run claimed_at", error))?,
        started_at: row
            .try_get("started_at")
            .map_err(|error| store_error("decode run started_at", error))?,
        finished_at: row
            .try_get("finished_at")
            .map_err(|error| store_error("decode run finished_at", error))?,
        cancelled_at: row
            .try_get("cancelled_at")
            .map_err(|error| store_error("decode run cancelled_at", error))?,
        retention_until: row
            .try_get("retention_until")
            .map_err(|error| store_error("decode run retention_until", error))?,
    })
}

fn row_to_attempt(row: &PgRow) -> Result<AutomationRunAttemptRecord, AutomationError> {
    let status_code: i16 = row
        .try_get("status")
        .map_err(|error| store_error("decode attempt status", error))?;
    Ok(AutomationRunAttemptRecord {
        id: decode_u64(row, "id")?,
        uuid: row
            .try_get("uuid")
            .map_err(|error| store_error("decode attempt uuid", error))?,
        attempt_id: row
            .try_get("attempt_id")
            .map_err(|error| store_error("decode attempt_id", error))?,
        tenant_id: decode_u64(row, "tenant_id")?,
        organization_id: decode_u64(row, "organization_id")?,
        run_id: row
            .try_get("run_id")
            .map_err(|error| store_error("decode attempt run_id", error))?,
        attempt_no: u16::try_from(
            row.try_get::<i16, _>("attempt_no")
                .map_err(|error| store_error("decode attempt_no", error))?,
        )
        .map_err(|_| AutomationError::store("stored attempt_no is invalid"))?,
        worker_id: row
            .try_get("worker_id")
            .map_err(|error| store_error("decode worker_id", error))?,
        status: AutomationRunAttemptStatus::from_db_code(status_code)
            .ok_or_else(|| AutomationError::store("stored attempt status is invalid"))?,
        lease_token_hash: row
            .try_get("lease_token_hash")
            .map_err(|error| store_error("decode attempt lease hash", error))?,
        fencing_token: u64::try_from(
            row.try_get::<i64, _>("fencing_token")
                .map_err(|error| store_error("decode attempt fencing", error))?,
        )
        .map_err(|_| AutomationError::store("stored attempt fencing is invalid"))?,
        failure_class: row
            .try_get("failure_class")
            .map_err(|error| store_error("decode attempt failure_class", error))?,
        error_code: row
            .try_get("error_code")
            .map_err(|error| store_error("decode attempt error_code", error))?,
        error_detail: row
            .try_get("error_detail")
            .map_err(|error| store_error("decode attempt error_detail", error))?,
        created_at: row
            .try_get("created_at")
            .map_err(|error| store_error("decode attempt created_at", error))?,
        updated_at: row
            .try_get("updated_at")
            .map_err(|error| store_error("decode attempt updated_at", error))?,
        started_at: row
            .try_get("started_at")
            .map_err(|error| store_error("decode attempt started_at", error))?,
        heartbeat_at: row
            .try_get("heartbeat_at")
            .map_err(|error| store_error("decode attempt heartbeat_at", error))?,
        finished_at: row
            .try_get("finished_at")
            .map_err(|error| store_error("decode attempt finished_at", error))?,
        retention_until: row
            .try_get("retention_until")
            .map_err(|error| store_error("decode attempt retention_until", error))?,
    })
}

/// PostgreSQL-backed automation store installed by the Agents server.
pub struct PostgresAgentAutomationStore {
    pool: BlockingPostgresPool,
    id_generator: AgentBusinessIdGenerator,
}

impl PostgresAgentAutomationStore {
    pub fn from_pool(pool: BlockingPostgresPool) -> KernelResult<Self> {
        Ok(Self {
            pool,
            id_generator: AgentBusinessIdGenerator::new_default()?,
        })
    }

    fn next_id(&self) -> Result<u64, AutomationError> {
        self.id_generator.next_id().map_err(map_kernel)
    }

    async fn fetch_task<'e, E>(
        executor: E,
        tenant_id: u64,
        organization_id: u64,
        automation_id: &str,
    ) -> Result<Option<AutomationTaskRecord>, AutomationError>
    where
        E: sqlx::Executor<'e, Database = Postgres>,
    {
        let query = format!(
            "SELECT {TASK_COLUMNS} FROM ai_agent_automation_task \
             WHERE tenant_id = $1 AND organization_id = $2 AND automation_id = $3"
        );
        let row = sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
            .bind(tenant_id as i64)
            .bind(organization_id as i64)
            .bind(automation_id)
            .fetch_optional(executor)
            .await
            .map_err(|error| store_error("load automation task", error))?;
        row.as_ref().map(row_to_task).transpose()
    }

    async fn fetch_run<'e, E>(
        executor: E,
        tenant_id: u64,
        organization_id: u64,
        run_id: &str,
    ) -> Result<Option<AutomationRunRecord>, AutomationError>
    where
        E: sqlx::Executor<'e, Database = Postgres>,
    {
        let query = format!(
            "SELECT {RUN_COLUMNS} FROM ai_agent_automation_run \
             WHERE tenant_id = $1 AND organization_id = $2 AND run_id = $3"
        );
        let row = sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
            .bind(tenant_id as i64)
            .bind(organization_id as i64)
            .bind(run_id)
            .fetch_optional(executor)
            .await
            .map_err(|error| store_error("load automation run", error))?;
        row.as_ref().map(row_to_run).transpose()
    }

    async fn update_task_tx(
        tx: &mut Transaction<'_, Postgres>,
        task: &AutomationTaskRecord,
        expected_version: u64,
    ) -> Result<Option<AutomationTaskRecord>, AutomationError> {
        let columns = task_columns(task)?;
        let query = format!("{UPDATE_TASK_SQL}{TASK_COLUMNS}");
        let row = sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
            .bind(&task.agent_id)
            .bind(task.owner_user_id as i64)
            .bind(columns.timing_kind)
            .bind(&columns.title)
            .bind(&columns.prompt)
            .bind(&columns.scheduled_at)
            .bind(columns.after_seconds)
            .bind(columns.every_seconds)
            .bind(&columns.local_time)
            .bind(&columns.timezone)
            .bind(&columns.weekdays_json)
            .bind(&columns.cron_expression)
            .bind(&columns.rrule)
            .bind(columns.target_kind)
            .bind(&columns.target_session_id)
            .bind(&columns.target_create_json)
            .bind(&columns.involved_session_ids_json)
            .bind(&columns.pending_delivery_json)
            .bind(&columns.last_delivery_json)
            .bind(&columns.delivery_history_json)
            .bind(&columns.client_task_json)
            .bind(task.task.status.as_db_code())
            .bind(task.ended_reason.as_db_code())
            .bind(task.generation as i64)
            .bind(task.version as i64)
            .bind(&task.next_fire_at)
            .bind(task.policy.misfire_policy.as_db_code())
            .bind(task.policy.overlap_policy.as_db_code())
            .bind(task.policy.max_concurrent_runs as i16)
            .bind(task.policy.max_catch_up_runs as i16)
            .bind(task.policy.max_attempts as i16)
            .bind(task.policy.timeout_seconds as i32)
            .bind(task.policy.priority)
            .bind(task.source_version as i16)
            .bind(task.source.as_db_code())
            .bind(&task.created_at)
            .bind(&task.updated_at)
            .bind(&task.ended_at)
            .bind(&task.retention_until)
            .bind(task.tenant_id as i64)
            .bind(task.organization_id as i64)
            .bind(&task.automation_id)
            .bind(expected_version as i64)
            .fetch_optional(&mut **tx)
            .await
            .map_err(|error| store_error("update automation task", error))?;
        row.as_ref().map(row_to_task).transpose()
    }

    async fn insert_task_tx(
        tx: &mut Transaction<'_, Postgres>,
        id: u64,
        task: &AutomationTaskRecord,
    ) -> Result<AutomationTaskRecord, AutomationError> {
        let columns = task_columns(task)?;
        let query = format!("{INSERT_TASK_SQL}{TASK_COLUMNS}");
        let row = sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
            .bind(id as i64)
            .bind(&task.uuid)
            .bind(task.tenant_id as i64)
            .bind(task.organization_id as i64)
            .bind(&task.automation_id)
            .bind(&task.agent_id)
            .bind(task.owner_user_id as i64)
            .bind(columns.timing_kind)
            .bind(&columns.title)
            .bind(&columns.prompt)
            .bind(&columns.scheduled_at)
            .bind(columns.after_seconds)
            .bind(columns.every_seconds)
            .bind(&columns.local_time)
            .bind(&columns.timezone)
            .bind(&columns.weekdays_json)
            .bind(&columns.cron_expression)
            .bind(&columns.rrule)
            .bind(columns.target_kind)
            .bind(&columns.target_session_id)
            .bind(&columns.target_create_json)
            .bind(&columns.involved_session_ids_json)
            .bind(&columns.pending_delivery_json)
            .bind(&columns.last_delivery_json)
            .bind(&columns.delivery_history_json)
            .bind(&columns.client_task_json)
            .bind(task.task.status.as_db_code())
            .bind(task.ended_reason.as_db_code())
            .bind(task.generation as i64)
            .bind(task.version as i64)
            .bind(&task.next_fire_at)
            .bind(task.policy.misfire_policy.as_db_code())
            .bind(task.policy.overlap_policy.as_db_code())
            .bind(task.policy.max_concurrent_runs as i16)
            .bind(task.policy.max_catch_up_runs as i16)
            .bind(task.policy.max_attempts as i16)
            .bind(task.policy.timeout_seconds as i32)
            .bind(task.policy.priority)
            .bind(task.source_version as i16)
            .bind(task.source.as_db_code())
            .bind(&task.created_at)
            .bind(&task.updated_at)
            .bind(&task.ended_at)
            .bind(&task.retention_until)
            .fetch_optional(&mut **tx)
            .await
            .map_err(|error| store_error("insert automation task", error))?;
        row.as_ref()
            .map(row_to_task)
            .transpose()?
            .ok_or_else(|| AutomationError::conflict("automation task already exists"))
    }

    async fn insert_attempt_tx(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        attempt: &AutomationRunAttemptRecord,
    ) -> Result<AutomationRunAttemptRecord, AutomationError> {
        let query = format!("{INSERT_ATTEMPT_SQL}{ATTEMPT_COLUMNS}");
        let row = sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
            .bind(attempt.id as i64)
            .bind(&attempt.uuid)
            .bind(&attempt.attempt_id)
            .bind(attempt.tenant_id as i64)
            .bind(attempt.organization_id as i64)
            .bind(&attempt.run_id)
            .bind(attempt.attempt_no as i16)
            .bind(&attempt.worker_id)
            .bind(attempt.status.as_db_code())
            .bind(&attempt.lease_token_hash)
            .bind(attempt.fencing_token as i64)
            .bind(&attempt.failure_class)
            .bind(&attempt.error_code)
            .bind(&attempt.error_detail)
            .bind(&attempt.created_at)
            .bind(&attempt.updated_at)
            .bind(&attempt.started_at)
            .bind(&attempt.heartbeat_at)
            .bind(&attempt.finished_at)
            .bind(&attempt.retention_until)
            .fetch_one(&mut **tx)
            .await
            .map_err(|error| store_error("insert automation attempt", error))?;
        row_to_attempt(&row)
    }

    fn build_run(
        &self,
        id: u64,
        task: &AutomationTaskRecord,
        run_id: &str,
        trigger_kind: AutomationTriggerKind,
        scheduled_for: &str,
        idempotency_key: &str,
        prompt_snapshot: &str,
        now: &str,
        max_attempts: u16,
    ) -> AutomationRunRecord {
        AutomationRunRecord {
            id,
            uuid: sdkwork_utils_rust::uuid(),
            run_id: run_id.to_string(),
            tenant_id: task.tenant_id,
            organization_id: task.organization_id,
            automation_id: task.automation_id.clone(),
            agent_id: task.agent_id.clone(),
            owner_user_id: task.owner_user_id,
            trigger_kind,
            schedule_generation: task.generation,
            scheduled_for: scheduled_for.to_string(),
            status: AutomationRunStatus::Pending,
            idempotency_key: idempotency_key.to_string(),
            payload_hash: sdkwork_agents_automation::automation_payload_hash(
                &task.automation_id,
                task.generation,
                scheduled_for,
                prompt_snapshot,
            ),
            prompt_snapshot: prompt_snapshot.to_string(),
            target_session_id: None,
            delivery_message_id: None,
            attempt_count: 0,
            max_attempts,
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
        }
    }

    async fn insert_run_tx(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        run: &AutomationRunRecord,
    ) -> Result<Option<AutomationRunRecord>, AutomationError> {
        let query = format!("{INSERT_RUN_SQL}{RUN_COLUMNS}");
        let row = sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
            .bind(run.id as i64)
            .bind(&run.uuid)
            .bind(run.tenant_id as i64)
            .bind(run.organization_id as i64)
            .bind(&run.run_id)
            .bind(&run.automation_id)
            .bind(&run.agent_id)
            .bind(run.owner_user_id as i64)
            .bind(run.trigger_kind.as_db_code())
            .bind(run.schedule_generation as i64)
            .bind(&run.scheduled_for)
            .bind(run.status.as_db_code())
            .bind(&run.idempotency_key)
            .bind(&run.payload_hash)
            .bind(&run.prompt_snapshot)
            .bind(&run.target_session_id)
            .bind(&run.delivery_message_id)
            .bind(run.attempt_count as i16)
            .bind(run.max_attempts as i16)
            .bind(&run.available_at)
            .bind(&run.lease_owner)
            .bind(&run.lease_token_hash)
            .bind(&run.lease_expires_at)
            .bind(run.fencing_token as i64)
            .bind(&run.timeout_at)
            .bind(&run.failure_class)
            .bind(&run.error_code)
            .bind(&run.error_detail)
            .bind(run.version as i64)
            .bind(&run.created_at)
            .bind(&run.updated_at)
            .bind(&run.claimed_at)
            .bind(&run.started_at)
            .bind(&run.finished_at)
            .bind(&run.cancelled_at)
            .bind(&run.retention_until)
            .fetch_optional(&mut **tx)
            .await
            .map_err(|error| store_error("insert automation run", error))?;
        row.as_ref().map(row_to_run).transpose()
    }
}

impl AutomationStore for PostgresAgentAutomationStore {
    fn get_task(
        &self,
        tenant_id: u64,
        organization_id: u64,
        automation_id: &str,
    ) -> Result<Option<AutomationTaskRecord>, AutomationError> {
        let pool = self.pool.pool().clone();
        let automation_id = automation_id.to_string();
        self.pool.block_on(async move {
            Self::fetch_task(&pool, tenant_id, organization_id, &automation_id).await
        })
    }

    fn list_tasks(
        &self,
        query: &AutomationListQuery,
    ) -> Result<AutomationTaskPage, AutomationError> {
        let pool = self.pool.pool().clone();
        let query = query.clone();
        self.pool.block_on(async move {
            let mut items = Vec::new();
            let mut total = 0_i64;
            {
                let mut count_sql = String::from(
                    "SELECT COUNT(*)::bigint AS total FROM ai_agent_automation_task \
                     WHERE tenant_id = $1 AND organization_id = $2",
                );
                let status = query.status.map(ScheduleStatus::as_db_code);
                if query.agent_id.is_some() {
                    count_sql.push_str(" AND agent_id = $3");
                }
                if query.owner_user_id.is_some() {
                    count_sql.push_str(" AND owner_user_id = $4");
                }
                if status.is_some() {
                    count_sql.push_str(" AND status = $5");
                }
                let mut count_query = sqlx::query(sqlx::AssertSqlSafe(count_sql.as_str()))
                    .bind(query.tenant_id as i64)
                    .bind(query.organization_id as i64);
                if let Some(agent_id) = &query.agent_id {
                    count_query = count_query.bind(agent_id.clone());
                }
                if let Some(owner) = query.owner_user_id {
                    count_query = count_query.bind(owner as i64);
                }
                if let Some(status) = status {
                    count_query = count_query.bind(status);
                }
                let row = count_query
                    .fetch_one(&pool)
                    .await
                    .map_err(|error| store_error("count automation tasks", error))?;
                total = row
                    .try_get("total")
                    .map_err(|error| store_error("decode task count", error))?;
            }
            let mut select_sql = format!(
                "SELECT {TASK_COLUMNS} FROM ai_agent_automation_task \
                 WHERE tenant_id = $1 AND organization_id = $2"
            );
            let status = query.status.map(ScheduleStatus::as_db_code);
            if query.agent_id.is_some() {
                select_sql.push_str(" AND agent_id = $3");
            }
            if query.owner_user_id.is_some() {
                select_sql.push_str(" AND owner_user_id = $4");
            }
            if status.is_some() {
                select_sql.push_str(" AND status = $5");
            }
            select_sql.push_str(" ORDER BY updated_at DESC, id DESC LIMIT $6 OFFSET $7");
            let mut select_query = sqlx::query(sqlx::AssertSqlSafe(select_sql.as_str()))
                .bind(query.tenant_id as i64)
                .bind(query.organization_id as i64);
            if let Some(agent_id) = &query.agent_id {
                select_query = select_query.bind(agent_id.clone());
            }
            if let Some(owner) = query.owner_user_id {
                select_query = select_query.bind(owner as i64);
            }
            if let Some(status) = status {
                select_query = select_query.bind(status);
            }
            let rows = select_query
                .bind(query.limit as i64)
                .bind(query.offset as i64)
                .fetch_all(&pool)
                .await
                .map_err(|error| store_error("list automation tasks", error))?;
            for row in &rows {
                items.push(row_to_task(row)?);
            }
            Ok(AutomationTaskPage {
                items,
                total: u64::try_from(total).unwrap_or(0),
            })
        })
    }

    fn insert_task(
        &self,
        task: AutomationTaskRecord,
    ) -> Result<AutomationTaskRecord, AutomationError> {
        task.validate()?;
        let id = self.next_id()?;
        let pool = self.pool.pool().clone();
        let mut task = task;
        task.id = id;
        self.pool.block_on(async move {
            let mut tx = pool
                .begin()
                .await
                .map_err(|error| store_error("begin automation insert", error))?;
            let created = PostgresAgentAutomationStore::insert_task_tx(&mut tx, id, &task).await?;
            tx.commit()
                .await
                .map_err(|error| store_error("commit automation insert", error))?;
            Ok(created)
        })
    }

    fn update_task(
        &self,
        task: AutomationTaskRecord,
        expected_version: u64,
    ) -> Result<AutomationTaskRecord, AutomationError> {
        task.validate()?;
        let pool = self.pool.pool().clone();
        self.pool.block_on(async move {
            let mut tx = pool
                .begin()
                .await
                .map_err(|error| store_error("begin automation update", error))?;
            let updated = PostgresAgentAutomationStore::update_task_tx(&mut tx, &task, expected_version).await?;
            tx.commit()
                .await
                .map_err(|error| store_error("commit automation update", error))?;
            updated.ok_or_else(|| AutomationError::conflict("automation task version mismatch"))
        })
    }

    fn delete_task(
        &self,
        tenant_id: u64,
        organization_id: u64,
        automation_id: &str,
        expected_version: Option<u64>,
    ) -> Result<AutomationTaskRecord, AutomationError> {
        let pool = self.pool.pool().clone();
        let automation_id = automation_id.to_string();
        self.pool.block_on(async move {
            let mut tx = pool
                .begin()
                .await
                .map_err(|error| store_error("begin automation delete", error))?;
            let existing = PostgresAgentAutomationStore::fetch_task(
                &mut *tx,
                tenant_id,
                organization_id,
                &automation_id,
            )
            .await?
            .ok_or_else(|| AutomationError::not_found("automation task was not found"))?;
            if expected_version.is_some_and(|version| version != existing.version) {
                return Err(AutomationError::conflict("automation task version mismatch"));
            }
            let query = format!(
                "DELETE FROM ai_agent_automation_task \
                 WHERE tenant_id = $1 AND organization_id = $2 AND automation_id = $3 \
                 AND version = $4 RETURNING {TASK_COLUMNS}"
            );
            let row = sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
                .bind(tenant_id as i64)
                .bind(organization_id as i64)
                .bind(&automation_id)
                .bind(existing.version as i64)
                .fetch_optional(&mut *tx)
                .await
                .map_err(|error| store_error("delete automation task", error))?;
            let deleted = row
                .as_ref()
                .map(row_to_task)
                .transpose()?
                .ok_or_else(|| AutomationError::conflict("automation task version mismatch"))?;
            tx.commit()
                .await
                .map_err(|error| store_error("commit automation delete", error))?;
            Ok(deleted)
        })
    }

    fn materialize_due(
        &self,
        request: &MaterializeAutomationRequest,
    ) -> Result<Vec<AutomationRunRecord>, AutomationError> {
        let pool = self.pool.pool().clone();
        let now = request.now.clone();
        let limit = request.limit;
        let store = PostgresAgentAutomationStoreRef {
            id_generator: &self.id_generator,
        };
        self.pool.block_on(async move {
            let mut tx = pool
                .begin()
                .await
                .map_err(|error| store_error("begin automation materialize", error))?;
            let query = format!(
                "SELECT {TASK_COLUMNS} FROM ai_agent_automation_task \
                 WHERE status = 0 AND next_fire_at IS NOT NULL AND next_fire_at <= $1::timestamptz \
                 ORDER BY next_fire_at ASC, priority DESC, id ASC LIMIT $2 FOR UPDATE SKIP LOCKED"
            );
            let rows = sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
                .bind(&now)
                .bind(limit as i64)
                .fetch_all(&mut *tx)
                .await
                .map_err(|error| store_error("select due automation tasks", error))?;
            let mut created = Vec::new();
            for row in &rows {
                let current = row_to_task(row)?;
                let query = "SELECT COUNT(*)::bigint AS active FROM ai_agent_automation_run \
                             WHERE tenant_id = $1 AND organization_id = $2 AND automation_id = $3 \
                             AND status IN (0, 1, 2, 6)";
                let active_row = sqlx::query(query)
                    .bind(current.tenant_id as i64)
                    .bind(current.organization_id as i64)
                    .bind(&current.automation_id)
                    .fetch_one(&mut *tx)
                    .await
                    .map_err(|error| store_error("count active automation runs", error))?;
                let active: i64 = active_row
                    .try_get("active")
                    .map_err(|error| store_error("decode active run count", error))?;
                let overlap_blocked = match current.policy.overlap_policy {
                    OverlapPolicy::Skip => active >= 1,
                    OverlapPolicy::Queue => {
                        active >= i64::from(current.policy.max_concurrent_runs)
                    }
                };
                let remaining = limit.saturating_sub(created.len());
                let plan = sdkwork_agents_automation::plan_materialization(
                    &current,
                    &now,
                    remaining,
                    overlap_blocked,
                )?;
                let mut updated = current.clone();
                let emitted = !plan.occurrences.is_empty();
                if let Some(next_record) = plan.next_record.clone() {
                    updated.task.record = next_record;
                    if updated.task.status == ScheduleStatus::Active {
                        updated.next_fire_at =
                            Some(updated.task.record.scheduled_at().to_string());
                    }
                } else if emitted {
                    updated.next_fire_at = None;
                } else {
                    updated.next_fire_at = None;
                    updated.task.status = plan.status;
                    updated.ended_reason = plan.ended_reason;
                    updated.ended_at = plan.ended_at.clone();
                    if updated.task.status == ScheduleStatus::Ended && updated.ended_at.is_none() {
                        updated.ended_at = Some(now.clone());
                    }
                }
                updated.updated_at = now.clone();
                updated.version = current.version.saturating_add(1);
                updated.validate()?;
                for occurrence in &plan.occurrences {
                    let run_id = format!("arun_{}", sdkwork_utils_rust::uuid());
                    let idempotency_key = format!(
                        "automation:{}:{}:{}",
                        current.automation_id, current.generation, occurrence
                    );
                    let next_id = store.next_id()?;
                    let run = AutomationRunRecord {
                        id: next_id,
                        uuid: sdkwork_utils_rust::uuid(),
                        run_id,
                        tenant_id: current.tenant_id,
                        organization_id: current.organization_id,
                        automation_id: current.automation_id.clone(),
                        agent_id: current.agent_id.clone(),
                        owner_user_id: current.owner_user_id,
                        trigger_kind: AutomationTriggerKind::Scheduled,
                        schedule_generation: current.generation,
                        scheduled_for: occurrence.clone(),
                        status: AutomationRunStatus::Pending,
                        idempotency_key,
                        payload_hash: sdkwork_agents_automation::automation_payload_hash(
                            &current.automation_id,
                            current.generation,
                            occurrence,
                            current.task.record.prompt(),
                        ),
                        prompt_snapshot: current.task.record.prompt().to_string(),
                        target_session_id: None,
                        delivery_message_id: None,
                        attempt_count: 0,
                        max_attempts: current.policy.max_attempts,
                        available_at: now.clone(),
                        lease_owner: None,
                        lease_token_hash: None,
                        lease_expires_at: None,
                        fencing_token: 0,
                        timeout_at: None,
                        failure_class: None,
                        error_code: None,
                        error_detail: None,
                        version: 0,
                        created_at: now.clone(),
                        updated_at: now.clone(),
                        claimed_at: None,
                        started_at: None,
                        finished_at: None,
                        cancelled_at: None,
                        retention_until: None,
                    };
                    let query = "INSERT INTO ai_agent_automation_run (\
                        id, uuid, tenant_id, organization_id, run_id, automation_id, agent_id, owner_user_id, \
                        trigger_kind, schedule_generation, scheduled_for, status, idempotency_key, payload_hash, \
                        prompt_snapshot, attempt_count, max_attempts, available_at, fencing_token, version, \
                        created_at, updated_at) \
                        VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11::timestamptz,$12,$13,$14,$15,$16,$17,\
                        $18::timestamptz,0,0,$19::timestamptz,$20::timestamptz) \
                        ON CONFLICT DO NOTHING RETURNING id";
                    let inserted = sqlx::query(query)
                        .bind(run.id as i64)
                        .bind(&run.uuid)
                        .bind(run.tenant_id as i64)
                        .bind(run.organization_id as i64)
                        .bind(&run.run_id)
                        .bind(&run.automation_id)
                        .bind(&run.agent_id)
                        .bind(run.owner_user_id as i64)
                        .bind(run.trigger_kind.as_db_code())
                        .bind(run.schedule_generation as i64)
                        .bind(&run.scheduled_for)
                        .bind(run.status.as_db_code())
                        .bind(&run.idempotency_key)
                        .bind(&run.payload_hash)
                        .bind(&run.prompt_snapshot)
                        .bind(run.attempt_count as i16)
                        .bind(run.max_attempts as i16)
                        .bind(&run.available_at)
                        .bind(&run.created_at)
                        .bind(&run.updated_at)
                        .fetch_optional(&mut *tx)
                        .await
                        .map_err(|error| store_error("insert scheduled automation run", error))?;
                    if inserted.is_some() {
                        created.push(run);
                    }
                }
                let updated_row = PostgresAgentAutomationStore::update_task_tx(
                    &mut tx,
                    &updated,
                    current.version,
                )
                .await?;
                if updated_row.is_none() {
                    return Err(AutomationError::conflict(
                        "automation task changed during materialization",
                    ));
                }
            }
            tx.commit()
                .await
                .map_err(|error| store_error("commit automation materialize", error))?;
            Ok(created)
        })
    }

    fn claim_runs(
        &self,
        request: &ClaimAutomationRunsRequest,
    ) -> Result<Vec<AutomationRunClaim>, AutomationError> {
        let pool = self.pool.pool().clone();
        let request = request.clone();
        let store = AutomationClaimContext {
            id_generator: &self.id_generator,
        };
        self.pool.block_on(async move {
            let mut tx = pool
                .begin()
                .await
                .map_err(|error| store_error("begin automation claim", error))?;
            let query = format!(
                "SELECT {RUN_COLUMNS} FROM ai_agent_automation_run \
                 WHERE status = 0 AND available_at <= $1::timestamptz \
                 ORDER BY available_at ASC, scheduled_for ASC, id ASC LIMIT $2 FOR UPDATE SKIP LOCKED"
            );
            let rows = sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
                .bind(&request.now)
                .bind(request.limit as i64)
                .fetch_all(&mut *tx)
                .await
                .map_err(|error| store_error("select claimable automation runs", error))?;
            let mut claims = Vec::new();
            for row in &rows {
                let current = row_to_run(row)?;
                let Some(mut task) = PostgresAgentAutomationStore::fetch_task(
                    &mut *tx,
                    current.tenant_id,
                    current.organization_id,
                    &current.automation_id,
                )
                .await?
                else {
                    continue;
                };
                let target_session_id = match &task.task.target {
                    ScheduleStoredTarget::Session { session_id }
                    | ScheduleStoredTarget::NewOnce { session_id, .. } => session_id.clone(),
                    ScheduleStoredTarget::New { .. } => {
                        match task.task.pending_delivery.as_ref() {
                            Some(pending) => pending.target_session_id.clone(),
                            None => {
                                let session_id = format!("session-auto-{}", sdkwork_utils_rust::uuid());
                                task.task.pending_delivery =
                                    Some(sdkwork_agents_automation::client::PendingDelivery {
                                        target_session_id: session_id.clone(),
                                    });
                                task.updated_at = request.now.clone();
                                task.version = task.version.saturating_add(1);
                                if PostgresAgentAutomationStore::update_task_tx(
                                    &mut tx,
                                    &task,
                                    task.version.saturating_sub(1),
                                )
                                .await?
                                .is_none()
                                {
                                    return Err(AutomationError::conflict(
                                        "automation task changed while resolving target session",
                                    ));
                                }
                                session_id
                            }
                        }
                    }
                };
                let token = format!("lease_{}", sdkwork_utils_rust::uuid());
                let token_hash = sdkwork_utils_rust::sha256_hash(token.as_bytes());
                let expires_at = chrono::DateTime::parse_from_rfc3339(&request.now)
                    .map_err(|_| AutomationError::validation("now must be RFC 3339"))?
                    .with_timezone(&chrono::Utc)
                    .checked_add_signed(chrono::Duration::seconds(i64::from(request.lease_seconds)))
                    .ok_or_else(|| AutomationError::validation("lease expiry overflow"))?;
                let expires_text = sdkwork_agents_automation::format_instant(expires_at);
                let fencing = current.fencing_token.saturating_add(1);
                let attempt_no = current.attempt_count.saturating_add(1);
                let attempt_id = format!("aatt_{}", sdkwork_utils_rust::uuid());
                let attempt_id_value = store.next_id()?;
                let attempt = AutomationRunAttemptRecord {
                    id: attempt_id_value,
                    uuid: sdkwork_utils_rust::uuid(),
                    attempt_id: attempt_id.clone(),
                    tenant_id: current.tenant_id,
                    organization_id: current.organization_id,
                    run_id: current.run_id.clone(),
                    attempt_no,
                    worker_id: request.worker_id.clone(),
                    status: AutomationRunAttemptStatus::Claimed,
                    lease_token_hash: token_hash.clone(),
                    fencing_token: fencing,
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
                store.insert_attempt(&mut tx, &attempt).await?;
                let update_run = "UPDATE ai_agent_automation_run SET \
                    status=$1, lease_owner=$2, lease_token_hash=$3, lease_expires_at=$4::timestamptz, \
                    fencing_token=$5, attempt_count=$6, max_attempts=$7, claimed_at=$8::timestamptz, \
                    target_session_id=$9, updated_at=$10::timestamptz, version=version+1 \
                    WHERE tenant_id=$11 AND organization_id=$12 AND run_id=$13 RETURNING id";
                sqlx::query(update_run)
                    .bind(AutomationRunStatus::Claimed.as_db_code())
                    .bind(&request.worker_id)
                    .bind(&token_hash)
                    .bind(&expires_text)
                    .bind(fencing as i64)
                    .bind(attempt_no as i16)
                    .bind(task.policy.max_attempts as i16)
                    .bind(&request.now)
                    .bind(&target_session_id)
                    .bind(&request.now)
                    .bind(current.tenant_id as i64)
                    .bind(current.organization_id as i64)
                    .bind(&current.run_id)
                    .fetch_one(&mut *tx)
                    .await
                    .map_err(|error| store_error("claim automation run", error))?;
                let updated_run = PostgresAgentAutomationStore::fetch_run(
                    &mut *tx,
                    current.tenant_id,
                    current.organization_id,
                    &current.run_id,
                )
                .await?
                .ok_or_else(|| AutomationError::store("claimed run disappeared"))?;
                claims.push(AutomationRunClaim {
                    run: updated_run,
                    attempt,
                    lease: AutomationRunLease {
                        tenant_id: current.tenant_id,
                        organization_id: current.organization_id,
                        run_id: current.run_id,
                        attempt_id,
                        worker_id: request.worker_id.clone(),
                        lease_token: token,
                        fencing_token: fencing,
                    },
                });
            }
            tx.commit()
                .await
                .map_err(|error| store_error("commit automation claim", error))?;
            Ok(claims)
        })
    }

    fn get_run(
        &self,
        tenant_id: u64,
        organization_id: u64,
        run_id: &str,
    ) -> Result<Option<AutomationRunRecord>, AutomationError> {
        let pool = self.pool.pool().clone();
        let run_id = run_id.to_string();
        self.pool.block_on(async move {
            PostgresAgentAutomationStore::fetch_run(&pool, tenant_id, organization_id, &run_id).await
        })
    }

    fn list_runs(
        &self,
        tenant_id: u64,
        organization_id: u64,
        automation_id: &str,
        limit: usize,
    ) -> Result<Vec<AutomationRunRecord>, AutomationError> {
        let pool = self.pool.pool().clone();
        let automation_id = automation_id.to_string();
        self.pool.block_on(async move {
            let query = format!(
                "SELECT {RUN_COLUMNS} FROM ai_agent_automation_run \
                 WHERE tenant_id=$1 AND organization_id=$2 AND automation_id=$3 \
                 ORDER BY scheduled_for DESC, id DESC LIMIT $4"
            );
            let rows = sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
                .bind(tenant_id as i64)
                .bind(organization_id as i64)
                .bind(&automation_id)
                .bind(limit as i64)
                .fetch_all(&pool)
                .await
                .map_err(|error| store_error("list automation runs", error))?;
            rows.iter().map(row_to_run).collect()
        })
    }

    fn create_manual_run(
        &self,
        task: &AutomationTaskRecord,
        run_id: &str,
        idempotency_key: &str,
        requested_at: &str,
    ) -> Result<AutomationRunRecord, AutomationError> {
        let pool = self.pool.pool().clone();
        let task = task.clone();
        let run_id = run_id.to_string();
        let idempotency_key = idempotency_key.to_string();
        let requested_at = requested_at.to_string();
        let store = AutomationClaimContext {
            id_generator: &self.id_generator,
        };
        self.pool.block_on(async move {
            let mut tx = pool
                .begin()
                .await
                .map_err(|error| store_error("begin manual automation run", error))?;
            let existing_query = format!(
                "SELECT {RUN_COLUMNS} FROM ai_agent_automation_run \
                 WHERE tenant_id=$1 AND organization_id=$2 AND owner_user_id=$3 AND idempotency_key=$4"
            );
            let existing = sqlx::query(sqlx::AssertSqlSafe(existing_query.as_str()))
                .bind(task.tenant_id as i64)
                .bind(task.organization_id as i64)
                .bind(task.owner_user_id as i64)
                .bind(&idempotency_key)
                .fetch_optional(&mut *tx)
                .await
                .map_err(|error| store_error("lookup manual automation run", error))?;
            if let Some(row) = existing {
                let run = row_to_run(&row)?;
                tx.commit()
                    .await
                    .map_err(|error| store_error("commit manual automation run", error))?;
                return Ok(run);
            }
            let id = store.next_id()?;
            let run = store.build_run(
                id,
                &task,
                &run_id,
                AutomationTriggerKind::Manual,
                &requested_at,
                &idempotency_key,
                task.task.record.prompt(),
                &requested_at,
                task.policy.max_attempts,
            );
            let query = format!("{INSERT_RUN_SQL}{RUN_COLUMNS}");
            let row = sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
                .bind(run.id as i64)
                .bind(&run.uuid)
                .bind(run.tenant_id as i64)
                .bind(run.organization_id as i64)
                .bind(&run.run_id)
                .bind(&run.automation_id)
                .bind(&run.agent_id)
                .bind(run.owner_user_id as i64)
                .bind(run.trigger_kind.as_db_code())
                .bind(run.schedule_generation as i64)
                .bind(&run.scheduled_for)
                .bind(run.status.as_db_code())
                .bind(&run.idempotency_key)
                .bind(&run.payload_hash)
                .bind(&run.prompt_snapshot)
                .bind(&run.target_session_id)
                .bind(&run.delivery_message_id)
                .bind(run.attempt_count as i16)
                .bind(run.max_attempts as i16)
                .bind(&run.available_at)
                .bind(&run.lease_owner)
                .bind(&run.lease_token_hash)
                .bind(&run.lease_expires_at)
                .bind(run.fencing_token as i64)
                .bind(&run.timeout_at)
                .bind(&run.failure_class)
                .bind(&run.error_code)
                .bind(&run.error_detail)
                .bind(run.version as i64)
                .bind(&run.created_at)
                .bind(&run.updated_at)
                .bind(&run.claimed_at)
                .bind(&run.started_at)
                .bind(&run.finished_at)
                .bind(&run.cancelled_at)
                .bind(&run.retention_until)
                .fetch_one(&mut *tx)
                .await
                .map_err(|error| store_error("insert manual automation run", error))?;
            let run = row_to_run(&row)?;
            tx.commit()
                .await
                .map_err(|error| store_error("commit manual automation run", error))?;
            Ok(run)
        })
    }

    fn mark_run_running(
        &self,
        lease: &AutomationRunLease,
        started_at: &str,
    ) -> Result<AutomationRunRecord, AutomationError> {
        let pool = self.pool.pool().clone();
        let lease = lease.clone();
        let started_at = started_at.to_string();
        self.pool.block_on(async move {
            let mut tx = pool
                .begin()
                .await
                .map_err(|error| store_error("begin automation run start", error))?;
            let current = PostgresAgentAutomationStore::fetch_run(
                &mut *tx,
                lease.tenant_id,
                lease.organization_id,
                &lease.run_id,
            )
            .await?
            .ok_or_else(|| AutomationError::not_found("automation run was not found"))?;
            verify_lease(&current, &lease, &started_at)?;
            if current.status != AutomationRunStatus::Claimed {
                return Err(AutomationError::conflict(
                    "automation run is not in a claimable running transition",
                ));
            }
            let query = format!(
                "UPDATE ai_agent_automation_run SET status=$1, started_at=$2::timestamptz, \
                 updated_at=$3::timestamptz, version=version+1 \
                 WHERE tenant_id=$4 AND organization_id=$5 AND run_id=$6 RETURNING {RUN_COLUMNS}"
            );
            let row = sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
                .bind(AutomationRunStatus::Running.as_db_code())
                .bind(&started_at)
                .bind(&started_at)
                .bind(lease.tenant_id as i64)
                .bind(lease.organization_id as i64)
                .bind(&lease.run_id)
                .fetch_one(&mut *tx)
                .await
                .map_err(|error| store_error("mark automation run running", error))?;
            update_attempt_tx(&mut tx, &lease, AutomationRunAttemptStatus::Running, &started_at, None).await?;
            let run = row_to_run(&row)?;
            tx.commit()
                .await
                .map_err(|error| store_error("commit automation run start", error))?;
            Ok(run)
        })
    }

    fn complete_run(
        &self,
        lease: &AutomationRunLease,
        delivered: &AutomationRunDelivered,
        completed_at: &str,
    ) -> Result<AutomationRunRecord, AutomationError> {
        let pool = self.pool.pool().clone();
        let lease = lease.clone();
        let delivered = delivered.clone();
        let completed_at = completed_at.to_string();
        self.pool.block_on(async move {
            let mut tx = pool
                .begin()
                .await
                .map_err(|error| store_error("begin automation run complete", error))?;
            let current = PostgresAgentAutomationStore::fetch_run(
                &mut *tx,
                lease.tenant_id,
                lease.organization_id,
                &lease.run_id,
            )
            .await?
            .ok_or_else(|| AutomationError::not_found("automation run was not found"))?;
            verify_lease(&current, &lease, &completed_at)?;
            if !matches!(
                current.status,
                AutomationRunStatus::Claimed | AutomationRunStatus::Running
            ) {
                return Err(AutomationError::conflict(
                    "automation run is not in an active lease state",
                ));
            }
            let mut task = PostgresAgentAutomationStore::fetch_task(
                &mut *tx,
                current.tenant_id,
                current.organization_id,
                &current.automation_id,
            )
            .await?
            .ok_or_else(|| AutomationError::not_found("automation task was not found"))?;
            let receipt = sdkwork_agents_automation::ScheduleDeliveryRecord {
                scheduled_at: delivered.scheduled_at.clone(),
                delivered_at: delivered.delivered_at.clone(),
                message_id: delivered.message_id.clone(),
                target_session_id: Some(delivered.target_session_id.clone()),
                prompt: Some(current.prompt_snapshot.clone()),
            };
            task.task
                .append_delivery(receipt, None, Some(completed_at.clone()))?;
            if let ScheduleStoredTarget::NewOnce { session_id, .. } = &task.task.target {
                if *session_id == delivered.target_session_id {
                    task.task.target = ScheduleStoredTarget::Session {
                        session_id: session_id.clone(),
                    };
                }
            }
            if task.next_fire_at.is_none() && task.task.status == ScheduleStatus::Active {
                task.task.status = ScheduleStatus::Ended;
                task.ended_reason = EndedReason::Completed;
                task.ended_at = Some(completed_at.clone());
            }
            task.updated_at = completed_at.clone();
            task.version = task.version.saturating_add(1);
            task.validate()?;
            if PostgresAgentAutomationStore::update_task_tx(&mut tx, &task, task.version - 1)
                .await?
                .is_none()
            {
                return Err(AutomationError::conflict(
                    "automation task changed during run completion",
                ));
            }
            let query = format!(
                "UPDATE ai_agent_automation_run SET status=$1, target_session_id=$2, \
                 delivery_message_id=$3, finished_at=$4::timestamptz, updated_at=$5::timestamptz, \
                 lease_owner=NULL, lease_token_hash=NULL, lease_expires_at=NULL, \
                 version=version+1 WHERE tenant_id=$6 AND organization_id=$7 AND run_id=$8 \
                 RETURNING {RUN_COLUMNS}"
            );
            let row = sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
                .bind(AutomationRunStatus::Succeeded.as_db_code())
                .bind(&delivered.target_session_id)
                .bind(&delivered.message_id)
                .bind(&completed_at)
                .bind(&completed_at)
                .bind(lease.tenant_id as i64)
                .bind(lease.organization_id as i64)
                .bind(&lease.run_id)
                .fetch_one(&mut *tx)
                .await
                .map_err(|error| store_error("complete automation run", error))?;
            update_attempt_tx(
                &mut tx,
                &lease,
                AutomationRunAttemptStatus::Succeeded,
                &completed_at,
                None,
            )
            .await?;
            let run = row_to_run(&row)?;
            tx.commit()
                .await
                .map_err(|error| store_error("commit automation run completion", error))?;
            Ok(run)
        })
    }

    fn fail_run(
        &self,
        request: &FailAutomationRunRequest,
    ) -> Result<AutomationRunRecord, AutomationError> {
        let pool = self.pool.pool().clone();
        let request = request.clone();
        self.pool.block_on(async move {
            let mut tx = pool
                .begin()
                .await
                .map_err(|error| store_error("begin automation run failure", error))?;
            let lease = &request.lease;
            let current = PostgresAgentAutomationStore::fetch_run(
                &mut *tx,
                lease.tenant_id,
                lease.organization_id,
                &lease.run_id,
            )
            .await?
            .ok_or_else(|| AutomationError::not_found("automation run was not found"))?;
            verify_lease(&current, lease, &request.failed_at)?;
            let exhausted = current.attempt_count >= current.max_attempts;
            let retry_allowed = matches!(request.disposition, RunFailureDisposition::Retry)
                && !exhausted
                && request.retry_at.is_some();
            let (status, finished_at, available_at) = if retry_allowed {
                (
                    AutomationRunStatus::Pending,
                    None,
                    request.retry_at.clone().unwrap_or_else(|| request.failed_at.clone()),
                )
            } else if request.disposition == RunFailureDisposition::Reconcile {
                (AutomationRunStatus::Reconciling, None, request.failed_at.clone())
            } else if exhausted && request.disposition == RunFailureDisposition::Retry {
                (AutomationRunStatus::DeadLetter, Some(request.failed_at.clone()), request.failed_at.clone())
            } else {
                (AutomationRunStatus::Failed, Some(request.failed_at.clone()), request.failed_at.clone())
            };
            let query = format!(
                "UPDATE ai_agent_automation_run SET status=$1, available_at=$2::timestamptz, \
                 finished_at=$3::timestamptz, lease_owner=NULL, lease_token_hash=NULL, \
                 lease_expires_at=NULL, failure_class=$4, error_code=$5, updated_at=$6::timestamptz, \
                 version=version+1 WHERE tenant_id=$7 AND organization_id=$8 AND run_id=$9 \
                 RETURNING {RUN_COLUMNS}"
            );
            let row = sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
                .bind(status.as_db_code())
                .bind(&available_at)
                .bind(&finished_at)
                .bind(&request.failure_class)
                .bind(&request.error_code)
                .bind(&request.failed_at)
                .bind(lease.tenant_id as i64)
                .bind(lease.organization_id as i64)
                .bind(&lease.run_id)
                .fetch_one(&mut *tx)
                .await
                .map_err(|error| store_error("fail automation run", error))?;
            update_attempt_tx(
                &mut tx,
                lease,
                AutomationRunAttemptStatus::Failed,
                &request.failed_at,
                Some((request.failure_class.clone(), request.error_code.clone())),
            )
            .await?;
            let run = row_to_run(&row)?;
            tx.commit()
                .await
                .map_err(|error| store_error("commit automation run failure", error))?;
            Ok(run)
        })
    }

    fn recover_expired_leases(
        &self,
        now: &str,
        limit: usize,
    ) -> Result<u64, AutomationError> {
        let pool = self.pool.pool().clone();
        let now = now.to_string();
        self.pool.block_on(async move {
            let mut tx = pool
                .begin()
                .await
                .map_err(|error| store_error("begin automation lease recovery", error))?;
            let query = format!(
                "SELECT {RUN_COLUMNS} FROM ai_agent_automation_run \
                 WHERE status IN (1, 2) AND lease_expires_at IS NOT NULL \
                 AND lease_expires_at < $1::timestamptz \
                 ORDER BY lease_expires_at ASC, id ASC LIMIT $2 FOR UPDATE SKIP LOCKED"
            );
            let rows = sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
                .bind(&now)
                .bind(limit as i64)
                .fetch_all(&mut *tx)
                .await
                .map_err(|error| store_error("select expired automation leases", error))?;
            let mut recovered = 0_u64;
            for row in &rows {
                let current = row_to_run(row)?;
                let exhausted = current.attempt_count >= current.max_attempts;
                let status = if exhausted {
                    AutomationRunStatus::DeadLetter
                } else {
                    AutomationRunStatus::Pending
                };
                let finished = exhausted.then(|| now.clone());
                sqlx::query(
                    "UPDATE ai_agent_automation_run SET status=$1, available_at=$2::timestamptz, \
                     finished_at=$3::timestamptz, lease_owner=NULL, lease_token_hash=NULL, \
                     lease_expires_at=NULL, failure_class='lease_expired', error_code='lease_expired', \
                     updated_at=$4::timestamptz, version=version+1 \
                     WHERE tenant_id=$5 AND organization_id=$6 AND run_id=$7",
                )
                .bind(status.as_db_code())
                .bind(&now)
                .bind(&finished)
                .bind(&now)
                .bind(current.tenant_id as i64)
                .bind(current.organization_id as i64)
                .bind(&current.run_id)
                .execute(&mut *tx)
                .await
                .map_err(|error| store_error("recover expired automation run", error))?;
                sqlx::query(
                    "UPDATE ai_agent_automation_run_attempt SET status=$1, finished_at=$2::timestamptz, \
                     updated_at=$3::timestamptz, failure_class='lease_expired', error_code='lease_expired' \
                     WHERE tenant_id=$4 AND organization_id=$5 AND run_id=$6 AND status IN (0, 1)",
                )
                .bind(AutomationRunAttemptStatus::LeaseExpired.as_db_code())
                .bind(&now)
                .bind(&now)
                .bind(current.tenant_id as i64)
                .bind(current.organization_id as i64)
                .bind(&current.run_id)
                .execute(&mut *tx)
                .await
                .map_err(|error| store_error("recover expired automation attempt", error))?;
                recovered += 1;
            }
            tx.commit()
                .await
                .map_err(|error| store_error("commit automation lease recovery", error))?;
            Ok(recovered)
        })
    }
}

struct PostgresAgentAutomationStoreRef<'a> {
    id_generator: &'a AgentBusinessIdGenerator,
}

impl PostgresAgentAutomationStoreRef<'_> {
    fn next_id(&self) -> Result<u64, AutomationError> {
        self.id_generator.next_id().map_err(map_kernel)
    }
}

struct AutomationClaimContext<'a> {
    id_generator: &'a AgentBusinessIdGenerator,
}

impl AutomationClaimContext<'_> {
    fn next_id(&self) -> Result<u64, AutomationError> {
        self.id_generator.next_id().map_err(map_kernel)
    }

    fn build_run(
        &self,
        id: u64,
        task: &AutomationTaskRecord,
        run_id: &str,
        trigger_kind: AutomationTriggerKind,
        scheduled_for: &str,
        idempotency_key: &str,
        prompt_snapshot: &str,
        now: &str,
        max_attempts: u16,
    ) -> AutomationRunRecord {
        AutomationRunRecord {
            id,
            uuid: sdkwork_utils_rust::uuid(),
            run_id: run_id.to_string(),
            tenant_id: task.tenant_id,
            organization_id: task.organization_id,
            automation_id: task.automation_id.clone(),
            agent_id: task.agent_id.clone(),
            owner_user_id: task.owner_user_id,
            trigger_kind,
            schedule_generation: task.generation,
            scheduled_for: scheduled_for.to_string(),
            status: AutomationRunStatus::Pending,
            idempotency_key: idempotency_key.to_string(),
            payload_hash: sdkwork_agents_automation::automation_payload_hash(
                &task.automation_id,
                task.generation,
                scheduled_for,
                prompt_snapshot,
            ),
            prompt_snapshot: prompt_snapshot.to_string(),
            target_session_id: None,
            delivery_message_id: None,
            attempt_count: 0,
            max_attempts,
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
        }
    }

    async fn insert_attempt(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        attempt: &AutomationRunAttemptRecord,
    ) -> Result<(), AutomationError> {
        let query = format!("{INSERT_ATTEMPT_SQL}{ATTEMPT_COLUMNS}");
        sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
            .bind(attempt.id as i64)
            .bind(&attempt.uuid)
            .bind(&attempt.attempt_id)
            .bind(attempt.tenant_id as i64)
            .bind(attempt.organization_id as i64)
            .bind(&attempt.run_id)
            .bind(attempt.attempt_no as i16)
            .bind(&attempt.worker_id)
            .bind(attempt.status.as_db_code())
            .bind(&attempt.lease_token_hash)
            .bind(attempt.fencing_token as i64)
            .bind(&attempt.failure_class)
            .bind(&attempt.error_code)
            .bind(&attempt.error_detail)
            .bind(&attempt.created_at)
            .bind(&attempt.updated_at)
            .bind(&attempt.started_at)
            .bind(&attempt.heartbeat_at)
            .bind(&attempt.finished_at)
            .bind(&attempt.retention_until)
            .execute(&mut **tx)
            .await
            .map_err(|error| store_error("insert automation attempt", error))?;
        Ok(())
    }
}

fn verify_lease(
    run: &AutomationRunRecord,
    lease: &AutomationRunLease,
    now: &str,
) -> Result<(), AutomationError> {
    if run.status != AutomationRunStatus::Claimed && run.status != AutomationRunStatus::Running {
        return Err(AutomationError::conflict(
            "automation run is not in a leasable state",
        ));
    }
    if run.lease_owner.as_deref() != Some(lease.worker_id.as_str())
        || run.fencing_token != lease.fencing_token
        || run.lease_token_hash.as_deref()
            != Some(sdkwork_utils_rust::sha256_hash(lease.lease_token.as_bytes()).as_str())
    {
        return Err(AutomationError::conflict(
            "automation run lease is stale or fenced",
        ));
    }
    if let Some(expires) = &run.lease_expires_at {
        if expires.as_str() <= now {
            return Err(AutomationError::conflict("automation run lease expired"));
        }
    }
    Ok(())
}

async fn update_attempt_tx(
    tx: &mut Transaction<'_, Postgres>,
    lease: &AutomationRunLease,
    status: AutomationRunAttemptStatus,
    at: &str,
    error: Option<(String, String)>,
) -> Result<(), AutomationError> {
    let finished_at = matches!(
        status,
        AutomationRunAttemptStatus::Succeeded
            | AutomationRunAttemptStatus::Failed
            | AutomationRunAttemptStatus::LeaseExpired
            | AutomationRunAttemptStatus::Cancelled
    )
    .then(|| at.to_string());
    let started_at = (status == AutomationRunAttemptStatus::Running).then(|| at.to_string());
    let heartbeat_at = (status == AutomationRunAttemptStatus::Running).then(|| at.to_string());
    sqlx::query(
        "UPDATE ai_agent_automation_run_attempt SET status=$1, updated_at=$2::timestamptz, \
         started_at=COALESCE($3::timestamptz, started_at), heartbeat_at=COALESCE($4::timestamptz, heartbeat_at), \
         finished_at=$5::timestamptz, failure_class=COALESCE($6, failure_class), \
         error_code=COALESCE($7, error_code) \
         WHERE tenant_id=$8 AND organization_id=$9 AND attempt_id=$10",
    )
    .bind(status.as_db_code())
    .bind(at)
    .bind(&started_at)
    .bind(&heartbeat_at)
    .bind(&finished_at)
    .bind(error.as_ref().map(|value| value.0.clone()))
    .bind(error.as_ref().map(|value| value.1.clone()))
    .bind(lease.tenant_id as i64)
    .bind(lease.organization_id as i64)
    .bind(&lease.attempt_id)
    .execute(&mut **tx)
    .await
    .map_err(|error| store_error("update automation attempt", error))?;
    Ok(())
}
