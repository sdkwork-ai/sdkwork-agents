//! Reusable per-agent growth domain for SDKWork Agents.
//!
//! Growth is an agent capability, not an IoT capability. A managed agent can
//! represent an electronic pet, a simulated character, an assistant, or a
//! hardware-bound entity; every consumer (AIoT, pet apps, chat consoles, ...)
//! reads and evolves the same agent-scoped state through the Agents API.
//!
//! Design rules:
//! - identity is `(tenant_id, organization_id, agent_id)`; hardware/device ids
//!   are never part of the growth key;
//! - state transitions are deterministic and pure ([`apply_growth_interaction`]);
//! - persistence and optimistic concurrency live behind [`AgentGrowthStore`];
//! - numeric fields are bounded so hostile or buggy clients cannot overflow or
//!   bloat stored rows.

use std::collections::BTreeMap;
use std::fmt::{Display, Formatter};
use std::str::FromStr;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

pub const STAT_MIN: i64 = 0;
pub const STAT_MAX: i64 = 100;
pub const MAX_LEVEL: i64 = 999;
pub const MAX_EXPERIENCE_POINTS: i64 = 1_000_000_000;
pub const MAX_TRAITS: usize = 32;
pub const MAX_TRAIT_LENGTH: usize = 64;
pub const DEFAULT_STORE_CAPACITY: usize = 4_096;
/// Bounded optimistic-concurrency retries for one interaction when another
/// surface (AIoT dialogue, pet app, console) updated the same agent first.
pub const MAX_APPLY_CONFLICT_RETRIES: usize = 3;

/// Growth stage of an agent/pet. Stages only advance; they never regress.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentGrowthStage {
    Egg,
    Hatchling,
    Juvenile,
    Adult,
    Elder,
}

impl AgentGrowthStage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Egg => "egg",
            Self::Hatchling => "hatchling",
            Self::Juvenile => "juvenile",
            Self::Adult => "adult",
            Self::Elder => "elder",
        }
    }
}

impl FromStr for AgentGrowthStage {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "egg" => Ok(Self::Egg),
            "hatchling" | "hatch" => Ok(Self::Hatchling),
            "juvenile" | "child" => Ok(Self::Juvenile),
            "adult" => Ok(Self::Adult),
            "elder" | "mentor" => Ok(Self::Elder),
            other => Err(format!("unsupported agent growth stage: {other}")),
        }
    }
}

/// Pet-raising interaction kinds. A new kind can be added without changing
/// storage or orchestration; only the policy table grows (open/closed).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentGrowthInteractionKind {
    Feed,
    Groom,
    Play,
    Train,
    Rest,
    Chat,
    Heal,
    TaskComplete,
}

impl AgentGrowthInteractionKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Feed => "feed",
            Self::Groom => "groom",
            Self::Play => "play",
            Self::Train => "train",
            Self::Rest => "rest",
            Self::Chat => "chat",
            Self::Heal => "heal",
            Self::TaskComplete => "task_complete",
        }
    }

    fn policy(self) -> InteractionPolicy {
        match self {
            Self::Feed => InteractionPolicy {
                base_experience: 8,
                satiety: 25,
                energy: 0,
                mood: 5,
                hygiene: 0,
                health: 2,
                affection: 1,
            },
            Self::Groom => InteractionPolicy {
                base_experience: 8,
                satiety: 0,
                energy: -2,
                mood: 5,
                hygiene: 30,
                health: 2,
                affection: 2,
            },
            Self::Play => InteractionPolicy {
                base_experience: 12,
                satiety: -5,
                energy: -12,
                mood: 18,
                hygiene: -8,
                health: 2,
                affection: 6,
            },
            Self::Train => InteractionPolicy {
                base_experience: 18,
                satiety: -5,
                energy: -15,
                mood: -4,
                hygiene: -4,
                health: 1,
                affection: 2,
            },
            Self::Rest => InteractionPolicy {
                base_experience: 4,
                satiety: -3,
                energy: 35,
                mood: 3,
                hygiene: 0,
                health: 3,
                affection: 0,
            },
            Self::Chat => InteractionPolicy {
                base_experience: 10,
                satiety: 0,
                energy: -2,
                mood: 8,
                hygiene: 0,
                health: 0,
                affection: 4,
            },
            Self::Heal => InteractionPolicy {
                base_experience: 6,
                satiety: 0,
                energy: -2,
                mood: 3,
                hygiene: 5,
                health: 20,
                affection: 2,
            },
            Self::TaskComplete => InteractionPolicy {
                base_experience: 25,
                satiety: -8,
                energy: -10,
                mood: 8,
                hygiene: -5,
                health: 0,
                affection: 3,
            },
        }
    }
}

