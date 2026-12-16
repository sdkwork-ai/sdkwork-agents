//! Usage metering read model (`agents.usage.*`).
//!
//! Commercial metering surface over the durable turn facts
//! (`ai_agent_turn.input_tokens / output_tokens / cached_tokens`). Billing,
//! orders and quotas stay owned by the platform gateway; this module only
//! exposes the aggregation facts that answering "how much did tenant X spend
//! on agent Y" requires. Aggregates are computed from the same rows that back
//! `agents.turns.list`; no separate ledger is maintained here.
//!
//! # Reporting dimensions
//!
//! The backend-admin usage surface reports three dimensions. Only two of them
//! exist in the durable model, and the third is an explicit, documented gap:
//!
//! - **member** (`user_id`) — durable: `ai_agent_turn.owner_user_id`. Every turn
//!   row is attributed to the user that requested it, so the member filter and
//!   the `user` grouping are real data.
//! - **application** (`application_id`) — durable: the Agents-owned application
//!   identity is the managed agent definition (`ai_agent_turn.agent_id`). One
//!   turn belongs to exactly one agent, so per-application usage is per-agent
//!   usage; `application_id` is the documented alias of `agent_id` on this
//!   surface and never invents a value.
//! - **department** (`department_id`) — durable from 2026-12-10 as a turn
//!   snapshot: `ai_agent_turn.department_id` records the owner's primary
//!   department resolved at turn creation through the turn department
//!   resolver port (IAM remains the membership authority; no cross-module
//!   join happens at read time). Rows created before the snapshot existed, or
//!   while no resolver was wired, carry no snapshot:
//!   - `group_by=department` groups snapshot rows by department and every
//!     snapshot-less row under the single `unattributed` key (truthful);
//!   - a `department_id` filter matches only rows whose snapshot equals it.
//!
//! Display names are intentionally not joined into these responses: member
//! display names are owned by `sdkwork-iam` and agent display names are a
//! presentation concern of the calling console. Group `label` therefore mirrors
//! the group key (the member id and the agent id are stable, resolvable
//! identifiers) and never carries a fabricated name.
//!
//! # Login scope
//!
//! The usage read model is an explicitly scoped analytics operation over the
//! server-resolved login scope:
//!
//! - a `TENANT` login resolves `organization_id = 0` and aggregates every
//!   organization row belonging to the verified `tenant_id` (the whole-tenant
//!   statistics of the console analytics page);
//! - an `ORGANIZATION` login resolves a positive `organization_id` and reads
//!   only that organization's rows inside the verified `tenant_id`.
//!
//! The tenant predicate is always bound, so the tenant-wide branch never reads
//! another tenant's data, and an organization login never falls back to the
//! sentinel or widens to sibling organizations. The same resolved scope is
//! applied by the summary, grouped summary, record feed, export, and cursor
//! fingerprint so every usage surface reports the same population.

use sdkwork_agent_kernel::{KernelError, KernelResult};
use sdkwork_utils_rust::{parse_datetime, sha256_hash};
use serde::{Deserialize, Serialize};

use crate::list_cursors::{
    decode_created_at_cursor, encode_created_at_cursor, CreatedAtListCursor, LIST_CURSOR_VERSION,
};

const USAGE_CURSOR_KIND: &str = "usage";

/// Group key reported for rows that carry no attribution for the requested
/// dimension. Only the department dimension can currently produce it: members
/// and applications are mandatory durable columns on `ai_agent_turn`.
pub const USAGE_UNATTRIBUTED_GROUP_KEY: &str = "unattributed";

/// Human-readable label for [`USAGE_UNATTRIBUTED_GROUP_KEY`]. The console
/// renders it verbatim; it is a data label, not user-interface copy.
pub const USAGE_UNATTRIBUTED_GROUP_LABEL: &str = "Unattributed";

/// Dimension a usage summary may be grouped by. `user` and `application` are
/// durable dimensions; `department` groups by the turn snapshot, with
/// snapshot-less rows under the single unattributed bucket (see module docs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsageGroupBy {
    User,
    Department,
    Application,
}

impl UsageGroupBy {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Department => "department",
            Self::Application => "application",
        }
    }

    /// Parses the wire value of `group_by`.
    pub fn parse(value: &str) -> KernelResult<Self> {
        match value.trim() {
            "user" => Ok(Self::User),
            "department" => Ok(Self::Department),
            "application" => Ok(Self::Application),
            other => Err(KernelError::validation(format!(
                "group_by must be one of user, department, application; received {other}"
            ))),
        }
    }
}

