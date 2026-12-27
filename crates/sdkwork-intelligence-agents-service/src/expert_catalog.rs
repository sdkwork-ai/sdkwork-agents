//! Expert catalog read model over the managed-agent schema.
//!
//! The SDKWork expert catalog stores every expert as an ordinary managed agent
//! (`ai_agent`, `agent.expert.<slug>`) grouped by an `ai_agent_category` row
//! (`expert-<division>`), plus three aggregates defined by migration `0010`:
//! `ai_expert_team`, `ai_expert_team_member` and `ai_expert_persona`. The
//! market's editorial layer from migration `0011` adds `ai_expert_profile`
//! (usage count, badge, catalog order, publish time) and the curated
//! collections `ai_expert_collection` / `ai_expert_collection_item`.
//!
//! The catalog is authored in `sdkwork-specs/specs/expert-catalog` and seeded by
//! `scripts/generate-expert-seeds.mjs`; this module only reads it. It follows the
//! managed category catalog's store pattern: [`InMemoryExpertCatalogStore`] for
//! local development and contract tests, and
//! [`PostgresExpertCatalogStore`] over the canonical tables for
//! server-authoritative deployments.

use std::collections::{BTreeSet, HashMap};
use std::sync::Mutex;

use sdkwork_agent_kernel::{KernelError, KernelResult};
use sdkwork_featured_contract::{FeaturedShelfItemRecord, FeaturedShelfRecord};
use sdkwork_utils_rust::data_visibility::VisibilityViewer;
use serde::{Deserialize, Serialize};

#[cfg(feature = "postgres-sync")]
use sqlx::Row;

#[cfg(feature = "postgres-sync")]
use std::sync::Arc;

#[cfg(feature = "postgres-sync")]
use sdkwork_web_bootstrap::{CatalogCache, CatalogLoader, CatalogRefreshConfig, CatalogRefresher};

#[cfg(feature = "postgres-sync")]
use crate::id::AgentIdGenerator as _;
#[cfg(feature = "postgres-sync")]
use crate::postgres_sync_pool::BlockingPostgresPool;

/// Catalog locale ids carried by the persona rows.
pub const EXPERT_CATALOG_LOCALES: [&str; 2] = ["zh-CN", "en-US"];
/// Locale served when the requested persona is absent.
pub const EXPERT_CATALOG_DEFAULT_LOCALE: &str = "zh-CN";

/// One expert division (the catalog taxonomy level).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpertDivisionRecord {
    /// The bare catalog division code (`academic`), not the storage category
    /// code (`expert-academic`). Expert records carry the same value, so a
    /// consumer's category filter compares one vocabulary.
    pub code: String,
    /// Default-locale (`zh-CN`) display name.
    pub name: String,
    /// English display name.
    pub name_en: String,
    pub sort_order: i32,
    pub expert_count: u64,
}

/// One expert summary: the managed agent's stable identity, display data and
/// the market profile joined from `ai_expert_profile`.
///
/// The profile columns are optional at the database level, so an expert
/// without a profile row serves `usageCount: 0`, `badgeCode: null`,
/// `sortOrder: 0` and `publishedAt: null`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpertRecord {
    pub slug: String,
    pub agent_id: String,
    /// Default-locale (`zh-CN`) display name.
    pub name: String,
    /// English display name.
    pub name_en: String,
    /// Default-locale (`zh-CN`) description.
    pub description: String,
    /// English description.
    pub description_en: String,
    pub emoji: String,
    pub division_code: String,
    pub tags: Vec<String>,
    /// Curated editorial usage figure — never telemetry.
    pub usage_count: i32,
    pub badge_code: Option<String>,
    /// Catalog order of the expert inside its division.
    pub sort_order: i32,
    pub published_at: Option<String>,
    /// IAM role codes allowed to see this expert; empty means every role.
    pub allowed_role_codes: Vec<String>,
}

/// One source expert linked to its tenant-global public-market clone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpertPublicMarketPublicationRecord {
    pub source_slug: String,
    pub source_agent_id: String,
    pub public_slug: String,
    pub public_agent_id: String,
}

/// The filters of one catalog page read, resolved before the page is selected.
///
/// Pushing both into the page statement is what keeps `totalItems` exact: the
/// count and the page describe the same row set. `viewer_role_codes` is
/// [`None`] when the tenant's role restriction is off; otherwise the page keeps
/// rows whose `allowed_role_codes` is empty or intersects the list.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ExpertPageFilter {
    /// Bare division code (`design`), already normalized from `expert-<code>`.
    pub division_code: Option<String>,
    /// The viewer's role codes while the tenant restriction is on.
    pub viewer_role_codes: Option<Vec<String>>,
}

impl ExpertPageFilter {
    /// Whether one in-memory catalog row matches this filter.
    fn matches(&self, expert: &ExpertRecord) -> bool {
        if let Some(division) = self.division_code.as_deref() {
            if expert.division_code != division {
                return false;
            }
        }
        match self.viewer_role_codes.as_deref() {
            None => true,
            Some(roles) => VisibilityViewer::new(roles.iter().cloned()).allows(
                !expert.allowed_role_codes.is_empty(),
                &expert.allowed_role_codes,
            ),
        }
    }
}

/// One page of the expert catalog plus the exact number of rows the same
/// filters match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpertPageRecord {
    pub items: Vec<ExpertRecord>,
    pub total_items: u64,
}

/// Expert catalog counters for one [`ExpertPageFilter`] in one resolved scope.
///
/// `total` counts every matching expert; `featured` counts matching experts
/// whose `badge_code` is present and non-blank after trimming.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ExpertSummaryRecord {
    pub total: u64,
    pub featured: u64,
}

/// Count one already-filtered expert row set.
pub(crate) fn summarize_expert_rows<'a>(
    rows: impl Iterator<Item = &'a ExpertRecord>,
) -> ExpertSummaryRecord {
    let mut summary = ExpertSummaryRecord::default();
    for expert in rows {
        summary.total = summary.total.saturating_add(1);
        if expert
            .badge_code
            .as_deref()
            .is_some_and(|badge| !badge.trim().is_empty())
        {
            summary.featured = summary.featured.saturating_add(1);
        }
    }
    summary
}

/// One immutable snapshot of the whole published expert catalog of one scope.
///
/// The market is a seeded catalog of a few hundred experts, so the entire
/// catalog fits in process memory. Serving a page from the snapshot turns the
/// unfiltered read into one filtered slice and keeps the statement's semantics:
/// the rows keep the creation-time order (`created_at DESC`, `id DESC`) they
/// were read in, and the division and viewer-role filters are the same in-memory
/// predicate the page statement applies ([`ExpertPageFilter::matches`]), so a
/// page and its total describe the same row set they described in SQL.
///
/// The snapshot is scope tagged: the catalog tables are tenant and organization
/// scoped, so a reader serves from the snapshot only when the request scope is
/// the scope the snapshot was filled for, and otherwise keeps reading the
/// statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpertCatalogSnapshot {
    /// Tenant the snapshot was filled for.
    pub tenant_id: u64,
    /// Organization the snapshot was filled for.
    pub organization_id: u64,
    /// Every published expert of the scope, in creation-time order.
    pub rows: Vec<ExpertRecord>,
    /// `slug` mapped to its index in [`Self::rows`].
    pub by_slug: HashMap<String, usize>,
    /// The division taxonomy with its expert counts.
    pub divisions: Vec<ExpertDivisionRecord>,
    /// The revision this snapshot represents; monotonic per process.
    pub generation: u64,
}

impl ExpertCatalogSnapshot {
    /// Build one snapshot and index its rows by slug.
    pub fn new(
        tenant_id: u64,
        organization_id: u64,
        rows: Vec<ExpertRecord>,
        divisions: Vec<ExpertDivisionRecord>,
        generation: u64,
    ) -> Self {
        let by_slug = rows
            .iter()
            .enumerate()
            .map(|(index, row)| (row.slug.clone(), index))
            .collect();
        Self {
            tenant_id,
            organization_id,
            rows,
            by_slug,
            divisions,
            generation,
        }
    }

    /// Whether this snapshot describes the requested tenant scope.
    pub fn covers(&self, tenant_id: u64, organization_id: u64) -> bool {
        self.tenant_id == tenant_id && self.organization_id == organization_id
    }

    /// One expert row by catalog slug.
    pub fn expert(&self, slug: &str) -> Option<&ExpertRecord> {
        self.by_slug
            .get(slug)
            .and_then(|index| self.rows.get(*index))
    }

    /// Slice one catalog page out of the snapshot with the page statement's
    /// `LIMIT`/`OFFSET` arithmetic.
    ///
    /// `total_items` is the number of rows the filters match, which is what
    /// `count(*) OVER ()` and [`EXPERT_PAGE_COUNT_SQL`] report for the same row
    /// set, so a page past the end still carries the exact total instead of
    /// falling back to a count statement.
    pub fn expert_page(
        &self,
        filter: &ExpertPageFilter,
        page: i64,
        page_size: i64,
    ) -> ExpertPageRecord {
        let page_size = page_size.max(1);
        let offset = (page.max(1) - 1).saturating_mul(page_size) as usize;
        let matching = self
            .rows
            .iter()
            .filter(|row| filter.matches(row))
            .collect::<Vec<_>>();
        let total_items = matching.len() as u64;
        ExpertPageRecord {
            items: matching
                .into_iter()
                .skip(offset)
                .take(page_size as usize)
                .cloned()
                .collect(),
            total_items,
        }
    }
}

/// One localized expert persona body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpertPersonaRecord {
    pub id: i64,
    pub created_at: String,
    pub expert_agent_id: String,
    pub expert_slug: String,
    pub locale: String,
    pub persona_text: String,
    pub content_sha256: String,
}

/// One ordered expert-team member, both display locales.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpertTeamMemberRow {
    pub expert_agent_id: String,
    pub expert_slug: String,
    pub position: i32,
    pub duty: String,
    pub duty_en: String,
    pub instructions: String,
    pub instructions_en: String,
}

/// One expert team, both display locales and its ordered members.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpertTeamRow {
    pub id: i64,
    pub created_at: String,
    pub team_id: String,
    /// The team's catalog division stored as an `ai_agent_category` code
    /// (`expert-<division>`). Cross-division builtin teams leave it `None`.
    pub category_code: Option<String>,
    /// The team's own avatar locator: a Drive node reference
    /// (`drive://spaces/<space>/nodes/<node>`) or an `https://` URL.
    /// `None` means no avatar was uploaded and clients render the
    /// deterministic fallback; the catalog never stores a placeholder image.
    pub avatar_uri: Option<String>,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    pub tags: Vec<String>,
    pub tags_en: Vec<String>,
    pub goal: String,
    pub goal_en: String,
    /// The team's shared constraints. Authored in one language: the catalog
    /// spec carries a single `constraints` string per team.
    pub constraints: String,
    pub delivery_requirements: String,
    pub delivery_requirements_en: String,
    pub examples: Vec<String>,
    pub examples_en: Vec<String>,
    pub coordinator_mode: String,
    pub coordinator_template_id: String,
    /// A custom coordinator's own prompt. Template coordinators leave it empty:
    /// the package resolves their text from `coordinator_template_id`.
    pub coordinator_prompt: String,
    pub sort_order: i32,
    /// IAM role codes allowed to see this team; empty means every role.
    pub allowed_role_codes: Vec<String>,
    pub members: Vec<ExpertTeamMemberRow>,
}

impl ExpertTeamRow {
    /// The localized (name, description, tags, goal, delivery, examples) slice.
    pub fn localized(&self, locale: &str) -> (&str, &str, &[String], &str, &str, &[String]) {
        if locale == "en-US" {
            (
                &self.name_en,
                &self.description_en,
                &self.tags_en,
                &self.goal_en,
                &self.delivery_requirements_en,
                &self.examples_en,
            )
        } else {
            (
                &self.name,
                &self.description,
                &self.tags,
                &self.goal,
                &self.delivery_requirements,
                &self.examples,
            )
        }
    }
}

impl ExpertTeamMemberRow {
    /// The localized (duty, instructions) pair.
    pub fn localized(&self, locale: &str) -> (&str, &str) {
        if locale == "en-US" {
            (&self.duty_en, &self.instructions_en)
        } else {
            (&self.duty, &self.instructions)
        }
    }
}

/// One ordered member of a curated expert collection, both display locales.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpertCollectionItemRow {
    pub expert_agent_id: String,
    pub expert_slug: String,
    pub position: i32,
    pub label: String,
    pub label_en: String,
    /// Optional copy that overrides the expert's own description on this shelf.
    pub display_description: Option<String>,
    /// Whether a one-click collection install includes this expert.
    pub install_with_collection: bool,
}

/// One curated expert collection (the market's featured shelf), both display
/// locales and its ordered members.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpertCollectionRow {
    pub id: i64,
    pub created_at: String,
    pub uuid: String,
    pub tenant_id: u64,
    pub organization_id: u64,
    pub collection_code: String,
    /// Presentation intent: `item` (exactly one member) or `collection`.
    pub kind: String,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    pub cover_key: String,
    pub artwork_url: Option<String>,
    pub visibility: String,
    pub allowed_role_codes: Vec<String>,
    pub version: u64,
    pub sort_order: i32,
    pub items: Vec<ExpertCollectionItemRow>,
}

impl ExpertCollectionRow {
    /// The localized (name, description) pair.
    pub fn localized(&self, locale: &str) -> (&str, &str) {
        if locale == "en-US" {
            (&self.name_en, &self.description_en)
        } else {
            (&self.name, &self.description)
        }
    }
}

impl ExpertCollectionItemRow {
    /// The localized member label.
    pub fn localized(&self, locale: &str) -> &str {
        if locale == "en-US" {
            &self.label_en
        } else {
            &self.label
        }
    }
}

/// One member of a curated shelf being written.
///
/// The member key is the owning catalog's stable business key; for the expert
/// catalog it is the expert's managed-agent id (`agent.expert.<slug>`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpertFeaturedShelfMemberCommand {
    pub item_key: String,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default = "default_true")]
    pub install_with_collection: bool,
    pub display_name: Option<String>,
    pub display_description: Option<String>,
}

/// One curated shelf being placed or replaced over the expert collections.
///
/// The whole shelf arrives at once — copy, presentation kind and the ordered
/// members — so replacing the member set is one idempotent request.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpertFeaturedShelfCommand {
    /// `expert`; kept on the body because the unified command carries it.
    #[serde(default)]
    pub scope: String,
    /// Stable handle inside the scope (`collection-<slug>` for the expert
    /// catalog).
    #[serde(default)]
    pub shelf_code: String,
    /// `item` (one card) or `collection` (a card that opens its members).
    pub kind: String,
    pub title: String,
    pub description: Option<String>,
    #[serde(default = "empty_json_object")]
    pub title_locales: serde_json::Value,
    #[serde(default = "empty_json_object")]
    pub description_locales: serde_json::Value,
    pub artwork_url: Option<String>,
    #[serde(default)]
    pub sort_order: i32,
    /// `private`, `organization`, `tenant` or `public`.
    pub visibility: Option<String>,
    #[serde(default)]
    pub allowed_role_codes: Vec<String>,
    pub members: Vec<ExpertFeaturedShelfMemberCommand>,
    /// Optional optimistic-concurrency token (decimal string).
    pub expected_version: Option<String>,
}

/// Coordinator modes the catalog accepts for a team.
pub const EXPERT_TEAM_COORDINATOR_MODES: [&str; 2] = ["template", "custom"];

/// Coordinator templates a `template` coordinator may name. The list mirrors
/// the `ck_ai_expert_team_coordinator_template` database constraint.
pub const EXPERT_TEAM_COORDINATOR_TEMPLATES: [&str; 6] = [
    "general",
    "product",
    "technical",
    "content",
    "data",
    "research",
];

/// One ordered member of an expert team being created or replaced.
///
/// Only the catalog slug travels on the wire: the server resolves the managed
/// agent id (`agent.expert.<slug>`) from the tenant's own expert catalog, so an
/// administration client can never point a team at an agent it does not own.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpertTeamMemberCommand {
    pub expert_slug: String,
    pub duty: String,
    #[serde(default)]
    pub instructions: String,
}

/// One expert team being created or replaced over the catalog tables.
///
/// The body is single-language: the request's `locale` decides which stored
/// locale the text replaces, and the other locale keeps whatever the catalog
/// already held. `teamId` is only read on create — the update route carries it
/// in the path.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpertTeamCommand {
    #[serde(default)]
    pub team_id: String,
    /// The team's catalog division. The wire value is the bare catalog code
    /// (`academic`); the server persists `expert-<division>`. Absent keeps the
    /// stored division on update and creates an unclassified team; an empty
    /// string clears it.
    #[serde(default)]
    pub division_code: Option<String>,
    /// The team's avatar locator. Absent keeps the stored avatar on update
    /// (so a content edit from a client that predates avatars never wipes
    /// one); a present empty string (or null) clears it; a present value
    /// must be a Drive node reference or an `https://` URL.
    #[serde(default)]
    pub avatar_uri: Option<String>,
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub goal: String,
    #[serde(default)]
    pub constraints: String,
    pub delivery_requirements: String,
    #[serde(default)]
    pub examples: Vec<String>,
    pub coordinator_mode: String,
    #[serde(default)]
    pub coordinator_template_id: String,
    #[serde(default)]
    pub coordinator_prompt: String,
    /// Catalog position. Absent keeps the stored position on update and `0` on
    /// create, so a content edit never reorders the catalog by accident.
    #[serde(default)]
    pub sort_order: Option<i32>,
    #[serde(default)]
    pub allowed_role_codes: Vec<String>,
    pub members: Vec<ExpertTeamMemberCommand>,
}

/// Whether `value` is a business team id (`team-<slug>`).
///
/// Mirrors the `ck_ai_expert_team_id` database constraint.
pub fn valid_team_id(value: &str) -> bool {
    let Some(rest) = value.strip_prefix("team-") else {
        return false;
    };
    let mut chars = rest.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_lowercase() {
        return false;
    }
    let tail = chars.as_str();
    tail.len() <= 63
        && tail
            .chars()
            .all(|value| value.is_ascii_lowercase() || value.is_ascii_digit() || value == '-')
}

/// Longest avatar locator the `avatar_uri` column accepts.
pub const EXPERT_TEAM_AVATAR_URI_MAX_CHARS: usize = 2048;

/// Whether `value` (already trimmed, non-empty) is an avatar locator the
/// catalog accepts: a Drive node reference
/// `drive://spaces/<space>/nodes/<node>` (both segments non-empty and
/// slash/whitespace free) or an `https://` URL without whitespace.
///
/// Mirrors the `ck_ai_expert_team_avatar_uri` database constraint, so an
/// in-memory write fails the same way a database write would.
pub fn valid_team_avatar_uri(value: &str) -> bool {
    if value.chars().count() > EXPERT_TEAM_AVATAR_URI_MAX_CHARS
        || value.chars().any(char::is_whitespace)
    {
        return false;
    }
    if let Some(rest) = value.strip_prefix("drive://spaces/") {
        let Some((space, node)) = rest.split_once("/nodes/") else {
            return false;
        };
        return !space.is_empty()
            && !space.contains('/')
            && !node.is_empty()
            && !node.contains('/');
    }
    value
        .strip_prefix("https://")
        .is_some_and(|rest| !rest.is_empty())
}

/// Reject a text field whose trimmed or raw length breaks its column bound.
fn require_text(field: &str, value: &str, max_chars: usize, allow_empty: bool) -> KernelResult<()> {
    let raw = value.chars().count();
    if raw > max_chars {
        return Err(KernelError::validation(format!(
            "{field} must be at most {max_chars} characters"
        )));
    }
    if !allow_empty && value.trim().is_empty() {
        return Err(KernelError::validation(format!(
            "{field} must not be empty"
        )));
    }
    Ok(())
}

/// Validate a create/replace command before it reaches a store.
///
/// The rules mirror the `ai_expert_team` / `ai_expert_team_member` check
/// constraints, so a local-development (in-memory) write fails the same way a
/// database write would instead of only failing in production.
pub fn validate_expert_team_command(command: &ExpertTeamCommand) -> KernelResult<()> {
    if !command.team_id.trim().is_empty() && !valid_team_id(command.team_id.trim()) {
        return Err(KernelError::validation(
            "teamId must match ^team-[a-z][a-z0-9-]{0,63}$",
        ));
    }
    require_text("name", &command.name, 255, false)?;
    if let Some(division) = command.division_code.as_deref() {
        let division = division.trim();
        if !division.is_empty()
            && (division.len() > 63
                || !division.chars().all(|value| {
                    value.is_ascii_lowercase() || value.is_ascii_digit() || value == '-'
                }))
        {
            return Err(KernelError::validation(
                "divisionCode must match ^[a-z][a-z0-9-]{0,63}$",
            ));
        }
    }
    if let Some(avatar_uri) = command.avatar_uri.as_deref() {
        let avatar_uri = avatar_uri.trim();
        if !avatar_uri.is_empty() && !valid_team_avatar_uri(avatar_uri) {
            return Err(KernelError::validation(
                "avatarUri must be a drive://spaces/<space>/nodes/<node> reference or an https:// URL",
            ));
        }
    }
    require_text("description", &command.description, 1000, false)?;
    require_text("goal", &command.goal, 4000, false)?;
    require_text("constraints", &command.constraints, 2000, true)?;
    require_text(
        "deliveryRequirements",
        &command.delivery_requirements,
        1000,
        false,
    )?;
    require_text(
        "coordinatorPrompt",
        &command.coordinator_prompt,
        12_000,
        true,
    )?;
    if !EXPERT_TEAM_COORDINATOR_MODES.contains(&command.coordinator_mode.trim()) {
        return Err(KernelError::validation(
            "coordinatorMode must be template or custom",
        ));
    }
    if command.coordinator_mode.trim() == "custom" {
        require_text(
            "coordinatorPrompt",
            &command.coordinator_prompt,
            12_000,
            false,
        )?;
    } else if command.coordinator_template_id.trim().is_empty()
        || !EXPERT_TEAM_COORDINATOR_TEMPLATES.contains(&command.coordinator_template_id.trim())
    {
        return Err(KernelError::validation(
            "coordinatorTemplateId must be one of general, product, technical, content, data, research",
        ));
    }
    if let Some(sort_order) = command.sort_order {
        if !(0..=9999).contains(&sort_order) {
            return Err(KernelError::validation(
                "sortOrder must be between 0 and 9999",
            ));
        }
    }
    if command.members.is_empty() {
        return Err(KernelError::validation("a team needs at least one member"));
    }
    if command.members.len() > 64 {
        return Err(KernelError::validation("a team carries at most 64 members"));
    }
    let mut seen: Vec<&str> = Vec::with_capacity(command.members.len());
    for member in &command.members {
        let slug = member.expert_slug.trim();
        if slug.is_empty() || slug.len() > 120 {
            return Err(KernelError::validation(
                "member expertSlug must be 1..=120 characters",
            ));
        }
        if !slug.chars().all(|value| {
            value.is_ascii_lowercase() || value.is_ascii_digit() || matches!(value, '.' | '-')
        }) {
            return Err(KernelError::validation(format!(
                "invalid member expertSlug: {}",
                member.expert_slug
            )));
        }
        if seen.iter().any(|existing| *existing == slug) {
            return Err(KernelError::validation(format!(
                "member expertSlug {slug} appears twice"
            )));
        }
        seen.push(slug);
        require_text("member duty", &member.duty, 255, false)?;
        require_text("member instructions", &member.instructions, 8000, false)?;
    }
    Ok(())
}

/// Merge one single-language command into the stored bilingual team shape.
///
/// `resolved_members` arrives in command order as `(expert_agent_id,
/// expert_slug)` pairs; the server resolves them from its own catalog so the
/// agent id is never taken from the request. Text in the request's locale
/// replaces that locale's column while the other locale keeps its stored text,
/// which keeps a Chinese edit from wiping an English translation (and the
/// reverse). Catalog order and the governance columns that are not part of the
/// content body are carried from `existing` when the command omits them.
pub fn team_row_from_command(
    existing: Option<&ExpertTeamRow>,
    command: &ExpertTeamCommand,
    resolved_members: &[(String, String)],
    locale: &str,
) -> ExpertTeamRow {
    let english = locale == "en-US";
    let text = |value: &str| value.trim().to_owned();
    let list = |values: &[String]| {
        values
            .iter()
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let pair = |edited: String, stored: Option<&String>| -> (String, String) {
        if english {
            (stored.cloned().unwrap_or_else(|| edited.clone()), edited)
        } else {
            (edited.clone(), stored.cloned().unwrap_or(edited))
        }
    };
    let name = pair(text(&command.name), existing.map(|team| &team.name));
    let description = pair(
        text(&command.description),
        existing.map(|team| &team.description),
    );
    let goal = pair(text(&command.goal), existing.map(|team| &team.goal));
    let delivery = pair(
        text(&command.delivery_requirements),
        existing.map(|team| &team.delivery_requirements),
    );
    let tags = list(&command.tags);
    let tags_pair = if english {
        (
            existing
                .map(|team| team.tags.clone())
                .unwrap_or_else(|| tags.clone()),
            tags,
        )
    } else {
        (
            tags.clone(),
            existing.map(|team| team.tags_en.clone()).unwrap_or(tags),
        )
    };
    let examples = list(&command.examples);
    let examples_pair = if english {
        (
            existing
                .map(|team| team.examples.clone())
                .unwrap_or_else(|| examples.clone()),
            examples,
        )
    } else {
        (
            examples.clone(),
            existing
                .map(|team| team.examples_en.clone())
                .unwrap_or(examples),
        )
    };
    let members = resolved_members
        .iter()
        .enumerate()
        .map(|(position, (agent_id, slug))| {
            let command_member = command
                .members
                .iter()
                .find(|member| member.expert_slug.trim() == slug.as_str());
            let duty = command_member
                .map(|member| text(&member.duty))
                .unwrap_or_default();
            let instructions = command_member
                .map(|member| text(&member.instructions))
                .unwrap_or_default();
            let stored = existing.and_then(|team| {
                team.members
                    .iter()
                    .find(|member| member.expert_slug == *slug)
            });
            let duty_pair = if english {
                (
                    stored
                        .map(|member| member.duty.clone())
                        .unwrap_or_else(|| duty.clone()),
                    duty,
                )
            } else {
                (
                    duty.clone(),
                    stored.map(|member| member.duty_en.clone()).unwrap_or(duty),
                )
            };
            let instructions_pair = if english {
                (
                    stored
                        .map(|member| member.instructions.clone())
                        .unwrap_or_else(|| instructions.clone()),
                    instructions,
                )
            } else {
                (
                    instructions.clone(),
                    stored
                        .map(|member| member.instructions_en.clone())
                        .unwrap_or(instructions),
                )
            };
            ExpertTeamMemberRow {
                expert_agent_id: agent_id.clone(),
                expert_slug: slug.clone(),
                position: position as i32,
                duty: duty_pair.0,
                duty_en: duty_pair.1,
                instructions: instructions_pair.0,
                instructions_en: instructions_pair.1,
            }
        })
        .collect::<Vec<_>>();

    ExpertTeamRow {
        id: existing.map(|team| team.id).unwrap_or(0),
        created_at: existing
            .map(|team| team.created_at.clone())
            .unwrap_or_default(),
        team_id: if command.team_id.trim().is_empty() {
            existing
                .map(|team| team.team_id.clone())
                .unwrap_or_default()
        } else {
            command.team_id.trim().to_owned()
        },
        category_code: match command.division_code.as_deref().map(str::trim) {
            // An explicit empty division clears a classification; an absent
            // field keeps what the stored team already had.
            Some("") => None,
            Some(division) => Some(format!("expert-{division}")),
            None => existing.and_then(|team| team.category_code.clone()),
        },
        avatar_uri: match command.avatar_uri.as_deref().map(str::trim) {
            // Same tri-state as the division: absent keeps the stored
            // avatar, an explicit empty value clears it, a value replaces
            // it. The avatar is locale-independent, so no per-locale pair
            // is involved.
            Some("") => None,
            Some(avatar_uri) => Some(avatar_uri.to_owned()),
            None => existing.and_then(|team| team.avatar_uri.clone()),
        },
        name: name.0,
        name_en: name.1,
        description: description.0,
        description_en: description.1,
        tags: tags_pair.0,
        tags_en: tags_pair.1,
        goal: goal.0,
        goal_en: goal.1,
        // Authored in one language by the catalog: replaced verbatim.
        constraints: text(&command.constraints),
        delivery_requirements: delivery.0,
        delivery_requirements_en: delivery.1,
        examples: examples_pair.0,
        examples_en: examples_pair.1,
        coordinator_mode: command.coordinator_mode.trim().to_owned(),
        coordinator_template_id: command.coordinator_template_id.trim().to_owned(),
        coordinator_prompt: text(&command.coordinator_prompt),
        sort_order: command
            .sort_order
            .or_else(|| existing.map(|team| team.sort_order))
            .unwrap_or(0),
        allowed_role_codes: command.allowed_role_codes.clone(),
        members,
    }
}

/// A unified [`FeaturedShelfRecord`] plus the expert catalog's own governance
/// columns.
///
/// The presentation fields are flattened, so a consumer that renders the shared
/// contract sees exactly [`FeaturedShelfRecord`]; the expert administration
/// surface additionally receives the visibility/role policy and the row version
/// it must send back on the next edit.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpertFeaturedShelfRecord {
    #[serde(flatten)]
    pub shelf: FeaturedShelfRecord,
    pub visibility: String,
    pub allowed_role_codes: Vec<String>,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub version: u64,
}

/// Presentation kinds a curated shelf can declare.
pub const EXPERT_FEATURED_KINDS: [&str; 2] = ["item", "collection"];
/// Visibility scopes a curated shelf can declare.
pub const EXPERT_FEATURED_VISIBILITIES: [&str; 4] = ["private", "organization", "tenant", "public"];

fn default_true() -> bool {
    true
}

fn empty_json_object() -> serde_json::Value {
    serde_json::json!({})
}