impl FromStr for AgentGrowthInteractionKind {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "feed" => Ok(Self::Feed),
            "groom" | "clean" => Ok(Self::Groom),
            "play" => Ok(Self::Play),
            "train" | "training" => Ok(Self::Train),
            "rest" | "sleep" => Ok(Self::Rest),
            "chat" | "talk" => Ok(Self::Chat),
            "heal" | "treat" => Ok(Self::Heal),
            "task_complete" | "task-complete" | "task" => Ok(Self::TaskComplete),
            other => Err(format!("unsupported agent growth interaction: {other}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct InteractionPolicy {
    base_experience: i64,
    satiety: i64,
    energy: i64,
    mood: i64,
    hygiene: i64,
    health: i64,
    affection: i64,
}

/// Immutable growth rules. Defaults follow a classic pet-raising curve:
/// early care levels quickly, later stages require sustained interaction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentGrowthPolicy {
    pub egg_experience: i64,
    pub hatchling_experience: i64,
    pub juvenile_experience: i64,
    pub adult_experience: i64,
    pub elder_experience: i64,
    pub experience_per_level: i64,
    pub offline_decay_per_hour: i64,
    pub max_offline_decay_hours: i64,
    pub low_care_threshold: i64,
}

impl Default for AgentGrowthPolicy {
    fn default() -> Self {
        Self {
            egg_experience: 0,
            hatchling_experience: 100,
            juvenile_experience: 400,
            adult_experience: 1_200,
            elder_experience: 3_000,
            experience_per_level: 100,
            offline_decay_per_hour: 2,
            max_offline_decay_hours: 24,
            low_care_threshold: 20,
        }
    }
}

impl AgentGrowthPolicy {
    pub fn validate(&self) -> Result<(), AgentGrowthError> {
        let thresholds = [
            self.egg_experience,
            self.hatchling_experience,
            self.juvenile_experience,
            self.adult_experience,
            self.elder_experience,
        ];
        if thresholds.iter().any(|value| *value < 0) {
            return Err(AgentGrowthError::InvalidPolicy(
                "stage thresholds must be non-negative".to_string(),
            ));
        }
        if !thresholds.windows(2).all(|pair| pair[1] > pair[0]) {
            return Err(AgentGrowthError::InvalidPolicy(
                "stage thresholds must be strictly increasing".to_string(),
            ));
        }
        if self.experience_per_level < 1 || self.experience_per_level > 10_000 {
            return Err(AgentGrowthError::InvalidPolicy(
                "experiencePerLevel must be within 1..=10000".to_string(),
            ));
        }
        if self.offline_decay_per_hour < 0 || self.offline_decay_per_hour > STAT_MAX {
            return Err(AgentGrowthError::InvalidPolicy(
                "offlineDecayPerHour must be within 0..=100".to_string(),
            ));
        }
        if self.max_offline_decay_hours < 0 || self.max_offline_decay_hours > 24 * 365 {
            return Err(AgentGrowthError::InvalidPolicy(
                "maxOfflineDecayHours must be within 0..=8760".to_string(),
            ));
        }
        if !(STAT_MIN..=STAT_MAX).contains(&self.low_care_threshold) {
            return Err(AgentGrowthError::InvalidPolicy(
                "lowCareThreshold must be within 0..=100".to_string(),
            ));
        }
        Ok(())
    }