/// Aggregated usage totals for one server-resolved login scope and filter
/// window. A tenant login covers every organization inside the tenant; an
/// organization login covers only its own organization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentUsageSummary {
    pub turn_count: u64,
    pub session_count: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cached_tokens: u64,
    /// Per-dimension grouped totals. `Some` only when the caller requested a
    /// `group_by` dimension, so the historical totals-only response shape is
    /// preserved for the tenant-wide summary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<AgentUsageGroup>>,
}

impl AgentUsageSummary {
    /// Totals-only summary used by callers that do not group.
    pub fn empty() -> Self {
        Self {
            turn_count: 0,
            session_count: 0,
            input_tokens: 0,
            output_tokens: 0,
            cached_tokens: 0,
            groups: None,
        }
    }
}

/// One grouped usage total. `key` is the stable dimension identifier (decimal
/// member id, agent/application id, or `unattributed`); `label` is the
/// consumer-displayable value and currently mirrors the key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentUsageGroup {
    pub key: String,
    pub label: String,
    pub turn_count: u64,
    pub session_count: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cached_tokens: u64,
    /// `input_tokens + output_tokens`, saturating. Cached tokens are a subset of
    /// the input tokens and are not added again.
    pub total_tokens: u64,
}

impl AgentUsageGroup {
    /// Builds a group from its accumulated partial sums.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        turn_count: u64,
        session_count: u64,
        input_tokens: u64,
        output_tokens: u64,
        cached_tokens: u64,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            turn_count,
            session_count,
            input_tokens,
            output_tokens,
            cached_tokens,
            total_tokens: input_tokens.saturating_add(output_tokens),
        }
    }

    /// Group key for a member id.
    pub fn member_key(owner_user_id: u64) -> String {
        owner_user_id.to_string()
    }

    /// Group key for an application (agent) id.
    pub fn application_key(agent_id: &str) -> String {
        agent_id.to_string()
    }
}

/// One turn-level usage fact row. `internal_id` is the storage tiebreak for
/// keyset pagination (`ORDER BY created_at DESC, id DESC`) and is never part
/// of the wire DTO.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentUsageRecord {
    pub internal_id: u64,
    pub turn_id: String,
    pub session_id: String,
    pub agent_id: String,
    pub owner_user_id: u64,
    /// Primary-department snapshot from turn creation; `None` for rows created
    /// before the snapshot existed or while no resolver was wired.
    pub department_id: Option<String>,
    pub status: String,
    pub model_id: Option<String>,
    pub provider_id: Option<String>,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cached_tokens: u64,
    pub created_at: String,
    pub completed_at: Option<String>,
}

impl AgentUsageRecord {
    /// The application identity this record is attributed to.
    ///
    /// The Agents-owned application identity is the managed agent definition, so
    /// the application dimension is the durable `agent_id` — never a fabricated
    /// or placeholder value. See the module documentation.
    pub fn application_id(&self) -> &str {
        self.agent_id.as_str()
    }

    /// The member identity this record is attributed to.
    pub fn user_id(&self) -> String {
        self.owner_user_id.to_string()
    }
}

/// Optional usage filters shared by the summary and record feeds.
///
/// Values are the raw wire strings: the service layer normalizes and validates
/// them into a repository query, so transports never construct SQL-shaped
/// values themselves.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UsageFilterSet {
    pub agent_id: Option<String>,
    pub session_id: Option<String>,
    pub model_id: Option<String>,
    /// Member dimension: decimal int64 string of the requesting user id.
    pub user_id: Option<String>,
    /// Department dimension: accepted by the contract and rejected by the
    /// service because no durable attribution exists (see module docs).
    pub department_id: Option<String>,
    /// Application dimension: the managed agent definition id.
    pub application_id: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
}

/// Filter scope for `agents.usage.summary`. All filters are conjunctive; an
/// absent filter widens the aggregate. The window bounds are inclusive
/// (`from <= created_at < to`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UsageSummaryQuery {
    pub tenant_id: u64,
    /// Server-resolved login scope: `0` (TENANT login) aggregates every
    /// organization inside the tenant; a positive value (ORGANIZATION login)
    /// restricts the aggregate to that organization.
    pub organization_id: u64,
    pub agent_id: Option<String>,
    pub session_id: Option<String>,
    pub model_id: Option<String>,
    /// Member dimension filter: durable `ai_agent_turn.owner_user_id`.
    pub user_id: Option<u64>,
    /// Department dimension filter. No durable attribution exists, so the
    /// service layer rejects this filter before it reaches a repository.
    pub department_id: Option<String>,
    /// Application dimension filter: the managed agent definition id.
    pub application_id: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    /// Optional grouping dimension. `Some` asks the repository to also return
    /// per-group totals in [`AgentUsageSummary::groups`].
    pub group_by: Option<UsageGroupBy>,
}