/// Validate one shelf before it is stored.
///
/// A shelf is either a single placement or a collection, so `kind` and the
/// member count must agree: an `item` shelf holds exactly one member, a
/// `collection` at least one. Member keys are unique and are the only handle the
/// catalog resolves, so they must be present and well formed.
pub fn validate_featured_shelf_command(command: &ExpertFeaturedShelfCommand) -> KernelResult<()> {
    if !command.scope.is_empty() && command.scope != "expert" {
        return Err(KernelError::validation(format!(
            "unsupported featured scope: {}",
            command.scope
        )));
    }
    validate_shelf_code(&command.shelf_code)?;
    if !EXPERT_FEATURED_KINDS.contains(&command.kind.as_str()) {
        return Err(KernelError::validation(format!(
            "unsupported featured kind: {}",
            command.kind
        )));
    }
    let title = command.title.trim();
    if title.is_empty() {
        return Err(KernelError::validation("featured shelf title is required"));
    }
    if title.chars().count() > 255 {
        return Err(KernelError::validation(
            "featured shelf title is longer than 255 characters",
        ));
    }
    if command
        .description
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| value.chars().count() > 1000)
    {
        return Err(KernelError::validation(
            "featured shelf description is longer than 1000 characters",
        ));
    }
    if !command.title_locales.is_object() || !command.description_locales.is_object() {
        return Err(KernelError::validation(
            "featured shelf locale maps must be JSON objects",
        ));
    }
    if command
        .artwork_url
        .as_deref()
        .is_some_and(|value| value.chars().count() > 1024)
    {
        return Err(KernelError::validation(
            "featured shelf artwork url is longer than 1024 characters",
        ));
    }
    if let Some(visibility) = command.visibility.as_deref() {
        if !EXPERT_FEATURED_VISIBILITIES.contains(&visibility) {
            return Err(KernelError::validation(format!(
                "unsupported featured visibility: {visibility}"
            )));
        }
    }
    for role_code in &command.allowed_role_codes {
        if !valid_role_code(role_code) {
            return Err(KernelError::validation(format!(
                "invalid featured shelf role code: {role_code}"
            )));
        }
    }
    if command.members.is_empty() {
        return Err(KernelError::validation(
            "a featured shelf needs at least one member",
        ));
    }
    if command.members.len() > 64 {
        return Err(KernelError::validation(
            "a featured shelf holds at most 64 members",
        ));
    }
    if command.kind == "item" && command.members.len() != 1 {
        return Err(KernelError::validation(
            "an item shelf holds exactly one member",
        ));
    }
    let mut seen = BTreeSet::new();
    for member in &command.members {
        if !valid_expert_agent_id(&member.item_key) {
            return Err(KernelError::validation(format!(
                "invalid featured member expert agent id: {}",
                member.item_key
            )));
        }
        if !seen.insert(member.item_key.as_str()) {
            return Err(KernelError::validation(format!(
                "duplicate featured member: {}",
                member.item_key
            )));
        }
        if member.sort_order < 0 {
            return Err(KernelError::validation(
                "featured member sort order must not be negative",
            ));
        }
    }
    if let Some(expected) = command.expected_version.as_deref() {
        expected
            .parse::<u64>()
            .map_err(|_| KernelError::validation("expectedVersion must be a decimal string"))?;
    }
    Ok(())
}

/// The expert collection table stores a stable `collection-<slug>` code.
pub fn validate_shelf_code(value: &str) -> KernelResult<()> {
    let suffix = value.strip_prefix("collection-").ok_or_else(|| {
        KernelError::validation(
            "featured shelf code must start with `collection-` for the expert catalog",
        )
    })?;
    let mut chars = suffix.chars();
    let first_is_letter = chars.next().is_some_and(|value| value.is_ascii_lowercase());
    let rest_is_valid =
        chars.all(|value| value.is_ascii_lowercase() || value.is_ascii_digit() || value == '-');
    if !first_is_letter || !rest_is_valid || suffix.len() > 64 || value.len() > 128 {
        return Err(KernelError::validation(format!(
            "invalid featured shelf code: {value}"
        )));
    }
    Ok(())
}

fn valid_expert_agent_id(value: &str) -> bool {
    let Some(slug) = value.strip_prefix("agent.expert.") else {
        return false;
    };
    !slug.is_empty()
        && slug.len() <= 112
        && slug.starts_with(|character: char| {
            character.is_ascii_lowercase() || character.is_ascii_digit()
        })
        && slug.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || character == '.'
                || character == '-'
        })
}

/// Maximum catalog slug length that still fits the managed-agent identity
/// (`agent.expert.<slug>` <= 128 characters).
const PUBLIC_IMPORT_EXPERT_SLUG_MAX: usize = 112;

/// Deterministic slug of one imported public expert inside an organization.
///
/// `ai_agent` identities are unique per tenant (`uk_ai_agent_tenant_agent_id`),
/// so an organization clone cannot reuse the tenant-global slug. Deriving the
/// clone slug from the source slug and the target organization id keeps a
/// repeated import a conflict and lets shelf import reuse an already cloned
/// expert deterministically.
pub(crate) fn public_import_expert_slug(organization_id: u64, source_slug: &str) -> String {
    let suffix = format!("-org-{organization_id}");
    let max_base = PUBLIC_IMPORT_EXPERT_SLUG_MAX.saturating_sub(suffix.len());
    let sanitized = source_slug
        .chars()
        .map(|character| {
            if character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-' {
                character
            } else {
                '-'
            }
        })
        .collect::<String>();
    let mut base = sanitized
        .trim_matches('-')
        .chars()
        .take(max_base)
        .collect::<String>();
    base = base.trim_end_matches('-').to_owned();
    if base.is_empty() {
        base = "expert".to_owned();
    }
    format!("{base}{suffix}")
}

/// Deterministic slug of one published public-market expert clone.
///
/// Organization experts are published into the verified tenant's tenant-global
/// tier (`organization_id = 0`) without colliding with the source row's
/// tenant-wide unique `agent_id`/`code`. Deriving the clone slug from the source
/// slug and the publishing organization keeps repeated publishes and the
/// derived clone identity deterministic.
pub(crate) fn public_publish_expert_slug(organization_id: u64, source_slug: &str) -> String {
    let suffix = format!("-public-{organization_id}");
    let max_base = PUBLIC_IMPORT_EXPERT_SLUG_MAX.saturating_sub(suffix.len());
    let sanitized = source_slug
        .chars()
        .map(|character| {
            if character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-' {
                character
            } else {
                '-'
            }
        })
        .collect::<String>();
    let mut base = sanitized
        .trim_matches('-')
        .chars()
        .take(max_base)
        .collect::<String>();
    base = base.trim_end_matches('-').to_owned();
    if base.is_empty() {
        base = "expert".to_owned();
    }
    format!("{base}{suffix}")
}

/// Manifest rewrite of one public expert clone: its identity fields point at
/// the new organization-owned managed agent while every other authored field
/// is copied verbatim from the public source row.
pub(crate) fn rewrite_imported_expert_manifest(
    manifest: &mut serde_json::Value,
    target_agent_id: &str,
    target_code: &str,
    target_slug: &str,
) -> KernelResult<()> {
    let object = manifest.as_object_mut().ok_or_else(|| {
        KernelError::provider_error("expert_catalog_store", "expert manifest is not an object")
    })?;
    object.insert(
        "agent_id".to_owned(),
        serde_json::Value::String(target_agent_id.to_owned()),
    );
    object.insert(
        "name".to_owned(),
        serde_json::Value::String(target_code.to_owned()),
    );
    if let Some(expert) = object
        .get_mut("expert")
        .and_then(serde_json::Value::as_object_mut)
    {
        expert.insert(
            "slug".to_owned(),
            serde_json::Value::String(target_slug.to_owned()),
        );
    }
    Ok(())
}

fn valid_role_code(value: &str) -> bool {
    let mut chars = value.chars();
    chars
        .next()
        .is_some_and(|character| character.is_ascii_lowercase())
        && value.len() <= 128
        && value.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || character == '_'
                || character == '.'
                || character == '-'
        })
}

/// The cover key of a shelf is the stable suffix of its collection code; the
/// seeded shelves and the client's illustration mapping both rely on it.
fn cover_key_for(shelf_code: &str) -> String {
    shelf_code
        .strip_prefix("collection-")
        .unwrap_or(shelf_code)
        .to_owned()
}

/// The English display copy of a locale map, falling back to the canonical
/// title when the caller supplied no English translation.
fn localized_or(value: &serde_json::Value, locale: &str, fallback: &str) -> String {
    value
        .get(locale)
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .unwrap_or(fallback)
        .to_owned()
}

/// Map one persisted collection to the unified shelf record.
pub fn featured_shelf_record(collection: &ExpertCollectionRow) -> ExpertFeaturedShelfRecord {
    let description = collection.description.trim();
    let artwork_url = collection
        .artwork_url
        .clone()
        .or_else(|| Some(collection.cover_key.clone()));
    let mut items = collection
        .items
        .iter()
        .map(|item| FeaturedShelfItemRecord {
            item_key: item.expert_agent_id.clone(),
            sort_order: item.position.saturating_mul(10),
            install_with_collection: item.install_with_collection,
            display_name: Some(item.label.clone()).filter(|value| !value.trim().is_empty()),
            display_description: item.display_description.clone(),
        })
        .collect::<Vec<_>>();
    items.sort_by_key(|item| item.sort_order);
    ExpertFeaturedShelfRecord {
        shelf: FeaturedShelfRecord {
            id: collection.id.to_string(),
            uuid: collection.uuid.clone(),
            shelf_code: collection.collection_code.clone(),
            scope: "expert".to_owned(),
            kind: collection.kind.clone(),
            title: collection.name.clone(),
            description: Some(description.to_owned()).filter(|value| !value.is_empty()),
            title_locales: serde_json::json!({
                "zh-CN": collection.name,
                "en-US": collection.name_en,
            }),
            description_locales: serde_json::json!({
                "zh-CN": collection.description,
                "en-US": collection.description_en,
            }),
            artwork_url,
            sort_order: collection.sort_order,
            items,
        },
        visibility: collection.visibility.clone(),
        allowed_role_codes: collection.allowed_role_codes.clone(),
        version: collection.version,
    }
}

/// Persistence contract for the expert catalog read model.
pub trait ExpertCatalogStore: Send + Sync {
    /// Whether this verified tenant/organization lane restricts catalog rows by IAM role.
    ///
    /// Mirrors the agent catalog's per-lane switch: on, a row with a non-empty
    /// `allowed_role_codes` is visible only to a viewer holding one of them;
    /// off, every viewer sees the whole published catalog in that verified
    /// tenant/organization lane. The default keeps in-memory and older stores
    /// unrestricted.
    fn role_restriction_enabled(
        &self,
        _tenant_id: u64,
        _organization_id: u64,
    ) -> KernelResult<bool> {
        Ok(false)
    }

    fn divisions(
        &self,
        tenant_id: u64,
        organization_id: u64,
    ) -> KernelResult<Vec<ExpertDivisionRecord>>;

    fn experts(&self, tenant_id: u64, organization_id: u64) -> KernelResult<Vec<ExpertRecord>>;

    /// One catalog page selected by the store, with the exact filtered total.
    ///
    /// `page` is one-based; the caller clamps it to the documented offset-page
    /// bounds before calling. The division and viewer-role filters are part of
    /// the page selection, so the returned `total_items` counts the same rows
    /// the page is drawn from instead of the whole published catalog.
    fn expert_page(
        &self,
        tenant_id: u64,
        organization_id: u64,
        filter: &ExpertPageFilter,
        page: i64,
        page_size: i64,
    ) -> KernelResult<ExpertPageRecord>;

    /// Aggregate the page filters over every matching expert row. Pagination is
    /// deliberately absent: the counters describe the full filtered row set.
    fn expert_summary(
        &self,
        tenant_id: u64,
        organization_id: u64,
        filter: &ExpertPageFilter,
    ) -> KernelResult<ExpertSummaryRecord>;

    fn expert(
        &self,
        tenant_id: u64,
        organization_id: u64,
        slug: &str,
    ) -> KernelResult<Option<ExpertRecord>>;

    fn persona(
        &self,
        tenant_id: u64,
        organization_id: u64,
        expert_agent_id: &str,
        locale: &str,
    ) -> KernelResult<Option<ExpertPersonaRecord>>;

    fn personas(
        &self,
        tenant_id: u64,
        organization_id: u64,
        locale: &str,
    ) -> KernelResult<Vec<ExpertPersonaRecord>>;

    fn teams(&self, tenant_id: u64, organization_id: u64) -> KernelResult<Vec<ExpertTeamRow>>;

    fn team(
        &self,
        tenant_id: u64,
        organization_id: u64,
        team_id: &str,
    ) -> KernelResult<Option<ExpertTeamRow>>;

    /// Replace the IAM role codes allowed to see one team.
    ///
    /// An empty list means every role. Returns whether the team exists; the
    /// caller re-reads it so the response carries the updated definition.
    fn set_team_role_codes(
        &self,
        tenant_id: u64,
        organization_id: u64,
        team_id: &str,
        role_codes: &[String],
    ) -> KernelResult<bool>;

    /// Insert one team and its member set.
    ///
    /// The business id is tenant scoped, so an existing `team_id` is a conflict
    /// rather than an overwrite: creating a team the operator meant to edit
    /// would silently replace its definition and members.
    fn insert_team(
        &self,
        tenant_id: u64,
        organization_id: u64,
        operator_id: u64,
        team: &ExpertTeamRow,
    ) -> KernelResult<()>;

    /// Replace one team's definition and member set wholesale.
    ///
    /// Returns whether the team exists in the tenant scope; the caller re-reads
    /// it so the response carries what was stored.
    fn replace_team(
        &self,
        tenant_id: u64,
        organization_id: u64,
        operator_id: u64,
        team: &ExpertTeamRow,
    ) -> KernelResult<bool>;

    /// Remove one team and its members.
    ///
    /// Returns whether the team existed; the membership rows cascade with it.
    fn delete_team(
        &self,
        tenant_id: u64,
        organization_id: u64,
        operator_id: u64,
        team_id: &str,
    ) -> KernelResult<bool>;

    fn collections(
        &self,
        tenant_id: u64,
        organization_id: u64,
    ) -> KernelResult<Vec<ExpertCollectionRow>>;

    fn collection(
        &self,
        tenant_id: u64,
        organization_id: u64,
        collection_code: &str,
    ) -> KernelResult<Option<ExpertCollectionRow>>;

    /// Curated shelves of the expert catalog, in curation order.
    fn featured_shelves(
        &self,
        tenant_id: u64,
        organization_id: u64,
    ) -> KernelResult<Vec<ExpertFeaturedShelfRecord>>;

    /// Place or replace one shelf and its whole member set.
    fn upsert_featured_shelf(
        &self,
        tenant_id: u64,
        organization_id: u64,
        operator_id: u64,
        command: &ExpertFeaturedShelfCommand,
    ) -> KernelResult<ExpertFeaturedShelfRecord>;

    /// Remove one shelf and its members. A missing shelf is not an error.
    fn delete_featured_shelf(
        &self,
        tenant_id: u64,
        organization_id: u64,
        shelf_code: &str,
    ) -> KernelResult<()>;

    /// Clones one active tenant-global public expert (`organization_id = 0`)
    /// into the caller's organization, including its translations, persona
    /// bodies and editorial profile. The clone gets a fresh deterministic
    /// organization-scoped slug/agent id; an existing clone conflicts, a
    /// missing public source is not found.
    fn import_public_expert(
        &self,
        tenant_id: u64,
        organization_id: u64,
        operator_id: u64,
        source_slug: &str,
    ) -> KernelResult<ExpertRecord>;

    /// Clones one organization-owned active expert into the verified tenant's
    /// tenant-global public-market bucket (`organization_id = 0`), copying its
    /// translations, personas, editorial profile and latest version.
    fn publish_public_expert(
        &self,
        tenant_id: u64,
        organization_id: u64,
        operator_id: u64,
        source_slug: &str,
    ) -> KernelResult<ExpertPublicMarketPublicationRecord>;

    /// Removes the tenant-global public clone published from this
    /// organization's expert; the source expert is untouched.
    fn unpublish_public_expert(
        &self,
        tenant_id: u64,
        organization_id: u64,
        source_slug: &str,
    ) -> KernelResult<()>;

    /// Organization-owned experts currently linked to an active public clone.
    fn public_expert_publications(
        &self,
        tenant_id: u64,
        organization_id: u64,
    ) -> KernelResult<Vec<ExpertPublicMarketPublicationRecord>>;
}

/// Local-development catalog backing: empty by default, seeded explicitly by
/// tests (`with_*` builders) that need a populated catalog.
#[derive(Default)]
pub struct InMemoryExpertCatalogStore {
    divisions: Mutex<Vec<ExpertDivisionRecord>>,
    experts: Mutex<Vec<ExpertRecord>>,
    personas: Mutex<Vec<ExpertPersonaRecord>>,
    teams: Mutex<Vec<ExpertTeamRow>>,
    collections: Mutex<Vec<ExpertCollectionRow>>,
    role_restriction: std::sync::atomic::AtomicBool,
    publications: Mutex<Vec<InMemoryExpertPublication>>,
}

#[derive(Clone)]
struct InMemoryExpertPublication {
    tenant_id: u64,
    organization_id: u64,
    record: ExpertPublicMarketPublicationRecord,
}

impl InMemoryExpertCatalogStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_divisions(self, divisions: Vec<ExpertDivisionRecord>) -> Self {
        *self.divisions.lock().unwrap() = divisions;
        self
    }

    pub fn with_experts(self, experts: Vec<ExpertRecord>) -> Self {
        *self.experts.lock().unwrap() = experts;
        self
    }

    pub fn with_personas(self, personas: Vec<ExpertPersonaRecord>) -> Self {
        *self.personas.lock().unwrap() = personas;
        self
    }

    pub fn with_teams(self, teams: Vec<ExpertTeamRow>) -> Self {
        *self.teams.lock().unwrap() = teams;
        self
    }

    pub fn with_collections(self, collections: Vec<ExpertCollectionRow>) -> Self {
        *self.collections.lock().unwrap() = collections;
        self
    }

    /// Turn the tenant's role restriction on for tests that exercise the
    /// app-side visibility filter.
    pub fn with_role_restriction(self, enabled: bool) -> Self {
        self.role_restriction
            .store(enabled, std::sync::atomic::Ordering::Relaxed);
        self
    }
}

impl ExpertCatalogStore for InMemoryExpertCatalogStore {
    fn role_restriction_enabled(
        &self,
        _tenant_id: u64,
        _organization_id: u64,
    ) -> KernelResult<bool> {
        Ok(self
            .role_restriction
            .load(std::sync::atomic::Ordering::Relaxed))
    }
    fn divisions(
        &self,
        _tenant_id: u64,
        _organization_id: u64,
    ) -> KernelResult<Vec<ExpertDivisionRecord>> {
        let mut divisions = self.divisions.lock().unwrap().clone();
        divisions.sort_by(|a, b| a.sort_order.cmp(&b.sort_order));
        Ok(divisions)
    }

    fn experts(&self, _tenant_id: u64, _organization_id: u64) -> KernelResult<Vec<ExpertRecord>> {
        Ok(self.experts.lock().unwrap().clone())
    }

    fn expert_page(
        &self,
        _tenant_id: u64,
        _organization_id: u64,
        filter: &ExpertPageFilter,
        page: i64,
        page_size: i64,
    ) -> KernelResult<ExpertPageRecord> {
        let experts = self.experts.lock().unwrap();
        let matching = experts
            .iter()
            .filter(|expert| filter.matches(expert))
            .cloned()
            .collect::<Vec<_>>();
        let total_items = matching.len() as u64;
        let page_size = page_size.max(1);
        let offset = (page.max(1) - 1).saturating_mul(page_size) as usize;
        Ok(ExpertPageRecord {
            items: matching
                .into_iter()
                .skip(offset)
                .take(page_size as usize)
                .collect(),
            total_items,
        })
    }

    fn expert_summary(
        &self,
        _tenant_id: u64,
        _organization_id: u64,
        filter: &ExpertPageFilter,
    ) -> KernelResult<ExpertSummaryRecord> {
        let experts = self.experts.lock().unwrap();
        Ok(summarize_expert_rows(
            experts.iter().filter(|expert| filter.matches(expert)),
        ))
    }

    fn expert(
        &self,
        _tenant_id: u64,
        _organization_id: u64,
        slug: &str,
    ) -> KernelResult<Option<ExpertRecord>> {
        Ok(self
            .experts
            .lock()
            .unwrap()
            .iter()
            .find(|expert| expert.slug == slug)
            .cloned())
    }

    fn persona(
        &self,
        _tenant_id: u64,
        _organization_id: u64,
        expert_agent_id: &str,
        locale: &str,
    ) -> KernelResult<Option<ExpertPersonaRecord>> {
        let persona = self
            .personas
            .lock()
            .unwrap()
            .iter()
            .find(|persona| persona.expert_agent_id == expert_agent_id && persona.locale == locale)
            .cloned();
        Ok(persona)
    }

    fn personas(
        &self,
        _tenant_id: u64,
        _organization_id: u64,
        locale: &str,
    ) -> KernelResult<Vec<ExpertPersonaRecord>> {
        let mut rows = self
            .personas
            .lock()
            .unwrap()
            .iter()
            .filter(|persona| persona.locale == locale)
            .cloned()
            .collect::<Vec<_>>();
        rows.sort_by(|left, right| {
            right
                .created_at
                .cmp(&left.created_at)
                .then_with(|| right.id.cmp(&left.id))
        });
        Ok(rows)
    }

    fn teams(&self, _tenant_id: u64, _organization_id: u64) -> KernelResult<Vec<ExpertTeamRow>> {
        let mut rows = self.teams.lock().unwrap().clone();
        rows.sort_by(|left, right| {
            left.sort_order
                .cmp(&right.sort_order)
                .then_with(|| right.created_at.cmp(&left.created_at))
                .then_with(|| right.id.cmp(&left.id))
        });
        Ok(rows)
    }

    fn team(
        &self,
        _tenant_id: u64,
        _organization_id: u64,
        team_id: &str,
    ) -> KernelResult<Option<ExpertTeamRow>> {
        Ok(self
            .teams
            .lock()
            .unwrap()
            .iter()
            .find(|team| team.team_id == team_id)
            .cloned())
    }

    fn set_team_role_codes(
        &self,
        _tenant_id: u64,
        _organization_id: u64,
        team_id: &str,
        role_codes: &[String],
    ) -> KernelResult<bool> {
        let mut teams = self.teams.lock().unwrap();
        match teams.iter_mut().find(|team| team.team_id == team_id) {
            Some(team) => {
                team.allowed_role_codes = role_codes.to_vec();
                Ok(true)
            }
            None => Ok(false),
        }
    }

    fn insert_team(
        &self,
        _tenant_id: u64,
        _organization_id: u64,
        _operator_id: u64,
        team: &ExpertTeamRow,
    ) -> KernelResult<()> {
        let mut teams = self
            .teams
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if teams
            .iter()
            .any(|existing| existing.team_id == team.team_id)
        {
            return Err(KernelError::conflict(format!(
                "expert team {} already exists",
                team.team_id
            )));
        }
        teams.push(team.clone());
        Ok(())
    }

    fn replace_team(
        &self,
        _tenant_id: u64,
        _organization_id: u64,
        _operator_id: u64,
        team: &ExpertTeamRow,
    ) -> KernelResult<bool> {
        let mut teams = self
            .teams
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        match teams
            .iter_mut()
            .find(|existing| existing.team_id == team.team_id)
        {
            Some(slot) => {
                *slot = team.clone();
                Ok(true)
            }
            None => Ok(false),
        }
    }

    fn delete_team(
        &self,
        _tenant_id: u64,
        _organization_id: u64,
        _operator_id: u64,
        team_id: &str,
    ) -> KernelResult<bool> {
        let mut teams = self
            .teams
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let before = teams.len();
        teams.retain(|team| team.team_id != team_id);
        Ok(teams.len() != before)
    }

    fn collections(
        &self,
        _tenant_id: u64,
        _organization_id: u64,
    ) -> KernelResult<Vec<ExpertCollectionRow>> {
        let mut rows = self.collections.lock().unwrap().clone();
        rows.sort_by(|left, right| {
            left.sort_order
                .cmp(&right.sort_order)
                .then_with(|| right.created_at.cmp(&left.created_at))
                .then_with(|| right.id.cmp(&left.id))
        });
        Ok(rows)
    }

    fn collection(
        &self,
        _tenant_id: u64,
        _organization_id: u64,
        collection_code: &str,
    ) -> KernelResult<Option<ExpertCollectionRow>> {
        Ok(self
            .collections
            .lock()
            .unwrap()
            .iter()
            .find(|collection| collection.collection_code == collection_code)
            .cloned())
    }

    fn featured_shelves(
        &self,
        tenant_id: u64,
        organization_id: u64,
    ) -> KernelResult<Vec<ExpertFeaturedShelfRecord>> {
        let collections = self
            .collections
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut rows = collections
            .iter()
            .filter(|collection| {
                collection.tenant_id == tenant_id && collection.organization_id == organization_id
            })
            .cloned()
            .collect::<Vec<_>>();
        rows.sort_by(|left, right| {
            left.sort_order
                .cmp(&right.sort_order)
                .then_with(|| right.created_at.cmp(&left.created_at))
                .then_with(|| right.id.cmp(&left.id))
        });
        Ok(rows.iter().map(featured_shelf_record).collect())
    }

    fn upsert_featured_shelf(
        &self,
        tenant_id: u64,
        organization_id: u64,
        _operator_id: u64,
        command: &ExpertFeaturedShelfCommand,
    ) -> KernelResult<ExpertFeaturedShelfRecord> {
        validate_featured_shelf_command(command)?;
        let expected_version = command
            .expected_version
            .as_deref()
            .map(|value| {
                value
                    .parse::<u64>()
                    .map_err(|_| KernelError::validation("invalid expectedVersion"))
            })
            .transpose()?;
        let title = command.title.trim().to_owned();
        let name_en = localized_or(&command.title_locales, "en-US", &title);
        let description = command
            .description
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or(title.as_str())
            .to_owned();
        let description_en = localized_or(&command.description_locales, "en-US", &description);

        let mut members = command.members.iter().collect::<Vec<_>>();
        members.sort_by_key(|member| member.sort_order);
        let items = members
            .iter()
            .enumerate()
            .map(|(position, member)| {
                let label = member
                    .display_name
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .unwrap_or(member.item_key.as_str())
                    .to_owned();
                ExpertCollectionItemRow {
                    expert_agent_id: member.item_key.clone(),
                    expert_slug: member
                        .item_key
                        .strip_prefix("agent.expert.")
                        .unwrap_or(member.item_key.as_str())
                        .to_owned(),
                    position: position as i32,
                    label: label.clone(),
                    label_en: label,
                    display_description: member.display_description.clone(),
                    install_with_collection: member.install_with_collection,
                }
            })
            .collect::<Vec<_>>();

        let mut collections = self
            .collections
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let existing_index = collections.iter().position(|collection| {
            collection.tenant_id == tenant_id
                && collection.organization_id == organization_id
                && collection.collection_code == command.shelf_code
        });
        let existing = existing_index.map(|index| collections[index].clone());
        if let (Some(expected), Some(existing)) = (expected_version, existing.as_ref()) {
            if existing.version != expected {
                return Err(KernelError::conflict("version mismatch")
                    .with_detail("sdkwork.version_mismatch", "true"));
            }
        }
        let row = ExpertCollectionRow {
            id: existing
                .as_ref()
                .map_or_else(next_in_memory_collection_id, |row| row.id),
            created_at: existing
                .as_ref()
                .map(|row| row.created_at.clone())
                .unwrap_or_default(),
            uuid: existing.as_ref().map_or_else(
                || featured_shelf_uuid(tenant_id, organization_id, &command.shelf_code),
                |row| row.uuid.clone(),
            ),
            tenant_id,
            organization_id,
            collection_code: command.shelf_code.clone(),
            kind: command.kind.clone(),
            name: title,
            name_en,
            description,
            description_en,
            cover_key: cover_key_for(&command.shelf_code),
            artwork_url: command.artwork_url.clone(),
            visibility: command
                .visibility
                .clone()
                .unwrap_or_else(|| "public".to_owned()),
            allowed_role_codes: command.allowed_role_codes.clone(),
            version: existing.as_ref().map_or(1, |row| row.version + 1),
            sort_order: command.sort_order,
            items,
        };
        match existing_index {
            Some(index) => collections[index] = row.clone(),
            None => collections.push(row.clone()),
        }
        Ok(featured_shelf_record(&row))
    }

    fn delete_featured_shelf(
        &self,
        tenant_id: u64,
        organization_id: u64,
        shelf_code: &str,
    ) -> KernelResult<()> {
        validate_shelf_code(shelf_code)?;
        let mut collections = self
            .collections
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        collections.retain(|collection| {
            !(collection.tenant_id == tenant_id
                && collection.organization_id == organization_id
                && collection.collection_code == shelf_code)
        });
        Ok(())
    }

    fn import_public_expert(
        &self,
        _tenant_id: u64,
        organization_id: u64,
        _operator_id: u64,
        source_slug: &str,
    ) -> KernelResult<ExpertRecord> {
        if organization_id == 0 {
            return Err(KernelError::validation(
                "importing a public expert requires an ORGANIZATION login",
            ));
        }
        let target_slug = public_import_expert_slug(organization_id, source_slug);
        let target_agent_id = format!("agent.expert.{target_slug}");
        let source = {
            let mut experts = self
                .experts
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let source = experts
                .iter()
                .find(|expert| expert.slug == source_slug)
                .cloned()
                .ok_or_else(|| KernelError::not_found("public expert not found"))?;
            if experts
                .iter()
                .any(|expert| expert.slug == target_slug || expert.agent_id == target_agent_id)
            {
                return Err(KernelError::conflict(format!(
                    "expert already exists in this organization: {source_slug}"
                )));
            }
            let mut clone = source.clone();
            clone.slug = target_slug.clone();
            clone.agent_id = target_agent_id.clone();
            experts.push(clone.clone());
            (source, clone)
        };
        let (source, clone) = source;
        let mut personas = self
            .personas
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let next_id = personas.iter().map(|persona| persona.id).max().unwrap_or(0) + 1;
        let clones = personas
            .iter()
            .filter(|persona| persona.expert_agent_id == source.agent_id)
            .cloned()
            .enumerate()
            .map(|(index, mut persona)| {
                persona.id = next_id + index as i64;
                persona.expert_agent_id = target_agent_id.clone();
                persona.expert_slug = target_slug.clone();
                persona
            })
            .collect::<Vec<_>>();
        personas.extend(clones);
        Ok(clone)
    }