    pub fn stage_for_experience(&self, experience_points: i64) -> AgentGrowthStage {
        let experience_points = experience_points.max(0);
        if experience_points >= self.elder_experience {
            AgentGrowthStage::Elder
        } else if experience_points >= self.adult_experience {
            AgentGrowthStage::Adult
        } else if experience_points >= self.juvenile_experience {
            AgentGrowthStage::Juvenile
        } else if experience_points >= self.hatchling_experience {
            AgentGrowthStage::Hatchling
        } else {
            AgentGrowthStage::Egg
        }
    }

    pub fn level_for_experience(&self, experience_points: i64) -> i64 {
        experience_points.max(0) / self.experience_per_level + 1
    }
}

/// Identity of one agent's growth row. Device ids are deliberately absent:
/// one agent/pet can be bound to many hardware or software surfaces.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentGrowthKey {
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    pub tenant_id: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    pub organization_id: i64,
    pub agent_id: String,
}

impl AgentGrowthKey {
    pub fn new(tenant_id: i64, organization_id: i64, agent_id: impl Into<String>) -> Self {
        Self {
            tenant_id,
            organization_id,
            agent_id: agent_id.into(),
        }
    }
}

/// Persisted per-agent pet-raising state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentGrowthState {
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    pub tenant_id: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    pub organization_id: i64,
    pub agent_id: String,
    pub stage: AgentGrowthStage,
    pub level: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    pub experience_points: i64,
    pub satiety: i64,
    pub energy: i64,
    pub mood: i64,
    pub hygiene: i64,
    pub health: i64,
    pub affection: i64,
    #[serde(default)]
    pub traits: Vec<String>,
    pub last_interaction_at: Option<String>,
    pub evolved_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    pub version: i64,
}

impl AgentGrowthState {
    pub fn new(key: &AgentGrowthKey, now: &str) -> Self {
        Self {
            tenant_id: key.tenant_id,
            organization_id: key.organization_id,
            agent_id: key.agent_id.clone(),
            stage: AgentGrowthStage::Egg,
            level: 1,
            experience_points: 0,
            satiety: 70,
            energy: 80,
            mood: 70,
            hygiene: 75,
            health: 90,
            affection: 20,
            traits: Vec::new(),
            last_interaction_at: None,
            evolved_at: None,
            created_at: now.to_string(),
            updated_at: now.to_string(),
            version: 0,
        }
    }

    pub fn key(&self) -> AgentGrowthKey {
        AgentGrowthKey::new(self.tenant_id, self.organization_id, &self.agent_id)
    }

    pub fn validate(&self) -> Result<(), AgentGrowthError> {
        if self.agent_id.trim().is_empty() {
            return Err(AgentGrowthError::InvalidState(
                "agentId must not be empty".to_string(),
            ));
        }
        for (name, value) in [
            ("satiety", self.satiety),
            ("energy", self.energy),
            ("mood", self.mood),
            ("hygiene", self.hygiene),
            ("health", self.health),
            ("affection", self.affection),
        ] {
            if !(STAT_MIN..=STAT_MAX).contains(&value) {
                return Err(AgentGrowthError::InvalidState(format!(
                    "{name} must be within 0..=100"
                )));
            }
        }
        if self.experience_points < 0 || self.experience_points > MAX_EXPERIENCE_POINTS {
            return Err(AgentGrowthError::InvalidState(
                "experiencePoints out of range".to_string(),
            ));
        }
        if self.level < 1 || self.level > MAX_LEVEL {
            return Err(AgentGrowthError::InvalidState(
                "level out of range".to_string(),
            ));
        }
        if self.version < 0 {
            return Err(AgentGrowthError::InvalidState(
                "version must be non-negative".to_string(),
            ));
        }
        if self.traits.len() > MAX_TRAITS {
            return Err(AgentGrowthError::InvalidState(
                "traits exceed bound".to_string(),
            ));
        }
        Ok(())
    }

