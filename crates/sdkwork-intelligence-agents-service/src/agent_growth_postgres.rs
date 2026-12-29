//! PostgreSQL-backed store for per-agent growth state.
//!
//! Table: `ai_agent_growth_state`, unique by
//! `(tenant_id, organization_id, agent_id)`. Device ids are never stored:
//! one agent/pet can be bound to many hardware or software surfaces and all of
//! them share this growth row.

use std::str::FromStr;

use sdkwork_agent_kernel::KernelResult;

use crate::id::{AgentBusinessIdGenerator, AgentIdGenerator};
use crate::pg_query_optional;
use crate::postgres_sync_pool::{BlockingPostgresPool, PgRow};
use sdkwork_agents_growth::{
    AgentGrowthError, AgentGrowthKey, AgentGrowthStage, AgentGrowthState, AgentGrowthStore,
};

const GROWTH_SELECT: &str = "\
    tenant_id, organization_id, agent_id, stage, level, experience_points, \
    satiety, energy, mood, hygiene, health, affection, traits_json, \
    to_char(last_interaction_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS last_interaction_at, \
    to_char(evolved_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS evolved_at, \
    to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS created_at, \
    to_char(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS updated_at, \
    version";

/// PostgreSQL-backed growth store installed by the Agents server composition.
pub struct PostgresAgentGrowthStore {
    pool: BlockingPostgresPool,
    id_generator: AgentBusinessIdGenerator,
}

impl PostgresAgentGrowthStore {
    pub fn from_pool(pool: BlockingPostgresPool) -> KernelResult<Self> {
        Ok(Self {
            pool,
            id_generator: AgentBusinessIdGenerator::new_default()?,
        })
    }
}

fn store_error(message: impl Into<String>) -> AgentGrowthError {
    AgentGrowthError::Store(message.into())
}

fn row_to_growth(row: &PgRow) -> Result<AgentGrowthState, AgentGrowthError> {
    use sqlx::Row as _;
    let stage_raw: String = row
        .try_get("stage")
        .map_err(|error| store_error(format!("decode growth stage: {error}")))?;
    let stage = AgentGrowthStage::from_str(stage_raw.as_str())
        .map_err(|error| store_error(format!("decode growth stage: {error}")))?;
    let traits_value: serde_json::Value = row
        .try_get("traits_json")
        .map_err(|error| store_error(format!("decode growth traits: {error}")))?;
    let traits: Vec<String> = serde_json::from_value(traits_value)
        .map_err(|error| store_error(format!("decode growth traits: {error}")))?;
    Ok(AgentGrowthState {
        tenant_id: row
            .try_get("tenant_id")
            .map_err(|error| store_error(format!("decode tenant_id: {error}")))?,
        organization_id: row
            .try_get("organization_id")
            .map_err(|error| store_error(format!("decode organization_id: {error}")))?,
        agent_id: row
            .try_get("agent_id")
            .map_err(|error| store_error(format!("decode agent_id: {error}")))?,
        stage,
        level: row
            .try_get("level")
            .map_err(|error| store_error(format!("decode level: {error}")))?,
        experience_points: row
            .try_get("experience_points")
            .map_err(|error| store_error(format!("decode experience_points: {error}")))?,
        satiety: row
            .try_get("satiety")
            .map_err(|error| store_error(format!("decode satiety: {error}")))?,
        energy: row
            .try_get("energy")
            .map_err(|error| store_error(format!("decode energy: {error}")))?,
        mood: row
            .try_get("mood")
            .map_err(|error| store_error(format!("decode mood: {error}")))?,
        hygiene: row
            .try_get("hygiene")
            .map_err(|error| store_error(format!("decode hygiene: {error}")))?,
        health: row
            .try_get("health")
            .map_err(|error| store_error(format!("decode health: {error}")))?,
        affection: row
            .try_get("affection")
            .map_err(|error| store_error(format!("decode affection: {error}")))?,
        traits,
        last_interaction_at: row
            .try_get("last_interaction_at")
            .map_err(|error| store_error(format!("decode last_interaction_at: {error}")))?,
        evolved_at: row
            .try_get("evolved_at")
            .map_err(|error| store_error(format!("decode evolved_at: {error}")))?,
        created_at: row
            .try_get("created_at")
            .map_err(|error| store_error(format!("decode created_at: {error}")))?,
        updated_at: row
            .try_get("updated_at")
            .map_err(|error| store_error(format!("decode updated_at: {error}")))?,
        version: row
            .try_get("version")
            .map_err(|error| store_error(format!("decode version: {error}")))?,
    })
}

impl AgentGrowthStore for PostgresAgentGrowthStore {
    fn load(&self, key: &AgentGrowthKey) -> Result<Option<AgentGrowthState>, AgentGrowthError> {
        let query = format!(
            "SELECT {GROWTH_SELECT} FROM ai_agent_growth_state \
             WHERE tenant_id = $1 AND organization_id = $2 AND agent_id = $3"
        );
        let row = pg_query_optional!(
            self.pool,
            sqlx::AssertSqlSafe(query.as_str()),
            key.tenant_id,
            key.organization_id,
            key.agent_id.clone()
        )
        .map_err(|error| store_error(error.to_string()))?;
        row.as_ref().map(row_to_growth).transpose()
    }