    fn publish_public_expert(
        &self,
        tenant_id: u64,
        organization_id: u64,
        _operator_id: u64,
        source_slug: &str,
    ) -> KernelResult<ExpertPublicMarketPublicationRecord> {
        if organization_id == 0 {
            return Err(KernelError::validation(
                "publishing an expert to the public market requires an ORGANIZATION login",
            ));
        }
        let target_slug = public_publish_expert_slug(organization_id, source_slug);
        let target_agent_id = format!("agent.expert.{target_slug}");
        {
            let publications = self
                .publications
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if publications.iter().any(|entry| {
                entry.tenant_id == tenant_id
                    && entry.organization_id == organization_id
                    && entry.record.source_slug == source_slug
            }) {
                return Err(KernelError::conflict(format!(
                    "expert is already published to the public market: {source_slug}"
                )));
            }
        }
        let source = {
            let mut experts = self
                .experts
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let source = experts
                .iter()
                .find(|expert| expert.slug == source_slug)
                .cloned()
                .ok_or_else(|| KernelError::not_found("expert not found"))?;
            if experts
                .iter()
                .any(|expert| expert.slug == target_slug || expert.agent_id == target_agent_id)
            {
                return Err(KernelError::conflict(format!(
                    "expert already exists in the public market: {source_slug}"
                )));
            }
            let mut clone = source.clone();
            clone.slug = target_slug.clone();
            clone.agent_id = target_agent_id.clone();
            experts.push(clone.clone());
            (source, clone)
        };
        let (source, clone) = source;
        let mut personas = self
            .personas
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let next_id = personas.iter().map(|persona| persona.id).max().unwrap_or(0) + 1;
        let clones = personas
            .iter()
            .filter(|persona| persona.expert_agent_id == source.agent_id)
            .cloned()
            .enumerate()
            .map(|(index, mut persona)| {
                persona.id = next_id + index as i64;
                persona.expert_agent_id = target_agent_id.clone();
                persona.expert_slug = target_slug.clone();
                persona
            })
            .collect::<Vec<_>>();
        personas.extend(clones);
        drop(personas);
        let record = ExpertPublicMarketPublicationRecord {
            source_slug: source.slug,
            source_agent_id: source.agent_id,
            public_slug: clone.slug,
            public_agent_id: clone.agent_id,
        };
        self.publications
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push(InMemoryExpertPublication {
                tenant_id,
                organization_id,
                record: record.clone(),
            });
        Ok(record)
    }

    fn unpublish_public_expert(
        &self,
        tenant_id: u64,
        organization_id: u64,
        source_slug: &str,
    ) -> KernelResult<()> {
        if organization_id == 0 {
            return Err(KernelError::validation(
                "unpublishing an expert from the public market requires an ORGANIZATION login",
            ));
        }
        let record = {
            let mut publications = self
                .publications
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let Some(index) = publications.iter().position(|entry| {
                entry.tenant_id == tenant_id
                    && entry.organization_id == organization_id
                    && entry.record.source_slug == source_slug
            }) else {
                return Err(KernelError::not_found(format!(
                    "expert is not published to the public market: {source_slug}"
                )));
            };
            publications.remove(index).record
        };
        self.experts
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .retain(|expert| {
                expert.slug != record.public_slug && expert.agent_id != record.public_agent_id
            });
        self.personas
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .retain(|persona| persona.expert_agent_id != record.public_agent_id);
        Ok(())
    }

    fn public_expert_publications(
        &self,
        tenant_id: u64,
        organization_id: u64,
    ) -> KernelResult<Vec<ExpertPublicMarketPublicationRecord>> {
        Ok(self
            .publications
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .iter()
            .filter(|entry| {
                entry.tenant_id == tenant_id && entry.organization_id == organization_id
            })
            .map(|entry| entry.record.clone())
            .collect())
    }
}

static IN_MEMORY_FEATURED_COLLECTION_NEXT_ID: std::sync::atomic::AtomicI64 =
    std::sync::atomic::AtomicI64::new(1);

fn next_in_memory_collection_id() -> i64 {
    IN_MEMORY_FEATURED_COLLECTION_NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

fn featured_shelf_uuid(tenant_id: u64, organization_id: u64, shelf_code: &str) -> String {
    let material = format!(
        "sdkwork.agents.storage.v1\nfeatured-expert-shelf\n{tenant_id}\n{organization_id}\n{shelf_code}"
    );
    format!(
        "featured.expert.{}",
        sdkwork_utils_rust::sha256_hash(material.as_bytes())
    )
}

/// Deterministic row uuid of one tenant's expert team.
///
/// The business id is already unique per tenant scope, so deriving the uuid from
/// it keeps a re-created team on the same storage identity and makes the value
/// stable across environments (the same property the featured shelves use).
#[cfg(feature = "postgres-sync")]
fn team_uuid(tenant_id: u64, organization_id: u64, team_id: &str) -> String {
    let material = format!(
        "sdkwork.agents.storage.v1\nexpert-team\n{tenant_id}\n{organization_id}\n{team_id}"
    );
    format!(
        "team.{}",
        sdkwork_utils_rust::sha256_hash(material.as_bytes())
    )
}

/// Encode one team text list for a `jsonb` column.
#[cfg(feature = "postgres-sync")]
fn encode_json_list(values: &[String]) -> KernelResult<String> {
    serde_json::to_string(values).map_err(|error| {
        KernelError::provider_error(
            "expert_catalog_store",
            format!("encode expert team list: {error}"),
        )
    })
}

/// One expert row as the catalog serves it. `a` is either an `ai_agent` row or
/// one row of the page CTE (both expose the same catalog columns), `t` is the
/// aggregated translation join below, and `p` is [`EXPERT_PROFILE_JOIN`].
///
/// The three manifest projections come from the generated `expert_slug` /
/// `expert_emoji` / `expert_division_code` columns (migration `0019`), so a
/// catalog read no longer detoasts `manifest_json` per row. The locale
/// fallbacks stay the base display columns: translation, else the base column,
/// else the empty string.
#[cfg(feature = "postgres-sync")]
const EXPERT_SELECT: &str = "a.agent_id, \
    COALESCE(t.name_zh, a.display_name, '') AS name_zh, \
    COALESCE(t.name_en, a.display_name, '') AS name_en, \
    COALESCE(t.description_zh, a.description, '') AS description_zh, \
    COALESCE(t.description_en, a.description, '') AS description_en, \
    COALESCE(a.expert_slug, '') AS slug, \
    COALESCE(a.expert_emoji, '') AS emoji, \
    COALESCE(a.expert_division_code, '') AS division_code, \
    a.tags_json::text AS tags_json, \
    COALESCE(a.allowed_role_codes::text, '[]') AS allowed_role_codes_json, \
    COALESCE(p.usage_count, 0) AS usage_count, \
    p.badge_code AS badge_code, \
    COALESCE(p.sort_order, 0) AS sort_order, \
    to_char(p.published_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS published_at";

/// The four localized display values of one expert, aggregated in one probe of
/// `ai_expert_translation`.
///
/// It replaces the four correlated scalar subqueries that ran once per catalog
/// row. `idx_ai_expert_translation_by_expert` (migration `0019`) keeps the
/// aggregate index-only, so a 20-row page pays 20 probes instead of 1,324.
#[cfg(feature = "postgres-sync")]
const EXPERT_PAGE_TRANSLATIONS: &str = "LEFT JOIN LATERAL ( \
        SELECT max(t.value) FILTER (WHERE t.locale = 'zh-CN' AND t.field_name = 'name') AS name_zh, \
               max(t.value) FILTER (WHERE t.locale = 'en-US' AND t.field_name = 'name') AS name_en, \
               max(t.value) FILTER (WHERE t.locale = 'zh-CN' AND t.field_name = 'description') AS description_zh, \
               max(t.value) FILTER (WHERE t.locale = 'en-US' AND t.field_name = 'description') AS description_en \
        FROM ai_expert_translation t \
        WHERE t.tenant_id = a.tenant_id AND t.organization_id = a.organization_id \
          AND t.expert_agent_id = a.agent_id \
    ) t ON TRUE";

/// The whole-catalog translation aggregate: one grouped pass over the tenant's
/// translation rows, joined to the catalog by agent id.
///
/// The internal fill path (teams, collections, personas and the division
/// recomputation) reads every catalog row, so grouping once and joining beats
/// probing the translation table per row even when the probe is index-only.
#[cfg(feature = "postgres-sync")]
const EXPERT_FILL_TRANSLATIONS: &str = "LEFT JOIN ( \
        SELECT t.tenant_id, t.organization_id, t.expert_agent_id, \
               max(t.value) FILTER (WHERE t.locale = 'zh-CN' AND t.field_name = 'name') AS name_zh, \
               max(t.value) FILTER (WHERE t.locale = 'en-US' AND t.field_name = 'name') AS name_en, \
               max(t.value) FILTER (WHERE t.locale = 'zh-CN' AND t.field_name = 'description') AS description_zh, \
               max(t.value) FILTER (WHERE t.locale = 'en-US' AND t.field_name = 'description') AS description_en \
        FROM ai_expert_translation t \
        WHERE t.tenant_id = $1 AND t.organization_id = $2 \
        GROUP BY t.tenant_id, t.organization_id, t.expert_agent_id \
    ) t ON t.tenant_id = a.tenant_id AND t.organization_id = a.organization_id \
       AND t.expert_agent_id = a.agent_id";

/// The expert profile is optional: a LEFT JOIN keeps experts without an
/// editorial profile row serving with neutral defaults.
#[cfg(feature = "postgres-sync")]
const EXPERT_PROFILE_JOIN: &str = "LEFT JOIN ai_expert_profile p \
    ON p.tenant_id = a.tenant_id AND p.organization_id = a.organization_id \
   AND p.expert_agent_id = a.agent_id AND p.deleted_at IS NULL";

/// One catalog page, selected and sliced by SQL.
///
/// `$1`/`$2` are the tenant scope, `$3`/`$4` the `LIMIT`/`OFFSET`, `$5` the
/// bare division code and `$6` the viewer's role codes: `NULL` turns a filter
/// off. The `page` CTE applies the same predicates as the partial index
/// `idx_ai_agent_expert_catalog_order` (migration `0017`), so PostgreSQL can
/// serve the filter from that partial index; the page is then ordered newest
/// first (`created_at DESC`, `id DESC`) and cut at the page boundary before any
/// translation or profile row is read. Dropping a predicate here silently turns
/// every page back into a full agent scan, which
/// `catalog_sql_matches_the_partial_index_predicates` guards.
///
/// `count(*) OVER ()` is evaluated before `LIMIT`, so the same statement also
/// carries the exact number of rows the filters match. A page past the end has
/// no row to carry it; [`PostgresExpertCatalogStore::expert_page`] then reads
/// [`EXPERT_PAGE_COUNT_SQL`].
#[cfg(feature = "postgres-sync")]
static EXPERT_PAGE_SQL: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    format!(
        "WITH page AS ( \
             SELECT a.agent_id, a.tenant_id, a.organization_id, a.display_name, a.description, \
                    a.created_at, a.id, \
                    a.expert_slug, a.expert_emoji, a.expert_division_code, \
                    a.tags_json, a.allowed_role_codes, \
                    count(*) OVER () AS total_items \
             FROM ai_agent a \
             WHERE a.tenant_id = $1 AND a.organization_id = $2 \
               AND a.deleted_at IS NULL AND a.status = 1 \
               AND a.manifest_json->>'domain' = 'experts' \
               AND a.manifest_json->>'manifest_type' = 'agent' \
               AND ($5::text IS NULL \
                    OR a.expert_division_code IN ($5, 'expert-' || $5)) \
               AND ($6::text[] IS NULL \
                    OR jsonb_array_length(a.allowed_role_codes) = 0 \
                    OR a.allowed_role_codes ?| $6::text[]) \
             ORDER BY a.created_at DESC, a.id DESC \
             LIMIT $3 OFFSET $4 \
         ) \
         SELECT {EXPERT_SELECT}, a.total_items FROM page a \
         {EXPERT_PAGE_TRANSLATIONS} {EXPERT_PROFILE_JOIN} \
         ORDER BY a.created_at DESC, a.id DESC"
    )
});

/// Exact catalog total for a page past the end, where [`EXPERT_PAGE_SQL`] has
/// no row to carry `count(*) OVER ()`.
#[cfg(feature = "postgres-sync")]
const EXPERT_PAGE_COUNT_SQL: &str = "SELECT count(*) AS total_items FROM ai_agent a \
     WHERE a.tenant_id = $1 AND a.organization_id = $2 \
       AND a.deleted_at IS NULL AND a.status = 1 \
       AND a.manifest_json->>'domain' = 'experts' \
       AND a.manifest_json->>'manifest_type' = 'agent' \
       AND ($3::text IS NULL OR a.expert_division_code IN ($3, 'expert-' || $3)) \
       AND ($4::text[] IS NULL \
            OR jsonb_array_length(a.allowed_role_codes) = 0 \
            OR a.allowed_role_codes ?| $4::text[])";

/// Whole-catalog expert counters for one exact tenant/organization lane, with the same
/// filters and tenant/organization predicate as [`EXPERT_PAGE_COUNT_SQL`].
/// `featured_items` mirrors the admin badge check: a present profile badge
/// that is non-blank after trimming.
#[cfg(feature = "postgres-sync")]
static EXPERT_SUMMARY_SQL: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    format!(
        "SELECT count(*)::bigint AS total_items, \
                count(*) FILTER (WHERE p.badge_code IS NOT NULL \
                    AND btrim(p.badge_code) <> '')::bigint AS featured_items \
         FROM ai_agent a {EXPERT_PROFILE_JOIN} \
         WHERE a.tenant_id = $1 AND a.organization_id = $2 \
           AND a.deleted_at IS NULL AND a.status = 1 \
           AND a.manifest_json->>'domain' = 'experts' \
           AND a.manifest_json->>'manifest_type' = 'agent' \
           AND ($3::text IS NULL \
                OR a.expert_division_code IN ($3, 'expert-' || $3)) \
           AND ($4::text[] IS NULL \
                OR jsonb_array_length(a.allowed_role_codes) = 0 \
                OR a.allowed_role_codes ?| $4::text[])"
    )
});

/// The whole-catalog internal fill read.
///
/// Teams, collections, personas and the role-restricted division counts need
/// every visible expert, not a page, so this statement stays unpaginated and
/// joins the grouped translation aggregate once instead of probing per row.
#[cfg(feature = "postgres-sync")]
static EXPERT_FILL_SQL: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    format!(
        "SELECT {EXPERT_SELECT} FROM ai_agent a {EXPERT_FILL_TRANSLATIONS} {EXPERT_PROFILE_JOIN} \
         WHERE a.tenant_id = $1 AND a.organization_id = $2 \
           AND a.deleted_at IS NULL AND a.status = 1 \
           AND a.manifest_json->>'domain' = 'experts' \
           AND a.manifest_json->>'manifest_type' = 'agent' \
         ORDER BY a.created_at DESC, a.id DESC"
    )
});

/// The detail read by catalog slug.
///
/// The generated `expert_slug` column (migration `0019`) is the lookup key, and
/// `idx_ai_agent_expert_slug_gen` serves it as one index entry, so a detail
/// request no longer evaluates the manifest expression for every agent. The
/// single translation row set is aggregated in one probe as well.
#[cfg(feature = "postgres-sync")]
static EXPERT_DETAIL_SQL: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    format!(
        "SELECT {EXPERT_SELECT} FROM ai_agent a {EXPERT_PAGE_TRANSLATIONS} {EXPERT_PROFILE_JOIN} \
         WHERE a.tenant_id = $1 AND a.organization_id = $2 \
           AND a.deleted_at IS NULL AND a.status = 1 \
           AND a.manifest_json->>'domain' = 'experts' \
           AND a.expert_slug = $3 \
         LIMIT 1"
    )
});

/// Division taxonomy with its expert counts.
///
/// The count is one grouped aggregation over the expert rows (served by
/// `idx_ai_agent_expert_catalog_order`) instead of a correlated `count(*)` per
/// division, which used to rescan the tenant's agent population once per row.
/// The aggregation keys on the same generated division column the expert
/// reads serve (`expert_division_code`, bare code, falling back to the
/// manifest category code for rows written before the projection existed),
/// normalized back to the `expert-<code>` storage spelling the taxonomy
/// rows carry; keying on `category_code` alone silently counted zero for
/// experts whose manifest carries only the division projection.
///
/// Scope is the exact resolved tenant and organization lane. A tenant login
/// reads the tenant-global `0` lane; an organization login reads its own
/// positive lane. There is no union with seeded rows from another lane.
#[cfg(feature = "postgres-sync")]
const EXPERT_DIVISIONS_SQL: &str = "WITH visible_categories AS ( \
        SELECT DISTINCT ON (c.category_code) c.* \
        FROM ai_agent_category c \
        WHERE c.tenant_id = $1 AND c.organization_id = $2 \
          AND c.deleted_at IS NULL AND c.status = 1 \
          AND c.category_code LIKE 'expert-%' \
    ) \
    SELECT vc.category_code, \
        COALESCE((SELECT t.value FROM ai_agent_category_translation t \
            WHERE t.tenant_id = vc.tenant_id AND t.organization_id = vc.organization_id \
              AND t.category_code = vc.category_code AND t.locale = 'zh-CN' \
              AND t.field_name = 'name'), vc.name) AS name_zh, \
        COALESCE((SELECT t.value FROM ai_agent_category_translation t \
            WHERE t.tenant_id = vc.tenant_id AND t.organization_id = vc.organization_id \
              AND t.category_code = vc.category_code AND t.locale = 'en-US' \
              AND t.field_name = 'name'), vc.name) AS name_en, \
        vc.sort_order, \
        COALESCE(counts.expert_count, 0) AS expert_count \
    FROM visible_categories vc \
    LEFT JOIN ( \
        SELECT CASE WHEN scoped.raw_code LIKE 'expert-%' THEN scoped.raw_code \
                    ELSE 'expert-' || scoped.raw_code END AS division_category_code, \
               count(*) AS expert_count \
        FROM ( \
            SELECT COALESCE(NULLIF(a.expert_division_code, ''), NULLIF(a.category_code, '')) AS raw_code \
            FROM ai_agent a \
            WHERE a.tenant_id = $1 AND a.organization_id = $2 \
              AND a.deleted_at IS NULL AND a.status = 1 \
              AND a.manifest_json->>'domain' = 'experts' \
              AND a.manifest_json->>'manifest_type' = 'agent' \
        ) scoped \
        WHERE scoped.raw_code IS NOT NULL \
        GROUP BY 1 \
    ) AS counts ON counts.division_category_code = vc.category_code \
    WHERE vc.status = 1 AND vc.deleted_at IS NULL \
    ORDER BY vc.sort_order ASC, vc.created_at DESC, vc.id DESC";

/// Every published expert of one tenant scope, in creation-time order.
///
/// One statement feeds both the keyword search and the snapshot fill, so the
/// two paths can never serve a different row set.
#[cfg(feature = "postgres-sync")]
fn load_scope_experts(
    pool: &BlockingPostgresPool,
    tenant_id: u64,
    organization_id: u64,
) -> KernelResult<Vec<ExpertRecord>> {
    let rows = crate::pg_query!(
        pool,
        sqlx::AssertSqlSafe(EXPERT_FILL_SQL.as_str()),
        tenant_id as i64,
        organization_id as i64
    )?;
    rows.iter().map(row_to_expert).collect()
}

/// The division taxonomy of one tenant scope with its expert counts.
#[cfg(feature = "postgres-sync")]
fn load_scope_divisions(
    pool: &BlockingPostgresPool,
    tenant_id: u64,
    organization_id: u64,
) -> KernelResult<Vec<ExpertDivisionRecord>> {
    let rows = crate::pg_query!(
        pool,
        sqlx::AssertSqlSafe(EXPERT_DIVISIONS_SQL),
        tenant_id as i64,
        organization_id as i64
    )?;
    rows.iter()
        .map(|row| {
            let category: String = row.try_get("category_code").map_err(row_error)?;
            Ok(ExpertDivisionRecord {
                code: category
                    .strip_prefix("expert-")
                    .map(str::to_owned)
                    .unwrap_or(category),
                name: row.try_get("name_zh").map_err(row_error)?,
                name_en: row.try_get("name_en").map_err(row_error)?,
                sort_order: row.try_get("sort_order").map_err(row_error)?,
                expert_count: row.try_get::<i64, _>("expert_count").map_err(row_error)? as u64,
            })
        })
        .collect()
}

#[cfg(feature = "postgres-sync")]
const COLLECTION_SELECT: &str = "id, uuid, tenant_id, organization_id, collection_code, kind, \
    name, name_en, description, description_en, cover_key, artwork_url, visibility, \
    allowed_role_codes_json::text AS allowed_role_codes_json, version, sort_order, \
    created_at::text AS created_at";

#[cfg(feature = "postgres-sync")]
const COLLECTION_ITEM_SELECT: &str = "i.collection_code, i.expert_agent_id, i.position, \
    i.label, i.label_en, i.display_description, i.install_with_collection, \
    COALESCE(a.manifest_json #>> '{expert,slug}', '') AS expert_slug";

#[cfg(feature = "postgres-sync")]
const TEAM_SELECT: &str = "id, created_at::text AS created_at, \
    team_id, category_code, name, name_en, description, description_en, \
    tags_json::text AS tags_json, tags_en_json::text AS tags_en_json, \
    goal, goal_en, constraints_text, delivery_requirements, delivery_requirements_en, \
    examples_json::text AS examples_json, examples_en_json::text AS examples_en_json, \
    coordinator_mode, coordinator_template_id, coordinator_prompt, sort_order, \
    COALESCE(allowed_role_codes::text, '[]') AS allowed_role_codes_json, avatar_uri";

#[cfg(feature = "postgres-sync")]
const TEAM_MEMBER_SELECT: &str = "m.team_id, m.expert_agent_id, m.position, \
    m.duty, m.duty_en, m.instructions, m.instructions_en, \
    COALESCE(a.manifest_json #>> '{expert,slug}', '') AS expert_slug";

/// PostgreSQL-backed expert catalog over the canonical managed-agent tables.
#[cfg(feature = "postgres-sync")]
pub struct PostgresExpertCatalogStore {
    pool: BlockingPostgresPool,
    id_generator: crate::id::AgentBusinessIdGenerator,
    /// Proactively refreshed whole-catalog snapshot. Absent when the process did
    /// not install a refresher (task workers and tests), which keeps every read
    /// on the statement path.
    cache: Option<ExpertCatalogCache>,
}

#[cfg(feature = "postgres-sync")]
impl PostgresExpertCatalogStore {
    pub fn from_pool(pool: BlockingPostgresPool) -> KernelResult<Self> {
        Ok(Self {
            pool,
            id_generator: crate::id::AgentBusinessIdGenerator::new_default()?,
            cache: None,
        })
    }

    /// Install the process-wide catalog snapshot this store serves from.
    ///
    /// A published snapshot only answers reads of the scope it was filled for;
    /// every other scope, and every process without a refresher, keeps reading
    /// the page statement.
    pub fn with_catalog_cache(mut self, cache: ExpertCatalogCache) -> Self {
        self.cache = Some(cache);
        self
    }

    /// The published snapshot, when this process holds one for `tenant_id` /
    /// `organization_id`.
    fn snapshot(&self, tenant_id: u64, organization_id: u64) -> Option<Arc<ExpertCatalogSnapshot>> {
        let snapshot = self.cache.as_ref()?.load()?;
        snapshot
            .covers(tenant_id, organization_id)
            .then_some(snapshot)
    }

    /// Ask the refresher to rebuild the snapshot after a catalog write.
    ///
    /// The refresher debounces the rebuild, so a bulk import that writes
    /// thousands of rows costs one refill.
    fn mark_catalog_dirty(&self) {
        if let Some(cache) = &self.cache {
            cache.mark_dirty();
        }
    }

    /// One expert row read from exactly one organization lane.
    fn expert_in(
        &self,
        tenant_id: u64,
        organization_id: u64,
        slug: &str,
    ) -> KernelResult<Option<ExpertRecord>> {
        let row = crate::pg_query_optional!(
            self.pool,
            sqlx::AssertSqlSafe(EXPERT_DETAIL_SQL.as_str()),
            tenant_id as i64,
            organization_id as i64,
            slug
        )?;
        row.as_ref().map(row_to_expert).transpose()
    }

    /// One persona row read from exactly one organization lane.
    fn persona_in(
        &self,
        tenant_id: u64,
        organization_id: u64,
        expert_agent_id: &str,
        locale: &str,
    ) -> KernelResult<Option<ExpertPersonaRecord>> {
        let query = "SELECT p.id, p.created_at::text AS created_at, p.expert_agent_id, \
            COALESCE(a.manifest_json #>> '{expert,slug}', '') AS expert_slug, \
            p.locale, p.persona_text, p.content_sha256 \
            FROM ai_expert_persona p \
            LEFT JOIN ai_agent a \
              ON a.tenant_id = p.tenant_id AND a.organization_id = p.organization_id \
             AND a.agent_id = p.expert_agent_id \
            WHERE p.tenant_id = $1 AND p.organization_id = $2 \
              AND p.expert_agent_id = $3 AND p.locale = $4 \
            LIMIT 1";
        let row = crate::pg_query_optional!(
            self.pool,
            sqlx::AssertSqlSafe(query),
            tenant_id as i64,
            organization_id as i64,
            expert_agent_id,
            locale
        )?;
        row.as_ref()
            .map(|row| {
                Ok(ExpertPersonaRecord {
                    id: row.try_get("id").map_err(row_error)?,
                    created_at: row.try_get("created_at").map_err(row_error)?,
                    expert_agent_id: row.try_get("expert_agent_id").map_err(row_error)?,
                    expert_slug: row.try_get("expert_slug").map_err(row_error)?,
                    locale: row.try_get("locale").map_err(row_error)?,
                    persona_text: row.try_get("persona_text").map_err(row_error)?,
                    content_sha256: row.try_get("content_sha256").map_err(row_error)?,
                })
            })
            .transpose()
    }

    /// The persona rows of one locale read from exactly one organization lane.
    fn personas_in(
        &self,
        tenant_id: u64,
        organization_id: u64,
        locale: &str,
    ) -> KernelResult<Vec<ExpertPersonaRecord>> {
        let query = "SELECT p.id, p.created_at::text AS created_at, p.expert_agent_id, \
            COALESCE(a.manifest_json #>> '{expert,slug}', '') AS expert_slug, \
            p.locale, p.persona_text, p.content_sha256 \
            FROM ai_expert_persona p \
            LEFT JOIN ai_agent a \
              ON a.tenant_id = p.tenant_id AND a.organization_id = p.organization_id \
             AND a.agent_id = p.expert_agent_id \
            WHERE p.tenant_id = $1 AND p.organization_id = $2 AND p.locale = $3 \
            ORDER BY p.created_at DESC, p.id DESC";
        let rows = crate::pg_query!(
            self.pool,
            sqlx::AssertSqlSafe(query),
            tenant_id as i64,
            organization_id as i64,
            locale
        )?;
        rows.iter()
            .map(|row| {
                Ok(ExpertPersonaRecord {
                    id: row.try_get("id").map_err(row_error)?,
                    created_at: row.try_get("created_at").map_err(row_error)?,
                    expert_agent_id: row.try_get("expert_agent_id").map_err(row_error)?,
                    expert_slug: row.try_get("expert_slug").map_err(row_error)?,
                    locale: row.try_get("locale").map_err(row_error)?,
                    persona_text: row.try_get("persona_text").map_err(row_error)?,
                    content_sha256: row.try_get("content_sha256").map_err(row_error)?,
                })
            })
            .collect()
    }

    /// The teams of exactly one organization lane, ordered as the catalog table
    /// orders them.
    fn teams_in(&self, tenant_id: u64, organization_id: u64) -> KernelResult<Vec<ExpertTeamRow>> {
        let teams_query = format!(
            "SELECT {TEAM_SELECT} FROM ai_expert_team \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL AND status = 1 \
             ORDER BY sort_order ASC, created_at DESC, id DESC"
        );
        let members_query = format!(
            "SELECT {TEAM_MEMBER_SELECT} \
             FROM ai_expert_team_member m \
             LEFT JOIN ai_agent a \
               ON a.tenant_id = m.tenant_id AND a.organization_id = m.organization_id \
              AND a.agent_id = m.expert_agent_id \
             WHERE m.tenant_id = $1 AND m.organization_id = $2 AND m.deleted_at IS NULL \
             ORDER BY m.team_id ASC, m.position ASC"
        );
        let team_rows = crate::pg_query!(
            self.pool,
            sqlx::AssertSqlSafe(teams_query.as_str()),
            tenant_id as i64,
            organization_id as i64
        )?;
        let member_rows = crate::pg_query!(
            self.pool,
            sqlx::AssertSqlSafe(members_query.as_str()),
            tenant_id as i64,
            organization_id as i64
        )?;
        team_rows
            .iter()
            .map(|team| team_from_rows(team, &member_rows))
            .collect()
    }

    /// One team read from exactly one organization lane.
    fn team_in(
        &self,
        tenant_id: u64,
        organization_id: u64,
        team_id: &str,
    ) -> KernelResult<Option<ExpertTeamRow>> {
        let teams_query = format!(
            "SELECT {TEAM_SELECT} FROM ai_expert_team \
             WHERE tenant_id = $1 AND organization_id = $2 AND team_id = $3 \
               AND deleted_at IS NULL AND status = 1 \
             LIMIT 1"
        );
        let members_query = format!(
            "SELECT {TEAM_MEMBER_SELECT} \
             FROM ai_expert_team_member m \
             LEFT JOIN ai_agent a \
               ON a.tenant_id = m.tenant_id AND a.organization_id = m.organization_id \
              AND a.agent_id = m.expert_agent_id \
             WHERE m.tenant_id = $1 AND m.organization_id = $2 AND m.team_id = $3 \
               AND m.deleted_at IS NULL \
             ORDER BY m.position ASC"
        );
        let team_row = crate::pg_query_optional!(
            self.pool,
            sqlx::AssertSqlSafe(teams_query.as_str()),
            tenant_id as i64,
            organization_id as i64,
            team_id
        )?;
        let Some(team) = team_row else {
            return Ok(None);
        };
        let member_rows = crate::pg_query!(
            self.pool,
            sqlx::AssertSqlSafe(members_query.as_str()),
            tenant_id as i64,
            organization_id as i64,
            team_id
        )?;
        Ok(Some(team_from_rows(&team, &member_rows)?))
    }

