-- sdkwork:migration
-- id: 0048_agent_automation
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Add the SDKWork Agents automation domain. Automation tasks mirror
--   the sdkwork-birdcoder2 client `schedule` storage domain version 3
--   (compatible versions 1 and 2): seven authoritative timing kinds, three
--   session delivery targets, and task-embedded delivery history. Cloud
--   scheduling adds a next-fire cursor, policy columns, logical runs, leased
--   attempts, fencing, and reconciliation state in three tables:
--   `ai_agent_automation_task`, `ai_agent_automation_run`, and
--   `ai_agent_automation_run_attempt`.
-- reversible: true
-- rollback: down-migration drops the three automation tables; existing agent,
--   session, and generic task rows are untouched.
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

CREATE TABLE IF NOT EXISTS ai_agent_automation_task (
    id BIGINT NOT NULL PRIMARY KEY,
    uuid VARCHAR(96) NOT NULL,
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    automation_id VARCHAR(128) NOT NULL,
    agent_id VARCHAR(128) NOT NULL,
    owner_user_id BIGINT NOT NULL,
    timing_kind SMALLINT NOT NULL,
    title VARCHAR(120) NOT NULL,
    prompt TEXT NOT NULL,
    scheduled_at TIMESTAMPTZ NOT NULL,
    after_seconds BIGINT,
    every_seconds BIGINT,
    local_time VARCHAR(12),
    timezone VARCHAR(128),
    weekdays_json JSONB,
    cron_expression VARCHAR(128),
    rrule TEXT,
    target_kind SMALLINT NOT NULL,
    target_session_id VARCHAR(128),
    target_create_json JSONB NOT NULL DEFAULT '{}'::jsonb,
    involved_session_ids_json JSONB NOT NULL DEFAULT '[]'::jsonb,
    pending_delivery_json JSONB,
    last_delivery_json JSONB,
    delivery_history_json JSONB NOT NULL
        DEFAULT '{"records":[],"earlierRecordsUnavailable":false,"earlierRecordsPruned":false}'::jsonb,
    client_task_json JSONB NOT NULL,
    status SMALLINT NOT NULL DEFAULT 0,
    ended_reason SMALLINT NOT NULL DEFAULT 0,
    generation BIGINT NOT NULL DEFAULT 1,
    version BIGINT NOT NULL DEFAULT 0,
    next_fire_at TIMESTAMPTZ,
    misfire_policy SMALLINT NOT NULL DEFAULT 1,
    overlap_policy SMALLINT NOT NULL DEFAULT 0,
    max_concurrent_runs SMALLINT NOT NULL DEFAULT 1,
    max_catch_up_runs SMALLINT NOT NULL DEFAULT 16,
    max_attempts SMALLINT NOT NULL DEFAULT 3,
    timeout_seconds INTEGER NOT NULL DEFAULT 900,
    priority SMALLINT NOT NULL DEFAULT 0,
    client_unit_version SMALLINT NOT NULL DEFAULT 3,
    source_kind SMALLINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    ended_at TIMESTAMPTZ,
    retention_until TIMESTAMPTZ,
    CONSTRAINT uk_ai_agent_automation_task_uuid UNIQUE (uuid),
    CONSTRAINT uk_ai_agent_automation_task_scope UNIQUE (
        tenant_id, organization_id, automation_id
    ),
    CONSTRAINT ck_ai_agent_automation_task_timing_kind CHECK (
        timing_kind BETWEEN 0 AND 6
    ),
    CONSTRAINT ck_ai_agent_automation_task_timing_shape CHECK (
        CASE timing_kind
            WHEN 0 THEN after_seconds IS NOT NULL AND after_seconds > 0
                AND every_seconds IS NULL AND local_time IS NULL
                AND timezone IS NULL AND weekdays_json IS NULL
                AND cron_expression IS NULL AND rrule IS NULL
            WHEN 1 THEN after_seconds IS NULL AND every_seconds IS NULL
                AND local_time IS NULL AND timezone IS NULL
                AND weekdays_json IS NULL AND cron_expression IS NULL
                AND rrule IS NULL
            WHEN 2 THEN every_seconds IS NOT NULL AND every_seconds >= 60
                AND after_seconds IS NULL AND local_time IS NULL
                AND timezone IS NULL AND weekdays_json IS NULL
                AND cron_expression IS NULL AND rrule IS NULL
            WHEN 3 THEN local_time IS NOT NULL AND timezone IS NOT NULL
                AND after_seconds IS NULL AND every_seconds IS NULL
                AND weekdays_json IS NULL AND cron_expression IS NULL
                AND rrule IS NULL
            WHEN 4 THEN local_time IS NOT NULL AND timezone IS NOT NULL
                AND weekdays_json IS NOT NULL
                AND jsonb_typeof(weekdays_json) = 'array'
                AND jsonb_array_length(weekdays_json) BETWEEN 1 AND 7
                AND after_seconds IS NULL AND every_seconds IS NULL
                AND cron_expression IS NULL AND rrule IS NULL
            WHEN 5 THEN cron_expression IS NOT NULL AND timezone IS NOT NULL
                AND after_seconds IS NULL AND every_seconds IS NULL
                AND local_time IS NULL AND weekdays_json IS NULL
                AND rrule IS NULL
            WHEN 6 THEN rrule IS NOT NULL
                AND after_seconds IS NULL AND every_seconds IS NULL
                AND local_time IS NULL AND timezone IS NULL
                AND weekdays_json IS NULL AND cron_expression IS NULL
            ELSE FALSE
        END
    ),
    CONSTRAINT ck_ai_agent_automation_task_title CHECK (
        char_length(BTRIM(title)) BETWEEN 1 AND 120
    ),
    CONSTRAINT ck_ai_agent_automation_task_prompt CHECK (
        octet_length(prompt) BETWEEN 1 AND 262144 AND BTRIM(prompt) <> ''
    ),
    CONSTRAINT ck_ai_agent_automation_task_target CHECK (
        target_kind BETWEEN 0 AND 2
        AND (
            target_kind = 2
            OR (target_session_id IS NOT NULL AND char_length(BTRIM(target_session_id)) > 0)
        )
        AND jsonb_typeof(target_create_json) = 'object'
        AND octet_length(target_create_json::text) <= 8192
    ),
    CONSTRAINT ck_ai_agent_automation_task_involved CHECK (
        jsonb_typeof(involved_session_ids_json) = 'array'
        AND jsonb_array_length(involved_session_ids_json) <= 64
    ),
    CONSTRAINT ck_ai_agent_automation_task_history CHECK (
        jsonb_typeof(delivery_history_json) = 'object'
        AND octet_length(delivery_history_json::text) <= 1048576
        AND (last_delivery_json IS NULL OR jsonb_typeof(last_delivery_json) = 'object')
        AND (pending_delivery_json IS NULL OR jsonb_typeof(pending_delivery_json) = 'object')
        AND jsonb_typeof(client_task_json) = 'object'
        AND octet_length(client_task_json::text) <= 1048576
    ),
    CONSTRAINT ck_ai_agent_automation_task_status CHECK (status BETWEEN 0 AND 2),
    CONSTRAINT ck_ai_agent_automation_task_ended_reason CHECK (
        ended_reason BETWEEN 0 AND 2
    ),
    CONSTRAINT ck_ai_agent_automation_task_lifecycle CHECK (
        (status = 0 AND ended_reason = 0 AND ended_at IS NULL)
        OR (status = 1 AND ended_reason = 0 AND ended_at IS NULL AND next_fire_at IS NULL)
        OR (status = 2 AND ended_at IS NOT NULL AND next_fire_at IS NULL)
    ),
    CONSTRAINT ck_ai_agent_automation_task_generation CHECK (generation > 0),
    CONSTRAINT ck_ai_agent_automation_task_version CHECK (version >= 0),
    CONSTRAINT ck_ai_agent_automation_task_policy CHECK (
        misfire_policy BETWEEN 0 AND 2
        AND overlap_policy BETWEEN 0 AND 1
        AND max_concurrent_runs BETWEEN 1 AND 32
        AND max_catch_up_runs BETWEEN 1 AND 100
        AND max_attempts BETWEEN 1 AND 20
        AND timeout_seconds BETWEEN 1 AND 86400
        AND priority BETWEEN -100 AND 100
    ),
    CONSTRAINT ck_ai_agent_automation_task_source CHECK (
        client_unit_version BETWEEN 1 AND 3 AND source_kind IN (0, 1)
    ),
    CONSTRAINT fk_ai_agent_automation_task_agent FOREIGN KEY (tenant_id, agent_id)
        REFERENCES ai_agent (tenant_id, agent_id) ON DELETE RESTRICT
);