    fn create(&self, state: &AgentGrowthState) -> Result<AgentGrowthState, AgentGrowthError> {
        state.validate()?;
        let id = self
            .id_generator
            .next_id()
            .map_err(|error| store_error(error.to_string()))? as i64;
        let uuid = sdkwork_utils_rust::uuid();
        let traits_json = serde_json::to_value(&state.traits)
            .map_err(|error| store_error(format!("encode growth traits: {error}")))?;
        let query = format!(
            "INSERT INTO ai_agent_growth_state \
             (id, uuid, tenant_id, organization_id, agent_id, stage, level, experience_points, \
              satiety, energy, mood, hygiene, health, affection, traits_json, \
              last_interaction_at, evolved_at, version, created_at, updated_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, \
                     $16::timestamptz, $17::timestamptz, $18, $19::timestamptz, $20::timestamptz) \
             ON CONFLICT (tenant_id, organization_id, agent_id) DO NOTHING \
             RETURNING {GROWTH_SELECT}"
        );
        let row = pg_query_optional!(
            self.pool,
            sqlx::AssertSqlSafe(query.as_str()),
            id,
            uuid,
            state.tenant_id,
            state.organization_id,
            state.agent_id.clone(),
            state.stage.as_str(),
            state.level,
            state.experience_points,
            state.satiety,
            state.energy,
            state.mood,
            state.hygiene,
            state.health,
            state.affection,
            traits_json,
            state.last_interaction_at.clone(),
            state.evolved_at.clone(),
            state.version,
            state.created_at.clone(),
            state.updated_at.clone()
        )
        .map_err(|error| store_error(error.to_string()))?;
        if let Some(row) = row {
            return row_to_growth(&row);
        }
        // Concurrent creator won the unique key: return the existing row so
        // first-read initialization stays idempotent.
        let select = format!(
            "SELECT {GROWTH_SELECT} FROM ai_agent_growth_state \
             WHERE tenant_id = $1 AND organization_id = $2 AND agent_id = $3"
        );
        let existing = pg_query_optional!(
            self.pool,
            sqlx::AssertSqlSafe(select.as_str()),
            state.tenant_id,
            state.organization_id,
            state.agent_id.clone()
        )
        .map_err(|error| store_error(error.to_string()))?;
        match existing {
            Some(row) => row_to_growth(&row),
            None => Err(store_error("growth state create returned no row")),
        }
    }

    fn save(
        &self,
        state: &AgentGrowthState,
        expected_version: i64,
    ) -> Result<AgentGrowthState, AgentGrowthError> {
        state.validate()?;
        let traits_json = serde_json::to_value(&state.traits)
            .map_err(|error| store_error(format!("encode growth traits: {error}")))?;
        let query = format!(
            "UPDATE ai_agent_growth_state SET \
                 stage = $5, level = $6, experience_points = $7, \
                 satiety = $8, energy = $9, mood = $10, hygiene = $11, health = $12, affection = $13, \
                 traits_json = $14, last_interaction_at = $15::timestamptz, \
                 evolved_at = $16::timestamptz, updated_at = $17::timestamptz, version = $18 \
             WHERE tenant_id = $1 AND organization_id = $2 AND agent_id = $3 AND version = $4 \
             RETURNING {GROWTH_SELECT}"
        );
        let row = pg_query_optional!(
            self.pool,
            sqlx::AssertSqlSafe(query.as_str()),
            state.tenant_id,
            state.organization_id,
            state.agent_id.clone(),
            expected_version,
            state.stage.as_str(),
            state.level,
            state.experience_points,
            state.satiety,
            state.energy,
            state.mood,
            state.hygiene,
            state.health,
            state.affection,
            traits_json,
            state.last_interaction_at.clone(),
            state.evolved_at.clone(),
            state.updated_at.clone(),
            state.version
        )
        .map_err(|error| store_error(error.to_string()))?;
        if let Some(row) = row {
            return row_to_growth(&row);
        }
        let actual_query = format!(
            "SELECT version FROM ai_agent_growth_state \
             WHERE tenant_id = $1 AND organization_id = $2 AND agent_id = $3"
        );
        let existing = pg_query_optional!(
            self.pool,
            sqlx::AssertSqlSafe(actual_query.as_str()),
            state.tenant_id,
            state.organization_id,
            state.agent_id.clone()
        )
        .map_err(|error| store_error(error.to_string()))?;
        match existing {
            Some(row) => {
                use sqlx::Row as _;
                let actual: i64 = row
                    .try_get("version")
                    .map_err(|error| store_error(format!("decode version: {error}")))?;
                Err(AgentGrowthError::VersionConflict {
                    expected: expected_version,
                    actual,
                })
            }
            None => Err(store_error("growth state row does not exist")),
        }
    }
}