    /// The curated collections of exactly one organization lane.
    fn collections_in(
        &self,
        tenant_id: u64,
        organization_id: u64,
    ) -> KernelResult<Vec<ExpertCollectionRow>> {
        let collections_query = format!(
            "SELECT {COLLECTION_SELECT} FROM ai_expert_collection \
             WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL AND status = 1 \
             ORDER BY sort_order ASC, created_at DESC, id DESC"
        );
        let items_query = format!(
            "SELECT {COLLECTION_ITEM_SELECT} \
             FROM ai_expert_collection_item i \
             LEFT JOIN ai_agent a \
               ON a.tenant_id = i.tenant_id AND a.organization_id = i.organization_id \
              AND a.agent_id = i.expert_agent_id \
             WHERE i.tenant_id = $1 AND i.organization_id = $2 AND i.deleted_at IS NULL \
             ORDER BY i.collection_code ASC, i.position ASC"
        );
        let collection_rows = crate::pg_query!(
            self.pool,
            sqlx::AssertSqlSafe(collections_query.as_str()),
            tenant_id as i64,
            organization_id as i64
        )?;
        let item_rows = crate::pg_query!(
            self.pool,
            sqlx::AssertSqlSafe(items_query.as_str()),
            tenant_id as i64,
            organization_id as i64
        )?;
        collection_rows
            .iter()
            .map(|collection| collection_from_rows(collection, &item_rows))
            .collect()
    }

    /// One collection read from exactly one organization lane.
    fn collection_in(
        &self,
        tenant_id: u64,
        organization_id: u64,
        collection_code: &str,
    ) -> KernelResult<Option<ExpertCollectionRow>> {
        let collections_query = format!(
            "SELECT {COLLECTION_SELECT} FROM ai_expert_collection \
             WHERE tenant_id = $1 AND organization_id = $2 AND collection_code = $3 \
               AND deleted_at IS NULL AND status = 1 \
             LIMIT 1"
        );
        let items_query = format!(
            "SELECT {COLLECTION_ITEM_SELECT} \
             FROM ai_expert_collection_item i \
             LEFT JOIN ai_agent a \
               ON a.tenant_id = i.tenant_id AND a.organization_id = i.organization_id \
              AND a.agent_id = i.expert_agent_id \
             WHERE i.tenant_id = $1 AND i.organization_id = $2 AND i.collection_code = $3 \
               AND i.deleted_at IS NULL \
             ORDER BY i.position ASC"
        );
        let collection_row = crate::pg_query_optional!(
            self.pool,
            sqlx::AssertSqlSafe(collections_query.as_str()),
            tenant_id as i64,
            organization_id as i64,
            collection_code
        )?;
        let Some(collection) = collection_row else {
            return Ok(None);
        };
        let item_rows = crate::pg_query!(
            self.pool,
            sqlx::AssertSqlSafe(items_query.as_str()),
            tenant_id as i64,
            organization_id as i64,
            collection_code
        )?;
        Ok(Some(collection_from_rows(&collection, &item_rows)?))
    }
}

/// Metric label of the process-wide expert catalog cache.
#[cfg(feature = "postgres-sync")]
pub const EXPERT_CATALOG_CACHE_LABEL: &str = "agents.expert_catalog";

/// Prefix of the refresh cadence variable, `SDKWORK_AGENTS_EXPERT`, so
/// [`CatalogRefreshConfig::from_env`] reads
/// `SDKWORK_AGENTS_EXPERT_CATALOG_REFRESH_SECONDS`.
#[cfg(feature = "postgres-sync")]
pub const EXPERT_CATALOG_REFRESH_ENV_PREFIX: &str = "SDKWORK_AGENTS_EXPERT";

/// Refresh cadence when the environment says nothing: one refill per minute.
#[cfg(feature = "postgres-sync")]
pub const EXPERT_CATALOG_REFRESH_DEFAULT_SECONDS: u64 = 60;

/// Tenant the expert catalog is seeded and served for.
#[cfg(feature = "postgres-sync")]
pub const EXPERT_CATALOG_DEFAULT_TENANT_ID: u64 = 100_001;

/// Organization lane the expert catalog is seeded and served for.
#[cfg(feature = "postgres-sync")]
pub const EXPERT_CATALOG_DEFAULT_ORGANIZATION_ID: u64 = 0;

/// Optional override of the tenant the snapshot is filled for.
#[cfg(feature = "postgres-sync")]
pub const ENV_EXPERT_CATALOG_TENANT_ID: &str = "SDKWORK_AGENTS_EXPERT_CATALOG_TENANT_ID";

/// Optional override of the organization lane the snapshot is filled for.
#[cfg(feature = "postgres-sync")]
pub const ENV_EXPERT_CATALOG_ORGANIZATION_ID: &str =
    "SDKWORK_AGENTS_EXPERT_CATALOG_ORGANIZATION_ID";

/// The process-wide expert catalog snapshot.
#[cfg(feature = "postgres-sync")]
pub type ExpertCatalogCache = Arc<CatalogCache<ExpertCatalogSnapshot>>;

/// Refresher that keeps [`ExpertCatalogCache`] warm.
#[cfg(feature = "postgres-sync")]
pub type ExpertCatalogRefresher =
    CatalogRefresher<ExpertCatalogSnapshot, PostgresExpertCatalogLoader>;

/// Builds [`ExpertCatalogSnapshot`] from the canonical catalog statements.
///
/// The whole published catalog of one scope is read in one grouped-translation
/// fill statement plus one division statement — the two reads the paginated
/// path used to run per page — so a refill costs milliseconds.
#[cfg(feature = "postgres-sync")]
pub struct PostgresExpertCatalogLoader {
    pool: BlockingPostgresPool,
    tenant_id: u64,
    organization_id: u64,
    generation: std::sync::atomic::AtomicU64,
}

#[cfg(feature = "postgres-sync")]
impl PostgresExpertCatalogLoader {
    /// Fill the snapshot for one explicit catalog scope.
    pub fn new(pool: BlockingPostgresPool, tenant_id: u64, organization_id: u64) -> Self {
        Self {
            pool,
            tenant_id,
            organization_id,
            generation: std::sync::atomic::AtomicU64::new(0),
        }
    }

    /// Fill the snapshot for the scope the deployment seeds and serves.
    ///
    /// `SDKWORK_AGENTS_EXPERT_CATALOG_TENANT_ID` and
    /// `SDKWORK_AGENTS_EXPERT_CATALOG_ORGANIZATION_ID` override the seeded
    /// platform scope; a request outside that scope keeps reading the page
    /// statement, so an override can never change what a tenant sees.
    pub fn from_env(pool: BlockingPostgresPool) -> Self {
        let tenant_id = env_u64(
            ENV_EXPERT_CATALOG_TENANT_ID,
            EXPERT_CATALOG_DEFAULT_TENANT_ID,
        );
        let organization_id = env_u64(
            ENV_EXPERT_CATALOG_ORGANIZATION_ID,
            EXPERT_CATALOG_DEFAULT_ORGANIZATION_ID,
        );
        Self::new(pool, tenant_id, organization_id)
    }
}

#[cfg(feature = "postgres-sync")]
#[async_trait::async_trait]
impl CatalogLoader for PostgresExpertCatalogLoader {
    type Item = ExpertCatalogSnapshot;

    /// The canonical schema keeps no catalog generation row, so every tick
    /// refills; a refill is one small indexed read and stays independent of the
    /// publication order of the two statements.
    async fn probe(&self) -> Result<Option<u64>, String> {
        Ok(None)
    }

    async fn fill(&self) -> Result<(u64, Self::Item), String> {
        let rows = load_scope_experts(&self.pool, self.tenant_id, self.organization_id)
            .map_err(|error| error.to_string())?;
        let divisions = load_scope_divisions(&self.pool, self.tenant_id, self.organization_id)
            .map_err(|error| error.to_string())?;
        let generation = self
            .generation
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
            + 1;
        Ok((
            generation,
            ExpertCatalogSnapshot::new(
                self.tenant_id,
                self.organization_id,
                rows,
                divisions,
                generation,
            ),
        ))
    }
}

/// Build one cache + refresher pair for `pool`.
///
/// The caller starts the refresher once a Tokio runtime is available
/// (`CatalogRefresher::start` warms the snapshot and then runs the timer); the
/// store keeps serving the statement until the first fill publishes.
#[cfg(feature = "postgres-sync")]
pub fn build_expert_catalog_cache(
    pool: &BlockingPostgresPool,
) -> (ExpertCatalogCache, Arc<ExpertCatalogRefresher>) {
    let cache = Arc::new(CatalogCache::new(EXPERT_CATALOG_CACHE_LABEL));
    let loader = Arc::new(PostgresExpertCatalogLoader::from_env(pool.clone()));
    let refresher = Arc::new(CatalogRefresher::new(
        cache.clone(),
        loader,
        expert_catalog_refresh_config(),
    ));
    (cache, refresher)
}

/// Refresh cadence for the expert catalog cache.
#[cfg(feature = "postgres-sync")]
pub fn expert_catalog_refresh_config() -> CatalogRefreshConfig {
    CatalogRefreshConfig::from_env(
        EXPERT_CATALOG_REFRESH_ENV_PREFIX,
        EXPERT_CATALOG_REFRESH_DEFAULT_SECONDS,
    )
}

/// The first catalogue cache the process installed, if any.
///
/// Kept for callers that only need one handle. Invalidation must not use this:
/// a process can compose more than one Agents surface, and each surface owns a
/// cache (see [`PROCESS_EXPERT_CATALOG_CACHES`]).
#[cfg(feature = "postgres-sync")]
pub fn expert_catalog_cache() -> Option<&'static ExpertCatalogCache> {
    PROCESS_EXPERT_CATALOG_CACHE.get()
}

/// Publish `cache` as a process-wide catalogue cache.
///
/// A deployment can compose the Agents app-api and backend-api contributions in
/// the same process (the CloudRouter edge runtime does), and each contribution
/// builds its own `AgentHttpState` and catalogue snapshot. Every installed cache
/// is retained here so a write served by one surface invalidates all of them;
/// keeping only the first would leave the public market on the other surface
/// serving a snapshot taken before the write.
#[cfg(feature = "postgres-sync")]
pub fn install_expert_catalog_cache(cache: ExpertCatalogCache) {
    let _ = PROCESS_EXPERT_CATALOG_CACHE.set(cache.clone());
    let mut caches = PROCESS_EXPERT_CATALOG_CACHES
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    let pointer = Arc::as_ptr(&cache);
    if caches.iter().any(|cached| cached.as_ptr() == pointer) {
        return;
    }
    // Drop entries whose owning state was already shut down, so a test or a
    // re-bootstrap cannot grow this registry for the life of the process.
    caches.retain(|cached| cached.strong_count() > 0);
    caches.push(Arc::downgrade(&cache));
}

/// Mark every installed catalogue cache stale after a catalog write.
///
/// The write paths that do not own a cache ([`ExpertCatalogStore`]
/// implementations outside this module, and the managed-agent repository whose
/// status writes feed the market) reach every surface through this handle.
/// Without an installed cache this is a no-op.
#[cfg(feature = "postgres-sync")]
pub fn mark_expert_catalog_dirty() {
    let Some(registry) = PROCESS_EXPERT_CATALOG_CACHES.get() else {
        return;
    };
    mark_catalog_caches_dirty(registry);
}

/// Marks every live cache in `registry` dirty and drops dead handles.
#[cfg(feature = "postgres-sync")]
fn mark_catalog_caches_dirty(registry: &CatalogCacheRegistry) {
    let mut caches = registry.lock().unwrap_or_else(|poison| poison.into_inner());
    caches.retain(|cached| match cached.upgrade() {
        Some(cache) => {
            cache.mark_dirty();
            true
        }
        None => false,
    });
}

#[cfg(feature = "postgres-sync")]
static PROCESS_EXPERT_CATALOG_CACHE: std::sync::OnceLock<ExpertCatalogCache> =
    std::sync::OnceLock::new();

/// Handles of every catalogue cache installed in this process.
#[cfg(feature = "postgres-sync")]
type CatalogCacheRegistry = Mutex<Vec<std::sync::Weak<CatalogCache<ExpertCatalogSnapshot>>>>;

/// Registry of every catalogue cache installed in this process.
///
/// Weak handles keep the registry from extending the lifetime of an
/// `AgentHttpState` that has already been dropped.
#[cfg(feature = "postgres-sync")]
static PROCESS_EXPERT_CATALOG_CACHES: std::sync::OnceLock<CatalogCacheRegistry> =
    std::sync::OnceLock::new();

/// One optional numeric environment value, falling back to `default`.
#[cfg(feature = "postgres-sync")]
fn env_u64(key: &str, default: u64) -> u64 {
    std::env::var(key)
        .ok()
        .and_then(|raw| raw.trim().parse::<u64>().ok())
        .unwrap_or(default)
}

#[cfg(feature = "postgres-sync")]
fn row_error(error: sqlx::Error) -> KernelError {
    KernelError::provider_error("expert_catalog_row", error.to_string())
}

#[cfg(feature = "postgres-sync")]
fn string_list(raw: &str) -> Vec<String> {
    serde_json::from_str::<Vec<String>>(raw).unwrap_or_default()
}

#[cfg(feature = "postgres-sync")]
fn team_from_rows(
    team: &sqlx::postgres::PgRow,
    members: &[sqlx::postgres::PgRow],
) -> KernelResult<ExpertTeamRow> {
    let team_id: String = team.try_get("team_id").map_err(row_error)?;
    let mut ordered = Vec::new();
    for member in members {
        let member_team: String = member.try_get("team_id").map_err(row_error)?;
        if member_team != team_id {
            continue;
        }
        ordered.push(ExpertTeamMemberRow {
            expert_agent_id: member.try_get("expert_agent_id").map_err(row_error)?,
            expert_slug: member.try_get("expert_slug").map_err(row_error)?,
            position: member.try_get("position").map_err(row_error)?,
            duty: member.try_get("duty").map_err(row_error)?,
            duty_en: member.try_get("duty_en").map_err(row_error)?,
            instructions: member.try_get("instructions").map_err(row_error)?,
            instructions_en: member.try_get("instructions_en").map_err(row_error)?,
        });
    }
    Ok(ExpertTeamRow {
        id: team.try_get("id").map_err(row_error)?,
        created_at: team.try_get("created_at").map_err(row_error)?,
        team_id,
        category_code: team.try_get("category_code").map_err(row_error)?,
        avatar_uri: team.try_get("avatar_uri").map_err(row_error)?,
        name: team.try_get("name").map_err(row_error)?,
        name_en: team.try_get("name_en").map_err(row_error)?,
        description: team.try_get("description").map_err(row_error)?,
        description_en: team.try_get("description_en").map_err(row_error)?,
        tags: string_list(&team.try_get::<String, _>("tags_json").map_err(row_error)?),
        tags_en: string_list(
            &team
                .try_get::<String, _>("tags_en_json")
                .map_err(row_error)?,
        ),
        goal: team.try_get("goal").map_err(row_error)?,
        goal_en: team.try_get("goal_en").map_err(row_error)?,
        constraints: team.try_get("constraints_text").map_err(row_error)?,
        delivery_requirements: team.try_get("delivery_requirements").map_err(row_error)?,
        delivery_requirements_en: team
            .try_get("delivery_requirements_en")
            .map_err(row_error)?,
        examples: string_list(
            &team
                .try_get::<String, _>("examples_json")
                .map_err(row_error)?,
        ),
        examples_en: string_list(
            &team
                .try_get::<String, _>("examples_en_json")
                .map_err(row_error)?,
        ),
        coordinator_mode: team.try_get("coordinator_mode").map_err(row_error)?,
        coordinator_template_id: team.try_get("coordinator_template_id").map_err(row_error)?,
        coordinator_prompt: team.try_get("coordinator_prompt").map_err(row_error)?,
        sort_order: team.try_get("sort_order").map_err(row_error)?,
        allowed_role_codes: string_list(
            &team
                .try_get::<String, _>("allowed_role_codes_json")
                .map_err(row_error)?,
        ),
        members: ordered,
    })
}

/// Write the ordered member set of one team inside the caller's transaction.
///
/// The caller has already removed the previous rows, so this only inserts; the
/// `(team_id, position)` and `(team_id, expert_agent_id)` uniqueness the schema
/// enforces therefore cannot collide with a stale position.
#[cfg(feature = "postgres-sync")]
#[allow(clippy::too_many_arguments)]
async fn write_team_members(
    transaction: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    tenant_id: i64,
    organization_id: i64,
    team_uuid: &str,
    team_id: &str,
    members: &[ExpertTeamMemberRow],
    member_ids: &[i64],
) -> Result<(), sqlx::Error> {
    for (index, member) in members.iter().enumerate() {
        let Some(id) = member_ids.get(index).copied() else {
            continue;
        };
        sqlx::query(
            "INSERT INTO ai_expert_team_member (\
                id, uuid, tenant_id, organization_id, team_id, expert_agent_id, \
                position, duty, duty_en, instructions, instructions_en, \
                created_at, updated_at\
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, \
                CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)",
        )
        .bind(id)
        .bind(format!("{team_uuid}.member.{index}"))
        .bind(tenant_id)
        .bind(organization_id)
        .bind(team_id)
        .bind(member.expert_agent_id.as_str())
        .bind(member.position)
        .bind(member.duty.as_str())
        .bind(member.duty_en.as_str())
        .bind(member.instructions.as_str())
        .bind(member.instructions_en.as_str())
        .execute(&mut **transaction)
        .await?;
    }
    Ok(())
}

#[cfg(feature = "postgres-sync")]
impl ExpertCatalogStore for PostgresExpertCatalogStore {
    fn role_restriction_enabled(&self, tenant_id: u64, organization_id: u64) -> KernelResult<bool> {
        let rows = crate::pg_query!(
            self.pool,
            sqlx::AssertSqlSafe(
                "SELECT role_restriction_enabled FROM agent_visibility_policy WHERE tenant_id = $1 AND organization_id = $2"
            ),
            tenant_id as i64,
            organization_id as i64,
        )?;
        match rows.first() {
            Some(row) => Ok(row
                .try_get::<bool, _>("role_restriction_enabled")
                .map_err(row_error)?),
            None => Ok(false),
        }
    }

    fn divisions(
        &self,
        tenant_id: u64,
        organization_id: u64,
    ) -> KernelResult<Vec<ExpertDivisionRecord>> {
        load_scope_divisions(&self.pool, tenant_id, organization_id)
    }

    fn experts(&self, tenant_id: u64, organization_id: u64) -> KernelResult<Vec<ExpertRecord>> {
        load_scope_experts(&self.pool, tenant_id, organization_id)
    }

    fn expert_page(
        &self,
        tenant_id: u64,
        organization_id: u64,
        filter: &ExpertPageFilter,
        page: i64,
        page_size: i64,
    ) -> KernelResult<ExpertPageRecord> {
        // A published snapshot of this scope holds every row the page statement
        // would read, so the page is one filtered slice instead of a statement.
        // The slice reproduces the same `LIMIT`/`OFFSET` window and the same
        // exact total; any other scope keeps the statement path below.
        if let Some(snapshot) = self.snapshot(tenant_id, organization_id) {
            return Ok(snapshot.expert_page(filter, page, page_size));
        }
        let page_size = page_size.max(1);
        let offset = (page.max(1) - 1).saturating_mul(page_size);
        let rows = crate::pg_query!(
            self.pool,
            sqlx::AssertSqlSafe(EXPERT_PAGE_SQL.as_str()),
            tenant_id as i64,
            organization_id as i64,
            page_size,
            offset,
            filter.division_code.as_deref(),
            filter.viewer_role_codes.clone(),
        )?;
        let total_items = match rows.first() {
            Some(row) => row.try_get::<i64, _>("total_items").map_err(row_error)? as u64,
            None => {
                let row = crate::pg_query!(
                    self.pool,
                    sqlx::AssertSqlSafe(EXPERT_PAGE_COUNT_SQL),
                    tenant_id as i64,
                    organization_id as i64,
                    filter.division_code.as_deref(),
                    filter.viewer_role_codes.clone(),
                )?
                .into_iter()
                .next();
                row.map(|row| row.try_get::<i64, _>("total_items"))
                    .transpose()
                    .map_err(row_error)?
                    .unwrap_or(0) as u64
            }
        };
        Ok(ExpertPageRecord {
            items: rows
                .iter()
                .map(row_to_expert)
                .collect::<KernelResult<_>>()?,
            total_items,
        })
    }

    fn expert_summary(
        &self,
        tenant_id: u64,
        organization_id: u64,
        filter: &ExpertPageFilter,
    ) -> KernelResult<ExpertSummaryRecord> {
        // A published snapshot already holds every row of this scope, so the
        // counters are one in-memory filter over exactly the rows the page
        // would be sliced from.
        if let Some(snapshot) = self.snapshot(tenant_id, organization_id) {
            return Ok(summarize_expert_rows(
                snapshot.rows.iter().filter(|expert| filter.matches(expert)),
            ));
        }
        let row = crate::pg_query!(
            self.pool,
            sqlx::AssertSqlSafe(EXPERT_SUMMARY_SQL.as_str()),
            tenant_id as i64,
            organization_id as i64,
            filter.division_code.as_deref(),
            filter.viewer_role_codes.clone(),
        )?
        .into_iter()
        .next();
        let Some(row) = row else {
            return Ok(ExpertSummaryRecord::default());
        };
        Ok(ExpertSummaryRecord {
            total: row.try_get::<i64, _>("total_items").map_err(row_error)? as u64,
            featured: row.try_get::<i64, _>("featured_items").map_err(row_error)? as u64,
        })
    }

    fn expert(
        &self,
        tenant_id: u64,
        organization_id: u64,
        slug: &str,
    ) -> KernelResult<Option<ExpertRecord>> {
        self.expert_in(tenant_id, organization_id, slug)
    }

    fn persona(
        &self,
        tenant_id: u64,
        organization_id: u64,
        expert_agent_id: &str,
        locale: &str,
    ) -> KernelResult<Option<ExpertPersonaRecord>> {
        self.persona_in(tenant_id, organization_id, expert_agent_id, locale)
    }

    fn personas(
        &self,
        tenant_id: u64,
        organization_id: u64,
        locale: &str,
    ) -> KernelResult<Vec<ExpertPersonaRecord>> {
        self.personas_in(tenant_id, organization_id, locale)
    }

    fn teams(&self, tenant_id: u64, organization_id: u64) -> KernelResult<Vec<ExpertTeamRow>> {
        self.teams_in(tenant_id, organization_id)
    }

    fn team(
        &self,
        tenant_id: u64,
        organization_id: u64,
        team_id: &str,
    ) -> KernelResult<Option<ExpertTeamRow>> {
        self.team_in(tenant_id, organization_id, team_id)
    }

    fn set_team_role_codes(
        &self,
        tenant_id: u64,
        organization_id: u64,
        team_id: &str,
        role_codes: &[String],
    ) -> KernelResult<bool> {
        let roles_json = serde_json::to_string(role_codes).map_err(|error| {
            KernelError::provider_error(
                "expert_catalog_store",
                format!("encode team allowed role codes: {error}"),
            )
        })?;
        let affected = crate::pg_execute!(
            self.pool,
            sqlx::AssertSqlSafe(
                "UPDATE ai_expert_team \
                 SET allowed_role_codes = $3::jsonb, \
                     updated_at = CURRENT_TIMESTAMP, \
                     version = version + 1 \
                 WHERE tenant_id = $1 AND organization_id = $2 AND team_id = $4 \
                   AND deleted_at IS NULL"
            ),
            tenant_id as i64,
            organization_id as i64,
            roles_json,
            team_id
        )?;
        if affected > 0 {
            self.mark_catalog_dirty();
        }
        Ok(affected > 0)
    }

    fn insert_team(
        &self,
        tenant_id: u64,
        organization_id: u64,
        operator_id: u64,
        team: &ExpertTeamRow,
    ) -> KernelResult<()> {
        let uuid = team_uuid(tenant_id, organization_id, &team.team_id);
        let id = self.id_generator.next_id()? as i64;
        let member_ids = team
            .members
            .iter()
            .map(|_| self.id_generator.next_id().map(|value| value as i64))
            .collect::<KernelResult<Vec<_>>>()?;
        let team = team.clone();
        let tags_json = encode_json_list(&team.tags)?;
        let tags_en_json = encode_json_list(&team.tags_en)?;
        let examples_json = encode_json_list(&team.examples)?;
        let examples_en_json = encode_json_list(&team.examples_en)?;
        let roles_json = encode_json_list(&team.allowed_role_codes)?;
        let team_id = team.team_id.clone();
        let pool = self.pool.clone();
        let pg = pool.pool().clone();
        let inserted = pool.run_kernel(async move {
            let mut transaction = pg.begin().await?;
            let exists = sqlx::query(
                "SELECT 1 FROM ai_expert_team \
                 WHERE tenant_id = $1 AND organization_id = $2 AND team_id = $3",
            )
            .bind(tenant_id as i64)
            .bind(organization_id as i64)
            .bind(team.team_id.as_str())
            .fetch_optional(&mut *transaction)
            .await?;
            if exists.is_some() {
                transaction.rollback().await?;
                return Ok(false);
            }
            sqlx::query(
                "INSERT INTO ai_expert_team (\
                    id, uuid, tenant_id, organization_id, team_id, name, name_en, \
                    description, description_en, tags_json, tags_en_json, goal, goal_en, \
                    constraints_text, coordinator_prompt, delivery_requirements, \
                    delivery_requirements_en, examples_json, examples_en_json, \
                    coordinator_mode, coordinator_template_id, coordinator_template_version, \
                    allowed_role_codes, status, sort_order, version, created_by, updated_by, \
                    created_at, updated_at, category_code, avatar_uri\
                 ) VALUES (\
                    $1, $2, $3, $4, $5, $6, $7, $8, $9, $10::jsonb, $11::jsonb, $12, $13, \
                    $14, $15, $16, $17, $18::jsonb, $19::jsonb, $20, $21, $22, $23::jsonb, \
                    1, $24, 1, $25, $25, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, $26, $27\
                 )",
            )
            .bind(id)
            .bind(uuid.as_str())
            .bind(tenant_id as i64)
            .bind(organization_id as i64)
            .bind(team.team_id.as_str())
            .bind(team.name.as_str())
            .bind(team.name_en.as_str())
            .bind(team.description.as_str())
            .bind(team.description_en.as_str())
            .bind(tags_json.as_str())
            .bind(tags_en_json.as_str())
            .bind(team.goal.as_str())
            .bind(team.goal_en.as_str())
            .bind(team.constraints.as_str())
            .bind(team.coordinator_prompt.as_str())
            .bind(team.delivery_requirements.as_str())
            .bind(team.delivery_requirements_en.as_str())
            .bind(examples_json.as_str())
            .bind(examples_en_json.as_str())
            .bind(team.coordinator_mode.as_str())
            .bind(team.coordinator_template_id.as_str())
            .bind(1_i32)
            .bind(roles_json.as_str())
            .bind(team.sort_order)
            .bind(operator_id as i64)
            .bind(team.category_code.as_deref())
            .bind(team.avatar_uri.as_deref())
            .execute(&mut *transaction)
            .await?;
            write_team_members(
                &mut transaction,
                tenant_id as i64,
                organization_id as i64,
                &uuid,
                &team.team_id,
                &team.members,
                &member_ids,
            )
            .await?;
            transaction.commit().await?;
            Ok(true)
        })?;
        if !inserted {
            return Err(KernelError::conflict(format!(
                "expert team {} already exists",
                team_id
            )));
        }
        self.mark_catalog_dirty();
        Ok(())
    }