impl UsageSummaryQuery {
    pub fn for_tenant(tenant_id: u64, organization_id: u64) -> Self {
        Self {
            tenant_id,
            organization_id,
            ..Self::default()
        }
    }

    pub fn with_agent(mut self, agent_id: impl Into<String>) -> Self {
        self.agent_id = Some(agent_id.into());
        self
    }

    pub fn with_session(mut self, session_id: impl Into<String>) -> Self {
        self.session_id = Some(session_id.into());
        self
    }

    pub fn with_model(mut self, model_id: impl Into<String>) -> Self {
        self.model_id = Some(model_id.into());
        self
    }

    pub fn with_user(mut self, user_id: u64) -> Self {
        self.user_id = Some(user_id);
        self
    }

    pub fn with_department(mut self, department_id: impl Into<String>) -> Self {
        self.department_id = Some(department_id.into());
        self
    }

    pub fn with_application(mut self, application_id: impl Into<String>) -> Self {
        self.application_id = Some(application_id.into());
        self
    }

    pub fn with_group_by(mut self, group_by: UsageGroupBy) -> Self {
        self.group_by = Some(group_by);
        self
    }

    /// Sets the aggregation window. Both bounds must be RFC 3339 timestamps.
    pub fn with_window(mut self, from: impl Into<String>, to: impl Into<String>) -> Self {
        self.from = Some(from.into());
        self.to = Some(to.into());
        self
    }

    /// Validates the optional window bounds; keeps the canonical string form
    /// so the same value can be hashed into the cursor fingerprint.
    pub fn validated(self) -> KernelResult<Self> {
        for bound in [self.from.as_deref(), self.to.as_deref()]
            .into_iter()
            .flatten()
        {
            if parse_datetime(bound, None).is_none() {
                return Err(KernelError::validation(
                    "from and to must be RFC 3339 timestamps",
                ));
            }
        }
        Ok(self)
    }

    /// True when a department snapshot filter was requested. Repositories match
    /// it against the turn's creation-time `department_id` snapshot; rows
    /// without a snapshot never match (historical rows stay unattributed).
    pub fn has_department_filter(&self) -> bool {
        self.department_id.is_some()
    }
}

/// Filter scope for `agents.usage.records` — same filters as the summary plus
/// cursor-window pagination over `ORDER BY created_at DESC, id DESC`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageRecordListQuery {
    pub tenant_id: u64,
    /// Server-resolved login scope: `0` (TENANT login) lists every
    /// organization inside the tenant; a positive value (ORGANIZATION login)
    /// restricts the feed to that organization.
    pub organization_id: u64,
    pub agent_id: Option<String>,
    pub session_id: Option<String>,
    pub model_id: Option<String>,
    /// Member dimension filter: durable `ai_agent_turn.owner_user_id`.
    pub user_id: Option<u64>,
    /// Department dimension filter. No durable attribution exists, so the
    /// service layer rejects this filter before it reaches a repository.
    pub department_id: Option<String>,
    /// Application dimension filter: the managed agent definition id.
    pub application_id: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub pagination: crate::ports::PaginationParams,
    pub cursor: Option<CreatedAtListCursor>,
}

impl UsageRecordListQuery {
    pub fn for_tenant(tenant_id: u64, organization_id: u64) -> Self {
        Self {
            tenant_id,
            organization_id,
            agent_id: None,
            session_id: None,
            model_id: None,
            user_id: None,
            department_id: None,
            application_id: None,
            from: None,
            to: None,
            pagination: crate::ports::PaginationParams::default(),
            cursor: None,
        }
    }

    pub fn with_agent(mut self, agent_id: impl Into<String>) -> Self {
        self.agent_id = Some(agent_id.into());
        self
    }

    pub fn with_session(mut self, session_id: impl Into<String>) -> Self {
        self.session_id = Some(session_id.into());
        self
    }

    pub fn with_model(mut self, model_id: impl Into<String>) -> Self {
        self.model_id = Some(model_id.into());
        self
    }

    pub fn with_user(mut self, user_id: u64) -> Self {
        self.user_id = Some(user_id);
        self
    }