    pub fn is_low_care(&self, policy: &AgentGrowthPolicy) -> bool {
        [
            self.satiety,
            self.energy,
            self.mood,
            self.hygiene,
            self.health,
        ]
        .into_iter()
        .any(|value| value <= policy.low_care_threshold)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentGrowthInteractionCommand {
    pub kind: AgentGrowthInteractionKind,
    #[serde(default)]
    pub idempotency_key: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub traits: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentGrowthInteractionOutcome {
    pub state: AgentGrowthState,
    pub kind: AgentGrowthInteractionKind,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    pub experience_gained: i64,
    pub stage_before: AgentGrowthStage,
    pub stage_after: AgentGrowthStage,
    pub level_before: i64,
    pub level_after: i64,
    pub evolved: bool,
    pub decay_applied: i64,
    pub low_care_penalty: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentGrowthError {
    InvalidPolicy(String),
    InvalidState(String),
    InvalidTimestamp(String),
    VersionConflict { expected: i64, actual: i64 },
    StaleInteraction(String),
    Store(String),
}

impl Display for AgentGrowthError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidPolicy(message) => write!(formatter, "invalid growth policy: {message}"),
            Self::InvalidState(message) => write!(formatter, "invalid growth state: {message}"),
            Self::InvalidTimestamp(message) => {
                write!(formatter, "invalid growth timestamp: {message}")
            }
            Self::VersionConflict { expected, actual } => write!(
                formatter,
                "growth state version conflict: expected {expected}, actual {actual}"
            ),
            Self::StaleInteraction(message) => {
                write!(formatter, "stale growth interaction: {message}")
            }
            Self::Store(message) => write!(formatter, "growth store error: {message}"),
        }
    }
}

impl std::error::Error for AgentGrowthError {}

pub fn parse_growth_timestamp(raw: &str) -> Result<OffsetDateTime, AgentGrowthError> {
    OffsetDateTime::parse(raw.trim(), &Rfc3339)
        .map_err(|error| AgentGrowthError::InvalidTimestamp(format!("{raw}: {error}")))
}

pub fn format_growth_timestamp(at: OffsetDateTime) -> String {
    at.format(&Rfc3339)
        .unwrap_or_else(|_| at.unix_timestamp().to_string())
}

/// Applies one pet-raising interaction to a state without I/O.
///
/// Care penalties: when any core need is at or below the policy threshold, XP
/// is halved (rounded down, minimum 1) so neglect slows growth without locking
/// the pet out of recovery interactions. Offline decay is applied first and is
/// bounded by `max_offline_decay_hours`.
pub fn apply_growth_interaction(
    state: &AgentGrowthState,
    command: &AgentGrowthInteractionCommand,
    policy: &AgentGrowthPolicy,
    occurred_at: &str,
) -> Result<AgentGrowthInteractionOutcome, AgentGrowthError> {
    policy.validate()?;
    state.validate()?;
    let now = parse_growth_timestamp(occurred_at)?;
    let interaction = command.kind.policy();

    let mut next = state.clone();
    let mut decay_applied = 0i64;
    if let Some(last_raw) = state.last_interaction_at.as_deref() {
        let last = parse_growth_timestamp(last_raw)?;
        let elapsed_minutes = (now - last).whole_minutes();
        if elapsed_minutes > 0 {
            let hours = (elapsed_minutes / 60).min(policy.max_offline_decay_hours);
            if hours > 0 && policy.offline_decay_per_hour > 0 {
                let decay = hours.saturating_mul(policy.offline_decay_per_hour);
                for value in [
                    &mut next.satiety,
                    &mut next.energy,
                    &mut next.mood,
                    &mut next.hygiene,
                    &mut next.affection,
                ] {
                    let before = *value;
                    *value = (*value - decay).max(STAT_MIN);
                    decay_applied = decay_applied.saturating_add(before - *value);
                }
                // Health only decays when other needs are already critically low.
                if next.satiety <= policy.low_care_threshold
                    || next.hygiene <= policy.low_care_threshold
                    || next.mood <= policy.low_care_threshold
                {
                    let before = next.health;
                    next.health = (next.health - (hours + 1) / 2).max(STAT_MIN);
                    decay_applied = decay_applied.saturating_add(before - next.health);
                }
            }
        }
    }

    let low_care_penalty = state.is_low_care(policy)
        || [
            next.satiety,
            next.energy,
            next.mood,
            next.hygiene,
            next.health,
        ]
        .into_iter()
        .any(|value| value <= policy.low_care_threshold);
    let mut experience_gained = interaction.base_experience;
    if low_care_penalty {
        experience_gained = (experience_gained / 2).max(1);
    }
    if next.affection >= 80 && command.kind == AgentGrowthInteractionKind::Train {
        experience_gained = experience_gained.saturating_add(4);
    }

    next.satiety = (next.satiety + interaction.satiety).clamp(STAT_MIN, STAT_MAX);
    next.energy = (next.energy + interaction.energy).clamp(STAT_MIN, STAT_MAX);
    next.mood = (next.mood + interaction.mood).clamp(STAT_MIN, STAT_MAX);
    next.hygiene = (next.hygiene + interaction.hygiene).clamp(STAT_MIN, STAT_MAX);
    next.health = (next.health + interaction.health).clamp(STAT_MIN, STAT_MAX);
    next.affection = (next.affection + interaction.affection).clamp(STAT_MIN, STAT_MAX);

    let level_before = state.level;
    let stage_before = state.stage;
    next.experience_points = state
        .experience_points
        .saturating_add(experience_gained)
        .min(MAX_EXPERIENCE_POINTS);
    let experience_gained = next
        .experience_points
        .saturating_sub(state.experience_points);
    next.level = policy
        .level_for_experience(next.experience_points)
        .max(level_before)
        .min(MAX_LEVEL);
    let threshold_stage = policy.stage_for_experience(next.experience_points);
    next.stage = if threshold_stage > state.stage {
        threshold_stage
    } else {
        state.stage
    };
    let evolved = next.stage > state.stage;
    if evolved {
        next.evolved_at = Some(occurred_at.to_string());
    }
    if let Some(trait_name) = command.kind.trait_name() {
        push_trait(&mut next.traits, trait_name);
    }
    for trait_name in &command.traits {
        push_trait(&mut next.traits, trait_name);
    }
    next.last_interaction_at = Some(occurred_at.to_string());
    next.updated_at = occurred_at.to_string();
    next.version = state.version.saturating_add(1);
    next.validate()?;
    let stage_after = next.stage;
    let level_after = next.level;

    Ok(AgentGrowthInteractionOutcome {
        state: next,
        kind: command.kind,
        experience_gained,
        stage_before,
        stage_after,
        level_before,
        level_after,
        evolved,
        decay_applied,
        low_care_penalty,
    })
}

impl AgentGrowthInteractionKind {
    fn trait_name(self) -> Option<&'static str> {
        match self {
            Self::Train => Some("disciplined"),
            Self::Chat => Some("social"),
            Self::Play => Some("playful"),
            Self::Groom => Some("neat"),
            Self::Heal => Some("caring"),
            Self::TaskComplete => Some("diligent"),
            Self::Feed | Self::Rest => None,
        }
    }
}