CREATE INDEX IF NOT EXISTS idx_ai_agent_automation_task_due
    ON ai_agent_automation_task (next_fire_at, priority DESC, id)
    WHERE status = 0 AND next_fire_at IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_ai_agent_automation_task_agent_status
    ON ai_agent_automation_task (
        tenant_id, organization_id, agent_id, status, updated_at DESC, id DESC
    );
CREATE INDEX IF NOT EXISTS idx_ai_agent_automation_task_owner_status
    ON ai_agent_automation_task (
        tenant_id, organization_id, owner_user_id, status, updated_at DESC, id DESC
    );
CREATE INDEX IF NOT EXISTS idx_ai_agent_automation_task_tenant_updated
    ON ai_agent_automation_task (
        tenant_id, organization_id, updated_at DESC, id DESC
    );

CREATE TABLE IF NOT EXISTS ai_agent_automation_run (
    id BIGINT NOT NULL PRIMARY KEY,
    uuid VARCHAR(96) NOT NULL,
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    run_id VARCHAR(128) NOT NULL,
    automation_id VARCHAR(128) NOT NULL,
    agent_id VARCHAR(128) NOT NULL,
    owner_user_id BIGINT NOT NULL,
    trigger_kind SMALLINT NOT NULL,
    schedule_generation BIGINT NOT NULL,
    scheduled_for TIMESTAMPTZ NOT NULL,
    status SMALLINT NOT NULL DEFAULT 0,
    idempotency_key VARCHAR(256) NOT NULL,
    payload_hash VARCHAR(128) NOT NULL,
    prompt_snapshot TEXT NOT NULL,
    target_session_id VARCHAR(128),
    delivery_message_id VARCHAR(128),
    attempt_count SMALLINT NOT NULL DEFAULT 0,
    max_attempts SMALLINT NOT NULL DEFAULT 3,
    available_at TIMESTAMPTZ NOT NULL,
    lease_owner VARCHAR(128),
    lease_token_hash VARCHAR(128),
    lease_expires_at TIMESTAMPTZ,
    fencing_token BIGINT NOT NULL DEFAULT 0,
    timeout_at TIMESTAMPTZ,
    failure_class VARCHAR(64),
    error_code VARCHAR(128),
    error_detail VARCHAR(1024),
    version BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    claimed_at TIMESTAMPTZ,
    started_at TIMESTAMPTZ,
    finished_at TIMESTAMPTZ,
    cancelled_at TIMESTAMPTZ,
    retention_until TIMESTAMPTZ,
    CONSTRAINT uk_ai_agent_automation_run_uuid UNIQUE (uuid),
    CONSTRAINT uk_ai_agent_automation_run_scope UNIQUE (
        tenant_id, organization_id, run_id
    ),
    CONSTRAINT uk_ai_agent_automation_run_idempotency UNIQUE (
        tenant_id, organization_id, owner_user_id, idempotency_key
    ),
    CONSTRAINT ck_ai_agent_automation_run_trigger CHECK (trigger_kind BETWEEN 0 AND 3),
    CONSTRAINT ck_ai_agent_automation_run_status CHECK (status BETWEEN 0 AND 7),
    CONSTRAINT ck_ai_agent_automation_run_generation CHECK (schedule_generation > 0),
    CONSTRAINT ck_ai_agent_automation_run_attempts CHECK (
        max_attempts BETWEEN 1 AND 20
        AND attempt_count BETWEEN 0 AND max_attempts
    ),
    CONSTRAINT ck_ai_agent_automation_run_prompt CHECK (
        octet_length(prompt_snapshot) BETWEEN 1 AND 262144
    ),
    CONSTRAINT ck_ai_agent_automation_run_fencing CHECK (fencing_token >= 0),
    CONSTRAINT ck_ai_agent_automation_run_version CHECK (version >= 0),
    CONSTRAINT ck_ai_agent_automation_run_lease CHECK (
        (status IN (1, 2) AND lease_owner IS NOT NULL
            AND lease_token_hash IS NOT NULL AND lease_expires_at IS NOT NULL)
        OR (status NOT IN (1, 2) AND lease_owner IS NULL
            AND lease_token_hash IS NULL AND lease_expires_at IS NULL)
    ),
    CONSTRAINT ck_ai_agent_automation_run_terminal CHECK (
        (status IN (3, 4, 5, 7) AND finished_at IS NOT NULL)
        OR (status NOT IN (3, 4, 5, 7) AND finished_at IS NULL)
    ),
    CONSTRAINT fk_ai_agent_automation_run_task FOREIGN KEY (
        tenant_id, organization_id, automation_id
    ) REFERENCES ai_agent_automation_task (tenant_id, organization_id, automation_id)
        ON DELETE CASCADE
);