    pub fn with_department(mut self, department_id: impl Into<String>) -> Self {
        self.department_id = Some(department_id.into());
        self
    }

    pub fn with_application(mut self, application_id: impl Into<String>) -> Self {
        self.application_id = Some(application_id.into());
        self
    }

    pub fn with_window(mut self, from: impl Into<String>, to: impl Into<String>) -> Self {
        self.from = Some(from.into());
        self.to = Some(to.into());
        self
    }

    pub fn with_pagination(mut self, pagination: crate::ports::PaginationParams) -> Self {
        self.pagination = pagination;
        self
    }

    pub fn with_cursor(mut self, cursor: CreatedAtListCursor) -> Self {
        self.cursor = Some(cursor);
        self
    }

    pub fn validated(self) -> KernelResult<Self> {
        for bound in [self.from.as_deref(), self.to.as_deref()]
            .into_iter()
            .flatten()
        {
            if parse_datetime(bound, None).is_none() {
                return Err(KernelError::validation(
                    "from and to must be RFC 3339 timestamps",
                ));
            }
        }
        Ok(self)
    }

    /// True when a department attribution was requested (see
    /// [`UsageSummaryQuery::has_department_filter`]).
    pub fn has_department_filter(&self) -> bool {
        self.department_id.is_some()
    }
}

/// Scope fingerprint shared by the summary and records feeds so a records
/// cursor can never be replayed against a different filter window.
pub(crate) fn usage_list_scope_fingerprint(
    tenant_id: u64,
    organization_id: u64,
    agent_id: Option<&str>,
    session_id: Option<&str>,
    model_id: Option<&str>,
    user_id: Option<u64>,
    department_id: Option<&str>,
    application_id: Option<&str>,
    from: Option<&str>,
    to: Option<&str>,
) -> String {
    sha256_hash(
        serde_json::json!({
            "version": LIST_CURSOR_VERSION,
            "kind": USAGE_CURSOR_KIND,
            "tenantId": tenant_id.to_string(),
            "organizationId": organization_id.to_string(),
            "agentId": agent_id,
            "sessionId": session_id,
            "modelId": model_id,
            "userId": user_id.map(|value| value.to_string()),
            "departmentId": department_id,
            "applicationId": application_id,
            "from": from,
            "to": to,
            "sort": ["-createdAt", "-id"],
        })
        .to_string()
        .as_bytes(),
    )
}

/// Group key for one turn fact under the requested dimension.
///
/// Member and application are durable columns on `ai_agent_turn`; department
/// uses the turn's creation-time snapshot, falling back to the single
/// unattributed key for snapshot-less rows.
pub(crate) fn turn_group_key(
    group_by: UsageGroupBy,
    owner_user_id: u64,
    agent_id: &str,
    department_id: Option<&str>,
) -> String {
    match group_by {
        UsageGroupBy::User => AgentUsageGroup::member_key(owner_user_id),
        UsageGroupBy::Application => AgentUsageGroup::application_key(agent_id),
        UsageGroupBy::Department => department_id
            .filter(|value| !value.trim().is_empty())
            .unwrap_or(USAGE_UNATTRIBUTED_GROUP_KEY)
            .to_string(),
    }
}

/// Display label for a group key. Labels currently mirror the key because
/// member and department names are owned by `sdkwork-iam` and agent names are
/// a console presentation concern; a fabricated name is never produced here.
/// The unattributed bucket keeps its explicit label.
pub(crate) fn turn_group_label(group_by: UsageGroupBy, key: &str) -> String {
    match group_by {
        UsageGroupBy::Department if key == USAGE_UNATTRIBUTED_GROUP_KEY => {
            USAGE_UNATTRIBUTED_GROUP_LABEL.to_string()
        }
        UsageGroupBy::User | UsageGroupBy::Application | UsageGroupBy::Department => {
            key.to_string()
        }
    }
}

/// Sorted group ordering: highest token total first, then turn count, then key.
/// Deterministic so repeated aggregations of the same facts compare equal.
pub(crate) fn sort_usage_groups(groups: &mut [AgentUsageGroup]) {
    groups.sort_by(|left, right| {
        right
            .total_tokens
            .cmp(&left.total_tokens)
            .then_with(|| right.turn_count.cmp(&left.turn_count))
            .then_with(|| left.key.cmp(&right.key))
    });
}

