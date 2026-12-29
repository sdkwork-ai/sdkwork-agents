//! Client storage compatibility for the `sdkwork-birdcoder2` Automation
//! schedule domain.
//!
//! The client persists `schedule` domain version 3 (compatible versions 1 and
//! 2) either as `<DSH_HOME>/storages/schedule.json` or as one SQLite row per
//! task in `u_schedule_tasks` (`key` = task id, `value` = task JSON text).
//! This module decodes those rows and envelopes into the same normalized task
//! value and emits the current v3 shape, so cloud scheduling and client storage
//! share one authoritative task vocabulary.

use std::collections::BTreeMap;

use chrono::DateTime;
use sdkwork_utils_rust::sha256_hash;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::error::AutomationError;
use crate::schedule::{parse_instant, ScheduleRecord};

pub const CLIENT_SCHEDULE_DOMAIN_NAME: &str = "schedule";
pub const CLIENT_SCHEDULE_DOMAIN_VERSION: u32 = 3;
pub const CLIENT_SCHEDULE_COMPATIBLE_VERSIONS: [u32; 2] = [1, 2];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScheduleStatus {
    Active,
    Paused,
    Ended,
}

impl ScheduleStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Paused => "paused",
            Self::Ended => "ended",
        }
    }

    pub fn as_db_code(self) -> i16 {
        match self {
            Self::Active => 0,
            Self::Paused => 1,
            Self::Ended => 2,
        }
    }

    pub fn from_db_code(value: i16) -> Option<Self> {
        match value {
            0 => Some(Self::Active),
            1 => Some(Self::Paused),
            2 => Some(Self::Ended),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScheduleDeliveryReceipt {
    pub scheduled_at: String,
    pub delivered_at: String,
    pub message_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_session_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScheduleDeliveryRecord {
    pub scheduled_at: String,
    pub delivered_at: String,
    pub message_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScheduleDeliveryHistory {
    pub records: Vec<ScheduleDeliveryRecord>,
    pub earlier_records_unavailable: bool,
    #[serde(default)]
    pub earlier_records_pruned: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ScheduleDestination {
    Workspace {
        #[serde(rename = "workspaceId")]
        workspace_id: String,
    },
    Directory {
        cwd: String,
    },
    Default,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleCreateSpec {
    pub destination: ScheduleDestination,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_preset: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleStoredTarget {
    Session {
        session_id: String,
    },
    NewOnce {
        session_id: String,
        create: ScheduleCreateSpec,
    },
    New {
        create: ScheduleCreateSpec,
    },
}

impl ScheduleStoredTarget {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Session { .. } => "session",
            Self::NewOnce { .. } => "new_once",
            Self::New { .. } => "new",
        }
    }

    pub fn session_id(&self) -> Option<&str> {
        match self {
            Self::Session { session_id } | Self::NewOnce { session_id, .. } => Some(session_id),
            Self::New { .. } => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingDelivery {
    pub target_session_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleTask {
    pub record: ScheduleRecord,
    pub target: ScheduleStoredTarget,
    pub involved_session_ids: Vec<String>,
    pub status: ScheduleStatus,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub last_delivery: Option<ScheduleDeliveryReceipt>,
    pub delivery_history: ScheduleDeliveryHistory,
    pub pending_delivery: Option<PendingDelivery>,
}

impl ScheduleTask {
    pub fn task_id(&self) -> &str {
        self.record.id()
    }

    pub fn validate(&self) -> Result<(), AutomationError> {
        self.record.validate()?;
        if let ScheduleStoredTarget::Session { session_id } = &self.target {
            if session_id.trim().is_empty() {
                return Err(AutomationError::validation(
                    "session target requires a non-empty sessionId",
                ));
            }
        }
        if let ScheduleStoredTarget::NewOnce { session_id, .. } = &self.target {
            if session_id.trim().is_empty() {
                return Err(AutomationError::validation(
                    "new_once target requires a non-empty reserved sessionId",
                ));
            }
        }
        if let Some(workspace_id) = destination_workspace_id(&self.target) {
            if workspace_id.trim().is_empty() {
                return Err(AutomationError::validation(
                    "workspace destination requires a non-empty workspaceId",
                ));
            }
        }
        if let Some(agent_preset) = destination_agent_preset(&self.target) {
            if agent_preset.trim().is_empty() {
                return Err(AutomationError::validation(
                    "agentPreset must be non-empty when present",
                ));
            }
        }
        if let Some(created_at) = &self.created_at {
            parse_instant(created_at)?;
        }
        if let Some(updated_at) = &self.updated_at {
            parse_instant(updated_at)?;
        }
        for record in &self.delivery_history.records {
            parse_instant(&record.scheduled_at)?;
            parse_instant(&record.delivered_at)?;
            if record.message_id.trim().is_empty() {
                return Err(AutomationError::validation(
                    "delivery messageId must be non-empty",
                ));
            }
            if record.target_session_id.is_none() {
                return Err(AutomationError::validation(
                    "saved delivery must name its targetSessionId",
                ));
            }
        }
        let unique: std::collections::BTreeSet<&str> = self
            .delivery_history
            .records
            .iter()
            .map(|record| record.message_id.as_str())
            .collect();
        if unique.len() != self.delivery_history.records.len() {
            return Err(AutomationError::validation(
                "delivery history message identities must be unique within a task",
            ));
        }
        if let Some(last) = &self.last_delivery {
            parse_instant(&last.scheduled_at)?;
            parse_instant(&last.delivered_at)?;
            if last.message_id.trim().is_empty() {
                return Err(AutomationError::validation(
                    "lastDelivery messageId must be non-empty",
                ));
            }
            if last.target_session_id.is_none() {
                return Err(AutomationError::validation(
                    "lastDelivery must name its targetSessionId",
                ));
            }
            match self.delivery_history.records.last() {
                Some(latest) if same_receipt(latest, last) => {}
                _ => {
                    return Err(AutomationError::validation(
                        "lastDelivery must match the latest saved delivery receipt",
                    ))
                }
            }
        } else if !self.delivery_history.records.is_empty() {
            return Err(AutomationError::validation(
                "delivery history requires a matching lastDelivery",
            ));
        }
        if let Some(pending) = &self.pending_delivery {
            if pending.target_session_id.trim().is_empty() {
                return Err(AutomationError::validation(
                    "pendingDelivery requires a non-empty targetSessionId",
                ));
            }
        }
        Ok(())
    }

    /// Current v3 stored task JSON shape.
    pub fn to_stored_value(&self) -> Result<Value, AutomationError> {
        self.validate()?;
        let mut map = Map::new();
        map.insert(
            "record".to_string(),
            serde_json::to_value(&self.record).map_err(json_error)?,
        );
        map.insert("target".to_string(), stored_target_value(&self.target));
        map.insert(
            "involvedSessionIds".to_string(),
            serde_json::to_value(&self.involved_session_ids).map_err(json_error)?,
        );
        map.insert(
            "status".to_string(),
            Value::String(self.status.as_str().to_string()),
        );
        if let Some(created_at) = &self.created_at {
            map.insert("createdAt".to_string(), Value::String(created_at.clone()));
        }
        if let Some(updated_at) = &self.updated_at {
            map.insert("updatedAt".to_string(), Value::String(updated_at.clone()));
        }
        if let Some(last) = &self.last_delivery {
            map.insert(
                "lastDelivery".to_string(),
                serde_json::to_value(last).map_err(json_error)?,
            );
        }
        map.insert(
            "deliveryHistory".to_string(),
            serde_json::to_value(&self.delivery_history).map_err(json_error)?,
        );
        if let Some(pending) = &self.pending_delivery {
            map.insert(
                "pendingDelivery".to_string(),
                serde_json::json!({ "targetSessionId": pending.target_session_id }),
            );
        }
        Ok(Value::Object(map))
    }

    /// Public management/catalog projection: the record is flattened beside
    /// the delivery target, matching the client `ScheduleCatalogEntry` value.
    pub fn to_catalog_value(&self) -> Result<Value, AutomationError> {
        let stored = self.to_stored_value()?;
        let mut map = stored.as_object().cloned().unwrap_or_default();
        let record = map
            .remove("record")
            .ok_or_else(|| AutomationError::validation("schedule task record missing"))?;
        let record_object = record
            .as_object()
            .cloned()
            .ok_or_else(|| AutomationError::validation("schedule task record must be an object"))?;
        for (key, value) in record_object {
            map.insert(key, value);
        }
        map.insert("target".to_string(), public_target_value(&self.target));
        Ok(Value::Object(map))
    }

    pub fn append_delivery(
        &mut self,
        receipt: ScheduleDeliveryRecord,
        next_record: Option<ScheduleRecord>,
        ended_at: Option<String>,
    ) -> Result<(), AutomationError> {
        let summary = ScheduleDeliveryReceipt {
            scheduled_at: receipt.scheduled_at.clone(),
            delivered_at: receipt.delivered_at.clone(),
            message_id: receipt.message_id.clone(),
            target_session_id: receipt.target_session_id.clone(),
        };
        self.delivery_history.records.push(receipt);
        self.delivery_history.earlier_records_unavailable = false;
        self.last_delivery = Some(summary);
        self.pending_delivery = None;
        if let Some(record) = next_record {
            self.record = record;
        }
        if let Some(instant) = ended_at.or_else(|| self.updated_at.clone()) {
            self.updated_at = Some(instant);
        }
        Ok(())
    }
}

fn same_receipt(record: &ScheduleDeliveryRecord, receipt: &ScheduleDeliveryReceipt) -> bool {
    record.scheduled_at == receipt.scheduled_at
        && record.delivered_at == receipt.delivered_at
        && record.message_id == receipt.message_id
        && record.target_session_id == receipt.target_session_id
}

fn json_error(error: serde_json::Error) -> AutomationError {
    AutomationError::store(format!("failed to encode automation task: {error}"))
}

fn stored_target_value(target: &ScheduleStoredTarget) -> Value {
    match target {
        ScheduleStoredTarget::Session { session_id } => {
            serde_json::json!({ "kind": "session", "sessionId": session_id })
        }
        ScheduleStoredTarget::NewOnce { session_id, create } => serde_json::json!({
            "kind": "new_once",
            "sessionId": session_id,
            "create": stored_create_value(create),
        }),
        ScheduleStoredTarget::New { create } => serde_json::json!({
            "kind": "new",
            "create": stored_create_value(create),
        }),
    }
}

fn stored_create_value(create: &ScheduleCreateSpec) -> Value {
    let destination = match &create.destination {
        ScheduleDestination::Workspace { workspace_id } => {
            serde_json::json!({ "kind": "workspace", "workspaceId": workspace_id })
        }
        ScheduleDestination::Directory { cwd } => {
            serde_json::json!({ "kind": "directory", "cwd": cwd })
        }
        ScheduleDestination::Default => serde_json::json!({ "kind": "default" }),
    };
    let mut map = Map::new();
    map.insert("destination".to_string(), destination);
    if let Some(preset) = &create.agent_preset {
        map.insert("agentPreset".to_string(), Value::String(preset.clone()));
    }
    Value::Object(map)
}

fn public_target_value(target: &ScheduleStoredTarget) -> Value {
    match target {
        ScheduleStoredTarget::Session { session_id } => {
            serde_json::json!({ "kind": "session", "sessionId": session_id })
        }
        ScheduleStoredTarget::NewOnce { session_id, create } => serde_json::json!({
            "kind": "new_once",
            "sessionId": session_id,
            "create": public_create_value(create),
        }),
        ScheduleStoredTarget::New { create } => serde_json::json!({
            "kind": "new",
            "create": public_create_value(create),
        }),
    }
}

fn public_create_value(create: &ScheduleCreateSpec) -> Value {
    let mut map = Map::new();
    match &create.destination {
        ScheduleDestination::Workspace { workspace_id } => {
            map.insert(
                "workspaceId".to_string(),
                Value::String(workspace_id.clone()),
            );
        }
        ScheduleDestination::Directory { cwd } => {
            map.insert("cwd".to_string(), Value::String(cwd.clone()));
        }
        ScheduleDestination::Default => {}
    }
    if let Some(preset) = &create.agent_preset {
        map.insert("agentPreset".to_string(), Value::String(preset.clone()));
    }
    Value::Object(map)
}

pub fn default_reserved_session_id(task_id: &str) -> String {
    format!("session-schedule-{}", sha256_hash(task_id.as_bytes()))
}

pub fn decode_schedule_task(value: &Value) -> Result<ScheduleTask, AutomationError> {
    let object = value
        .as_object()
        .ok_or_else(|| AutomationError::validation("schedule task must be a JSON object"))?;
    let allowed = [
        "record",
        "sessionId",
        "target",
        "involvedSessionIds",
        "status",
        "createdAt",
        "updatedAt",
        "lastDelivery",
        "deliveryHistory",
        "pendingDelivery",
    ];
    for key in object.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(AutomationError::validation(format!(
                "unexpected schedule task field `{key}`"
            )));
        }
    }
    let record_value = object
        .get("record")
        .ok_or_else(|| AutomationError::validation("schedule task requires record"))?;
    let record: ScheduleRecord = serde_json::from_value(record_value.clone())
        .map_err(|error| AutomationError::validation(format!("invalid schedule record: {error}")))?;
    record.validate()?;
    let legacy_session_id = match object.get("sessionId") {
        None | Some(Value::Null) => None,
        Some(Value::String(value)) if !value.trim().is_empty() => Some(value.clone()),
        Some(_) => {
            return Err(AutomationError::validation(
                "a missing target requires a valid stored sessionId",
            ))
        }
    };
    let target_value = object.get("target").cloned().unwrap_or(Value::Null);
    let saved_target = if target_value.is_null() {
        None
    } else {
        Some(target_value)
    };
    let has_receipt_target =
        saved_target.is_none() && legacy_session_id.is_some();
    let target = match saved_target.as_ref() {
        Some(value) => parse_stored_target(value, record.id())?,
        None => match legacy_session_id.clone() {
            Some(session_id) => ScheduleStoredTarget::Session { session_id },
            None => ScheduleStoredTarget::NewOnce {
                session_id: default_reserved_session_id(record.id()),
                create: ScheduleCreateSpec {
                    destination: ScheduleDestination::Default,
                    agent_preset: None,
                },
            },
        },
    };
    let status = match object.get("status") {
        None | Some(Value::Null) => ScheduleStatus::Active,
        Some(Value::String(value)) => match value.as_str() {
            "active" => ScheduleStatus::Active,
            "paused" => ScheduleStatus::Paused,
            "ended" | "inactive" => ScheduleStatus::Ended,
            other => {
                return Err(AutomationError::validation(format!(
                    "invalid schedule task status `{other}`"
                )))
            }
        },
        Some(_) => return Err(AutomationError::validation("status must be a string")),
    };
    let involved_session_ids = match object.get("involvedSessionIds") {
        None | Some(Value::Null) => match &target {
            ScheduleStoredTarget::New { .. } => Vec::new(),
            ScheduleStoredTarget::Session { session_id }
            | ScheduleStoredTarget::NewOnce { session_id, .. } => vec![session_id.clone()],
        },
        Some(value) => serde_json::from_value(value.clone())
            .map_err(|_| AutomationError::validation("involvedSessionIds must be string array"))?,
    };
    let created_at = optional_instant_field(object, "createdAt")?;
    let updated_at = optional_instant_field(object, "updatedAt")?;
    let last_delivery = match object.get("lastDelivery") {
        None | Some(Value::Null) => None,
        Some(value) => Some(parse_receipt(value, &target, has_receipt_target)?),
    };
    let delivery_history = match object.get("deliveryHistory") {
        None | Some(Value::Null) => build_legacy_history(&last_delivery, &target, has_receipt_target)?,
        Some(value) => parse_delivery_history(value, &target, has_receipt_target)?,
    };
    let pending_delivery = match object.get("pendingDelivery") {
        None | Some(Value::Null) => None,
        Some(value) => {
            let pending = value.as_object().ok_or_else(|| {
                AutomationError::validation("pendingDelivery must be an object")
            })?;
            if pending.len() != 1 {
                return Err(AutomationError::validation(
                    "pendingDelivery requires exactly targetSessionId",
                ));
            }
            let session_id = pending
                .get("targetSessionId")
                .and_then(Value::as_str)
                .filter(|value| !value.trim().is_empty())
                .ok_or_else(|| AutomationError::validation("pendingDelivery requires targetSessionId"))?;
            Some(PendingDelivery {
                target_session_id: session_id.to_string(),
            })
        }
    };
    let task = ScheduleTask {
        record,
        target,
        involved_session_ids,
        status,
        created_at,
        updated_at,
        last_delivery,
        delivery_history,
        pending_delivery,
    };
    task.validate()?;
    Ok(task)
}

fn optional_instant_field(
    object: &Map<String, Value>,
    key: &str,
) -> Result<Option<String>, AutomationError> {
    match object.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(value)) => {
            parse_instant(value)?;
            Ok(Some(value.clone()))
        }
        Some(_) => Err(AutomationError::validation(format!(
            "{key} must be a canonical UTC instant string"
        ))),
    }
}

fn parse_stored_target(value: &Value, task_id: &str) -> Result<ScheduleStoredTarget, AutomationError> {
    let object = value
        .as_object()
        .ok_or_else(|| AutomationError::validation("target must be an object"))?;
    let kind = object
        .get("kind")
        .and_then(Value::as_str)
        .ok_or_else(|| AutomationError::validation("target requires kind"))?;
    match kind {
        "session" => {
            ensure_keys(object, &["kind", "sessionId"], "session target")?;
            let session_id = non_empty_string(object, "sessionId", "session target")?;
            Ok(ScheduleStoredTarget::Session { session_id })
        }
        "new_once" => {
            ensure_keys_subset(object, &["kind", "sessionId", "create"], "new_once target")?;
            let session_id = match object.get("sessionId") {
                None | Some(Value::Null) => default_reserved_session_id(task_id),
                Some(Value::String(value)) if !value.trim().is_empty() => value.clone(),
                Some(_) => {
                    return Err(AutomationError::validation(
                        "new_once sessionId must be a non-empty string",
                    ))
                }
            };
            let create = parse_create_spec(object.get("create"))?;
            Ok(ScheduleStoredTarget::NewOnce { session_id, create })
        }
        "new" => {
            ensure_keys(object, &["kind", "create"], "new target")?;
            let create = parse_create_spec(Some(
                object
                    .get("create")
                    .ok_or_else(|| AutomationError::validation("new target requires create"))?,
            ))?;
            Ok(ScheduleStoredTarget::New { create })
        }
        other => Err(AutomationError::validation(format!(
            "invalid deliverable target kind `{other}`"
        ))),
    }
}

fn parse_create_spec(value: Option<&Value>) -> Result<ScheduleCreateSpec, AutomationError> {
    let Some(value) = value else {
        return Ok(ScheduleCreateSpec {
            destination: ScheduleDestination::Default,
            agent_preset: None,
        });
    };
    if value.is_null() {
        return Ok(ScheduleCreateSpec {
            destination: ScheduleDestination::Default,
            agent_preset: None,
        });
    }
    let object = value
        .as_object()
        .ok_or_else(|| AutomationError::validation("target create must be an object"))?;
    let agent_preset = match object.get("agentPreset") {
        None | Some(Value::Null) => None,
        Some(Value::String(preset)) if !preset.trim().is_empty() => Some(preset.clone()),
        Some(_) => {
            return Err(AutomationError::validation(
                "agentPreset must be a non-empty string",
            ))
        }
    };
    if let Some(destination) = object.get("destination") {
        ensure_keys_subset(object, &["destination", "agentPreset"], "target create")?;
        let destination_object = destination
            .as_object()
            .ok_or_else(|| AutomationError::validation("destination must be an object"))?;
        let kind = destination_object
            .get("kind")
            .and_then(Value::as_str)
            .ok_or_else(|| AutomationError::validation("destination requires kind"))?;
        let destination = match kind {
            "workspace" => {
                ensure_keys(destination_object, &["kind", "workspaceId"], "workspace destination")?;
                ScheduleDestination::Workspace {
                    workspace_id: non_empty_string(
                        destination_object,
                        "workspaceId",
                        "workspace destination",
                    )?,
                }
            }
            "directory" => {
                ensure_keys(destination_object, &["kind", "cwd"], "directory destination")?;
                ScheduleDestination::Directory {
                    cwd: non_empty_string(destination_object, "cwd", "directory destination")?,
                }
            }
            "default" => {
                ensure_keys(destination_object, &["kind"], "default destination")?;
                ScheduleDestination::Default
            }
            other => {
                return Err(AutomationError::validation(format!(
                    "invalid destination kind `{other}`"
                )))
            }
        };
        return Ok(ScheduleCreateSpec {
            destination,
            agent_preset,
        });
    }
    // Version 1 and 2 stored `create.cwd` without a destination; it maps to the
    // directory destination until workspace adoption resolves it.
    ensure_keys_subset(object, &["cwd", "agentPreset"], "legacy target create")?;
    let destination = match object.get("cwd") {
        None | Some(Value::Null) => ScheduleDestination::Default,
        Some(Value::String(cwd)) if !cwd.trim().is_empty() => {
            ScheduleDestination::Directory { cwd: cwd.clone() }
        }
        Some(_) => {
            return Err(AutomationError::validation(
                "legacy create.cwd must be a non-empty string",
            ))
        }
    };
    Ok(ScheduleCreateSpec {
        destination,
        agent_preset,
    })
}

fn parse_receipt(
    value: &Value,
    target: &ScheduleStoredTarget,
    has_receipt_target: bool,
) -> Result<ScheduleDeliveryReceipt, AutomationError> {
    let object = value
        .as_object()
        .ok_or_else(|| AutomationError::validation("delivery receipt must be an object"))?;
    ensure_keys_subset(
        object,
        &["scheduledAt", "deliveredAt", "messageId", "targetSessionId"],
        "delivery receipt",
    )?;
    let scheduled_at = non_empty_string(object, "scheduledAt", "delivery receipt")?;
    let delivered_at = non_empty_string(object, "deliveredAt", "delivery receipt")?;
    parse_instant(&scheduled_at)?;
    parse_instant(&delivered_at)?;
    let message_id = non_empty_string(object, "messageId", "delivery receipt")?;
    let target_session_id = resolve_receipt_target(object.get("targetSessionId"), target, has_receipt_target)?;
    Ok(ScheduleDeliveryReceipt {
        scheduled_at,
        delivered_at,
        message_id,
        target_session_id: Some(target_session_id),
    })
}

fn parse_delivery_history(
    value: &Value,
    target: &ScheduleStoredTarget,
    has_receipt_target: bool,
) -> Result<ScheduleDeliveryHistory, AutomationError> {
    let object = value
        .as_object()
        .ok_or_else(|| AutomationError::validation("deliveryHistory must be an object"))?;
    ensure_keys_subset(
        object,
        &["records", "earlierRecordsUnavailable", "earlierRecordsPruned"],
        "deliveryHistory",
    )?;
    let records_value = object
        .get("records")
        .and_then(Value::as_array)
        .ok_or_else(|| AutomationError::validation("deliveryHistory.records must be an array"))?;
    let mut records = Vec::with_capacity(records_value.len());
    for item in records_value {
        let item_object = item
            .as_object()
            .ok_or_else(|| AutomationError::validation("delivery record must be an object"))?;
        ensure_keys_subset(
            item_object,
            &[
                "scheduledAt",
                "deliveredAt",
                "messageId",
                "targetSessionId",
                "prompt",
            ],
            "delivery record",
        )?;
        let scheduled_at = non_empty_string(item_object, "scheduledAt", "delivery record")?;
        let delivered_at = non_empty_string(item_object, "deliveredAt", "delivery record")?;
        parse_instant(&scheduled_at)?;
        parse_instant(&delivered_at)?;
        let message_id = non_empty_string(item_object, "messageId", "delivery record")?;
        let target_session_id = resolve_receipt_target(
            item_object.get("targetSessionId"),
            target,
            has_receipt_target,
        )?;
        let prompt = match item_object.get("prompt") {
            None | Some(Value::Null) => None,
            Some(Value::String(prompt)) => Some(prompt.clone()),
            Some(_) => {
                return Err(AutomationError::validation("delivery record prompt must be a string"))
            }
        };
        records.push(ScheduleDeliveryRecord {
            scheduled_at,
            delivered_at,
            message_id,
            target_session_id: Some(target_session_id),
            prompt,
        });
    }
    let earlier_records_unavailable = object
        .get("earlierRecordsUnavailable")
        .and_then(Value::as_bool)
        .ok_or_else(|| AutomationError::validation("deliveryHistory.earlierRecordsUnavailable is required"))?;
    let earlier_records_pruned = object
        .get("earlierRecordsPruned")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    Ok(ScheduleDeliveryHistory {
        records,
        earlier_records_unavailable,
        earlier_records_pruned,
    })
}

fn build_legacy_history(
    last_delivery: &Option<ScheduleDeliveryReceipt>,
    target: &ScheduleStoredTarget,
    has_receipt_target: bool,
) -> Result<ScheduleDeliveryHistory, AutomationError> {
    let _ = target;
    let _ = has_receipt_target;
    let records = last_delivery
        .as_ref()
        .map(|receipt| {
            vec![ScheduleDeliveryRecord {
                scheduled_at: receipt.scheduled_at.clone(),
                delivered_at: receipt.delivered_at.clone(),
                message_id: receipt.message_id.clone(),
                target_session_id: receipt.target_session_id.clone(),
                prompt: None,
            }]
        })
        .unwrap_or_default();
    Ok(ScheduleDeliveryHistory {
        records,
        earlier_records_unavailable: true,
        earlier_records_pruned: false,
    })
}

fn resolve_receipt_target(
    explicit: Option<&Value>,
    target: &ScheduleStoredTarget,
    has_receipt_target: bool,
) -> Result<String, AutomationError> {
    match explicit {
        Some(Value::String(value)) if !value.trim().is_empty() => Ok(value.clone()),
        Some(Value::Null) | None => match target {
            ScheduleStoredTarget::Session { session_id }
            | ScheduleStoredTarget::NewOnce { session_id, .. } => Ok(session_id.clone()),
            ScheduleStoredTarget::New { .. } => Err(AutomationError::validation(
                "a saved delivery without an existing destination must name its targetSessionId",
            )),
        },
        Some(_) => {
            let _ = has_receipt_target;
            Err(AutomationError::validation(
                "targetSessionId must be a non-empty string",
            ))
        }
    }
}

fn ensure_keys(
    object: &Map<String, Value>,
    expected: &[&str],
    label: &str,
) -> Result<(), AutomationError> {
    ensure_keys_subset(object, expected, label)?;
    for key in expected {
        if !object.contains_key(*key) {
            return Err(AutomationError::validation(format!(
                "{label} is missing field `{key}`"
            )));
        }
    }
    Ok(())
}

fn ensure_keys_subset(
    object: &Map<String, Value>,
    allowed: &[&str],
    label: &str,
) -> Result<(), AutomationError> {
    for key in object.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(AutomationError::validation(format!(
                "{label} has unexpected field `{key}`"
            )));
        }
    }
    Ok(())
}

fn non_empty_string(
    object: &Map<String, Value>,
    key: &str,
    label: &str,
) -> Result<String, AutomationError> {
    match object.get(key) {
        Some(Value::String(value)) if !value.trim().is_empty() => Ok(value.clone()),
        _ => Err(AutomationError::validation(format!(
            "{label} requires non-empty string `{key}`"
        ))),
    }
}

fn destination_workspace_id(target: &ScheduleStoredTarget) -> Option<&str> {
    match target {
        ScheduleStoredTarget::NewOnce { create, .. } | ScheduleStoredTarget::New { create } => {
            match &create.destination {
                ScheduleDestination::Workspace { workspace_id } => Some(workspace_id.as_str()),
                _ => None,
            }
        }
        ScheduleStoredTarget::Session { .. } => None,
    }
}

fn destination_agent_preset(target: &ScheduleStoredTarget) -> Option<&str> {
    match target {
        ScheduleStoredTarget::NewOnce { create, .. } | ScheduleStoredTarget::New { create } => {
            create.agent_preset.as_deref()
        }
        ScheduleStoredTarget::Session { .. } => None,
    }
}

/// Decoded client schedule storage unit: version accepted plus normalized tasks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientScheduleUnit {
    pub source_version: u32,
    pub tasks: Vec<ScheduleTask>,
}

/// Decode `<DSH_HOME>/storages/schedule.json` content or the SQLite unit
/// collection. Accepts declared versions 1, 2, and 3.
pub fn decode_client_schedule_unit(value: &Value) -> Result<ClientScheduleUnit, AutomationError> {
    let object = value
        .as_object()
        .ok_or_else(|| AutomationError::validation("schedule unit must be an object"))?;
    let unit = object
        .get("unit")
        .and_then(Value::as_object)
        .ok_or_else(|| AutomationError::validation("schedule unit requires unit envelope"))?;
    let name = unit
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| AutomationError::validation("schedule unit requires name"))?;
    if name != CLIENT_SCHEDULE_DOMAIN_NAME {
        return Err(AutomationError::validation("schedule unit name must be `schedule`"));
    }
    let version = unit
        .get("version")
        .and_then(Value::as_u64)
        .and_then(|value| u32::try_from(value).ok())
        .ok_or_else(|| AutomationError::validation("schedule unit requires an integer version"))?;
    if version != CLIENT_SCHEDULE_DOMAIN_VERSION
        && !CLIENT_SCHEDULE_COMPATIBLE_VERSIONS.contains(&version)
    {
        return Err(AutomationError::validation(format!(
            "unsupported schedule unit version {version}"
        )));
    }
    if let Some(global) = object.get("global") {
        if !global.is_null() {
            return Err(AutomationError::validation("schedule unit declares no global value"));
        }
    }
    let tables = object
        .get("tables")
        .and_then(Value::as_object)
        .ok_or_else(|| AutomationError::validation("schedule unit requires tables"))?;
    let tasks_table = tables
        .get("tasks")
        .and_then(Value::as_object)
        .ok_or_else(|| AutomationError::validation("schedule unit requires tables.tasks"))?;
    let mut tasks = Vec::with_capacity(tasks_table.len());
    for (key, row) in tasks_table {
        let task = decode_schedule_task(row)?;
        if task.task_id() != key {
            return Err(AutomationError::validation(format!(
                "schedule task key `{key}` does not match record.id `{}`",
                task.task_id()
            )));
        }
        tasks.push(task);
    }
    Ok(ClientScheduleUnit {
        source_version: version,
        tasks,
    })
}

/// Encode normalized tasks as the current client storage v3 unit envelope.
pub fn encode_client_schedule_unit(tasks: &[ScheduleTask]) -> Result<Value, AutomationError> {
    let mut table = Map::new();
    for task in tasks {
        task.validate()?;
        table.insert(task.task_id().to_string(), task.to_stored_value()?);
    }
    Ok(serde_json::json!({
        "unit": { "name": CLIENT_SCHEDULE_DOMAIN_NAME, "version": CLIENT_SCHEDULE_DOMAIN_VERSION },
        "global": null,
        "tables": { "tasks": Value::Object(table) }
    }))
}

/// Decode one client SQLite `u_schedule_tasks` row (`key` + JSON `value` text).
pub fn decode_client_sqlite_task_row(
    key: &str,
    value_json: &str,
) -> Result<ScheduleTask, AutomationError> {
    let value: Value = serde_json::from_str(value_json)
        .map_err(|error| AutomationError::validation(format!("invalid schedule task JSON: {error}")))?;
    let task = decode_schedule_task(&value)?;
    if task.task_id() != key {
        return Err(AutomationError::validation(format!(
            "u_schedule_tasks key `{key}` does not match record.id `{}`",
            task.task_id()
        )));
    }
    Ok(task)
}

/// Encode a task as the opaque JSON text stored in `u_schedule_tasks.value`.
pub fn encode_client_sqlite_task_value(task: &ScheduleTask) -> Result<String, AutomationError> {
    task.to_stored_value()?;
    Ok(serde_json::to_string(&task.to_stored_value()?).map_err(json_error)?)
}

/// Map task ids to SQLite rows (`key`, `value`) for client-compatible import
/// or export tooling without coupling to a SQLite driver.
pub fn client_sqlite_rows(
    tasks: &[ScheduleTask],
) -> Result<BTreeMap<String, String>, AutomationError> {
    let mut rows = BTreeMap::new();
    for task in tasks {
        rows.insert(
            task.task_id().to_string(),
            encode_client_sqlite_task_value(task)?,
        );
    }
    Ok(rows)
}

/// Format an RFC 3339 timestamp from unix milliseconds in canonical form.
pub fn canonical_instant_from_millis(millis: i64) -> Result<String, AutomationError> {
    let instant = DateTime::from_timestamp_millis(millis)
        .ok_or_else(|| AutomationError::validation("timestamp milliseconds out of range"))?;
    Ok(crate::schedule::format_instant(instant))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample_cron_task() -> Value {
        json!({
            "record": {
                "id": "deploy-check", "kind": "cron", "title": "Deploy check",
                "prompt": "Check the deployment.", "expression": "0 9 * * 1-5",
                "timeZone": "Asia/Shanghai", "scheduledAt": "2099-01-01T01:00:00.000Z"
            },
            "target": { "kind": "session", "sessionId": "existing-session" },
            "status": "active", "involvedSessionIds": ["existing-session"],
            "createdAt": "2026-10-21T00:00:00.000Z",
            "updatedAt": "2026-10-21T00:00:00.000Z",
            "deliveryHistory": {
                "records": [], "earlierRecordsUnavailable": false, "earlierRecordsPruned": false
            }
        })
    }

    #[test]
    fn decodes_and_reencodes_client_v3_stored_task() {
        let task = decode_schedule_task(&sample_cron_task()).expect("task");
        assert_eq!(task.task_id(), "deploy-check");
        assert_eq!(task.status, ScheduleStatus::Active);
        let encoded = task.to_stored_value().expect("stored");
        assert_eq!(encoded["record"]["expression"], "0 9 * * 1-5");
        assert_eq!(encoded["deliveryHistory"]["earlierRecordsUnavailable"], false);
        assert_eq!(decoded_again(&encoded).task_id(), "deploy-check");
    }

    fn decoded_again(value: &Value) -> ScheduleTask {
        decode_schedule_task(value).expect("decoded again")
    }

    #[test]
    fn decodes_client_v1_legacy_session_binding_and_inactive_status() {
        let legacy = json!({
            "record": {
                "id": "legacy", "kind": "at", "title": "Legacy", "prompt": "Check",
                "scheduledAt": "2099-01-01T00:00:00.000Z"
            },
            "sessionId": "old-session",
            "status": "inactive",
            "lastDelivery": {
                "scheduledAt": "2099-01-01T00:00:00.000Z",
                "deliveredAt": "2099-01-01T00:00:01.000Z",
                "messageId": "msg-1"
            }
        });
        let task = decode_schedule_task(&legacy).expect("legacy task");
        assert_eq!(task.status, ScheduleStatus::Ended);
        assert_eq!(
            task.target,
            ScheduleStoredTarget::Session {
                session_id: "old-session".to_string()
            }
        );
        assert_eq!(task.delivery_history.records.len(), 1);
        assert!(task.delivery_history.earlier_records_unavailable);
        assert_eq!(
            task.delivery_history.records[0].target_session_id.as_deref(),
            Some("old-session")
        );
    }

    #[test]
    fn missing_target_reserves_deterministic_new_once_session() {
        let value = json!({
            "record": {
                "id": "reserved", "kind": "every", "title": "Reserved", "prompt": "Work",
                "everySeconds": 60, "scheduledAt": "2099-01-01T00:00:00.000Z"
            }
        });
        let first = decode_schedule_task(&value).expect("task");
        let second = decode_schedule_task(&value).expect("task");
        assert_eq!(first.target, second.target);
        match &first.target {
            ScheduleStoredTarget::NewOnce { session_id, .. } => {
                assert!(session_id.starts_with("session-schedule-"));
                assert_eq!(first.involved_session_ids, vec![session_id.clone()]);
            }
            other => panic!("unexpected target: {other:?}"),
        }
    }

    #[test]
    fn rejects_last_delivery_history_disagreement_and_duplicate_receipts() {
        let mut value = sample_cron_task();
        value["lastDelivery"] = json!({
            "scheduledAt": "2099-01-01T01:00:00.000Z",
            "deliveredAt": "2099-01-01T01:00:01.000Z",
            "messageId": "msg-1",
            "targetSessionId": "existing-session"
        });
        assert!(decode_schedule_task(&value).is_err());
        value["deliveryHistory"]["records"] = json!([{
            "scheduledAt": "2099-01-01T01:00:00.000Z",
            "deliveredAt": "2099-01-01T01:00:01.000Z",
            "messageId": "msg-1",
            "targetSessionId": "existing-session"
        }]);
        assert!(decode_schedule_task(&value).is_ok());
    }

    #[test]
    fn decodes_client_unit_and_sqlite_rows_with_key_check() {
        let task = sample_cron_task();
        let unit = json!({
            "unit": { "name": "schedule", "version": 2 },
            "global": null,
            "tables": { "tasks": { "deploy-check": task } }
        });
        let decoded = decode_client_schedule_unit(&unit).expect("unit");
        assert_eq!(decoded.source_version, 2);
        assert_eq!(decoded.tasks.len(), 1);
        let encoded = encode_client_schedule_unit(&decoded.tasks).expect("encoded");
        assert_eq!(encoded["unit"]["version"], 3);
        let row = encode_client_sqlite_task_value(&decoded.tasks[0]).expect("row");
        assert_eq!(
            decode_client_sqlite_task_row("deploy-check", &row)
                .expect("row")
                .task_id(),
            "deploy-check"
        );
        assert!(decode_client_sqlite_task_row("other", &row).is_err());
    }

    #[test]
    fn rejects_unsupported_unit_version_and_extra_task_fields() {
        let unit = json!({
            "unit": { "name": "schedule", "version": 4 },
            "global": null,
            "tables": { "tasks": {} }
        });
        assert!(decode_client_schedule_unit(&unit).is_err());
        let mut task = sample_cron_task();
        task["unexpected"] = json!(true);
        assert!(decode_schedule_task(&task).is_err());
    }
}