    fn replace_team(
        &self,
        tenant_id: u64,
        organization_id: u64,
        operator_id: u64,
        team: &ExpertTeamRow,
    ) -> KernelResult<bool> {
        let uuid = team_uuid(tenant_id, organization_id, &team.team_id);
        let member_ids = team
            .members
            .iter()
            .map(|_| self.id_generator.next_id().map(|value| value as i64))
            .collect::<KernelResult<Vec<_>>>()?;
        let team = team.clone();
        let tags_json = encode_json_list(&team.tags)?;
        let tags_en_json = encode_json_list(&team.tags_en)?;
        let examples_json = encode_json_list(&team.examples)?;
        let examples_en_json = encode_json_list(&team.examples_en)?;
        let roles_json = encode_json_list(&team.allowed_role_codes)?;
        let pool = self.pool.clone();
        let pg = pool.pool().clone();
        let replaced = pool.run_kernel(async move {
            let mut transaction = pg.begin().await?;
            let affected = sqlx::query(
                "UPDATE ai_expert_team SET \
                    name = $4, name_en = $5, description = $6, description_en = $7, \
                    tags_json = $8::jsonb, tags_en_json = $9::jsonb, \
                    goal = $10, goal_en = $11, constraints_text = $12, \
                    coordinator_prompt = $13, delivery_requirements = $14, \
                    delivery_requirements_en = $15, examples_json = $16::jsonb, \
                    examples_en_json = $17::jsonb, coordinator_mode = $18, \
                    coordinator_template_id = $19, allowed_role_codes = $21::jsonb, \
                    sort_order = $22, updated_by = $23, coordinator_template_version = $20, \
                    category_code = $24, avatar_uri = $25, \
                    status = 1, deleted_at = NULL, \
                    updated_at = CURRENT_TIMESTAMP, version = version + 1 \
                 WHERE tenant_id = $1 AND organization_id = $2 AND team_id = $3 \
                   AND deleted_at IS NULL",
            )
            .bind(tenant_id as i64)
            .bind(organization_id as i64)
            .bind(team.team_id.as_str())
            .bind(team.name.as_str())
            .bind(team.name_en.as_str())
            .bind(team.description.as_str())
            .bind(team.description_en.as_str())
            .bind(tags_json.as_str())
            .bind(tags_en_json.as_str())
            .bind(team.goal.as_str())
            .bind(team.goal_en.as_str())
            .bind(team.constraints.as_str())
            .bind(team.coordinator_prompt.as_str())
            .bind(team.delivery_requirements.as_str())
            .bind(team.delivery_requirements_en.as_str())
            .bind(examples_json.as_str())
            .bind(examples_en_json.as_str())
            .bind(team.coordinator_mode.as_str())
            .bind(team.coordinator_template_id.as_str())
            .bind(1_i32)
            .bind(roles_json.as_str())
            .bind(team.sort_order)
            .bind(operator_id as i64)
            .bind(team.category_code.as_deref())
            .bind(team.avatar_uri.as_deref())
            .execute(&mut *transaction)
            .await?
            .rows_affected();
            if affected == 0 {
                transaction.rollback().await?;
                return Ok(false);
            }
            sqlx::query(
                "DELETE FROM ai_expert_team_member \
                 WHERE tenant_id = $1 AND organization_id = $2 AND team_id = $3",
            )
            .bind(tenant_id as i64)
            .bind(organization_id as i64)
            .bind(team.team_id.as_str())
            .execute(&mut *transaction)
            .await?;
            write_team_members(
                &mut transaction,
                tenant_id as i64,
                organization_id as i64,
                &uuid,
                &team.team_id,
                &team.members,
                &member_ids,
            )
            .await?;
            transaction.commit().await?;
            Ok(true)
        });
        if matches!(&replaced, Ok(true)) {
            self.mark_catalog_dirty();
        }
        replaced
    }

    fn delete_team(
        &self,
        tenant_id: u64,
        organization_id: u64,
        _operator_id: u64,
        team_id: &str,
    ) -> KernelResult<bool> {
        let affected = crate::pg_execute!(
            self.pool,
            sqlx::AssertSqlSafe(
                "DELETE FROM ai_expert_team \
                 WHERE tenant_id = $1 AND organization_id = $2 AND team_id = $3"
            ),
            tenant_id as i64,
            organization_id as i64,
            team_id
        )?;
        if affected > 0 {
            self.mark_catalog_dirty();
        }
        Ok(affected > 0)
    }

    fn collections(
        &self,
        tenant_id: u64,
        organization_id: u64,
    ) -> KernelResult<Vec<ExpertCollectionRow>> {
        self.collections_in(tenant_id, organization_id)
    }

    fn collection(
        &self,
        tenant_id: u64,
        organization_id: u64,
        collection_code: &str,
    ) -> KernelResult<Option<ExpertCollectionRow>> {
        self.collection_in(tenant_id, organization_id, collection_code)
    }

    fn featured_shelves(
        &self,
        tenant_id: u64,
        organization_id: u64,
    ) -> KernelResult<Vec<ExpertFeaturedShelfRecord>> {
        Ok(self
            .collections(tenant_id, organization_id)?
            .iter()
            .map(featured_shelf_record)
            .collect())
    }

    fn upsert_featured_shelf(
        &self,
        tenant_id: u64,
        organization_id: u64,
        operator_id: u64,
        command: &ExpertFeaturedShelfCommand,
    ) -> KernelResult<ExpertFeaturedShelfRecord> {
        validate_featured_shelf_command(command)?;
        let expected_version = command
            .expected_version
            .as_deref()
            .map(|value| {
                value
                    .parse::<u64>()
                    .map_err(|_| KernelError::validation("invalid expectedVersion"))
            })
            .transpose()?;

        let title = command.title.trim().to_owned();
        let name_en = localized_or(&command.title_locales, "en-US", &title);
        let description = command
            .description
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or(title.as_str())
            .to_owned();
        let description_en = localized_or(&command.description_locales, "en-US", &description);
        let cover_key = cover_key_for(&command.shelf_code);
        let visibility = command
            .visibility
            .clone()
            .unwrap_or_else(|| "public".to_owned());
        let roles_json = serde_json::to_string(&command.allowed_role_codes).map_err(|error| {
            KernelError::provider_error(
                "expert_catalog_store",
                format!("encode featured allowed role codes: {error}"),
            )
        })?;

        let mut members = command.members.iter().collect::<Vec<_>>();
        members.sort_by_key(|member| member.sort_order);
        let member_ids = members
            .iter()
            .map(|_| self.id_generator.next_id().map(|id| id as i64))
            .collect::<KernelResult<Vec<_>>>()?;

        let id = self.id_generator.next_id()? as i64;
        let uuid = featured_shelf_uuid(tenant_id, organization_id, &command.shelf_code);
        let upsert_sql = if expected_version.is_some() {
            "INSERT INTO ai_expert_collection (\
                id, uuid, tenant_id, organization_id, collection_code, kind, name, name_en, \
                description, description_en, cover_key, artwork_url, visibility, \
                allowed_role_codes_json, status, sort_order, version, created_by, updated_by, \
                created_at, updated_at\
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14::jsonb, \
                1, $15, 1, $16, $16, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP) \
             ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET \
                kind = EXCLUDED.kind, \
                name = EXCLUDED.name, \
                name_en = EXCLUDED.name_en, \
                description = EXCLUDED.description, \
                description_en = EXCLUDED.description_en, \
                cover_key = EXCLUDED.cover_key, \
                artwork_url = EXCLUDED.artwork_url, \
                visibility = EXCLUDED.visibility, \
                allowed_role_codes_json = EXCLUDED.allowed_role_codes_json, \
                status = 1, \
                sort_order = EXCLUDED.sort_order, \
                deleted_at = NULL, \
                version = ai_expert_collection.version + 1, \
                updated_at = CURRENT_TIMESTAMP, \
                updated_by = EXCLUDED.updated_by \
             WHERE ai_expert_collection.version = $17 \
             RETURNING id"
        } else {
            "INSERT INTO ai_expert_collection (\
                id, uuid, tenant_id, organization_id, collection_code, kind, name, name_en, \
                description, description_en, cover_key, artwork_url, visibility, \
                allowed_role_codes_json, status, sort_order, version, created_by, updated_by, \
                created_at, updated_at\
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14::jsonb, \
                1, $15, 1, $16, $16, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP) \
             ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET \
                kind = EXCLUDED.kind, \
                name = EXCLUDED.name, \
                name_en = EXCLUDED.name_en, \
                description = EXCLUDED.description, \
                description_en = EXCLUDED.description_en, \
                cover_key = EXCLUDED.cover_key, \
                artwork_url = EXCLUDED.artwork_url, \
                visibility = EXCLUDED.visibility, \
                allowed_role_codes_json = EXCLUDED.allowed_role_codes_json, \
                status = 1, \
                sort_order = EXCLUDED.sort_order, \
                deleted_at = NULL, \
                version = ai_expert_collection.version + 1, \
                updated_at = CURRENT_TIMESTAMP, \
                updated_by = EXCLUDED.updated_by \
             RETURNING id"
        };

        let pool = self.pool.clone();
        let pg = pool.pool().clone();
        let shelf_code = command.shelf_code.clone();
        let kind = command.kind.clone();
        let description_clone = description.clone();
        let name_en_clone = name_en.clone();
        let roles_json_clone = roles_json.clone();
        let artwork_url = command.artwork_url.clone();
        let sort_order = command.sort_order;
        let member_rows = members
            .iter()
            .zip(member_ids.iter())
            .enumerate()
            .map(|(position, (member, member_id))| {
                let label = member
                    .display_name
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .unwrap_or(member.item_key.as_str())
                    .to_owned();
                (
                    *member_id,
                    member.item_key.clone(),
                    position as i32,
                    label.clone(),
                    label,
                    member.display_description.clone(),
                    member.install_with_collection,
                )
            })
            .collect::<Vec<_>>();
        let upserted = pool.run_kernel(async move {
            let mut transaction = pg.begin().await?;
            let mut query = sqlx::query(upsert_sql)
                .bind(id)
                .bind(uuid.as_str())
                .bind(tenant_id as i64)
                .bind(organization_id as i64)
                .bind(shelf_code.as_str())
                .bind(kind.as_str())
                .bind(title.as_str())
                .bind(name_en_clone.as_str())
                .bind(description_clone.as_str())
                .bind(description_en.as_str())
                .bind(cover_key.as_str())
                .bind(artwork_url.as_deref())
                .bind(visibility.as_str())
                .bind(roles_json_clone.as_str())
                .bind(sort_order)
                .bind(operator_id as i64);
            if let Some(version) = expected_version {
                query = query.bind(version as i64);
            }
            let row = query.fetch_optional(&mut *transaction).await?;
            let Some(row) = row else {
                transaction.rollback().await?;
                return Ok(None);
            };
            let shelf_id: i64 = row.try_get("id")?;
            sqlx::query(
                "DELETE FROM ai_expert_collection_item \
                 WHERE tenant_id = $1 AND organization_id = $2 AND collection_code = $3",
            )
            .bind(tenant_id as i64)
            .bind(organization_id as i64)
            .bind(shelf_code.as_str())
            .execute(&mut *transaction)
            .await?;
            for (index, member) in member_rows.iter().enumerate() {
                sqlx::query(
                    "INSERT INTO ai_expert_collection_item (\
                        id, uuid, tenant_id, organization_id, collection_code, expert_agent_id, \
                        position, label, label_en, display_description, install_with_collection, \
                        created_at, updated_at\
                     ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, \
                        CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)",
                )
                .bind(member.0)
                .bind(format!("{uuid}.item.{index}"))
                .bind(tenant_id as i64)
                .bind(organization_id as i64)
                .bind(shelf_code.as_str())
                .bind(member.1.as_str())
                .bind(member.2)
                .bind(member.3.as_str())
                .bind(member.4.as_str())
                .bind(member.5.as_deref())
                .bind(member.6)
                .execute(&mut *transaction)
                .await?;
            }
            transaction.commit().await?;
            Ok(Some(shelf_id))
        })?;
        if upserted.is_none() {
            return Err(KernelError::conflict("featured shelf version mismatch")
                .with_detail("sdkwork.version_mismatch", "true"));
        }
        self.mark_catalog_dirty();
        self.collection(tenant_id, organization_id, &command.shelf_code)?
            .map(|collection| featured_shelf_record(&collection))
            .ok_or_else(|| KernelError::not_found("featured shelf not found after write"))
    }

    fn delete_featured_shelf(
        &self,
        tenant_id: u64,
        organization_id: u64,
        shelf_code: &str,
    ) -> KernelResult<()> {
        validate_shelf_code(shelf_code)?;
        crate::pg_execute!(
            self.pool,
            sqlx::AssertSqlSafe(
                "DELETE FROM ai_expert_collection \
                 WHERE tenant_id = $1 AND organization_id = $2 AND collection_code = $3"
            ),
            tenant_id as i64,
            organization_id as i64,
            shelf_code
        )?;
        self.mark_catalog_dirty();
        Ok(())
    }

    fn import_public_expert(
        &self,
        tenant_id: u64,
        organization_id: u64,
        operator_id: u64,
        source_slug: &str,
    ) -> KernelResult<ExpertRecord> {
        if organization_id == 0 {
            return Err(KernelError::validation(
                "importing a public expert requires an ORGANIZATION login",
            ));
        }
        let target_slug = public_import_expert_slug(organization_id, source_slug);
        let target_agent_id = format!("agent.expert.{target_slug}");
        let target_code = format!("expert-{target_slug}");
        let source = crate::pg_query_optional!(
            self.pool,
            sqlx::AssertSqlSafe(
                "SELECT agent_id, code, display_name, description, \
                        manifest_json::text AS manifest_json, manifest_schema_version, \
                        default_code_task_intent_json::text AS default_code_task_intent_json, \
                        implementation_provider_id, implementation_kind, implementation_type, \
                        tags_json::text AS tags_json, allowed_role_codes::text AS allowed_role_codes \
                 FROM ai_agent \
                 WHERE tenant_id = $1 AND organization_id = 0 \
                   AND deleted_at IS NULL AND status = 1 \
                   AND manifest_json->>'domain' = 'experts' \
                   AND manifest_json->>'manifest_type' = 'agent' \
                   AND expert_slug = $2 \
                 LIMIT 1"
            ),
            tenant_id as i64,
            source_slug
        )?
        .ok_or_else(|| KernelError::not_found("public expert not found"))?;
        let source_agent_id: String = source.try_get("agent_id").map_err(row_error)?;
        let source_manifest_text: String = source.try_get("manifest_json").map_err(row_error)?;
        let mut source_manifest: serde_json::Value = serde_json::from_str(&source_manifest_text)
            .map_err(|error| {
                KernelError::provider_error(
                    "expert_catalog_store",
                    format!("decode expert manifest: {error}"),
                )
            })?;
        rewrite_imported_expert_manifest(
            &mut source_manifest,
            &target_agent_id,
            &target_code,
            &target_slug,
        )?;
        let target_manifest_text = serde_json::to_string(&source_manifest).map_err(|error| {
            KernelError::provider_error(
                "expert_catalog_store",
                format!("encode expert manifest: {error}"),
            )
        })?;
        let conflict = crate::pg_query_optional!(
            self.pool,
            sqlx::AssertSqlSafe(
                "SELECT 1 FROM ai_agent \
                 WHERE tenant_id = $1 AND (agent_id = $2 OR code = $3) \
                 LIMIT 1"
            ),
            tenant_id as i64,
            target_agent_id.as_str(),
            target_code.as_str()
        )?;
        if conflict.is_some() {
            return Err(KernelError::conflict(format!(
                "expert already exists in this organization: {source_slug}"
            )));
        }
        let translations = crate::pg_query!(
            self.pool,
            sqlx::AssertSqlSafe(
                "SELECT locale, field_name, value, version \
                 FROM ai_expert_translation \
                 WHERE tenant_id = $1 AND organization_id = 0 AND expert_agent_id = $2 \
                 ORDER BY locale ASC, field_name ASC"
            ),
            tenant_id as i64,
            source_agent_id.as_str()
        )?;
        let personas = crate::pg_query!(
            self.pool,
            sqlx::AssertSqlSafe(
                "SELECT locale, persona_text, content_sha256 \
                 FROM ai_expert_persona \
                 WHERE tenant_id = $1 AND organization_id = 0 AND expert_agent_id = $2 \
                 ORDER BY locale ASC"
            ),
            tenant_id as i64,
            source_agent_id.as_str()
        )?;
        let profile = crate::pg_query_optional!(
            self.pool,
            sqlx::AssertSqlSafe(
                "SELECT usage_count, badge_code, sort_order, \
                        to_char(published_at AT TIME ZONE 'UTC', \
                            'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS published_at \
                 FROM ai_expert_profile \
                 WHERE tenant_id = $1 AND organization_id = 0 \
                   AND expert_agent_id = $2 AND deleted_at IS NULL \
                 LIMIT 1"
            ),
            tenant_id as i64,
            source_agent_id.as_str()
        )?;
        let version_row = crate::pg_query_optional!(
            self.pool,
            sqlx::AssertSqlSafe(
                "SELECT version.version_id, version.version_number, \
                        detail.manifest_json::text AS manifest_json, \
                        detail.default_code_task_intent_json::text AS default_code_task_intent_json, \
                        version.implementation_provider_id, version.implementation_kind, \
                        version.implementation_type, version.description \
                 FROM ai_agent_version AS version \
                 INNER JOIN ai_agent_version_detail AS detail \
                    ON detail.tenant_id = version.tenant_id \
                   AND detail.organization_id = version.organization_id \
                   AND detail.agent_id = version.agent_id \
                   AND detail.version_id = version.version_id \
                 WHERE version.tenant_id = $1 AND version.organization_id = 0 AND version.agent_id = $2 \
                 ORDER BY version.version_number DESC, version.id DESC \
                 LIMIT 1"
            ),
            tenant_id as i64,
            source_agent_id.as_str()
        )?;
        let uuid_material = format!(
            "sdkwork.agents.storage.v1\nexpert-import\n{tenant_id}\n{organization_id}\n{target_slug}"
        );
        let agent_uuid = format!(
            "expert.import.{}",
            sdkwork_utils_rust::sha256_hash(uuid_material.as_bytes())
        );
        let agent_id = self.id_generator.next_id()? as i64;
        let translation_ids = translations
            .iter()
            .map(|_| self.id_generator.next_id().map(|id| id as i64))
            .collect::<KernelResult<Vec<_>>>()?;
        let persona_ids = personas
            .iter()
            .map(|_| self.id_generator.next_id().map(|id| id as i64))
            .collect::<KernelResult<Vec<_>>>()?;
        let profile_id = if profile.is_some() {
            Some(self.id_generator.next_id()? as i64)
        } else {
            None
        };
        let version_id_numeric = if version_row.is_some() {
            Some(self.id_generator.next_id()? as i64)
        } else {
            None
        };
        let display_name: String = source.try_get("display_name").map_err(row_error)?;
        let description: Option<String> = source.try_get("description").map_err(row_error)?;
        let manifest_schema_version: Option<String> = source
            .try_get("manifest_schema_version")
            .map_err(row_error)?;
        let default_code_task_intent_json: Option<String> = source
            .try_get("default_code_task_intent_json")
            .map_err(row_error)?;
        let implementation_provider_id: Option<String> = source
            .try_get("implementation_provider_id")
            .map_err(row_error)?;
        let implementation_kind: Option<String> =
            source.try_get("implementation_kind").map_err(row_error)?;
        let implementation_type: String =
            source.try_get("implementation_type").map_err(row_error)?;
        let tags_json: String = source.try_get("tags_json").map_err(row_error)?;
        let allowed_role_codes: String = source.try_get("allowed_role_codes").map_err(row_error)?;
        let mut translation_plans = Vec::new();
        for (index, (row, new_id)) in translations.iter().zip(translation_ids).enumerate() {
            translation_plans.push((
                new_id,
                format!("{agent_uuid}.tr.{index}"),
                row.try_get::<String, _>("locale").map_err(row_error)?,
                row.try_get::<String, _>("field_name").map_err(row_error)?,
                row.try_get::<String, _>("value").map_err(row_error)?,
                row.try_get::<i64, _>("version").map_err(row_error)?,
            ));
        }
        let mut persona_plans = Vec::new();
        for (index, (row, new_id)) in personas.iter().zip(persona_ids).enumerate() {
            persona_plans.push((
                new_id,
                format!("{agent_uuid}.pa.{index}"),
                row.try_get::<String, _>("locale").map_err(row_error)?,
                row.try_get::<String, _>("persona_text")
                    .map_err(row_error)?,
                row.try_get::<String, _>("content_sha256")
                    .map_err(row_error)?,
            ));
        }
        let profile_plan = match (profile.as_ref(), profile_id) {
            (Some(row), Some(id)) => Some((
                id,
                format!("{agent_uuid}.pf"),
                row.try_get::<i32, _>("usage_count").map_err(row_error)?,
                row.try_get::<Option<String>, _>("badge_code")
                    .map_err(row_error)?,
                row.try_get::<i32, _>("sort_order").map_err(row_error)?,
                row.try_get::<Option<String>, _>("published_at")
                    .map_err(row_error)?,
            )),
            _ => None,
        };
        let version_plan = match (version_row.as_ref(), version_id_numeric) {
            (Some(row), Some(id)) => {
                let version_manifest_text: String =
                    row.try_get("manifest_json").map_err(row_error)?;
                let mut version_manifest: serde_json::Value =
                    serde_json::from_str(&version_manifest_text).map_err(|error| {
                        KernelError::provider_error(
                            "expert_catalog_store",
                            format!("decode expert version manifest: {error}"),
                        )
                    })?;
                rewrite_imported_expert_manifest(
                    &mut version_manifest,
                    &target_agent_id,
                    &target_code,
                    &target_slug,
                )?;
                let version_manifest_text =
                    serde_json::to_string(&version_manifest).map_err(|error| {
                        KernelError::provider_error(
                            "expert_catalog_store",
                            format!("encode expert version manifest: {error}"),
                        )
                    })?;
                Some((
                    id,
                    row.try_get::<String, _>("version_id").map_err(row_error)?,
                    row.try_get::<i64, _>("version_number").map_err(row_error)?,
                    version_manifest_text,
                    row.try_get::<Option<String>, _>("default_code_task_intent_json")
                        .map_err(row_error)?,
                    row.try_get::<Option<String>, _>("implementation_provider_id")
                        .map_err(row_error)?,
                    row.try_get::<Option<String>, _>("implementation_kind")
                        .map_err(row_error)?,
                    row.try_get::<Option<String>, _>("implementation_type")
                        .map_err(row_error)?,
                    row.try_get::<Option<String>, _>("description")
                        .map_err(row_error)?,
                ))
            }
            _ => None,
        };
        let pool = self.pool.clone();
        let pg = pool.pool().clone();
        let tenant_db = tenant_id as i64;
        let organization_db = organization_id as i64;
        let operator_db = operator_id as i64;
        let target_agent_id_for_insert = target_agent_id.clone();
        let target_code_for_insert = target_code.clone();
        let target_manifest_for_insert = target_manifest_text.clone();
        pool.run_kernel(async move {
            let mut transaction = pg.begin().await?;
            sqlx::query(
                "INSERT INTO ai_agent (\
                    id, uuid, tenant_id, organization_id, owner_user_id, agent_id, code, \
                    display_name, description, manifest_json, manifest_schema_version, \
                    default_code_task_intent_json, implementation_provider_id, \
                    implementation_kind, implementation_type, status, visibility, \
                    tags_json, allowed_role_codes, created_at, updated_at, deleted_at, version\
                 ) VALUES (\
                    $1, $2, $3, $4, $5, $6, $7, $8, $9, $10::jsonb, $11, $12::jsonb, \
                    $13, $14, $15, 1, 1, $16::jsonb, $17::jsonb, \
                    CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, NULL, 1\
                 )",
            )
            .bind(agent_id)
            .bind(agent_uuid.as_str())
            .bind(tenant_db)
            .bind(organization_db)
            .bind(operator_db)
            .bind(target_agent_id_for_insert.as_str())
            .bind(target_code_for_insert.as_str())
            .bind(display_name.as_str())
            .bind(description.as_deref())
            .bind(target_manifest_for_insert.as_str())
            .bind(manifest_schema_version.as_deref())
            .bind(default_code_task_intent_json.as_deref())
            .bind(implementation_provider_id.as_deref())
            .bind(implementation_kind.as_deref())
            .bind(implementation_type.as_str())
            .bind(tags_json.as_str())
            .bind(allowed_role_codes.as_str())
            .execute(&mut *transaction)
            .await?;
            for (id, uuid, locale, field_name, value, version) in &translation_plans {
                sqlx::query(
                    "INSERT INTO ai_expert_translation (\
                        id, uuid, tenant_id, organization_id, expert_agent_id, locale, \
                        field_name, value, version, created_at, updated_at\
                     ) VALUES (\
                        $1, $2, $3, $4, $5, $6, $7, $8, $9, \
                        CURRENT_TIMESTAMP, CURRENT_TIMESTAMP\
                     )",
                )
                .bind(id)
                .bind(uuid.as_str())
                .bind(tenant_db)
                .bind(organization_db)
                .bind(target_agent_id_for_insert.as_str())
                .bind(locale.as_str())
                .bind(field_name.as_str())
                .bind(value.as_str())
                .bind(version)
                .execute(&mut *transaction)
                .await?;
            }
            for (id, uuid, locale, persona_text, content_sha256) in &persona_plans {
                sqlx::query(
                    "INSERT INTO ai_expert_persona (\
                        id, uuid, tenant_id, organization_id, expert_agent_id, locale, \
                        persona_text, content_sha256, created_at, updated_at\
                     ) VALUES (\
                        $1, $2, $3, $4, $5, $6, $7, $8, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP\
                     )",
                )
                .bind(id)
                .bind(uuid.as_str())
                .bind(tenant_db)
                .bind(organization_db)
                .bind(target_agent_id_for_insert.as_str())
                .bind(locale.as_str())
                .bind(persona_text.as_str())
                .bind(content_sha256.as_str())
                .execute(&mut *transaction)
                .await?;
            }
            if let Some((id, uuid, usage_count, badge_code, sort_order, published_at)) =
                profile_plan
            {
                sqlx::query(
                    "INSERT INTO ai_expert_profile (\
                        id, uuid, tenant_id, organization_id, expert_agent_id, \
                        usage_count, badge_code, sort_order, published_at, \
                        created_by, updated_by, created_at, updated_at\
                     ) VALUES (\
                        $1, $2, $3, $4, $5, $6, $7, $8, $9::timestamptz, \
                        $10, $10, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP\
                     )",
                )
                .bind(id)
                .bind(uuid.as_str())
                .bind(tenant_db)
                .bind(organization_db)
                .bind(target_agent_id_for_insert.as_str())
                .bind(usage_count)
                .bind(badge_code.as_deref())
                .bind(sort_order)
                .bind(published_at.as_deref())
                .bind(operator_db)
                .execute(&mut *transaction)
                .await?;
            }
            if let Some((
                id,
                version_id,
                version_number,
                version_manifest,
                version_default_intent,
                version_provider_id,
                version_implementation_kind,
                version_implementation_type,
                version_description,
            )) = version_plan
            {
                sqlx::query(
                    "WITH inserted AS (\
                     INSERT INTO ai_agent_version (\
                        id, tenant_id, organization_id, agent_id, version_id, version_number, \
                        manifest_json, default_code_task_intent_json, implementation_provider_id, \
                        implementation_kind, implementation_type, description, created_by, \
                        created_at, activated_at\
                     ) VALUES (\
                        $1, $2, $3, $4, $5, $6, $7::jsonb, $8::jsonb, $9, $10, $11, $12, $13, \
                        CURRENT_TIMESTAMP, CURRENT_TIMESTAMP\
                     ) RETURNING tenant_id, organization_id, agent_id, version_id, manifest_json, \
                        default_code_task_intent_json, created_at, updated_at\
                     ) INSERT INTO ai_agent_version_detail (\
                        tenant_id, organization_id, agent_id, version_id, manifest_json, \
                        default_code_task_intent_json, created_at, updated_at\
                     ) SELECT tenant_id, organization_id, agent_id, version_id, manifest_json, \
                        default_code_task_intent_json, created_at, updated_at FROM inserted \
                     WHERE inserted.tenant_id = $2 AND inserted.organization_id = $3",
                )
                .bind(id)
                .bind(tenant_db)
                .bind(organization_db)
                .bind(target_agent_id_for_insert.as_str())
                .bind(version_id.as_str())
                .bind(version_number)
                .bind(version_manifest.as_str())
                .bind(version_default_intent.as_deref())
                .bind(version_provider_id.as_deref())
                .bind(version_implementation_kind.as_deref())
                .bind(version_implementation_type.as_deref())
                .bind(version_description.as_deref())
                .bind(operator_db)
                .execute(&mut *transaction)
                .await?;
            }
            transaction.commit().await?;
            Ok(())
        })?;
        self.mark_catalog_dirty();
        self.expert_in(tenant_id, organization_id, &target_slug)?
            .ok_or_else(|| KernelError::not_found("imported expert not found after write"))
    }