pub(crate) fn encode_usage_record_cursor(cursor: &CreatedAtListCursor) -> KernelResult<String> {
    encode_created_at_cursor(USAGE_CURSOR_KIND, cursor)
}

pub(crate) fn decode_usage_record_cursor(value: &str) -> KernelResult<CreatedAtListCursor> {
    decode_created_at_cursor(value, USAGE_CURSOR_KIND)
}

/// Hard row cap for the audited usage export (`agents.usage.exports.create`).
/// Exports beyond the cap are truncated explicitly in the response — never
/// silently partial — and the caller must narrow the filter window.
pub const USAGE_EXPORT_MAX_ROWS: usize = 10_000;

/// Repository page size used while walking records for an export.
pub const USAGE_EXPORT_PAGE_SIZE: usize = 200;

/// Audited usage export result: CSV document plus its coverage facts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentUsageExport {
    pub csv: String,
    pub row_count: usize,
    /// True when more rows matched the filters than the hard cap allowed.
    pub truncated: bool,
}

/// Renders usage fact rows as CSV. Fields are escaped per RFC 4180 (quote when
/// the value contains a comma, quote, or line break; inner quotes double).
/// The header row is always emitted, even for an empty export.
pub fn render_usage_records_csv(records: &[AgentUsageRecord]) -> String {
    let mut out = String::from(
        "turn_id,session_id,agent_id,application_id,user_id,department_id,status,model_id,provider_id,input_tokens,output_tokens,cached_tokens,total_tokens,created_at,completed_at\n",
    );
    for record in records {
        let total_tokens = record
            .input_tokens
            .saturating_add(record.output_tokens);
        let fields: [String; 15] = [
            record.turn_id.clone(),
            record.session_id.clone(),
            record.agent_id.clone(),
            record.application_id().to_string(),
            record.user_id(),
            record.department_id.clone().unwrap_or_default(),
            record.status.clone(),
            record.model_id.clone().unwrap_or_default(),
            record.provider_id.clone().unwrap_or_default(),
            record.input_tokens.to_string(),
            record.output_tokens.to_string(),
            record.cached_tokens.to_string(),
            total_tokens.to_string(),
            record.created_at.clone(),
            record.completed_at.clone().unwrap_or_default(),
        ];
        out.push_str(
            &fields
                .iter()
                .map(|field| csv_escape(field))
                .collect::<Vec<_>>()
                .join(","),
        );
        out.push('\n');
    }
    out
}