CREATE UNIQUE INDEX IF NOT EXISTS uk_ai_agent_automation_run_occurrence
    ON ai_agent_automation_run (
        tenant_id, organization_id, automation_id, schedule_generation, scheduled_for
    ) WHERE trigger_kind = 0;
CREATE INDEX IF NOT EXISTS idx_ai_agent_automation_run_claim
    ON ai_agent_automation_run (available_at, scheduled_for, id)
    WHERE status = 0;
CREATE INDEX IF NOT EXISTS idx_ai_agent_automation_run_active_task
    ON ai_agent_automation_run (
        tenant_id, organization_id, automation_id, status, scheduled_for, id
    ) WHERE status IN (1, 2, 6);
CREATE INDEX IF NOT EXISTS idx_ai_agent_automation_run_list
    ON ai_agent_automation_run (
        tenant_id, organization_id, automation_id, id DESC
    ) INCLUDE (owner_user_id, status, trigger_kind);
CREATE INDEX IF NOT EXISTS idx_ai_agent_automation_run_expired_lease
    ON ai_agent_automation_run (lease_expires_at, id)
    WHERE status IN (1, 2);
CREATE INDEX IF NOT EXISTS idx_ai_agent_automation_run_retention
    ON ai_agent_automation_run (tenant_id, organization_id, retention_until, id)
    WHERE retention_until IS NOT NULL;