    fn publish_public_expert(
        &self,
        tenant_id: u64,
        organization_id: u64,
        operator_id: u64,
        source_slug: &str,
    ) -> KernelResult<ExpertPublicMarketPublicationRecord> {
        if organization_id == 0 {
            return Err(KernelError::validation(
                "publishing an expert to the public market requires an ORGANIZATION login",
            ));
        }
        let source = crate::pg_query_optional!(
            self.pool,
            sqlx::AssertSqlSafe(
                "SELECT id, agent_id, code, display_name, description, \
                        manifest_json::text AS manifest_json, manifest_schema_version, \
                        default_code_task_intent_json::text AS default_code_task_intent_json, \
                        implementation_provider_id, implementation_kind, implementation_type, \
                        tags_json::text AS tags_json, allowed_role_codes::text AS allowed_role_codes, \
                        public_market_public_id \
                 FROM ai_agent \
                 WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL \
                   AND status = 1 AND manifest_json->>'domain' = 'experts' \
                   AND manifest_json->>'manifest_type' = 'agent' AND expert_slug = $3 \
                 LIMIT 1"
            ),
            tenant_id as i64,
            organization_id as i64,
            source_slug
        )?
        .ok_or_else(|| KernelError::not_found("expert not found"))?;
        let source_id: i64 = source.try_get("id").map_err(row_error)?;
        let source_agent_id: String = source.try_get("agent_id").map_err(row_error)?;
        let source_code: String = source.try_get("code").map_err(row_error)?;
        let source_manifest_text: String = source.try_get("manifest_json").map_err(row_error)?;
        let existing_public_id: i64 = source
            .try_get("public_market_public_id")
            .map_err(row_error)?;
        if existing_public_id != 0 {
            return Err(KernelError::conflict(format!(
                "expert is already published to the public market: {source_slug}"
            )));
        }
        let target_slug = public_publish_expert_slug(organization_id, source_slug);
        let target_agent_id = format!("agent.expert.{target_slug}");
        let target_code = format!("expert-{target_slug}");
        let mut target_manifest: serde_json::Value = serde_json::from_str(&source_manifest_text)
            .map_err(|error| {
                KernelError::provider_error(
                    "expert_catalog_store",
                    format!("decode expert manifest: {error}"),
                )
            })?;
        rewrite_imported_expert_manifest(
            &mut target_manifest,
            &target_agent_id,
            &target_code,
            &target_slug,
        )?;
        let target_manifest_text = serde_json::to_string(&target_manifest).map_err(|error| {
            KernelError::provider_error(
                "expert_catalog_store",
                format!("encode expert manifest: {error}"),
            )
        })?;
        let conflict = crate::pg_query_optional!(
            self.pool,
            sqlx::AssertSqlSafe(
                "SELECT 1 FROM ai_agent \
                 WHERE tenant_id = $1 AND (agent_id = $2 OR code = $3) \
                 LIMIT 1"
            ),
            tenant_id as i64,
            target_agent_id.as_str(),
            target_code.as_str()
        )?;
        if conflict.is_some() {
            return Err(KernelError::conflict(format!(
                "expert already exists in the public market: {source_slug}"
            )));
        }
        let translations = crate::pg_query!(
            self.pool,
            sqlx::AssertSqlSafe(
                "SELECT locale, field_name, value, version \
                 FROM ai_expert_translation \
                 WHERE tenant_id = $1 AND organization_id = $2 AND expert_agent_id = $3 \
                 ORDER BY locale ASC, field_name ASC"
            ),
            tenant_id as i64,
            organization_id as i64,
            source_agent_id.as_str()
        )?;
        let personas = crate::pg_query!(
            self.pool,
            sqlx::AssertSqlSafe(
                "SELECT locale, persona_text, content_sha256 \
                 FROM ai_expert_persona \
                 WHERE tenant_id = $1 AND organization_id = $2 AND expert_agent_id = $3 \
                 ORDER BY locale ASC"
            ),
            tenant_id as i64,
            organization_id as i64,
            source_agent_id.as_str()
        )?;
        let profile = crate::pg_query_optional!(
            self.pool,
            sqlx::AssertSqlSafe(
                "SELECT usage_count, badge_code, sort_order, \
                        to_char(published_at AT TIME ZONE 'UTC', \
                            'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS published_at \
                 FROM ai_expert_profile \
                 WHERE tenant_id = $1 AND organization_id = $2 \
                   AND expert_agent_id = $3 AND deleted_at IS NULL \
                 LIMIT 1"
            ),
            tenant_id as i64,
            organization_id as i64,
            source_agent_id.as_str()
        )?;
        let version_row = crate::pg_query_optional!(
            self.pool,
            sqlx::AssertSqlSafe(
                "SELECT version.version_id, version.version_number, \
                        detail.manifest_json::text AS manifest_json, \
                        detail.default_code_task_intent_json::text AS default_code_task_intent_json, \
                        version.implementation_provider_id, version.implementation_kind, \
                        version.implementation_type, version.description \
                 FROM ai_agent_version AS version \
                 INNER JOIN ai_agent_version_detail AS detail \
                    ON detail.tenant_id = version.tenant_id \
                   AND detail.organization_id = version.organization_id \
                   AND detail.agent_id = version.agent_id \
                   AND detail.version_id = version.version_id \
                 WHERE version.tenant_id = $1 AND version.organization_id = $2 AND version.agent_id = $3 \
                 ORDER BY version.version_number DESC, version.id DESC \
                 LIMIT 1"
            ),
            tenant_id as i64,
            organization_id as i64,
            source_agent_id.as_str()
        )?;
        let uuid_material = format!(
            "sdkwork.agents.storage.v1\nexpert-publish\n{tenant_id}\n{organization_id}\n{target_slug}"
        );
        let agent_uuid = format!(
            "expert.publish.{}",
            sdkwork_utils_rust::sha256_hash(uuid_material.as_bytes())
        );
        let agent_id = self.id_generator.next_id()? as i64;
        let translation_ids = translations
            .iter()
            .map(|_| self.id_generator.next_id().map(|id| id as i64))
            .collect::<KernelResult<Vec<_>>>()?;
        let persona_ids = personas
            .iter()
            .map(|_| self.id_generator.next_id().map(|id| id as i64))
            .collect::<KernelResult<Vec<_>>>()?;
        let profile_id = if profile.is_some() {
            Some(self.id_generator.next_id()? as i64)
        } else {
            None
        };
        let version_id_numeric = if version_row.is_some() {
            Some(self.id_generator.next_id()? as i64)
        } else {
            None
        };
        let display_name: String = source.try_get("display_name").map_err(row_error)?;
        let description: Option<String> = source.try_get("description").map_err(row_error)?;
        let manifest_schema_version: Option<String> = source
            .try_get("manifest_schema_version")
            .map_err(row_error)?;
        let default_code_task_intent_json: Option<String> = source
            .try_get("default_code_task_intent_json")
            .map_err(row_error)?;
        let implementation_provider_id: Option<String> = source
            .try_get("implementation_provider_id")
            .map_err(row_error)?;
        let implementation_kind: Option<String> =
            source.try_get("implementation_kind").map_err(row_error)?;
        let implementation_type: String =
            source.try_get("implementation_type").map_err(row_error)?;
        let tags_json: String = source.try_get("tags_json").map_err(row_error)?;
        let allowed_role_codes: String = source.try_get("allowed_role_codes").map_err(row_error)?;
        let mut translation_plans = Vec::new();
        for (index, (row, new_id)) in translations.iter().zip(translation_ids).enumerate() {
            translation_plans.push((
                new_id,
                format!("{agent_uuid}.tr.{index}"),
                row.try_get::<String, _>("locale").map_err(row_error)?,
                row.try_get::<String, _>("field_name").map_err(row_error)?,
                row.try_get::<String, _>("value").map_err(row_error)?,
                row.try_get::<i64, _>("version").map_err(row_error)?,
            ));
        }
        let mut persona_plans = Vec::new();
        for (index, (row, new_id)) in personas.iter().zip(persona_ids).enumerate() {
            persona_plans.push((
                new_id,
                format!("{agent_uuid}.pa.{index}"),
                row.try_get::<String, _>("locale").map_err(row_error)?,
                row.try_get::<String, _>("persona_text")
                    .map_err(row_error)?,
                row.try_get::<String, _>("content_sha256")
                    .map_err(row_error)?,
            ));
        }
        let profile_plan = match (profile.as_ref(), profile_id) {
            (Some(row), Some(id)) => Some((
                id,
                format!("{agent_uuid}.pf"),
                row.try_get::<i32, _>("usage_count").map_err(row_error)?,
                row.try_get::<Option<String>, _>("badge_code")
                    .map_err(row_error)?,
                row.try_get::<i32, _>("sort_order").map_err(row_error)?,
                row.try_get::<Option<String>, _>("published_at")
                    .map_err(row_error)?,
            )),
            _ => None,
        };
        let version_plan = match (version_row.as_ref(), version_id_numeric) {
            (Some(row), Some(id)) => {
                let version_manifest_text: String =
                    row.try_get("manifest_json").map_err(row_error)?;
                let mut version_manifest: serde_json::Value =
                    serde_json::from_str(&version_manifest_text).map_err(|error| {
                        KernelError::provider_error(
                            "expert_catalog_store",
                            format!("decode expert version manifest: {error}"),
                        )
                    })?;
                rewrite_imported_expert_manifest(
                    &mut version_manifest,
                    &target_agent_id,
                    &target_code,
                    &target_slug,
                )?;
                let version_manifest_text =
                    serde_json::to_string(&version_manifest).map_err(|error| {
                        KernelError::provider_error(
                            "expert_catalog_store",
                            format!("encode expert version manifest: {error}"),
                        )
                    })?;
                Some((
                    id,
                    row.try_get::<String, _>("version_id").map_err(row_error)?,
                    row.try_get::<i64, _>("version_number").map_err(row_error)?,
                    version_manifest_text,
                    row.try_get::<Option<String>, _>("default_code_task_intent_json")
                        .map_err(row_error)?,
                    row.try_get::<Option<String>, _>("implementation_provider_id")
                        .map_err(row_error)?,
                    row.try_get::<Option<String>, _>("implementation_kind")
                        .map_err(row_error)?,
                    row.try_get::<Option<String>, _>("implementation_type")
                        .map_err(row_error)?,
                    row.try_get::<Option<String>, _>("description")
                        .map_err(row_error)?,
                ))
            }
            _ => None,
        };
        let source_agent_id_for_record = source_agent_id.clone();
        let source_code_for_log = source_code.clone();
        let target_agent_id_for_insert = target_agent_id.clone();
        let target_code_for_insert = target_code.clone();
        let target_manifest_for_insert = target_manifest_text.clone();
        let pool = self.pool.clone();
        let pg = pool.pool().clone();
        let tenant_db = tenant_id as i64;
        let organization_db = organization_id as i64;
        let operator_db = operator_id as i64;
        let linked_rows = pool.run_kernel(async move {
            let mut transaction = pg.begin().await?;
            sqlx::query(
                "INSERT INTO ai_agent (\
                    id, uuid, tenant_id, organization_id, owner_user_id, agent_id, code, \
                    display_name, description, manifest_json, manifest_schema_version, \
                    default_code_task_intent_json, implementation_provider_id, \
                    implementation_kind, implementation_type, status, visibility, \
                    tags_json, allowed_role_codes, created_at, updated_at, deleted_at, version, \
                    public_market_source_organization_id, public_market_source_agent_id\
                 ) VALUES (\
                    $1, $2, $3, 0, $4, $5, $6, $7, $8, $9::jsonb, $10, $11::jsonb, \
                    $12, $13, $14, 1, 3, $15::jsonb, $16::jsonb, \
                    CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, NULL, 1, $17, $18\
                 )",
            )
            .bind(agent_id)
            .bind(agent_uuid.as_str())
            .bind(tenant_db)
            .bind(operator_db)
            .bind(target_agent_id_for_insert.as_str())
            .bind(target_code_for_insert.as_str())
            .bind(display_name.as_str())
            .bind(description.as_deref())
            .bind(target_manifest_for_insert.as_str())
            .bind(manifest_schema_version.as_deref())
            .bind(default_code_task_intent_json.as_deref())
            .bind(implementation_provider_id.as_deref())
            .bind(implementation_kind.as_deref())
            .bind(implementation_type.as_str())
            .bind(tags_json.as_str())
            .bind(allowed_role_codes.as_str())
            .bind(organization_db)
            .bind(source_id)
            .execute(&mut *transaction)
            .await?;
            for (id, uuid, locale, field_name, value, version) in &translation_plans {
                sqlx::query(
                    "INSERT INTO ai_expert_translation (\
                        id, uuid, tenant_id, organization_id, expert_agent_id, locale, \
                        field_name, value, version, created_at, updated_at\
                     ) VALUES (\
                        $1, $2, $3, 0, $4, $5, $6, $7, $8, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP\
                     )",
                )
                .bind(id)
                .bind(uuid.as_str())
                .bind(tenant_db)
                .bind(target_agent_id_for_insert.as_str())
                .bind(locale.as_str())
                .bind(field_name.as_str())
                .bind(value.as_str())
                .bind(version)
                .execute(&mut *transaction)
                .await?;
            }
            for (id, uuid, locale, persona_text, content_sha256) in &persona_plans {
                sqlx::query(
                    "INSERT INTO ai_expert_persona (\
                        id, uuid, tenant_id, organization_id, expert_agent_id, locale, \
                        persona_text, content_sha256, created_at, updated_at\
                     ) VALUES (\
                        $1, $2, $3, 0, $4, $5, $6, $7, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP\
                     )",
                )
                .bind(id)
                .bind(uuid.as_str())
                .bind(tenant_db)
                .bind(target_agent_id_for_insert.as_str())
                .bind(locale.as_str())
                .bind(persona_text.as_str())
                .bind(content_sha256.as_str())
                .execute(&mut *transaction)
                .await?;
            }
            if let Some((id, uuid, usage_count, badge_code, sort_order, published_at)) =
                profile_plan
            {
                sqlx::query(
                    "INSERT INTO ai_expert_profile (\
                        id, uuid, tenant_id, organization_id, expert_agent_id, \
                        usage_count, badge_code, sort_order, published_at, \
                        created_by, updated_by, created_at, updated_at\
                     ) VALUES (\
                        $1, $2, $3, 0, $4, $5, $6, $7, $8::timestamptz, \
                        $9, $9, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP\
                     )",
                )
                .bind(id)
                .bind(uuid.as_str())
                .bind(tenant_db)
                .bind(target_agent_id_for_insert.as_str())
                .bind(usage_count)
                .bind(badge_code.as_deref())
                .bind(sort_order)
                .bind(published_at.as_deref())
                .bind(operator_db)
                .execute(&mut *transaction)
                .await?;
            }
            if let Some((
                id,
                version_id,
                version_number,
                version_manifest,
                version_default_intent,
                version_provider_id,
                version_implementation_kind,
                version_implementation_type,
                version_description,
            )) = version_plan
            {
                sqlx::query(
                    "WITH inserted AS (\
                     INSERT INTO ai_agent_version (\
                        id, tenant_id, organization_id, agent_id, version_id, version_number, \
                        manifest_json, default_code_task_intent_json, implementation_provider_id, \
                        implementation_kind, implementation_type, description, created_by, \
                        created_at, activated_at\
                     ) VALUES (\
                        $1, $2, 0, $3, $4, $5, $6::jsonb, $7::jsonb, $8, $9, $10, $11, $12, \
                        CURRENT_TIMESTAMP, CURRENT_TIMESTAMP\
                     ) RETURNING tenant_id, organization_id, agent_id, version_id, manifest_json, \
                        default_code_task_intent_json, created_at, updated_at\
                     ) INSERT INTO ai_agent_version_detail (\
                        tenant_id, organization_id, agent_id, version_id, manifest_json, \
                        default_code_task_intent_json, created_at, updated_at\
                     ) SELECT tenant_id, organization_id, agent_id, version_id, manifest_json, \
                        default_code_task_intent_json, created_at, updated_at FROM inserted \
                     WHERE inserted.tenant_id = $2 AND inserted.organization_id = 0",
                )
                .bind(id)
                .bind(tenant_db)
                .bind(target_agent_id_for_insert.as_str())
                .bind(version_id.as_str())
                .bind(version_number)
                .bind(version_manifest.as_str())
                .bind(version_default_intent.as_deref())
                .bind(version_provider_id.as_deref())
                .bind(version_implementation_kind.as_deref())
                .bind(version_implementation_type.as_deref())
                .bind(version_description.as_deref())
                .bind(operator_db)
                .execute(&mut *transaction)
                .await?;
            }
            let linked = sqlx::query(
                "UPDATE ai_agent SET public_market_public_id = $4, version = version + 1, \
                        updated_at = CURRENT_TIMESTAMP \
                 WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 \
                   AND deleted_at IS NULL AND public_market_public_id = 0",
            )
            .bind(source_id)
            .bind(tenant_db)
            .bind(organization_db)
            .bind(agent_id)
            .execute(&mut *transaction)
            .await?;
            let affected = linked.rows_affected();
            transaction.commit().await?;
            Ok(affected)
        })?;
        if linked_rows != 1 {
            return Err(KernelError::conflict(format!(
                "expert changed while publishing: {source_code_for_log}"
            )));
        }
        self.mark_catalog_dirty();
        Ok(ExpertPublicMarketPublicationRecord {
            source_slug: source_slug.to_owned(),
            source_agent_id: source_agent_id_for_record,
            public_slug: target_slug,
            public_agent_id: target_agent_id,
        })
    }

    fn unpublish_public_expert(
        &self,
        tenant_id: u64,
        organization_id: u64,
        source_slug: &str,
    ) -> KernelResult<()> {
        if organization_id == 0 {
            return Err(KernelError::validation(
                "unpublishing an expert from the public market requires an ORGANIZATION login",
            ));
        }
        let source = crate::pg_query_optional!(
            self.pool,
            sqlx::AssertSqlSafe(
                "SELECT id, public_market_public_id FROM ai_agent \
                 WHERE tenant_id = $1 AND organization_id = $2 AND deleted_at IS NULL \
                   AND manifest_json->>'domain' = 'experts' \
                   AND manifest_json->>'manifest_type' = 'agent' AND expert_slug = $3 \
                 LIMIT 1"
            ),
            tenant_id as i64,
            organization_id as i64,
            source_slug
        )?
        .ok_or_else(|| KernelError::not_found("expert not found"))?;
        let source_id: i64 = source.try_get("id").map_err(row_error)?;
        let public_id: i64 = source
            .try_get("public_market_public_id")
            .map_err(row_error)?;
        if public_id == 0 {
            return Err(KernelError::not_found(format!(
                "expert is not published to the public market: {source_slug}"
            )));
        }
        let public_row = crate::pg_query_optional!(
            self.pool,
            sqlx::AssertSqlSafe(
                "SELECT agent_id FROM ai_agent \
                 WHERE id = $1 AND tenant_id = $2 AND organization_id = 0 \
                   AND public_market_source_organization_id = $3 \
                   AND public_market_source_agent_id = $4 AND deleted_at IS NULL \
                 LIMIT 1"
            ),
            public_id,
            tenant_id as i64,
            organization_id as i64,
            source_id
        )?
        .ok_or_else(|| {
            KernelError::not_found(format!(
                "expert is not published to the public market: {source_slug}"
            ))
        })?;
        let public_agent_id: String = public_row.try_get("agent_id").map_err(row_error)?;
        let pool = self.pool.clone();
        let pg = pool.pool().clone();
        let tenant_db = tenant_id as i64;
        let organization_db = organization_id as i64;
        let deleted_rows = pool.run_kernel(async move {
            let mut transaction = pg.begin().await?;
            for sql in [
                "DELETE FROM ai_expert_translation \
                 WHERE tenant_id = $1 AND organization_id = 0 AND expert_agent_id = $2",
                "DELETE FROM ai_expert_persona \
                 WHERE tenant_id = $1 AND organization_id = 0 AND expert_agent_id = $2",
                "DELETE FROM ai_expert_profile \
                 WHERE tenant_id = $1 AND organization_id = 0 AND expert_agent_id = $2",
                "DELETE FROM ai_agent_version \
                 WHERE tenant_id = $1 AND organization_id = 0 AND agent_id = $2",
            ] {
                sqlx::query(sql)
                    .bind(tenant_db)
                    .bind(public_agent_id.as_str())
                    .execute(&mut *transaction)
                    .await?;
            }
            let deleted = sqlx::query(
                "DELETE FROM ai_agent \
                 WHERE id = $1 AND tenant_id = $2 AND organization_id = 0 \
                   AND public_market_source_organization_id = $3 \
                   AND public_market_source_agent_id = $4",
            )
            .bind(public_id)
            .bind(tenant_db)
            .bind(organization_db)
            .bind(source_id)
            .execute(&mut *transaction)
            .await?;
            let affected = deleted.rows_affected();
            if affected == 1 {
                sqlx::query(
                    "UPDATE ai_agent SET public_market_public_id = 0, version = version + 1, \
                            updated_at = CURRENT_TIMESTAMP \
                     WHERE id = $1 AND tenant_id = $2 AND organization_id = $3 \
                       AND deleted_at IS NULL",
                )
                .bind(source_id)
                .bind(tenant_db)
                .bind(organization_db)
                .execute(&mut *transaction)
                .await?;
                transaction.commit().await?;
            } else {
                transaction.rollback().await?;
            }
            Ok(affected)
        })?;
        if deleted_rows != 1 {
            return Err(KernelError::not_found("public expert clone not found"));
        }
        self.mark_catalog_dirty();
        Ok(())
    }

    fn public_expert_publications(
        &self,
        tenant_id: u64,
        organization_id: u64,
    ) -> KernelResult<Vec<ExpertPublicMarketPublicationRecord>> {
        let rows = crate::pg_query!(
            self.pool,
            sqlx::AssertSqlSafe(
                "SELECT p.agent_id AS source_agent_id, p.expert_slug AS source_slug, \
                        a.agent_id AS public_agent_id, a.expert_slug AS public_slug \
                 FROM ai_agent p \
                 JOIN ai_agent a ON a.id = p.public_market_public_id \
                   AND a.tenant_id = p.tenant_id AND a.organization_id = 0 \
                   AND a.deleted_at IS NULL \
                 WHERE p.tenant_id = $1 AND p.organization_id = $2 \
                   AND p.deleted_at IS NULL AND p.public_market_public_id <> 0 \
                   AND p.manifest_json->>'domain' = 'experts' \
                 ORDER BY p.id ASC"
            ),
            tenant_id as i64,
            organization_id as i64
        )?;
        rows.iter()
            .map(|row| {
                Ok(ExpertPublicMarketPublicationRecord {
                    source_slug: row.try_get("source_slug").map_err(row_error)?,
                    source_agent_id: row.try_get("source_agent_id").map_err(row_error)?,
                    public_slug: row.try_get("public_slug").map_err(row_error)?,
                    public_agent_id: row.try_get("public_agent_id").map_err(row_error)?,
                })
            })
            .collect()
    }
}

#[cfg(feature = "postgres-sync")]
fn collection_from_rows(
    collection: &sqlx::postgres::PgRow,
    items: &[sqlx::postgres::PgRow],
) -> KernelResult<ExpertCollectionRow> {
    let collection_code: String = collection.try_get("collection_code").map_err(row_error)?;
    let mut ordered = Vec::new();
    for item in items {
        let item_collection: String = item.try_get("collection_code").map_err(row_error)?;
        if item_collection != collection_code {
            continue;
        }
        ordered.push(ExpertCollectionItemRow {
            expert_agent_id: item.try_get("expert_agent_id").map_err(row_error)?,
            expert_slug: item.try_get("expert_slug").map_err(row_error)?,
            position: item.try_get("position").map_err(row_error)?,
            label: item.try_get("label").map_err(row_error)?,
            label_en: item.try_get("label_en").map_err(row_error)?,
            display_description: item.try_get("display_description").map_err(row_error)?,
            install_with_collection: item.try_get("install_with_collection").map_err(row_error)?,
        });
    }
    Ok(ExpertCollectionRow {
        id: collection.try_get("id").map_err(row_error)?,
        created_at: collection.try_get("created_at").map_err(row_error)?,
        uuid: collection.try_get("uuid").map_err(row_error)?,
        tenant_id: collection
            .try_get::<i64, _>("tenant_id")
            .map_err(row_error)? as u64,
        organization_id: collection
            .try_get::<i64, _>("organization_id")
            .map_err(row_error)? as u64,
        collection_code,
        kind: collection.try_get("kind").map_err(row_error)?,
        name: collection.try_get("name").map_err(row_error)?,
        name_en: collection.try_get("name_en").map_err(row_error)?,
        description: collection.try_get("description").map_err(row_error)?,
        description_en: collection.try_get("description_en").map_err(row_error)?,
        cover_key: collection.try_get("cover_key").map_err(row_error)?,
        artwork_url: collection.try_get("artwork_url").map_err(row_error)?,
        visibility: collection.try_get("visibility").map_err(row_error)?,
        allowed_role_codes: string_list(
            &collection
                .try_get::<String, _>("allowed_role_codes_json")
                .map_err(row_error)?,
        ),
        version: collection.try_get::<i64, _>("version").map_err(row_error)? as u64,
        sort_order: collection.try_get("sort_order").map_err(row_error)?,
        items: ordered,
    })
}

#[cfg(feature = "postgres-sync")]
fn row_to_expert(row: &sqlx::postgres::PgRow) -> KernelResult<ExpertRecord> {
    Ok(ExpertRecord {
        slug: row.try_get("slug").map_err(row_error)?,
        agent_id: row.try_get("agent_id").map_err(row_error)?,
        name: row.try_get("name_zh").map_err(row_error)?,
        name_en: row.try_get("name_en").map_err(row_error)?,
        description: row.try_get("description_zh").map_err(row_error)?,
        description_en: row.try_get("description_en").map_err(row_error)?,
        emoji: row.try_get("emoji").map_err(row_error)?,
        division_code: {
            let category: String = row.try_get("division_code").map_err(row_error)?;
            category
                .strip_prefix("expert-")
                .map(str::to_owned)
                .unwrap_or(category)
        },
        tags: display_tags(
            &string_list(&row.try_get::<String, _>("tags_json").map_err(row_error)?),
            &row.try_get::<String, _>("division_code")
                .map_err(row_error)?,
        ),
        usage_count: row.try_get("usage_count").map_err(row_error)?,
        badge_code: row.try_get("badge_code").map_err(row_error)?,
        sort_order: row.try_get("sort_order").map_err(row_error)?,
        published_at: row.try_get("published_at").map_err(row_error)?,
        allowed_role_codes: string_list(
            &row.try_get::<String, _>("allowed_role_codes_json")
                .map_err(row_error)?,
        ),
    })
}

/// The managed-agent tag vocabulary that describes the record rather than the
/// expert. A card renders `tags` as its subject chips, so the catalog serves
/// the descriptive remainder and drops these plus the division the card already
/// shows through its category facet.
#[cfg(feature = "postgres-sync")]
const SYSTEM_EXPERT_TAGS: [&str; 4] = ["expert", "conversation", "official", "commercial"];

/// Keep only the tags that describe the expert's subject.
#[cfg(feature = "postgres-sync")]
fn display_tags(tags: &[String], category_code: &str) -> Vec<String> {
    let division = category_code
        .strip_prefix("expert-")
        .unwrap_or(category_code)
        .to_lowercase();
    tags.iter()
        .filter(|tag| {
            let lower = tag.to_lowercase();
            !SYSTEM_EXPERT_TAGS.contains(&lower.as_str()) && lower != division
        })
        .cloned()
        .collect()
}

/// Normalize a requested locale to one of the catalog locales.
pub fn normalize_catalog_locale(value: Option<&str>) -> &'static str {
    match value.map(str::trim) {
        Some(value) if value.eq_ignore_ascii_case("en-us") || value.eq_ignore_ascii_case("en") => {
            "en-US"
        }
        _ => EXPERT_CATALOG_DEFAULT_LOCALE,
    }
}