fn csv_escape(field: &str) -> String {
    if field.contains(',') || field.contains('"') || field.contains('\n') || field.contains('\r') {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fingerprint(
        user_id: Option<u64>,
        department_id: Option<&str>,
        application_id: Option<&str>,
    ) -> String {
        usage_list_scope_fingerprint(
            10,
            20,
            None,
            None,
            None,
            user_id,
            department_id,
            application_id,
            None,
            None,
        )
    }

    #[test]
    fn usage_cursor_is_kind_isolated() {
        let scope_fingerprint = usage_list_scope_fingerprint(
            10,
            20,
            Some("agent.usage"),
            None,
            Some("gpt-5.4"),
            None,
            None,
            None,
            None,
            None,
        );
        let cursor = CreatedAtListCursor {
            created_at: "2026-09-01T00:00:00.000Z".to_string(),
            internal_id: 9,
            scope_fingerprint: scope_fingerprint.clone(),
        };
        let encoded = encode_usage_record_cursor(&cursor).expect("encode usage cursor");
        assert_eq!(decode_usage_record_cursor(&encoded).unwrap(), cursor);
        // A turn-list cursor must not be replayable as a usage cursor.
        assert!(crate::list_cursors::decode_created_at_cursor(&encoded, "turn").is_err());
    }

    #[test]
    fn window_bounds_must_be_rfc3339() {
        let ok = UsageSummaryQuery::for_tenant(1, 2)
            .with_window("2026-09-01T00:00:00Z", "2026-09-02T00:00:00Z");
        assert!(ok.validated().is_ok());
        let bad =
            UsageSummaryQuery::for_tenant(1, 2).with_window("not-a-date", "2026-09-02T00:00:00Z");
        assert!(bad.validated().is_err());
    }

    #[test]
    fn fingerprint_depends_on_every_filter() {
        let base =
            usage_list_scope_fingerprint(10, 20, None, None, None, None, None, None, None, None);
        assert_ne!(
            base,
            usage_list_scope_fingerprint(
                10,
                20,
                Some("agent.a"),
                None,
                None,
                None,
                None,
                None,
                None,
                None
            )
        );
        assert_ne!(
            base,
            usage_list_scope_fingerprint(
                10,
                20,
                None,
                None,
                None,
                None,
                None,
                None,
                Some("2026-09-01T00:00:00Z"),
                None
            )
        );
    }

    #[test]
    fn fingerprint_depends_on_dimension_filters() {
        let base = fingerprint(None, None, None);
        assert_ne!(base, fingerprint(Some(42), None, None));
        assert_ne!(base, fingerprint(None, Some("dept.engineering"), None));
        assert_ne!(base, fingerprint(None, None, Some("agent.chat.default")));
    }

    #[test]
    fn group_by_wire_vocabulary_is_closed() {
        assert_eq!(UsageGroupBy::parse("user").unwrap(), UsageGroupBy::User);
        assert_eq!(
            UsageGroupBy::parse(" department ").unwrap(),
            UsageGroupBy::Department
        );
        assert_eq!(
            UsageGroupBy::parse("application").unwrap(),
            UsageGroupBy::Application
        );
        assert!(UsageGroupBy::parse("tenant").is_err());
        assert!(UsageGroupBy::parse("").is_err());
    }

    #[test]
    fn group_total_tokens_excludes_cached_tokens() {
        let group = AgentUsageGroup::new("user.1", "user.1", 2, 1, 150, 30, 40);
        assert_eq!(group.total_tokens, 180);
    }

    #[test]
    fn unattributed_group_label_is_explicit() {
        assert_eq!(
            turn_group_label(UsageGroupBy::Department, USAGE_UNATTRIBUTED_GROUP_KEY),
            USAGE_UNATTRIBUTED_GROUP_LABEL
        );
        assert_eq!(turn_group_label(UsageGroupBy::User, "100"), "100");
        assert_eq!(
            turn_group_label(UsageGroupBy::Application, "agent.chat.default"),
            "agent.chat.default"
        );
        assert_eq!(
            turn_group_key(UsageGroupBy::Department, 100, "agent.chat.default", None),
            USAGE_UNATTRIBUTED_GROUP_KEY
        );
        assert_eq!(
            turn_group_key(
                UsageGroupBy::Department,
                100,
                "agent.chat.default",
                Some("dept.engineering")
            ),
            "dept.engineering"
        );
        assert_eq!(
            turn_group_key(UsageGroupBy::User, 100, "agent.chat.default", None),
            "100"
        );
        assert_eq!(
            turn_group_key(UsageGroupBy::Application, 100, "agent.chat.default", None),
            "agent.chat.default"
        );
    }

    #[test]
    fn usage_csv_export_escapes_fields_and_always_emits_header() {
        let header = "turn_id,session_id,agent_id,application_id,user_id,department_id,status,model_id,provider_id,input_tokens,output_tokens,cached_tokens,total_tokens,created_at,completed_at\n";
        assert_eq!(render_usage_records_csv(&[]), header);
        let record = AgentUsageRecord {
            internal_id: 1,
            turn_id: "turn,1".to_string(),
            session_id: "session-1".to_string(),
            agent_id: "agent-1".to_string(),
            owner_user_id: 42,
            department_id: Some("dept.engineering".to_string()),
            status: "succeeded".to_string(),
            model_id: Some("gpt \"x\"".to_string()),
            provider_id: None,
            input_tokens: 10,
            output_tokens: 5,
            cached_tokens: 2,
            created_at: "2026-12-10T00:00:00Z".to_string(),
            completed_at: None,
        };
        let csv = render_usage_records_csv(&[record]);
        assert!(csv.starts_with(header));
        assert!(csv.contains("\"turn,1\""));
        assert!(csv.contains("\"gpt \"\"x\"\"\""));
        assert!(csv.contains("agent-1,agent-1,42,dept.engineering,succeeded"));
        assert!(csv.contains(",15,2026-12-10T00:00:00Z,\n"));
    }

    #[test]
    fn groups_sort_by_total_tokens_then_turns_then_key() {
        let mut groups = vec![
            AgentUsageGroup::new("b", "b", 1, 1, 10, 0, 0),
            AgentUsageGroup::new("a", "a", 1, 1, 10, 0, 0),
            AgentUsageGroup::new("top", "top", 1, 1, 100, 0, 0),
        ];
        sort_usage_groups(&mut groups);
        assert_eq!(
            groups
                .iter()
                .map(|group| group.key.as_str())
                .collect::<Vec<_>>(),
            vec!["top", "a", "b"]
        );
    }
}