CREATE TABLE IF NOT EXISTS ai_agent_automation_run_attempt (
    id BIGINT NOT NULL PRIMARY KEY,
    uuid VARCHAR(96) NOT NULL,
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    attempt_id VARCHAR(128) NOT NULL,
    run_id VARCHAR(128) NOT NULL,
    attempt_no SMALLINT NOT NULL,
    worker_id VARCHAR(128) NOT NULL,
    status SMALLINT NOT NULL DEFAULT 0,
    lease_token_hash VARCHAR(128) NOT NULL,
    fencing_token BIGINT NOT NULL,
    failure_class VARCHAR(64),
    error_code VARCHAR(128),
    error_detail VARCHAR(1024),
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    started_at TIMESTAMPTZ,
    heartbeat_at TIMESTAMPTZ,
    finished_at TIMESTAMPTZ,
    retention_until TIMESTAMPTZ,
    CONSTRAINT uk_ai_agent_automation_run_attempt_uuid UNIQUE (uuid),
    CONSTRAINT uk_ai_agent_automation_run_attempt_scope UNIQUE (
        tenant_id, organization_id, attempt_id
    ),
    CONSTRAINT uk_ai_agent_automation_run_attempt_number UNIQUE (
        tenant_id, organization_id, run_id, attempt_no
    ),
    CONSTRAINT ck_ai_agent_automation_run_attempt_number CHECK (attempt_no BETWEEN 1 AND 20),
    CONSTRAINT ck_ai_agent_automation_run_attempt_status CHECK (status BETWEEN 0 AND 5),
    CONSTRAINT ck_ai_agent_automation_run_attempt_fencing CHECK (fencing_token > 0),
    CONSTRAINT ck_ai_agent_automation_run_attempt_terminal CHECK (
        (status IN (2, 3, 4, 5) AND finished_at IS NOT NULL)
        OR (status IN (0, 1) AND finished_at IS NULL)
    ),
    CONSTRAINT fk_ai_agent_automation_run_attempt_run FOREIGN KEY (
        tenant_id, organization_id, run_id
    ) REFERENCES ai_agent_automation_run (tenant_id, organization_id, run_id)
        ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_ai_agent_automation_run_attempt_run
    ON ai_agent_automation_run_attempt (
        tenant_id, organization_id, run_id, attempt_no DESC, id DESC
    );
CREATE INDEX IF NOT EXISTS idx_ai_agent_automation_run_attempt_worker
    ON ai_agent_automation_run_attempt (worker_id, status, heartbeat_at, id)
    WHERE status IN (0, 1);

COMMIT;