/// Locale fallback order for a persona lookup.
pub fn persona_locale_candidates(locale: &str) -> Vec<&'static str> {
    if locale == "en-US" {
        vec!["en-US", "zh-CN"]
    } else {
        vec!["zh-CN", "en-US"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expert(slug: &str, division: &str) -> ExpertRecord {
        ExpertRecord {
            slug: slug.to_owned(),
            agent_id: format!("agent.expert.{slug}"),
            name: format!("expert {slug}"),
            name_en: format!("expert {slug}"),
            description: "desc".to_owned(),
            description_en: "desc".to_owned(),
            emoji: "🧩".to_owned(),
            division_code: division.to_owned(),
            tags: vec!["expert".to_owned(), division.to_owned()],
            usage_count: 12_800,
            badge_code: Some("leader".to_owned()),
            sort_order: 0,
            published_at: Some("2026-11-20T00:00:00Z".to_owned()),
            allowed_role_codes: Vec::new(),
        }
    }

    /// A process can compose the Agents app-api and backend-api surfaces
    /// separately, each with its own catalogue cache. An agent status write runs
    /// through one surface, so invalidating only the first installed cache
    /// leaves the public market on the other surface stale.
    #[cfg(feature = "postgres-sync")]
    #[test]
    fn catalog_writes_invalidate_every_installed_surface_cache() {
        let app_cache = Arc::new(CatalogCache::new("test.expert_catalog.app"));
        let backend_cache = Arc::new(CatalogCache::new("test.expert_catalog.backend"));
        let retired_cache = Arc::new(CatalogCache::new("test.expert_catalog.retired"));
        let publish = |cache: &CatalogCache<ExpertCatalogSnapshot>| {
            cache.publish(
                1,
                ExpertCatalogSnapshot::new(1, 0, Vec::new(), Vec::new(), 1),
            );
        };
        publish(app_cache.as_ref());
        publish(backend_cache.as_ref());
        let registry = Mutex::new(vec![
            Arc::downgrade(&app_cache),
            Arc::downgrade(&backend_cache),
            Arc::downgrade(&retired_cache),
        ]);
        drop(retired_cache);
        assert!(!app_cache.is_dirty());
        assert!(!backend_cache.is_dirty());

        mark_catalog_caches_dirty(&registry);

        assert!(
            app_cache.is_dirty(),
            "the app-api market cache must be invalidated by a backend write"
        );
        assert!(
            backend_cache.is_dirty(),
            "the backend cache must be invalidated by the same write"
        );
        assert_eq!(
            2,
            registry.lock().unwrap().len(),
            "a dropped surface must not be retained by the registry"
        );
    }

    /// The install entrypoint is what the Agents app-api and backend-api states
    /// call; a cache it does not register would never see a write on the other
    /// surface.
    #[cfg(feature = "postgres-sync")]
    #[test]
    fn installing_a_catalog_cache_registers_it_for_invalidation() {
        let cache = Arc::new(CatalogCache::new("test.expert_catalog.install"));
        cache.publish(
            1,
            ExpertCatalogSnapshot::new(1, 0, Vec::new(), Vec::new(), 1),
        );
        install_expert_catalog_cache(cache.clone());

        mark_expert_catalog_dirty();

        assert!(cache.is_dirty());
    }

    fn collection(collection_code: &str) -> ExpertCollectionRow {
        ExpertCollectionRow {
            id: 1,
            created_at: "2026-11-20T00:00:00.000Z".to_owned(),
            uuid: format!("uuid-{collection_code}"),
            tenant_id: 1,
            organization_id: 0,
            collection_code: collection_code.to_owned(),
            kind: "collection".to_owned(),
            name: "电商运营".to_owned(),
            name_en: "E-commerce Operations".to_owned(),
            description: "精选电商运营专家。".to_owned(),
            description_en: "Curated e-commerce operators.".to_owned(),
            cover_key: collection_code
                .strip_prefix("collection-")
                .unwrap_or(collection_code)
                .to_owned(),
            artwork_url: None,
            visibility: "public".to_owned(),
            allowed_role_codes: Vec::new(),
            version: 1,
            sort_order: 10,
            items: vec![ExpertCollectionItemRow {
                expert_agent_id: "agent.expert.marketing-ecommerce-operator".to_owned(),
                expert_slug: "marketing-ecommerce-operator".to_owned(),
                position: 0,
                label: "电商运营专家".to_owned(),
                label_en: "E-commerce Operations Specialist".to_owned(),
                display_description: None,
                install_with_collection: true,
            }],
        }
    }

    fn team(team_id: &str) -> ExpertTeamRow {
        ExpertTeamRow {
            id: 1,
            created_at: "2026-11-20T00:00:00.000Z".to_owned(),
            team_id: team_id.to_owned(),
            category_code: Some("expert-product".to_owned()),
            avatar_uri: None,
            name: "团队".to_owned(),
            name_en: "Team".to_owned(),
            description: "描述".to_owned(),
            description_en: "description".to_owned(),
            tags: vec!["评审".to_owned()],
            tags_en: vec!["review".to_owned()],
            goal: "目标".to_owned(),
            goal_en: "goal".to_owned(),
            constraints: "only review".to_owned(),
            delivery_requirements: "交付".to_owned(),
            delivery_requirements_en: "delivery".to_owned(),
            examples: vec!["示例".to_owned()],
            examples_en: vec!["example".to_owned()],
            coordinator_mode: "template".to_owned(),
            coordinator_template_id: "product".to_owned(),
            coordinator_prompt: String::new(),
            sort_order: 10,
            allowed_role_codes: Vec::new(),
            members: vec![ExpertTeamMemberRow {
                expert_agent_id: "agent.expert.product-manager".to_owned(),
                expert_slug: "product-manager".to_owned(),
                position: 0,
                duty: "需求".to_owned(),
                duty_en: "requirements".to_owned(),
                instructions: "检查".to_owned(),
                instructions_en: "check".to_owned(),
            }],
        }
    }

    fn team_command(avatar_uri: Option<String>) -> ExpertTeamCommand {
        ExpertTeamCommand {
            team_id: "team-product".to_owned(),
            division_code: Some("product".to_owned()),
            avatar_uri,
            name: "团队".to_owned(),
            description: "描述".to_owned(),
            tags: Vec::new(),
            goal: "目标".to_owned(),
            constraints: String::new(),
            delivery_requirements: "交付".to_owned(),
            examples: Vec::new(),
            coordinator_mode: "template".to_owned(),
            coordinator_template_id: "general".to_owned(),
            coordinator_prompt: String::new(),
            sort_order: None,
            allowed_role_codes: Vec::new(),
            members: vec![ExpertTeamMemberCommand {
                expert_slug: "product-manager".to_owned(),
                duty: "需求".to_owned(),
                instructions: "检查".to_owned(),
            }],
        }
    }

    #[test]
    fn team_avatar_uri_accepts_drive_and_https_locators_only() {
        assert!(valid_team_avatar_uri("drive://spaces/space-1/nodes/node-9"));
        assert!(valid_team_avatar_uri(
            "https://cdn.example.test/teams/product.png?v=2"
        ));
        for invalid in [
            "http://cdn.example.test/a.png",
            "drive://spaces/space-1/avatar-1",
            "drive://spaces//nodes/node-1",
            "drive://spaces/space-1/nodes/",
            "drive://spaces/space-1/nodes/node-1/extra",
            "https://",
            "https://cdn.example.test/a b.png",
            "javascript:alert(1)",
            "/avatars/team.png",
        ] {
            assert!(!valid_team_avatar_uri(invalid), "{invalid}");
        }
        let overlong = format!("https://{}", "a".repeat(EXPERT_TEAM_AVATAR_URI_MAX_CHARS));
        assert!(!valid_team_avatar_uri(&overlong));
        // A malformed avatar fails command validation before any store write.
        let command = team_command(Some("http://cdn.example.test/a.png".to_owned()));
        assert!(validate_expert_team_command(&command).is_err());
        // An empty avatar is the explicit clear signal and always validates.
        assert!(validate_expert_team_command(&team_command(Some(String::new()))).is_ok());
        assert!(validate_expert_team_command(&team_command(None)).is_ok());
    }

    #[test]
    fn team_avatar_uri_is_tri_state_on_replace() {
        let mut existing = team("team-product");
        existing.avatar_uri = Some("drive://spaces/space-1/nodes/avatar-1".to_owned());
        let members = vec![(
            "agent.expert.product-manager".to_owned(),
            "product-manager".to_owned(),
        )];
        // Absent keeps the stored avatar (a content edit never wipes it).
        let kept = team_row_from_command(Some(&existing), &team_command(None), &members, "zh-CN");
        assert_eq!(
            kept.avatar_uri.as_deref(),
            Some("drive://spaces/space-1/nodes/avatar-1")
        );
        // An explicit empty value clears it.
        let cleared = team_row_from_command(
            Some(&existing),
            &team_command(Some("  ".to_owned())),
            &members,
            "zh-CN",
        );
        assert_eq!(cleared.avatar_uri, None);
        // A value replaces it, trimmed.
        let replaced = team_row_from_command(
            Some(&existing),
            &team_command(Some(" https://cdn.example.test/t.png ".to_owned())),
            &members,
            "en-US",
        );
        assert_eq!(
            replaced.avatar_uri.as_deref(),
            Some("https://cdn.example.test/t.png")
        );
        // Create without an avatar stores none.
        let created = team_row_from_command(None, &team_command(None), &members, "zh-CN");
        assert_eq!(created.avatar_uri, None);
    }

    #[test]
    fn in_memory_store_serves_the_catalog() {
        let store = InMemoryExpertCatalogStore::new()
            .with_experts(vec![expert("product-manager", "product")])
            .with_personas(vec![ExpertPersonaRecord {
                id: 1,
                created_at: "2026-11-20T00:00:00.000Z".to_owned(),
                expert_agent_id: "agent.expert.product-manager".to_owned(),
                expert_slug: "product-manager".to_owned(),
                locale: "zh-CN".to_owned(),
                persona_text: "persona".to_owned(),
                content_sha256: "a".repeat(64),
            }])
            .with_teams(vec![team("team-product")])
            .with_collections(vec![collection("collection-ecommerce")]);
        assert_eq!(store.experts(1, 0).unwrap().len(), 1);
        assert_eq!(
            store
                .expert(1, 0, "product-manager")
                .unwrap()
                .unwrap()
                .division_code,
            "product"
        );
        assert!(store.expert(1, 0, "missing").unwrap().is_none());
        assert!(store
            .persona(1, 0, "agent.expert.product-manager", "zh-CN")
            .unwrap()
            .is_some());
        assert!(store
            .persona(1, 0, "agent.expert.product-manager", "en-US")
            .unwrap()
            .is_none());
        assert_eq!(store.teams(1, 0).unwrap().len(), 1);
        assert_eq!(
            store
                .team(1, 0, "team-product")
                .unwrap()
                .unwrap()
                .members
                .len(),
            1
        );
        assert_eq!(store.experts(1, 0).unwrap()[0].usage_count, 12_800);
        assert_eq!(
            store.experts(1, 0).unwrap()[0].badge_code.as_deref(),
            Some("leader")
        );
        assert_eq!(store.collections(1, 0).unwrap().len(), 1);
        assert_eq!(
            store
                .collection(1, 0, "collection-ecommerce")
                .unwrap()
                .unwrap()
                .items
                .len(),
            1
        );
        assert!(store.collection(1, 0, "missing").unwrap().is_none());
    }

    #[test]
    fn in_memory_expert_summary_counts_every_filtered_row_and_non_blank_badges() {
        let mut blank = expert("beta", "design");
        blank.badge_code = Some("   ".to_owned());
        let mut empty = expert("gamma", "engineering");
        empty.badge_code = Some(String::new());
        let mut unbadged = expert("delta", "engineering");
        unbadged.badge_code = None;
        let mut featured = expert("epsilon", "product");
        featured.badge_code = Some("rising".to_owned());
        let mut restricted = expert("zeta", "design");
        restricted.allowed_role_codes = vec!["org_finance".to_owned()];

        let store = InMemoryExpertCatalogStore::new().with_experts(vec![
            expert("alpha", "design"),
            blank,
            empty,
            unbadged,
            featured,
            restricted,
        ]);

        let all = store
            .expert_summary(100001, 0, &ExpertPageFilter::default())
            .unwrap();
        // Six rows match, including the blank/empty badges that are not
        // featured: the counters cover every row, not one page.
        assert_eq!((all.total, all.featured), (6, 3));
        let page = store
            .expert_page(100001, 0, &ExpertPageFilter::default(), 1, 1)
            .unwrap();
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.total_items, all.total);

        let design = store
            .expert_summary(
                100001,
                0,
                &ExpertPageFilter {
                    division_code: Some("design".to_owned()),
                    viewer_role_codes: None,
                },
            )
            .unwrap();
        assert_eq!((design.total, design.featured), (3, 2));

        let engineering = store
            .expert_summary(
                100001,
                0,
                &ExpertPageFilter {
                    division_code: Some("engineering".to_owned()),
                    viewer_role_codes: None,
                },
            )
            .unwrap();
        assert_eq!((engineering.total, engineering.featured), (2, 0));

        // An empty viewer excludes the role-restricted expert from both
        // counters; a matching role includes it again.
        let denied = store
            .expert_summary(
                100001,
                0,
                &ExpertPageFilter {
                    division_code: Some("design".to_owned()),
                    viewer_role_codes: Some(Vec::new()),
                },
            )
            .unwrap();
        assert_eq!((denied.total, denied.featured), (2, 1));
        let granted = store
            .expert_summary(
                100001,
                0,
                &ExpertPageFilter {
                    division_code: Some("design".to_owned()),
                    viewer_role_codes: Some(vec!["org_finance".to_owned()]),
                },
            )
            .unwrap();
        assert_eq!((granted.total, granted.featured), (3, 2));
    }

    #[test]
    fn in_memory_lists_keep_editorial_order_and_fall_back_to_newest() {
        let mut team_curated = team("team-curated");
        team_curated.id = 1;
        team_curated.sort_order = 5;
        team_curated.created_at = "2026-01-01T00:00:00.000Z".to_owned();
        let mut team_newer = team("team-newer");
        team_newer.id = 2;
        team_newer.sort_order = 0;
        team_newer.created_at = "2026-03-01T00:00:00.000Z".to_owned();
        let mut team_older = team("team-older");
        team_older.id = 3;
        team_older.sort_order = 0;
        team_older.created_at = "2026-02-01T00:00:00.000Z".to_owned();

        let mut collection_curated = collection("collection-curated");
        collection_curated.id = 1;
        collection_curated.sort_order = 5;
        collection_curated.created_at = "2026-01-01T00:00:00.000Z".to_owned();
        let mut collection_newer = collection("collection-newer");
        collection_newer.id = 2;
        collection_newer.sort_order = 0;
        collection_newer.created_at = "2026-03-01T00:00:00.000Z".to_owned();

        let persona_newer = ExpertPersonaRecord {
            id: 2,
            created_at: "2026-03-01T00:00:00.000Z".to_owned(),
            expert_agent_id: "agent.expert.newer".to_owned(),
            expert_slug: "newer".to_owned(),
            locale: "zh-CN".to_owned(),
            persona_text: "newer".to_owned(),
            content_sha256: "b".repeat(64),
        };
        let persona_older = ExpertPersonaRecord {
            id: 1,
            created_at: "2026-01-01T00:00:00.000Z".to_owned(),
            expert_agent_id: "agent.expert.older".to_owned(),
            expert_slug: "older".to_owned(),
            locale: "zh-CN".to_owned(),
            persona_text: "older".to_owned(),
            content_sha256: "a".repeat(64),
        };

        let store = InMemoryExpertCatalogStore::new()
            .with_teams(vec![team_curated, team_older, team_newer])
            .with_collections(vec![collection_curated, collection_newer])
            .with_personas(vec![persona_older, persona_newer]);

        let teams = store
            .teams(1, 0)
            .unwrap()
            .into_iter()
            .map(|row| row.team_id)
            .collect::<Vec<_>>();
        assert_eq!(teams, vec!["team-newer", "team-older", "team-curated"]);

        let collections = store
            .collections(1, 0)
            .unwrap()
            .into_iter()
            .map(|row| row.collection_code)
            .collect::<Vec<_>>();
        assert_eq!(collections, vec!["collection-newer", "collection-curated"]);

        let personas = store
            .personas(1, 0, "zh-CN")
            .unwrap()
            .into_iter()
            .map(|row| row.expert_agent_id)
            .collect::<Vec<_>>();
        assert_eq!(personas, vec!["agent.expert.newer", "agent.expert.older"]);
    }

    #[test]
    fn in_memory_store_pages_and_counts_the_same_filtered_rows() {
        let store = InMemoryExpertCatalogStore::new().with_experts(vec![
            expert("product-manager", "product"),
            expert("engineering-api", "engineering"),
            ExpertRecord {
                allowed_role_codes: vec!["org_finance".to_owned()],
                ..expert("finance-auditor", "finance")
            },
        ]);

        let first = store
            .expert_page(1, 0, &ExpertPageFilter::default(), 1, 2)
            .unwrap();
        assert_eq!(first.total_items, 3);
        assert_eq!(first.items.len(), 2);
        let second = store
            .expert_page(1, 0, &ExpertPageFilter::default(), 2, 2)
            .unwrap();
        assert_eq!(second.total_items, 3);
        assert_eq!(second.items.len(), 1);
        assert_eq!(second.items[0].slug, "finance-auditor");

        // The division filter narrows the page before the total is counted.
        let engineering = ExpertPageFilter {
            division_code: Some("engineering".to_owned()),
            viewer_role_codes: None,
        };
        let page = store.expert_page(1, 0, &engineering, 1, 10).unwrap();
        assert_eq!(page.total_items, 1);
        assert_eq!(page.items[0].slug, "engineering-api");

        // A restricted viewer with no matching role sees only open rows; the
        // page drops the finance-only expert everywhere, including the total.
        let restricted = ExpertPageFilter {
            division_code: None,
            viewer_role_codes: Some(Vec::new()),
        };
        let page = store.expert_page(1, 0, &restricted, 1, 10).unwrap();
        assert_eq!(page.total_items, 2);
        assert!(page
            .items
            .iter()
            .all(|expert| expert.allowed_role_codes.is_empty()));

        let matching_role = ExpertPageFilter {
            division_code: None,
            viewer_role_codes: Some(vec!["org_finance".to_owned()]),
        };
        let page = store.expert_page(1, 0, &matching_role, 1, 10).unwrap();
        assert_eq!(page.total_items, 3);

        // Legacy mixed-case viewer role codes normalize through the shared
        // VisibilityViewer before intersecting with the stored grant.
        let mixed_case_role = ExpertPageFilter {
            division_code: None,
            viewer_role_codes: Some(vec![" ORG_FINANCE ".to_owned()]),
        };
        let page = store.expert_page(1, 0, &mixed_case_role, 1, 10).unwrap();
        assert_eq!(page.total_items, 3);
    }

    #[test]
    fn localizes_collections_and_member_labels() {
        let collection = collection("collection-ecommerce");
        assert_eq!(
            collection.localized("zh-CN"),
            ("电商运营", "精选电商运营专家。")
        );
        assert_eq!(
            collection.localized("en-US"),
            ("E-commerce Operations", "Curated e-commerce operators.")
        );
        assert_eq!(collection.items[0].localized("zh-CN"), "电商运营专家");
        assert_eq!(
            collection.items[0].localized("en-US"),
            "E-commerce Operations Specialist"
        );
    }

    #[test]
    fn expert_without_profile_serializes_with_neutral_defaults() {
        // The profile is a LEFT JOIN: an expert with no `ai_expert_profile` row
        // must still serialize with zero usage, a null badge and no publish time.
        let value = serde_json::to_value(ExpertRecord {
            usage_count: 0,
            badge_code: None,
            sort_order: 0,
            published_at: None,
            ..expert("product-manager", "product")
        })
        .unwrap();
        assert_eq!(value["usageCount"], 0);
        assert!(value["badgeCode"].is_null());
        assert_eq!(value["sortOrder"], 0);
        assert!(value["publishedAt"].is_null());
    }

    #[test]
    fn locale_normalization_and_fallback() {
        assert_eq!(normalize_catalog_locale(Some("en")), "en-US");
        assert_eq!(normalize_catalog_locale(Some("EN-US")), "en-US");
        assert_eq!(normalize_catalog_locale(Some("fr-FR")), "zh-CN");
        assert_eq!(normalize_catalog_locale(None), "zh-CN");
        assert_eq!(persona_locale_candidates("en-US"), vec!["en-US", "zh-CN"]);
        assert_eq!(persona_locale_candidates("zh-CN"), vec!["zh-CN", "en-US"]);
    }

    fn featured_command(
        kind: &str,
        shelf_code: &str,
        member_keys: &[(&str, i32)],
    ) -> ExpertFeaturedShelfCommand {
        ExpertFeaturedShelfCommand {
            scope: "expert".to_owned(),
            shelf_code: shelf_code.to_owned(),
            kind: kind.to_owned(),
            title: "电商运营".to_owned(),
            description: Some("精选电商运营专家。".to_owned()),
            title_locales: serde_json::json!({
                "zh-CN": "电商运营",
                "en-US": "E-commerce Operations",
            }),
            description_locales: serde_json::json!({
                "zh-CN": "精选电商运营专家。",
                "en-US": "Curated e-commerce operators.",
            }),
            artwork_url: Some("ecommerce".to_owned()),
            sort_order: 10,
            visibility: Some("public".to_owned()),
            allowed_role_codes: Vec::new(),
            members: member_keys
                .iter()
                .map(|(key, sort_order)| ExpertFeaturedShelfMemberCommand {
                    item_key: (*key).to_owned(),
                    sort_order: *sort_order,
                    install_with_collection: true,
                    display_name: Some(format!("{key} card")),
                    display_description: Some("curated copy".to_owned()),
                })
                .collect(),
            expected_version: None,
        }
    }

    #[test]
    fn item_shelf_requires_exactly_one_member() {
        let store = InMemoryExpertCatalogStore::new();
        assert!(store
            .upsert_featured_shelf(1, 0, 7, &featured_command("item", "collection-single", &[]),)
            .is_err());
        assert!(store
            .upsert_featured_shelf(
                1,
                0,
                7,
                &featured_command(
                    "item",
                    "collection-single",
                    &[("agent.expert.alpha", 0), ("agent.expert.beta", 10),],
                ),
            )
            .is_err());
        assert!(store
            .upsert_featured_shelf(
                1,
                0,
                7,
                &featured_command("item", "collection-single", &[("agent.expert.alpha", 0)],),
            )
            .is_ok());
    }

    #[test]
    fn collection_keeps_member_order_and_overlay_copy() {
        let store = InMemoryExpertCatalogStore::new();
        let shelf = store
            .upsert_featured_shelf(
                1,
                0,
                7,
                &featured_command(
                    "collection",
                    "collection-ops",
                    &[("agent.expert.beta", 20), ("agent.expert.alpha", 10)],
                ),
            )
            .expect("place the collection");
        assert_eq!(shelf.shelf.kind, "collection");
        assert_eq!(
            shelf
                .shelf
                .items
                .iter()
                .map(|item| item.item_key.as_str())
                .collect::<Vec<_>>(),
            vec!["agent.expert.alpha", "agent.expert.beta"]
        );
        assert_eq!(
            shelf.shelf.items[0].display_name.as_deref(),
            Some("agent.expert.alpha card")
        );
        assert_eq!(
            shelf.shelf.items[0].display_description.as_deref(),
            Some("curated copy")
        );
        assert!(shelf.shelf.items[0].install_with_collection);
        assert_eq!(shelf.shelf.artwork_url.as_deref(), Some("ecommerce"));
    }

    #[test]
    fn featured_upsert_is_idempotent_and_replaces_members() {
        let store = InMemoryExpertCatalogStore::new();
        let first = store
            .upsert_featured_shelf(
                1,
                0,
                7,
                &featured_command(
                    "collection",
                    "collection-ops",
                    &[("agent.expert.alpha", 0), ("agent.expert.beta", 10)],
                ),
            )
            .expect("place");
        let second = store
            .upsert_featured_shelf(
                1,
                0,
                7,
                &featured_command(
                    "collection",
                    "collection-ops",
                    &[("agent.expert.alpha", 0), ("agent.expert.beta", 10)],
                ),
            )
            .expect("repeat place");
        assert_eq!(first.shelf.id, second.shelf.id);
        assert_eq!(first.shelf.uuid, second.shelf.uuid);
        assert_eq!(second.version, first.version + 1);
        assert_eq!(store.featured_shelves(1, 0).expect("list").len(), 1);

        let replaced = store
            .upsert_featured_shelf(
                1,
                0,
                7,
                &featured_command("collection", "collection-ops", &[("agent.expert.gamma", 0)]),
            )
            .expect("replace");
        assert_eq!(
            replaced
                .shelf
                .items
                .iter()
                .map(|item| item.item_key.as_str())
                .collect::<Vec<_>>(),
            vec!["agent.expert.gamma"]
        );
    }

    #[test]
    fn deleting_a_shelf_removes_its_members_and_stays_scoped() {
        let store = InMemoryExpertCatalogStore::new();
        store
            .upsert_featured_shelf(
                1,
                0,
                7,
                &featured_command("collection", "collection-ops", &[("agent.expert.alpha", 0)]),
            )
            .expect("place");
        assert_eq!(store.featured_shelves(2, 0).expect("other tenant").len(), 0);
        store
            .delete_featured_shelf(1, 0, "collection-ops")
            .expect("delete");
        assert!(store.featured_shelves(1, 0).expect("list").is_empty());
        // A missing shelf is a no-op.
        store
            .delete_featured_shelf(1, 0, "collection-ops")
            .expect("repeat delete");
    }

    #[cfg(feature = "postgres-sync")]
    #[test]
    fn serves_only_the_descriptive_tags() {
        // A managed expert's tags mix record vocabulary (`expert`,
        // `conversation`, `official`, `commercial`) and its division with any
        // descriptive tags. A card renders these as its subject chips, so the
        // catalog serves only what describes the expert.
        let tags = vec![
            "expert".to_owned(),
            "conversation".to_owned(),
            "marketing".to_owned(),
            "official".to_owned(),
            "commercial".to_owned(),
            "电商增长".to_owned(),
        ];
        assert_eq!(
            display_tags(&tags, "expert-marketing"),
            vec!["电商增长".to_owned()]
        );
        // A catalog with no descriptive tags serves an empty list rather than
        // the record vocabulary.
        assert!(display_tags(&tags[..5], "expert-marketing").is_empty());
    }

    /// The catalog reads only stay index-backed while their predicates match the
    /// partial indexes from migration `0017` and `0019`. Dropping
    /// `deleted_at IS NULL`, `status = 1` or the JSONB domain/manifest_type
    /// flags silently turns every expert page back into a full `ai_agent` scan,
    /// so the statements are pinned here the same way the page SQL of other
    /// catalogs is pinned.
    #[cfg(feature = "postgres-sync")]
    #[test]
    fn catalog_sql_matches_the_partial_index_predicates() {
        // Page read: deferred LIMIT/OFFSET over the ordered partial index, so
        // only the page rows reach the translation and profile joins.
        let page_sql = EXPERT_PAGE_SQL.as_str();
        assert!(page_sql.contains("AND a.deleted_at IS NULL AND a.status = 1"));
        assert!(page_sql.contains("a.manifest_json->>'domain' = 'experts'"));
        assert!(page_sql.contains("a.manifest_json->>'manifest_type' = 'agent'"));
        assert!(page_sql.contains("ORDER BY a.created_at DESC, a.id DESC"));
        assert!(page_sql.contains("LIMIT $3 OFFSET $4"));
        assert!(page_sql.contains("count(*) OVER () AS total_items"));
        assert!(page_sql.contains(EXPERT_PAGE_TRANSLATIONS));
        assert!(page_sql.contains(EXPERT_PROFILE_JOIN));
        // Division and viewer roles are applied before the page boundary, so
        // the page and its exact total describe the same row set.
        assert!(page_sql.contains("AND ($5::text IS NULL"));
        assert!(page_sql.contains("a.allowed_role_codes ?| $6::text[]"));

        // Internal fill read: still unpaginated, but one grouped translation
        // aggregate instead of four correlated subqueries per row.
        let fill_sql = EXPERT_FILL_SQL.as_str();
        assert!(fill_sql.contains("AND a.deleted_at IS NULL AND a.status = 1"));
        assert!(fill_sql.contains("a.manifest_json->>'domain' = 'experts'"));
        assert!(fill_sql.contains("a.manifest_json->>'manifest_type' = 'agent'"));
        assert!(fill_sql.contains("ORDER BY a.created_at DESC, a.id DESC"));
        assert!(fill_sql.contains("GROUP BY t.tenant_id, t.organization_id, t.expert_agent_id"));
        assert!(fill_sql.contains(EXPERT_PROFILE_JOIN));
        assert!(!fill_sql.contains("(SELECT t.value"));

        let detail_sql = EXPERT_DETAIL_SQL.as_str();
        assert!(detail_sql.contains("AND a.deleted_at IS NULL AND a.status = 1"));
        assert!(detail_sql.contains("a.manifest_json->>'domain' = 'experts'"));
        assert!(detail_sql.contains("AND a.expert_slug = $3"));
        assert!(!detail_sql.contains("manifest_json #>> '{expert,slug}' = $3"));
        assert!(detail_sql.contains("LIMIT 1"));
        assert!(detail_sql.contains(EXPERT_PAGE_TRANSLATIONS));

        // The division counts aggregate once; a correlated `count(*)` per
        // division is what made the taxonomy read scale with the agent table.
        // They key on the generated division column the expert reads serve
        // (with the category code as fallback), and the taxonomy read binds the
        // same exact scope as the expert rows it counts.
        assert!(EXPERT_DIVISIONS_SQL
            .contains("COALESCE(NULLIF(a.expert_division_code, ''), NULLIF(a.category_code, ''))"));
        assert!(EXPERT_DIVISIONS_SQL.contains("organization_id = $2"));
        assert!(!EXPERT_DIVISIONS_SQL.contains("organization_id IN ("));
        assert!(!EXPERT_FILL_SQL.contains("organization_id IN ("));
        assert!(EXPERT_DIVISIONS_SQL.contains("DISTINCT ON (c.category_code)"));
        assert!(EXPERT_DIVISIONS_SQL.contains("a.manifest_json->>'domain' = 'experts'"));
        assert!(!EXPERT_DIVISIONS_SQL.contains("(SELECT count(*)"));
        assert!(EXPERT_DIVISIONS_SQL.contains("WHERE vc.status = 1 AND vc.deleted_at IS NULL"));
        assert!(EXPERT_DIVISIONS_SQL.contains("AND c.deleted_at IS NULL AND c.status = 1"));
        assert!(EXPERT_DIVISIONS_SQL
            .contains("ORDER BY vc.sort_order ASC, vc.created_at DESC, vc.id DESC"));
    }

    /// The summary aggregate binds the same tenant/organization/filter
    /// predicates as the list count and never paginates: the counters must
    /// cover every matching row, never one page.
    #[cfg(feature = "postgres-sync")]
    #[test]
    fn expert_summary_sql_is_scoped_and_counts_all_matching_rows() {
        let sql = EXPERT_SUMMARY_SQL.as_str();
        assert!(sql.contains("a.tenant_id = $1 AND a.organization_id = $2"));
        assert!(sql.contains("a.deleted_at IS NULL AND a.status = 1"));
        assert!(sql.contains("a.manifest_json->>'domain' = 'experts'"));
        assert!(sql.contains("a.manifest_json->>'manifest_type' = 'agent'"));
        assert!(sql.contains("AND ($3::text IS NULL"));
        assert!(sql.contains("a.expert_division_code IN ($3, 'expert-' || $3)"));
        assert!(sql.contains("AND ($4::text[] IS NULL"));
        assert!(sql.contains("a.allowed_role_codes ?| $4::text[]"));
        assert!(sql.contains("count(*)::bigint AS total_items"));
        assert!(sql.contains("count(*) FILTER (WHERE p.badge_code IS NOT NULL"));
        assert!(sql.contains("btrim(p.badge_code) <> ''"));
        assert!(sql.contains(EXPERT_PROFILE_JOIN));
        assert!(!sql.contains("LIMIT"));
        assert!(!sql.contains("OFFSET"));
    }

    /// The catalog projection reads the generated manifest columns and keeps
    /// the locale fallbacks: a missing translation serves the base display
    /// column, never NULL.
    #[cfg(feature = "postgres-sync")]
    #[test]
    fn catalog_projection_uses_generated_columns_and_keeps_fallbacks() {
        assert!(EXPERT_SELECT.contains("COALESCE(a.expert_slug, '') AS slug"));
        assert!(EXPERT_SELECT.contains("COALESCE(a.expert_emoji, '') AS emoji"));
        assert!(EXPERT_SELECT.contains("COALESCE(a.expert_division_code, '') AS division_code"));
        assert!(EXPERT_SELECT.contains("COALESCE(t.name_zh, a.display_name, '') AS name_zh"));
        assert!(EXPERT_SELECT.contains("COALESCE(t.name_en, a.display_name, '') AS name_en"));
        assert!(EXPERT_SELECT
            .contains("COALESCE(t.description_zh, a.description, '') AS description_zh"));
        assert!(EXPERT_SELECT
            .contains("COALESCE(t.description_en, a.description, '') AS description_en"));
        assert!(!EXPERT_SELECT.contains("manifest_json"));
    }

    /// Fresh installs get their schema from the consolidated baseline, not from
    /// the catch-up migrations, so the catalog indexes must be declared in both
    /// places. This pins the baseline half: a missing index here means a new
    /// deployment silently serves the catalog with the full `ai_agent` scan the
    /// migration was added to remove.
    #[cfg(feature = "postgres-sync")]
    #[test]
    fn baseline_declares_the_expert_catalog_indexes() {
        const BASELINE: &str =
            include_str!("../../../database/ddl/baseline/postgres/0001_agents_baseline.sql");

        // List read: ordered partial index over the expert rows.
        let order_index = BASELINE
            .find("CREATE INDEX IF NOT EXISTS idx_ai_agent_expert_catalog_order")
            .expect("baseline declares the expert catalog order index");
        let order_def = &BASELINE[order_index..(order_index + 420).min(BASELINE.len())];
        assert!(
            order_def.contains("ON ai_agent (tenant_id, organization_id, display_name, agent_id)")
        );
        assert!(order_def.contains("manifest_json->>'domain' = 'experts'"));
        assert!(order_def.contains("manifest_json->>'manifest_type' = 'agent'"));
        assert!(order_def.contains("status = 1"));
        assert!(order_def.contains("deleted_at IS NULL"));

        // Detail read: slug expression index.
        let slug_index = BASELINE
            .find("CREATE INDEX IF NOT EXISTS idx_ai_agent_expert_slug")
            .expect("baseline declares the expert slug index");
        let slug_def = &BASELINE[slug_index..(slug_index + 260).min(BASELINE.len())];
        assert!(slug_def.contains("(manifest_json #>> '{expert,slug}')"));
        assert!(slug_def.contains("manifest_json->>'domain' = 'experts'"));

        // Page/detail read: generated slug column, declared on the table and
        // on its own partial index.
        assert!(BASELINE.contains("expert_slug VARCHAR(128)"));
        assert!(BASELINE.contains(
            "GENERATED ALWAYS AS (NULLIF(BTRIM(manifest_json #>> '{expert,slug}'), '')) STORED"
        ));
        assert!(BASELINE.contains("expert_emoji VARCHAR(32)"));
        assert!(BASELINE.contains("expert_division_code VARCHAR(128)"));
        let generated_index = BASELINE
            .find("CREATE INDEX IF NOT EXISTS idx_ai_agent_expert_slug_gen")
            .expect("baseline declares the generated expert slug index");
        let generated_def = &BASELINE[generated_index..(generated_index + 320).min(BASELINE.len())];
        assert!(generated_def.contains("ON ai_agent (tenant_id, organization_id, expert_slug)"));
        assert!(generated_def.contains("manifest_json->>'domain' = 'experts'"));
        assert!(generated_def.contains("status = 1"));
        assert!(generated_def.contains("deleted_at IS NULL"));

        // Page/detail translation aggregate: one index-only probe per expert.
        let translation_index = BASELINE
            .find("CREATE INDEX IF NOT EXISTS idx_ai_expert_translation_by_expert")
            .expect("baseline declares the per-expert translation index");
        let translation_def =
            &BASELINE[translation_index..(translation_index + 260).min(BASELINE.len())];
        assert!(translation_def
            .contains("ON ai_expert_translation (tenant_id, organization_id, expert_agent_id)"));
        assert!(translation_def.contains("INCLUDE (locale, field_name, value)"));
    }

    /// A division with no experts must still be listed with `expertCount: 0`,
    /// which is why the taxonomy read is a `LEFT JOIN` over one aggregate and
    /// not an inner join.
    #[cfg(feature = "postgres-sync")]
    #[test]
    fn division_counts_keep_empty_divisions() {
        assert!(EXPERT_DIVISIONS_SQL.contains("LEFT JOIN ("));
        assert!(EXPERT_DIVISIONS_SQL.contains("COALESCE(counts.expert_count, 0) AS expert_count"));
        // Counts key on the expert rows' division projection, not only on
        // the manifest category code, so an expert whose manifest carries
        // just `expert.division_code` still counts toward its division.
        assert!(EXPERT_DIVISIONS_SQL.contains("NULLIF(a.expert_division_code, '')"));
        assert!(EXPERT_DIVISIONS_SQL.contains("division_category_code"));
    }

    /// Local verification harness: exercises the three catalog statements
    /// against a throwaway PostgreSQL schema through the real baseline plus
    /// migration `0019`. It is skipped unless `SDKWORK_AGENTS_POSTGRES_URL`
    /// points at a reachable database, like the crate's other live tests.
    #[cfg(feature = "postgres-sync")]
    #[tokio::test]
    async fn live_expert_catalog_statements_page_fill_and_detail() {
        const BASELINE: &str =
            include_str!("../../../database/ddl/baseline/postgres/0001_agents_baseline.sql");
        const MIGRATION: &str = include_str!(
            "../../../database/migrations/postgres/0019_expert_catalog_read_model.up.sql"
        );
        use sqlx::postgres::PgPoolOptions;
        use sqlx::Row;

        let Ok(url) = std::env::var("SDKWORK_AGENTS_POSTGRES_URL") else {
            return;
        };
        if url.trim().is_empty() {
            return;
        }
        let admin = PgPoolOptions::new()
            .max_connections(1)
            .connect(&url)
            .await
            .expect("connect the catalog check database");
        let schema = format!(
            "agents_expert_catalog_check_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        );
        let create_schema = format!("CREATE SCHEMA \"{schema}\"");
        sqlx::query(sqlx::AssertSqlSafe(create_schema))
            .execute(&admin)
            .await
            .expect("create the catalog check schema");
        let pool = PgPoolOptions::new()
            .max_connections(1)
            .connect(&url)
            .await
            .expect("connect the catalog check schema");
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "SET search_path TO \"{schema}\""
        )))
        .execute(&pool)
        .await
        .expect("set the catalog check search path");
        sqlx::raw_sql(BASELINE)
            .execute(&pool)
            .await
            .expect("apply the Agents baseline");
        sqlx::raw_sql(MIGRATION)
            .execute(&pool)
            .await
            .expect("apply the expert catalog read-model migration");

        async fn insert(
            pool: &sqlx::PgPool,
            id: i64,
            organization_id: i64,
            slug: &str,
            display_name: &str,
            division: &str,
            roles: serde_json::Value,
        ) {
            let manifest = serde_json::json!({
                "domain": "experts",
                "manifest_type": "agent",
                "expert": {
                    "slug": slug,
                    "emoji": "🧩",
                    "division_code": division,
                },
            });
            sqlx::query(
                "INSERT INTO ai_agent (
                     id, uuid, tenant_id, organization_id, owner_user_id, agent_id, code,
                     display_name, description, manifest_json, implementation_type,
                     status, visibility, tags_json, allowed_role_codes,
                     created_at, updated_at, version
                 ) VALUES ($1, $2, 100001, $9, 100, $3, $4, $5, $6, $7::jsonb,
                           'sdkwork-native', 1, 1, '[]'::jsonb, $8::jsonb,
                           to_timestamp(1700000004 - $1), to_timestamp(1700000004 - $1), 1)",
            )
            .bind(id)
            .bind(format!("agent-{id}"))
            .bind(format!("agent.expert.{slug}"))
            .bind(slug)
            .bind(display_name)
            .bind(format!("{display_name} description"))
            .bind(manifest)
            .bind(roles)
            .bind(organization_id)
            .execute(pool)
            .await
            .expect("insert catalog agent");
        }

        insert(
            &pool,
            1,
            0,
            "alpha",
            "A Expert",
            "design",
            serde_json::json!([]),
        )
        .await;
        insert(
            &pool,
            2,
            0,
            "beta",
            "B Expert",
            "engineering",
            serde_json::json!(["org_finance"]),
        )
        .await;
        // One row spells its division with the `expert-` prefix, which the
        // page filter must normalize like `row_to_expert` does for the API.
        insert(
            &pool,
            3,
            0,
            "gamma",
            "C Expert",
            "expert-design",
            serde_json::json!([]),
        )
        .await;
        insert(
            &pool,
            4,
            200_001,
            "org-only",
            "Org Expert",
            "design",
            serde_json::json!([]),
        )
        .await;
        let scoped_agent = |tenant_id: i64, organization_id: i64, agent_id: &'static str| {
            sqlx::query(crate::persistence::SQL_SELECT_AGENT_BY_TENANT_ORGANIZATION_AND_AGENT_ID)
                .bind(tenant_id)
                .bind(organization_id)
                .bind(agent_id)
                .fetch_optional(&pool)
        };
        assert!(scoped_agent(100001, 0, "agent.expert.alpha")
            .await
            .expect("read a tenant-global managed agent")
            .is_some());
        assert!(scoped_agent(100001, 200_001, "agent.expert.alpha")
            .await
            .expect("exclude another organization's managed agent")
            .is_none());
        assert!(scoped_agent(100001, 200_001, "agent.expert.org-only")
            .await
            .expect("read the organization's managed agent")
            .is_some());
        assert!(scoped_agent(999_999, 200_001, "agent.expert.org-only")
            .await
            .expect("exclude another tenant's managed agent")
            .is_none());
        sqlx::query(
            "INSERT INTO ai_expert_translation (
                 id, uuid, tenant_id, organization_id, expert_agent_id,
                 locale, field_name, value, version, created_at, updated_at
             ) VALUES
                 (1, 'tr-1', 100001, 0, 'agent.expert.alpha', 'zh-CN', 'name', '甲专家', 1,
                  CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
                 (2, 'tr-2', 100001, 0, 'agent.expert.alpha', 'en-US', 'name', 'Alpha Expert', 1,
                  CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
                 (3, 'tr-3', 100001, 0, 'agent.expert.alpha', 'zh-CN', 'description', '甲描述', 1,
                  CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)",
        )
        .execute(&pool)
        .await
        .expect("insert catalog translations");
        sqlx::query(
            "INSERT INTO ai_expert_profile (
                 id, uuid, tenant_id, organization_id, expert_agent_id,
                 usage_count, badge_code, sort_order, published_at,
                 created_at, updated_at
             ) VALUES (1, 'profile-1', 100001, 0, 'agent.expert.alpha',
                       12800, 'leader', 10, '2026-11-20T00:00:00Z',
                       CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)",
        )
        .execute(&pool)
        .await
        .expect("insert catalog profile");

        let page = sqlx::query(EXPERT_PAGE_SQL.as_str())
            .bind(100001_i64)
            .bind(0_i64)
            .bind(2_i64)
            .bind(0_i64)
            .bind(None::<String>)
            .bind(None::<Vec<String>>)
            .fetch_all(&pool)
            .await
            .expect("select the first catalog page");
        assert_eq!(page.len(), 2);
        assert_eq!(page[0].try_get::<i64, _>("total_items").unwrap(), 3);
        assert_eq!(
            page[0].try_get::<String, _>("agent_id").unwrap(),
            "agent.expert.alpha"
        );
        assert_eq!(page[0].try_get::<String, _>("name_zh").unwrap(), "甲专家");
        assert_eq!(
            page[0].try_get::<String, _>("name_en").unwrap(),
            "Alpha Expert"
        );
        assert_eq!(
            page[0].try_get::<String, _>("description_zh").unwrap(),
            "甲描述"
        );
        assert_eq!(
            page[0].try_get::<String, _>("description_en").unwrap(),
            "A Expert description"
        );
        assert_eq!(page[0].try_get::<String, _>("slug").unwrap(), "alpha");
        assert_eq!(
            page[0].try_get::<String, _>("division_code").unwrap(),
            "design"
        );
        assert_eq!(page[0].try_get::<i32, _>("usage_count").unwrap(), 12800);
        assert_eq!(
            page[0].try_get::<String, _>("badge_code").unwrap(),
            "leader"
        );
        let org_page = sqlx::query(EXPERT_PAGE_SQL.as_str())
            .bind(100001_i64)
            .bind(200_001_i64)
            .bind(10_i64)
            .bind(0_i64)
            .bind(None::<String>)
            .bind(None::<Vec<String>>)
            .fetch_all(&pool)
            .await
            .expect("select the organization page");
        assert_eq!(
            org_page.len(),
            1,
            "an organization never inherits tenant-global agents"
        );
        assert_eq!(
            org_page[0].try_get::<String, _>("slug").unwrap(),
            "org-only"
        );
        assert_eq!(org_page[0].try_get::<i64, _>("total_items").unwrap(), 1);
        let cross_tenant = sqlx::query(EXPERT_PAGE_SQL.as_str())
            .bind(999_999_i64)
            .bind(200_001_i64)
            .bind(10_i64)
            .bind(0_i64)
            .bind(None::<String>)
            .bind(None::<Vec<String>>)
            .fetch_all(&pool)
            .await
            .expect("select another tenant");
        assert!(
            cross_tenant.is_empty(),
            "the tenant predicate remains mandatory"
        );
        for (organization_id, expected_total, expected_featured) in
            [(0_i64, 3_i64, 1_i64), (200_001_i64, 1_i64, 0_i64)]
        {
            let summary = sqlx::query(EXPERT_SUMMARY_SQL.as_str())
                .bind(100001_i64)
                .bind(organization_id)
                .bind(None::<String>)
                .bind(None::<Vec<String>>)
                .fetch_one(&pool)
                .await
                .expect("count one exact catalog scope");
            assert_eq!(
                summary.try_get::<i64, _>("total_items").unwrap(),
                expected_total
            );
            assert_eq!(
                summary.try_get::<i64, _>("featured_items").unwrap(),
                expected_featured
            );
        }

        // Division filter (bare and `expert-` spellings) is applied in SQL, and
        // the role list keeps only open rows when the viewer holds no grant.
        let design = sqlx::query(EXPERT_PAGE_SQL.as_str())
            .bind(100001_i64)
            .bind(0_i64)
            .bind(10_i64)
            .bind(0_i64)
            .bind(Some("design".to_owned()))
            .bind(None::<Vec<String>>)
            .fetch_all(&pool)
            .await
            .expect("select the design page");
        assert_eq!(design.len(), 2);
        assert_eq!(design[0].try_get::<i64, _>("total_items").unwrap(), 2);
        let restricted = sqlx::query(EXPERT_PAGE_SQL.as_str())
            .bind(100001_i64)
            .bind(0_i64)
            .bind(10_i64)
            .bind(0_i64)
            .bind(None::<String>)
            .bind(Some(Vec::<String>::new()))
            .fetch_all(&pool)
            .await
            .expect("select the role-restricted page");
        assert_eq!(restricted.len(), 2);
        assert_eq!(restricted[0].try_get::<i64, _>("total_items").unwrap(), 2);
        let finance = sqlx::query(EXPERT_PAGE_SQL.as_str())
            .bind(100001_i64)
            .bind(0_i64)
            .bind(10_i64)
            .bind(0_i64)
            .bind(None::<String>)
            .bind(Some(vec!["org_finance".to_owned()]))
            .fetch_all(&pool)
            .await
            .expect("select the finance page");
        assert_eq!(finance.len(), 3);

        // A page past the end has no row for the window count; the count
        // statement still reports the exact total.
        let past_end = sqlx::query(EXPERT_PAGE_SQL.as_str())
            .bind(100001_i64)
            .bind(0_i64)
            .bind(10_i64)
            .bind(100_i64)
            .bind(None::<String>)
            .bind(None::<Vec<String>>)
            .fetch_all(&pool)
            .await
            .expect("select a page past the end");
        assert!(past_end.is_empty());
        let total: i64 = sqlx::query_scalar(EXPERT_PAGE_COUNT_SQL)
            .bind(100001_i64)
            .bind(0_i64)
            .bind(None::<String>)
            .bind(None::<Vec<String>>)
            .fetch_one(&pool)
            .await
            .expect("count a page past the end");
        assert_eq!(total, 3);

        let fill = sqlx::query(EXPERT_FILL_SQL.as_str())
            .bind(100001_i64)
            .bind(0_i64)
            .fetch_all(&pool)
            .await
            .expect("fill the whole catalog");
        assert_eq!(fill.len(), 3);
        assert_eq!(fill[0].try_get::<String, _>("name_zh").unwrap(), "甲专家");
        assert_eq!(fill[0].try_get::<String, _>("slug").unwrap(), "alpha");

        let detail = sqlx::query(EXPERT_DETAIL_SQL.as_str())
            .bind(100001_i64)
            .bind(0_i64)
            .bind("alpha")
            .fetch_optional(&pool)
            .await
            .expect("read the detail by generated slug")
            .expect("the generated slug resolves the expert");
        assert_eq!(
            detail.try_get::<String, _>("agent_id").unwrap(),
            "agent.expert.alpha"
        );
        assert_eq!(detail.try_get::<String, _>("name_zh").unwrap(), "甲专家");
        assert!(sqlx::query(EXPERT_DETAIL_SQL.as_str())
            .bind(100001_i64)
            .bind(200_001_i64)
            .bind("alpha")
            .fetch_optional(&pool)
            .await
            .expect("organization must not resolve a tenant-global slug")
            .is_none());
        let missing = sqlx::query(EXPERT_DETAIL_SQL.as_str())
            .bind(100001_i64)
            .bind(0_i64)
            .bind("missing")
            .fetch_optional(&pool)
            .await
            .expect("read a missing detail");
        assert!(missing.is_none());

        pool.close().await;
        let drop_schema = format!("DROP SCHEMA \"{schema}\" CASCADE");
        sqlx::query(sqlx::AssertSqlSafe(drop_schema))
            .execute(&admin)
            .await
            .expect("drop the catalog check schema");
        admin.close().await;
    }

    /// A pool whose connection is never opened: every statement it drives fails
    /// while connecting, so a read that returns rows from it cannot have run.
    #[cfg(feature = "postgres-sync")]
    fn unreachable_pool() -> crate::postgres_sync_pool::BlockingPostgresPool {
        let config = sdkwork_database_config::DatabaseConfig {
            engine: sdkwork_database_config::DatabaseEngine::Postgres,
            url: "postgres://sdkwork:sdkwork@127.0.0.1:1/sdkwork_agents_catalog_snapshot"
                .to_owned(),
            ..sdkwork_database_config::DatabaseConfig::default()
        };
        let pg_pool = sqlx::postgres::PgPoolOptions::new()
            .acquire_timeout(std::time::Duration::from_millis(500))
            .connect_lazy(&config.url)
            .expect("lazy postgres pool builds");
        crate::postgres_sync_pool::BlockingPostgresPool::from_database_pool(
            sdkwork_database_sqlx::DatabasePool::Postgres(
                pg_pool,
                sdkwork_database_sqlx::PoolContext { config },
            ),
            std::sync::Arc::new(tokio::runtime::Runtime::new().expect("private runtime builds")),
        )
        .expect("blocking pool wraps a postgres database pool")
    }

    #[cfg(feature = "postgres-sync")]
    fn snapshot_rows() -> Vec<ExpertRecord> {
        let mut alpha = expert("alpha", "academic");
        alpha.name = "甲专家".to_owned();
        let mut beta = expert("beta", "academic");
        beta.name = "乙专家".to_owned();
        beta.allowed_role_codes = vec!["org_admin".to_owned()];
        let mut gamma = expert("gamma", "design");
        gamma.name = "丙专家".to_owned();
        vec![alpha, beta, gamma]
    }

    #[cfg(feature = "postgres-sync")]
    fn snapshot_cache() -> ExpertCatalogCache {
        let cache = std::sync::Arc::new(CatalogCache::new("test.expert_catalog"));
        cache.publish(
            7,
            ExpertCatalogSnapshot::new(
                100_001,
                0,
                snapshot_rows(),
                vec![ExpertDivisionRecord {
                    code: "academic".to_owned(),
                    name: "学术".to_owned(),
                    name_en: "Academic".to_owned(),
                    sort_order: 10,
                    expert_count: 2,
                }],
                7,
            ),
        );
        cache
    }

    /// An unfiltered page is one slice of the published snapshot: the statement
    /// would fail against this pool, so the rows prove it never ran.
    #[cfg(feature = "postgres-sync")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn an_unfiltered_page_is_served_from_the_published_snapshot() {
        let store = PostgresExpertCatalogStore::from_pool(unreachable_pool())
            .expect("store builds")
            .with_catalog_cache(snapshot_cache());
        let page = store
            .expert_page(100_001, 0, &ExpertPageFilter::default(), 1, 2)
            .expect("the snapshot answers the page");
        assert_eq!(page.total_items, 3);
        assert_eq!(
            page.items
                .iter()
                .map(|row| row.slug.as_str())
                .collect::<Vec<_>>(),
            ["alpha", "beta"]
        );
        let last = store
            .expert_page(100_001, 0, &ExpertPageFilter::default(), 2, 2)
            .expect("the snapshot answers the last page");
        assert_eq!(last.total_items, 3);
        assert_eq!(
            last.items
                .iter()
                .map(|row| row.slug.as_str())
                .collect::<Vec<_>>(),
            ["gamma"]
        );
        // A page past the end keeps the exact total instead of a count read.
        let past_end = store
            .expert_page(100_001, 0, &ExpertPageFilter::default(), 9, 2)
            .expect("the snapshot answers a page past the end");
        assert_eq!(past_end.total_items, 3);
        assert!(past_end.items.is_empty());
    }

    /// The division and viewer-role filters keep the page statement's meaning
    /// over the snapshot: the page and its total come from the same row set.
    #[cfg(feature = "postgres-sync")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_filtered_page_keeps_the_statement_predicates_over_the_snapshot() {
        let store = PostgresExpertCatalogStore::from_pool(unreachable_pool())
            .expect("store builds")
            .with_catalog_cache(snapshot_cache());
        let by_division = store
            .expert_page(
                100_001,
                0,
                &ExpertPageFilter {
                    division_code: Some("academic".to_owned()),
                    viewer_role_codes: None,
                },
                1,
                20,
            )
            .expect("the snapshot answers a division page");
        assert_eq!(by_division.total_items, 2);

        let restricted = store
            .expert_page(
                100_001,
                0,
                &ExpertPageFilter {
                    division_code: None,
                    viewer_role_codes: Some(vec!["org_finance".to_owned()]),
                },
                1,
                20,
            )
            .expect("the snapshot answers a role-restricted page");
        // Every row without a role list stays visible; `beta` requires
        // `org_admin`, exactly as `allowed_role_codes ?| $6` decides.
        assert_eq!(
            restricted
                .items
                .iter()
                .map(|row| row.slug.as_str())
                .collect::<Vec<_>>(),
            ["alpha", "gamma"]
        );
        assert_eq!(restricted.total_items, 2);
    }

    /// A keyword search keeps reading the aggregated fill statement, which is
    /// the path the snapshot does not replace; with no reachable database it
    /// must fail instead of answering from the snapshot.
    #[cfg(feature = "postgres-sync")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_keyword_search_keeps_reading_the_catalog_statement() {
        let store = PostgresExpertCatalogStore::from_pool(unreachable_pool())
            .expect("store builds")
            .with_catalog_cache(snapshot_cache());
        assert!(store.experts(100_001, 0).is_err());
    }

    /// Without a published snapshot the page falls back to the statement.
    #[cfg(feature = "postgres-sync")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn an_empty_cache_falls_back_to_the_page_statement() {
        let store = PostgresExpertCatalogStore::from_pool(unreachable_pool())
            .expect("store builds")
            .with_catalog_cache(std::sync::Arc::new(CatalogCache::new(
                "test.expert_catalog.empty",
            )));
        assert!(store
            .expert_page(100_001, 0, &ExpertPageFilter::default(), 1, 20)
            .is_err());
    }

    /// A snapshot of another tenant scope never answers this tenant's page.
    #[cfg(feature = "postgres-sync")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_snapshot_of_another_scope_falls_back_to_the_page_statement() {
        let store = PostgresExpertCatalogStore::from_pool(unreachable_pool())
            .expect("store builds")
            .with_catalog_cache(snapshot_cache());
        assert!(store
            .expert_page(200_002, 0, &ExpertPageFilter::default(), 1, 20)
            .is_err());
    }

    /// A positive-organization snapshot must not answer the tenant-global `0`
    /// lane. The tenant comparison alone is not sufficient cache ownership.
    #[cfg(feature = "postgres-sync")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn an_organization_snapshot_never_answers_the_tenant_global_lane() {
        let cache = std::sync::Arc::new(CatalogCache::new(
            "test.expert_catalog.organization_snapshot",
        ));
        cache.publish(
            7,
            ExpertCatalogSnapshot::new(100_001, 17, snapshot_rows(), Vec::new(), 3),
        );
        let store = PostgresExpertCatalogStore::from_pool(unreachable_pool())
            .expect("store builds")
            .with_catalog_cache(cache);
        assert!(store
            .expert_page(100_001, 0, &ExpertPageFilter::default(), 1, 20)
            .is_err());
        assert!(store
            .expert_summary(100_001, 0, &ExpertPageFilter::default())
            .is_err());
    }

    /// The snapshot indexes its rows by slug for detail reads.
    #[cfg(feature = "postgres-sync")]
    #[test]
    fn the_snapshot_indexes_rows_by_slug() {
        let snapshot = ExpertCatalogSnapshot::new(100_001, 0, snapshot_rows(), Vec::new(), 3);
        assert_eq!(
            snapshot.expert("beta").map(|row| row.name.as_str()),
            Some("乙专家")
        );
        assert!(snapshot.expert("missing").is_none());
        assert!(snapshot.covers(100_001, 0));
        assert!(!snapshot.covers(100_001, 1));
    }

    /// The refresh cadence variable is the documented one and defaults to a
    /// minute; `0` disables the refresher.
    #[cfg(feature = "postgres-sync")]
    #[test]
    fn refresh_cadence_reads_the_documented_variable() {
        assert_eq!(
            format!("{EXPERT_CATALOG_REFRESH_ENV_PREFIX}_CATALOG_REFRESH_SECONDS"),
            "SDKWORK_AGENTS_EXPERT_CATALOG_REFRESH_SECONDS"
        );
        assert_eq!(60, EXPERT_CATALOG_REFRESH_DEFAULT_SECONDS);
        assert!(!CatalogRefreshConfig::new(0).enabled());
        assert!(CatalogRefreshConfig::new(EXPERT_CATALOG_REFRESH_DEFAULT_SECONDS).enabled());
    }

    #[test]
    fn public_import_slug_is_deterministic_scoped_and_bounded() {
        let slug = public_import_expert_slug(77, "product-manager");
        assert_eq!(slug, "product-manager-org-77");
        assert_eq!(slug, public_import_expert_slug(77, "product-manager"));
        assert_ne!(slug, public_import_expert_slug(78, "product-manager"));
        let long_source = "a".repeat(200);
        let bounded = public_import_expert_slug(77, &long_source);
        assert!(bounded.len() <= PUBLIC_IMPORT_EXPERT_SLUG_MAX);
        assert!(bounded.ends_with("-org-77"));
        assert_eq!(public_import_expert_slug(77, "!!!"), "expert-org-77");
    }

    #[test]
    fn rewrite_imported_expert_manifest_updates_only_identity_fields() {
        let mut manifest = serde_json::json!({
            "domain": "experts",
            "agent_id": "agent.expert.source",
            "name": "expert-source",
            "display_name": "Source Expert",
            "expert": {
                "slug": "source",
                "division_code": "design",
                "emoji": "🎨"
            }
        });
        rewrite_imported_expert_manifest(
            &mut manifest,
            "agent.expert.target-org-9",
            "expert-target-org-9",
            "target-org-9",
        )
        .expect("manifest rewrite");
        assert_eq!(manifest["agent_id"], "agent.expert.target-org-9");
        assert_eq!(manifest["name"], "expert-target-org-9");
        assert_eq!(manifest["display_name"], "Source Expert");
        assert_eq!(manifest["expert"]["slug"], "target-org-9");
        assert_eq!(manifest["expert"]["division_code"], "design");
    }

    #[test]
    fn in_memory_import_clones_public_expert_and_conflicts_on_repeat() {
        let store = InMemoryExpertCatalogStore::new()
            .with_experts(vec![expert("product-manager", "product")])
            .with_personas(vec![ExpertPersonaRecord {
                id: 1,
                created_at: "2026-11-20T00:00:00.000Z".to_owned(),
                expert_agent_id: "agent.expert.product-manager".to_owned(),
                expert_slug: "product-manager".to_owned(),
                locale: "zh-CN".to_owned(),
                persona_text: "product manager persona".to_owned(),
                content_sha256: "a".repeat(64),
            }]);
        let imported = store
            .import_public_expert(100_001, 77, 9, "product-manager")
            .expect("import expert");
        assert_eq!(imported.slug, "product-manager-org-77");
        assert_eq!(imported.agent_id, "agent.expert.product-manager-org-77");
        assert_eq!(imported.name, "expert product-manager");
        assert_eq!(imported.usage_count, 12_800);
        let persona = store
            .persona(100_001, 77, "agent.expert.product-manager-org-77", "zh-CN")
            .expect("persona")
            .expect("cloned persona");
        assert_eq!(persona.persona_text, "product manager persona");
        assert_eq!(persona.expert_slug, "product-manager-org-77");
        let conflict = store
            .import_public_expert(100_001, 77, 9, "product-manager")
            .expect_err("repeat import conflicts");
        assert_eq!(
            conflict.kind(),
            sdkwork_agent_kernel::KernelErrorKind::Conflict
        );
        assert_eq!(
            store
                .import_public_expert(100_001, 77, 9, "missing")
                .unwrap_err()
                .kind(),
            sdkwork_agent_kernel::KernelErrorKind::ValidationError
        );
    }

    #[test]
    fn in_memory_publish_and_unpublish_public_expert_clone_with_publications() {
        let store = InMemoryExpertCatalogStore::new()
            .with_experts(vec![expert("org-expert", "product")])
            .with_personas(vec![ExpertPersonaRecord {
                id: 1,
                created_at: "2026-11-20T00:00:00.000Z".to_owned(),
                expert_agent_id: "agent.expert.org-expert".to_owned(),
                expert_slug: "org-expert".to_owned(),
                locale: "zh-CN".to_owned(),
                persona_text: "org persona".to_owned(),
                content_sha256: "a".repeat(64),
            }]);
        let publication = store
            .publish_public_expert(100_001, 77, 9, "org-expert")
            .expect("publish expert");
        assert_eq!(publication.public_slug, "org-expert-public-77");
        assert_eq!(
            publication.public_agent_id,
            "agent.expert.org-expert-public-77"
        );
        assert_eq!(store.publications.lock().unwrap().len(), 1);
        let published = store
            .publications
            .lock()
            .unwrap()
            .first()
            .cloned()
            .expect("publication link");
        assert_eq!(published.organization_id, 77);
        assert_eq!(
            store
                .persona(100_001, 0, "agent.expert.org-expert-public-77", "zh-CN")
                .expect("persona lookup")
                .expect("cloned persona")
                .expert_slug,
            "org-expert-public-77"
        );
        assert_eq!(
            store
                .publish_public_expert(100_001, 77, 9, "org-expert")
                .expect_err("repeat publish conflicts")
                .kind(),
            sdkwork_agent_kernel::KernelErrorKind::Conflict
        );
        assert_eq!(
            store
                .publish_public_expert(100_001, 0, 9, "org-expert")
                .expect_err("tenant login rejected")
                .kind(),
            sdkwork_agent_kernel::KernelErrorKind::ValidationError
        );
        let listed = store
            .public_expert_publications(100_001, 77)
            .expect("publications");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].source_slug, "org-expert");
        store
            .unpublish_public_expert(100_001, 77, "org-expert")
            .expect("unpublish expert");
        assert!(store
            .public_expert_publications(100_001, 77)
            .expect("publications")
            .is_empty());
        assert!(store
            .expert(100_001, 0, "org-expert-public-77")
            .expect("expert lookup")
            .is_none());
        assert_eq!(
            store
                .unpublish_public_expert(100_001, 77, "org-expert")
                .expect_err("repeat unpublish missing")
                .kind(),
            sdkwork_agent_kernel::KernelErrorKind::ValidationError
        );
    }
}