fn push_trait(traits: &mut Vec<String>, raw: &str) {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_TRAIT_LENGTH || traits.len() >= MAX_TRAITS {
        return;
    }
    if !traits.iter().any(|value| value == trimmed) {
        traits.push(trimmed.to_string());
    }
}

/// Storage port for per-agent growth state. Implementations must scope keys by
/// tenant and organization and enforce optimistic concurrency on `version`.
pub trait AgentGrowthStore: Send + Sync {
    fn load(&self, key: &AgentGrowthKey) -> Result<Option<AgentGrowthState>, AgentGrowthError>;

    fn create(&self, state: &AgentGrowthState) -> Result<AgentGrowthState, AgentGrowthError>;

    fn save(
        &self,
        state: &AgentGrowthState,
        expected_version: i64,
    ) -> Result<AgentGrowthState, AgentGrowthError>;
}

impl<T: AgentGrowthStore + ?Sized> AgentGrowthStore for std::sync::Arc<T> {
    fn load(&self, key: &AgentGrowthKey) -> Result<Option<AgentGrowthState>, AgentGrowthError> {
        (**self).load(key)
    }

    fn create(&self, state: &AgentGrowthState) -> Result<AgentGrowthState, AgentGrowthError> {
        (**self).create(state)
    }

    fn save(
        &self,
        state: &AgentGrowthState,
        expected_version: i64,
    ) -> Result<AgentGrowthState, AgentGrowthError> {
        (**self).save(state, expected_version)
    }
}

/// Bounded concurrency-safe fallback store for local development/tests.
pub struct InMemoryAgentGrowthStore {
    capacity: usize,
    states: Mutex<BTreeMap<AgentGrowthKey, AgentGrowthState>>,
}

impl Default for InMemoryAgentGrowthStore {
    fn default() -> Self {
        Self::new()
    }
}

impl InMemoryAgentGrowthStore {
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_STORE_CAPACITY)
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            states: Mutex::new(BTreeMap::new()),
        }
    }

    pub fn len(&self) -> usize {
        self.states.lock().map(|states| states.len()).unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl AgentGrowthStore for InMemoryAgentGrowthStore {
    fn load(&self, key: &AgentGrowthKey) -> Result<Option<AgentGrowthState>, AgentGrowthError> {
        let states = self
            .states
            .lock()
            .map_err(|_| AgentGrowthError::Store("growth store lock poisoned".to_string()))?;
        Ok(states.get(key).cloned())
    }

    fn create(&self, state: &AgentGrowthState) -> Result<AgentGrowthState, AgentGrowthError> {
        state.validate()?;
        let key = state.key();
        let mut states = self
            .states
            .lock()
            .map_err(|_| AgentGrowthError::Store("growth store lock poisoned".to_string()))?;
        if let Some(existing) = states.get(&key) {
            return Ok(existing.clone());
        }
        if states.len() >= self.capacity {
            if let Some(oldest_key) = states
                .iter()
                .min_by(|left, right| {
                    left.1
                        .updated_at
                        .cmp(&right.1.updated_at)
                        .then_with(|| left.0.cmp(right.0))
                })
                .map(|(key, _)| key.clone())
            {
                states.remove(&oldest_key);
            }
        }
        states.insert(key, state.clone());
        Ok(state.clone())
    }

    fn save(
        &self,
        state: &AgentGrowthState,
        expected_version: i64,
    ) -> Result<AgentGrowthState, AgentGrowthError> {
        state.validate()?;
        let key = state.key();
        let mut states = self
            .states
            .lock()
            .map_err(|_| AgentGrowthError::Store("growth store lock poisoned".to_string()))?;
        let Some(existing) = states.get(&key).cloned() else {
            return Err(AgentGrowthError::VersionConflict {
                expected: expected_version,
                actual: -1,
            });
        };
        if existing.version != expected_version {
            return Err(AgentGrowthError::VersionConflict {
                expected: expected_version,
                actual: existing.version,
            });
        }
        if state.version <= existing.version {
            return Err(AgentGrowthError::VersionConflict {
                expected: expected_version,
                actual: state.version,
            });
        }
        states.insert(key, state.clone());
        Ok(state.clone())
    }
}

/// Application service around the pure growth transition and its store.
pub struct AgentGrowthService<S> {
    store: S,
    policy: AgentGrowthPolicy,
}

impl<S: AgentGrowthStore> AgentGrowthService<S> {
    pub fn new(store: S, policy: AgentGrowthPolicy) -> Result<Self, AgentGrowthError> {
        policy.validate()?;
        Ok(Self { store, policy })
    }

    pub fn policy(&self) -> &AgentGrowthPolicy {
        &self.policy
    }

    pub fn get_or_create(
        &self,
        key: &AgentGrowthKey,
        now: &str,
    ) -> Result<AgentGrowthState, AgentGrowthError> {
        if let Some(state) = self.store.load(key)? {
            return Ok(state);
        }
        let state = AgentGrowthState::new(key, now);
        self.store.create(&state)
    }

    pub fn apply_interaction(
        &self,
        key: &AgentGrowthKey,
        command: &AgentGrowthInteractionCommand,
        occurred_at: &str,
    ) -> Result<AgentGrowthInteractionOutcome, AgentGrowthError> {
        let mut attempt = 0usize;
        loop {
            let current = self.get_or_create(key, occurred_at)?;
            let outcome = apply_growth_interaction(&current, command, &self.policy, occurred_at)?;
            match self.store.save(&outcome.state, current.version) {
                Ok(saved) => {
                    return Ok(AgentGrowthInteractionOutcome {
                        state: saved,
                        ..outcome
                    });
                }
                Err(AgentGrowthError::VersionConflict { .. })
                    if attempt + 1 < MAX_APPLY_CONFLICT_RETRIES =>
                {
                    attempt += 1;
                }
                Err(error) => return Err(error),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> AgentGrowthKey {
        AgentGrowthKey::new(7, 3, "agent.pet.mochi")
    }

    fn command(kind: AgentGrowthInteractionKind) -> AgentGrowthInteractionCommand {
        AgentGrowthInteractionCommand {
            kind,
            idempotency_key: None,
            source: Some("test".to_string()),
            traits: Vec::new(),
        }
    }

    #[test]
    fn policy_validates_and_maps_thresholds() {
        let policy = AgentGrowthPolicy::default();
        assert!(policy.validate().is_ok());
        assert_eq!(policy.stage_for_experience(0), AgentGrowthStage::Egg);
        assert_eq!(policy.stage_for_experience(99), AgentGrowthStage::Egg);
        assert_eq!(
            policy.stage_for_experience(100),
            AgentGrowthStage::Hatchling
        );
        assert_eq!(policy.stage_for_experience(400), AgentGrowthStage::Juvenile);
        assert_eq!(policy.stage_for_experience(1_200), AgentGrowthStage::Adult);
        assert_eq!(policy.stage_for_experience(3_000), AgentGrowthStage::Elder);
        assert_eq!(policy.level_for_experience(0), 1);
        assert_eq!(policy.level_for_experience(100), 2);

        let mut invalid = AgentGrowthPolicy::default();
        invalid.hatchling_experience = 0;
        assert!(matches!(
            invalid.validate(),
            Err(AgentGrowthError::InvalidPolicy(_))
        ));
    }

    #[test]
    fn interaction_evolves_and_advances_level_deterministically() {
        let policy = AgentGrowthPolicy::default();
        let key = key();
        let now = "2026-12-28T00:00:00Z";
        let mut state = AgentGrowthState::new(&key, now);
        state.experience_points = 96;
        state.last_interaction_at = Some(now.to_string());
        let outcome = apply_growth_interaction(
            &state,
            &command(AgentGrowthInteractionKind::TaskComplete),
            &policy,
            now,
        )
        .expect("interaction");
        assert_eq!(outcome.stage_before, AgentGrowthStage::Egg);
        assert_eq!(outcome.stage_after, AgentGrowthStage::Hatchling);
        assert!(outcome.evolved);
        assert_eq!(outcome.experience_gained, 25);
        assert_eq!(outcome.state.stage, AgentGrowthStage::Hatchling);
        assert_eq!(outcome.state.level, 2);
        assert_eq!(outcome.state.satiety, 62);
        assert_eq!(outcome.state.energy, 70);
        assert!(outcome
            .state
            .traits
            .iter()
            .any(|trait_name| trait_name == "diligent"));
    }

    #[test]
    fn offline_decay_is_bounded_and_health_decays_only_when_critical() {
        let policy = AgentGrowthPolicy::default();
        let mut state = AgentGrowthState::new(&key(), "2026-12-28T00:00:00Z");
        state.satiety = 50;
        state.last_interaction_at = Some("2026-12-28T00:00:00Z".to_string());
        let outcome = apply_growth_interaction(
            &state,
            &command(AgentGrowthInteractionKind::Chat),
            &policy,
            "2026-12-30T00:00:00Z", // 48h later, decay capped at 24h
        )
        .expect("interaction");
        let expected_decay = policy.offline_decay_per_hour * policy.max_offline_decay_hours;
        assert_eq!(outcome.decay_applied, expected_decay * 4 + 20 + 12);
        assert_eq!(outcome.state.satiety, 50 - expected_decay);
        assert_eq!(outcome.state.health, 90 - 12);
        assert_eq!(outcome.state.mood, 70 - expected_decay + 8);
    }

    #[test]
    fn low_care_reduces_experience_but_never_blocks_recovery() {
        let policy = AgentGrowthPolicy::default();
        let mut state = AgentGrowthState::new(&key(), "2026-12-28T00:00:00Z");
        state.satiety = 5;
        let outcome = apply_growth_interaction(
            &state,
            &command(AgentGrowthInteractionKind::Feed),
            &policy,
            "2026-12-28T00:00:00Z",
        )
        .expect("feed");
        assert!(outcome.low_care_penalty);
        assert_eq!(outcome.experience_gained, 4);
        assert_eq!(outcome.state.satiety, 30);
    }

    #[test]
    fn state_values_clamp_and_stage_never_regresses() {
        let policy = AgentGrowthPolicy::default();
        let mut state = AgentGrowthState::new(&key(), "2026-12-28T00:00:00Z");
        state.stage = AgentGrowthStage::Adult;
        state.experience_points = 0;
        state.mood = 99;
        state.energy = 2;
        let outcome = apply_growth_interaction(
            &state,
            &command(AgentGrowthInteractionKind::Play),
            &policy,
            "2026-12-28T00:00:00Z",
        )
        .expect("play");
        assert_eq!(outcome.state.stage, AgentGrowthStage::Adult);
        assert!(!outcome.evolved);
        assert_eq!(outcome.state.mood, 100);
        assert_eq!(outcome.state.energy, 0);
    }

    #[test]
    fn traits_are_deduplicated_and_bounded() {
        let state = AgentGrowthState::new(&key(), "2026-12-28T00:00:00Z");
        let policy = AgentGrowthPolicy::default();
        let outcome = apply_growth_interaction(
            &state,
            &AgentGrowthInteractionCommand {
                kind: AgentGrowthInteractionKind::Chat,
                idempotency_key: None,
                source: None,
                traits: (0..(MAX_TRAITS + 5))
                    .map(|index| format!("trait-{index}"))
                    .collect(),
            },
            &policy,
            "2026-12-28T00:00:00Z",
        )
        .expect("chat");
        assert_eq!(outcome.state.traits.len(), MAX_TRAITS);
        assert!(outcome.state.traits.iter().any(|value| value == "social"));
    }

    #[test]
    fn store_round_trip_enforces_optimistic_concurrency_and_capacity() {
        let key = key();
        let store = InMemoryAgentGrowthStore::with_capacity(2);
        let mut state = AgentGrowthState::new(&key, "2026-12-28T00:00:00Z");
        let created = store.create(&state).expect("create");
        assert_eq!(created.version, 0);
        assert_eq!(store.create(&state).expect("idempotent"), created);

        state.version = 1;
        state.mood = 80;
        let saved = store.save(&state, 0).expect("save");
        assert_eq!(saved.mood, 80);
        assert!(matches!(
            store.save(&state, 0),
            Err(AgentGrowthError::VersionConflict { .. })
        ));

        let other_key = AgentGrowthKey::new(7, 3, "agent.pet.other");
        let other = AgentGrowthState::new(&other_key, "2026-12-28T00:00:01Z");
        store.create(&other).expect("other");
        let third_key = AgentGrowthKey::new(7, 3, "agent.pet.third");
        let third = AgentGrowthState::new(&third_key, "2026-12-28T00:00:03Z");
        store.create(&third).expect("third");
        assert_eq!(store.len(), 2);
    }

    #[test]
    fn service_applies_interaction_and_rejects_bad_timestamp() {
        let store = InMemoryAgentGrowthStore::new();
        let service =
            AgentGrowthService::new(store, AgentGrowthPolicy::default()).expect("service");
        let outcome = service
            .apply_interaction(
                &key(),
                &command(AgentGrowthInteractionKind::Chat),
                "2026-12-28T00:00:00Z",
            )
            .expect("service interaction");
        assert_eq!(outcome.state.agent_id, "agent.pet.mochi");
        assert_eq!(outcome.state.affection, 24);
        assert!(matches!(
            service.apply_interaction(
                &key(),
                &command(AgentGrowthInteractionKind::Chat),
                "not-a-timestamp"
            ),
            Err(AgentGrowthError::InvalidTimestamp(_))
        ));
    }
}
