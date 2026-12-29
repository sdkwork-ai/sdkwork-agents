//! Client-compatible automation schedule values, validation, and occurrence
//! evaluation for the seven authoritative timing kinds:
//! `after`, `at`, `every`, `daily`, `weekly`, `cron`, and `rrule`.

pub mod calendar;
pub mod cron5;
pub mod rrule;

use std::fmt::{Display, Formatter};
use std::str::FromStr;

use chrono::{DateTime, Datelike, Duration, NaiveDate, Timelike, Utc};
use chrono_tz::Tz;
use serde::de::{self, Deserializer, MapAccess, Visitor};
use serde::ser::{SerializeMap, Serializer};
use serde::{Deserialize, Serialize};

use crate::error::AutomationError;

use self::calendar::{
    add_seconds_bounded, next_calendar_occurrence, normalize_local_time, parse_normalized_local_time,
    parse_timezone, previous_calendar_occurrence, resolve_local_at_input,
};
use self::cron5::Cron5;
use self::rrule::RRule;

pub const MAX_TITLE_CHARACTERS: usize = 120;
pub const MAX_PROMPT_BYTES: usize = 262_144;
pub const MIN_EVERY_SECONDS: u64 = 60;
pub const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimingKind {
    After,
    At,
    Every,
    Daily,
    Weekly,
    Cron,
    Rrule,
}

impl TimingKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::After => "after",
            Self::At => "at",
            Self::Every => "every",
            Self::Daily => "daily",
            Self::Weekly => "weekly",
            Self::Cron => "cron",
            Self::Rrule => "rrule",
        }
    }

    pub fn as_db_code(self) -> i16 {
        match self {
            Self::After => 0,
            Self::At => 1,
            Self::Every => 2,
            Self::Daily => 3,
            Self::Weekly => 4,
            Self::Cron => 5,
            Self::Rrule => 6,
        }
    }

    pub fn from_db_code(value: i16) -> Option<Self> {
        match value {
            0 => Some(Self::After),
            1 => Some(Self::At),
            2 => Some(Self::Every),
            3 => Some(Self::Daily),
            4 => Some(Self::Weekly),
            5 => Some(Self::Cron),
            6 => Some(Self::Rrule),
            _ => None,
        }
    }
}

impl Display for TimingKind {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// One authoritative stored timing record in the client schedule format.
///
/// Stored field names are camelCase (`scheduledAt`, `afterSeconds`,
/// `everySeconds`, `timeZone`). The decoder rejects missing or extra fields for
/// the selected kind, matching the client storage decoder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleRecord {
    After {
        id: String,
        title: String,
        prompt: String,
        after_seconds: u64,
        scheduled_at: String,
    },
    At {
        id: String,
        title: String,
        prompt: String,
        scheduled_at: String,
    },
    Every {
        id: String,
        title: String,
        prompt: String,
        every_seconds: u64,
        scheduled_at: String,
    },
    Daily {
        id: String,
        title: String,
        prompt: String,
        time: String,
        time_zone: String,
        scheduled_at: String,
    },
    Weekly {
        id: String,
        title: String,
        prompt: String,
        time: String,
        time_zone: String,
        weekdays: Vec<u8>,
        scheduled_at: String,
    },
    Cron {
        id: String,
        title: String,
        prompt: String,
        expression: String,
        time_zone: String,
        scheduled_at: String,
    },
    Rrule {
        id: String,
        title: String,
        prompt: String,
        rrule: String,
        scheduled_at: String,
    },
}

impl ScheduleRecord {
    pub fn id(&self) -> &str {
        match self {
            Self::After { id, .. }
            | Self::At { id, .. }
            | Self::Every { id, .. }
            | Self::Daily { id, .. }
            | Self::Weekly { id, .. }
            | Self::Cron { id, .. }
            | Self::Rrule { id, .. } => id,
        }
    }

    pub fn kind(&self) -> TimingKind {
        match self {
            Self::After { .. } => TimingKind::After,
            Self::At { .. } => TimingKind::At,
            Self::Every { .. } => TimingKind::Every,
            Self::Daily { .. } => TimingKind::Daily,
            Self::Weekly { .. } => TimingKind::Weekly,
            Self::Cron { .. } => TimingKind::Cron,
            Self::Rrule { .. } => TimingKind::Rrule,
        }
    }

    pub fn title(&self) -> &str {
        match self {
            Self::After { title, .. }
            | Self::At { title, .. }
            | Self::Every { title, .. }
            | Self::Daily { title, .. }
            | Self::Weekly { title, .. }
            | Self::Cron { title, .. }
            | Self::Rrule { title, .. } => title,
        }
    }

    pub fn prompt(&self) -> &str {
        match self {
            Self::After { prompt, .. }
            | Self::At { prompt, .. }
            | Self::Every { prompt, .. }
            | Self::Daily { prompt, .. }
            | Self::Weekly { prompt, .. }
            | Self::Cron { prompt, .. }
            | Self::Rrule { prompt, .. } => prompt,
        }
    }

    pub fn scheduled_at(&self) -> &str {
        match self {
            Self::After { scheduled_at, .. }
            | Self::At { scheduled_at, .. }
            | Self::Every { scheduled_at, .. }
            | Self::Daily { scheduled_at, .. }
            | Self::Weekly { scheduled_at, .. }
            | Self::Cron { scheduled_at, .. }
            | Self::Rrule { scheduled_at, .. } => scheduled_at,
        }
    }

    pub fn with_scheduled_at(&self, scheduled_at: String) -> Self {
        let mut cloned = self.clone();
        match &mut cloned {
            Self::After { scheduled_at: value, .. }
            | Self::At { scheduled_at: value, .. }
            | Self::Every { scheduled_at: value, .. }
            | Self::Daily { scheduled_at: value, .. }
            | Self::Weekly { scheduled_at: value, .. }
            | Self::Cron { scheduled_at: value, .. }
            | Self::Rrule { scheduled_at: value, .. } => *value = scheduled_at,
        }
        cloned
    }

    pub fn with_title_prompt(
        &self,
        title: String,
        prompt: String,
    ) -> Result<Self, AutomationError> {
        validate_title(&title)?;
        validate_prompt(&prompt)?;
        let mut cloned = self.clone();
        match &mut cloned {
            Self::After { title: t, prompt: p, .. }
            | Self::At { title: t, prompt: p, .. }
            | Self::Every { title: t, prompt: p, .. }
            | Self::Daily { title: t, prompt: p, .. }
            | Self::Weekly { title: t, prompt: p, .. }
            | Self::Cron { title: t, prompt: p, .. }
            | Self::Rrule { title: t, prompt: p, .. } => {
                *t = title;
                *p = prompt;
            }
        }
        Ok(cloned)
    }

    pub fn validate(&self) -> Result<(), AutomationError> {
        validate_title(self.title())?;
        validate_prompt(self.prompt())?;
        if self.id().trim().is_empty() || self.id().len() > 128 || self.id().trim() != self.id() {
            return Err(AutomationError::validation(
                "task id must be a non-empty trimmed string of at most 128 bytes",
            ));
        }
        parse_instant(self.scheduled_at())?;
        match self {
            Self::After { after_seconds, .. } => validate_after_seconds(*after_seconds),
            Self::At { .. } => Ok(()),
            Self::Every { every_seconds, .. } => validate_every_seconds(*every_seconds),
            Self::Daily { time, time_zone, .. } => {
                parse_normalized_local_time(time).map_err(AutomationError::validation)?;
                parse_timezone(time_zone).map_err(AutomationError::validation)?;
                Ok(())
            }
            Self::Weekly {
                time,
                time_zone,
                weekdays,
                ..
            } => {
                parse_normalized_local_time(time).map_err(AutomationError::validation)?;
                parse_timezone(time_zone).map_err(AutomationError::validation)?;
                validate_weekdays(weekdays)
            }
            Self::Cron {
                expression,
                time_zone,
                ..
            } => {
                Cron5::parse(expression)?;
                parse_timezone(time_zone).map_err(AutomationError::validation)?;
                Ok(())
            }
            Self::Rrule { rrule, .. } => {
                RRule::parse(rrule).map_err(AutomationError::validation)?;
                Ok(())
            }
        }
    }

    /// Next occurrence strictly after `after` in UTC.
    pub fn next_after(&self, after: DateTime<Utc>) -> Result<Option<DateTime<Utc>>, AutomationError> {
        self.validate()?;
        let scheduled_at = parse_instant(self.scheduled_at())?;
        match self {
            Self::After { .. } | Self::At { .. } => Ok((scheduled_at > after).then_some(scheduled_at)),
            Self::Every { every_seconds, .. } => {
                if scheduled_at > after {
                    return Ok(Some(scheduled_at));
                }
                let interval_ms = i64::try_from(*every_seconds)
                    .ok()
                    .and_then(|seconds| seconds.checked_mul(1000))
                    .ok_or_else(|| AutomationError::validation("everySeconds is out of range"))?;
                let delta_ms = (after - scheduled_at).num_milliseconds();
                let steps = delta_ms / interval_ms + 1;
                let next_ms = steps
                    .checked_mul(interval_ms)
                    .ok_or_else(|| AutomationError::validation("every recurrence overflow"))?;
                let candidate = scheduled_at
                    .checked_add_signed(Duration::milliseconds(next_ms))
                    .ok_or_else(|| AutomationError::validation("every recurrence is out of range"))?;
                if candidate.year() > 9999 {
                    return Ok(None);
                }
                Ok(Some(candidate))
            }
            Self::Daily {
                time, time_zone, ..
            } => {
                let time = parse_normalized_local_time(time).map_err(AutomationError::validation)?;
                let zone = Tz::from_str(time_zone).map_err(|_| AutomationError::validation("timeZone is invalid"))?;
                Ok(next_calendar_occurrence(time, zone, None, after))
            }
            Self::Weekly {
                time,
                time_zone,
                weekdays,
                ..
            } => {
                let time = parse_normalized_local_time(time).map_err(AutomationError::validation)?;
                let zone = Tz::from_str(time_zone).map_err(|_| AutomationError::validation("timeZone is invalid"))?;
                Ok(next_calendar_occurrence(time, zone, Some(weekdays), after))
            }
            Self::Cron {
                expression,
                time_zone,
                ..
            } => {
                let cron = Cron5::parse(expression)?;
                let zone = Tz::from_str(time_zone).map_err(|_| AutomationError::validation("timeZone is invalid"))?;
                Ok(cron.next_after(after, zone))
            }
            Self::Rrule { rrule, .. } => {
                let rule = RRule::parse(rrule).map_err(AutomationError::validation)?;
                Ok(rule.next_after(after))
            }
        }
    }

    /// Latest occurrence at or before `now`, constrained to occurrences at or
    /// after the committed `scheduledAt` occurrence, or None when the committed
    /// occurrence is still in the future.
    pub fn latest_due_at_or_before(
        &self,
        now: DateTime<Utc>,
    ) -> Result<Option<DateTime<Utc>>, AutomationError> {
        self.validate()?;
        let scheduled_at = parse_instant(self.scheduled_at())?;
        if scheduled_at > now {
            return Ok(None);
        }
        match self {
            Self::After { .. } | Self::At { .. } => Ok(Some(scheduled_at)),
            Self::Every { every_seconds, .. } => {
                let interval_ms = i64::try_from(*every_seconds)
                    .ok()
                    .and_then(|seconds| seconds.checked_mul(1000))
                    .ok_or_else(|| AutomationError::validation("everySeconds is out of range"))?;
                let delta_ms = (now - scheduled_at).num_milliseconds().max(0);
                let steps = delta_ms / interval_ms;
                let candidate = scheduled_at
                    .checked_add_signed(Duration::milliseconds(steps * interval_ms))
                    .ok_or_else(|| AutomationError::validation("every occurrence is out of range"))?;
                Ok(Some(candidate.max(scheduled_at)))
            }
            Self::Daily {
                time, time_zone, ..
            } => {
                let time = parse_normalized_local_time(time).map_err(AutomationError::validation)?;
                let zone = Tz::from_str(time_zone).map_err(|_| AutomationError::validation("timeZone is invalid"))?;
                Ok(previous_calendar_occurrence(time, zone, None, now)
                    .map(|candidate| candidate.max(scheduled_at))
                    .filter(|candidate| *candidate >= scheduled_at))
            }
            Self::Weekly {
                time,
                time_zone,
                weekdays,
                ..
            } => {
                let time = parse_normalized_local_time(time).map_err(AutomationError::validation)?;
                let zone = Tz::from_str(time_zone).map_err(|_| AutomationError::validation("timeZone is invalid"))?;
                Ok(previous_calendar_occurrence(time, zone, Some(weekdays), now)
                    .map(|candidate| candidate.max(scheduled_at))
                    .filter(|candidate| *candidate >= scheduled_at))
            }
            Self::Cron {
                expression,
                time_zone,
                ..
            } => {
                let cron = Cron5::parse(expression)?;
                let zone = Tz::from_str(time_zone).map_err(|_| AutomationError::validation("timeZone is invalid"))?;
                Ok(cron
                    .previous_at_or_before(now, zone)
                    .filter(|candidate| *candidate >= scheduled_at))
            }
            Self::Rrule { rrule, .. } => {
                let rule = RRule::parse(rrule).map_err(AutomationError::validation)?;
                Ok(rule
                    .previous_at_or_before(now)
                    .filter(|candidate| *candidate >= scheduled_at))
            }
        }
    }
}

impl Serialize for ScheduleRecord {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("id", self.id())?;
        map.serialize_entry("kind", self.kind().as_str())?;
        map.serialize_entry("title", self.title())?;
        map.serialize_entry("prompt", self.prompt())?;
        match self {
            Self::After {
                after_seconds,
                scheduled_at,
                ..
            } => {
                map.serialize_entry("afterSeconds", after_seconds)?;
                map.serialize_entry("scheduledAt", scheduled_at)?;
            }
            Self::At { scheduled_at, .. } => {
                map.serialize_entry("scheduledAt", scheduled_at)?;
            }
            Self::Every {
                every_seconds,
                scheduled_at,
                ..
            } => {
                map.serialize_entry("everySeconds", every_seconds)?;
                map.serialize_entry("scheduledAt", scheduled_at)?;
            }
            Self::Daily {
                time,
                time_zone,
                scheduled_at,
                ..
            } => {
                map.serialize_entry("time", time)?;
                map.serialize_entry("timeZone", time_zone)?;
                map.serialize_entry("scheduledAt", scheduled_at)?;
            }
            Self::Weekly {
                time,
                time_zone,
                weekdays,
                scheduled_at,
                ..
            } => {
                map.serialize_entry("time", time)?;
                map.serialize_entry("timeZone", time_zone)?;
                map.serialize_entry("weekdays", weekdays)?;
                map.serialize_entry("scheduledAt", scheduled_at)?;
            }
            Self::Cron {
                expression,
                time_zone,
                scheduled_at,
                ..
            } => {
                map.serialize_entry("expression", expression)?;
                map.serialize_entry("timeZone", time_zone)?;
                map.serialize_entry("scheduledAt", scheduled_at)?;
            }
            Self::Rrule {
                rrule, scheduled_at, ..
            } => {
                map.serialize_entry("rrule", rrule)?;
                map.serialize_entry("scheduledAt", scheduled_at)?;
            }
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for ScheduleRecord {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RecordVisitor;
        impl<'de> Visitor<'de> for RecordVisitor {
            type Value = ScheduleRecord;

            fn expecting(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("an Automation schedule record object")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>,
            {
                let mut entries: serde_json::Map<String, serde_json::Value> =
                    serde_json::Map::new();
                while let Some(key) = map.next_key::<String>()? {
                    if entries.contains_key(&key) {
                        return Err(de::Error::custom(format!("duplicate field `{key}`")));
                    }
                    entries.insert(key, map.next_value()?);
                }
                let value = serde_json::Value::Object(entries);
                parse_record_value(&value).map_err(de::Error::custom)
            }
        }
        deserializer.deserialize_map(RecordVisitor)
    }
}

fn parse_record_value(value: &serde_json::Value) -> Result<ScheduleRecord, String> {
    let object = value
        .as_object()
        .ok_or_else(|| "schedule record must be a JSON object".to_string())?;
    let kind = string_field(object, "kind")?;
    let common = ["id", "kind", "title", "prompt", "scheduledAt"];
    let extra: &[&str] = match kind.as_str() {
        "after" => &["afterSeconds"],
        "at" => &[],
        "every" => &["everySeconds"],
        "daily" => &["time", "timeZone"],
        "weekly" => &["time", "timeZone", "weekdays"],
        "cron" => &["expression", "timeZone"],
        "rrule" => &["rrule"],
        other => return Err(format!("unknown schedule record kind: {other}")),
    };
    let allowed: Vec<&str> = common.iter().copied().chain(extra.iter().copied()).collect();
    for key in object.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(format!("unexpected field `{key}` for kind `{kind}`"));
        }
    }
    for key in &allowed {
        if !object.contains_key(*key) {
            return Err(format!("missing field `{key}` for kind `{kind}`"));
        }
    }
    let id = string_field(object, "id")?;
    let title = string_field(object, "title")?;
    let prompt = string_field(object, "prompt")?;
    let scheduled_at = string_field(object, "scheduledAt")?;
    let record = match kind.as_str() {
        "after" => ScheduleRecord::After {
            id,
            title,
            prompt,
            after_seconds: u64_field(object, "afterSeconds")?,
            scheduled_at,
        },
        "at" => ScheduleRecord::At {
            id,
            title,
            prompt,
            scheduled_at,
        },
        "every" => ScheduleRecord::Every {
            id,
            title,
            prompt,
            every_seconds: u64_field(object, "everySeconds")?,
            scheduled_at,
        },
        "daily" => ScheduleRecord::Daily {
            id,
            title,
            prompt,
            time: string_field(object, "time")?,
            time_zone: string_field(object, "timeZone")?,
            scheduled_at,
        },
        "weekly" => ScheduleRecord::Weekly {
            id,
            title,
            prompt,
            time: string_field(object, "time")?,
            time_zone: string_field(object, "timeZone")?,
            weekdays: weekdays_field(object, "weekdays")?,
            scheduled_at,
        },
        "cron" => ScheduleRecord::Cron {
            id,
            title,
            prompt,
            expression: string_field(object, "expression")?,
            time_zone: string_field(object, "timeZone")?,
            scheduled_at,
        },
        "rrule" => ScheduleRecord::Rrule {
            id,
            title,
            prompt,
            rrule: string_field(object, "rrule")?,
            scheduled_at,
        },
        _ => unreachable!("kind validated above"),
    };
    record
        .validate()
        .map_err(|error| error.to_string())?;
    Ok(record)
}

fn string_field(object: &serde_json::Map<String, serde_json::Value>, key: &str) -> Result<String, String> {
    object
        .get(key)
        .and_then(serde_json::Value::as_str)
        .map(ToOwned::to_owned)
        .ok_or_else(|| format!("field `{key}` must be a string"))
}

fn u64_field(object: &serde_json::Map<String, serde_json::Value>, key: &str) -> Result<u64, String> {
    object
        .get(key)
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| format!("field `{key}` must be a non-negative integer"))
}

fn weekdays_field(
    object: &serde_json::Map<String, serde_json::Value>,
    key: &str,
) -> Result<Vec<u8>, String> {
    let values = object
        .get(key)
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| format!("field `{key}` must be an array"))?;
    let mut weekdays = Vec::with_capacity(values.len());
    for value in values {
        let day = value
            .as_u64()
            .and_then(|day| u8::try_from(day).ok())
            .ok_or_else(|| format!("field `{key}` entries must be integers"))?;
        weekdays.push(day);
    }
    Ok(weekdays)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DailyInput {
    pub time: String,
    pub time_zone: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeeklyInput {
    pub time: String,
    pub time_zone: String,
    pub weekdays: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CronInput {
    pub expression: String,
    pub time_zone: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocalAtInput {
    pub date: String,
    pub time: String,
    pub time_zone: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AtInput {
    Absolute(String),
    Local(LocalAtInput),
}

/// Typed timing selector accepted by the client-compatible management API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum TimingInput {
    After { after_seconds: u64 },
    At { at: AtInput },
    Every { every_seconds: u64 },
    Daily { daily: DailyInput },
    Weekly { weekly: WeeklyInput },
    Cron { cron: CronInput },
    Rrule { rrule: String },
}

impl<'de> Deserialize<'de> for TimingInput {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct InputVisitor;
        impl<'de> Visitor<'de> for InputVisitor {
            type Value = TimingInput;
            fn expecting(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a typed Automation timing selector")
            }
            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>,
            {
                let mut entries: serde_json::Map<String, serde_json::Value> =
                    serde_json::Map::new();
                while let Some(key) = map.next_key::<String>()? {
                    if entries.contains_key(&key) {
                        return Err(de::Error::custom(format!("duplicate field `{key}`")));
                    }
                    entries.insert(key, map.next_value()?);
                }
                parse_timing_input(&serde_json::Value::Object(entries)).map_err(de::Error::custom)
            }
        }
        deserializer.deserialize_map(InputVisitor)
    }
}

fn parse_timing_input(value: &serde_json::Value) -> Result<TimingInput, String> {
    let object = value
        .as_object()
        .ok_or_else(|| "timing must be a JSON object".to_string())?;
    let kind = string_field(object, "kind")?;
    let expected_key = match kind.as_str() {
        "after" => "after_seconds",
        "at" => "at",
        "every" => "every_seconds",
        "daily" => "daily",
        "weekly" => "weekly",
        "cron" => "cron",
        "rrule" => "rrule",
        other => return Err(format!("unknown timing kind: {other}")),
    };
    if object.len() != 2 || !object.contains_key(expected_key) {
        return Err(format!(
            "timing `{kind}` requires exactly `kind` and `{expected_key}`"
        ));
    }
    let payload = &object[expected_key];
    let input = match kind.as_str() {
        "after" => TimingInput::After {
            after_seconds: payload
                .as_u64()
                .ok_or_else(|| "after_seconds must be a non-negative integer".to_string())?,
        },
        "at" => TimingInput::At {
            at: serde_json::from_value(payload.clone())
                .map_err(|error| format!("at selector is invalid: {error}"))?,
        },
        "every" => TimingInput::Every {
            every_seconds: payload
                .as_u64()
                .ok_or_else(|| "every_seconds must be a non-negative integer".to_string())?,
        },
        "daily" => TimingInput::Daily {
            daily: serde_json::from_value(payload.clone())
                .map_err(|error| format!("daily selector is invalid: {error}"))?,
        },
        "weekly" => TimingInput::Weekly {
            weekly: serde_json::from_value(payload.clone())
                .map_err(|error| format!("weekly selector is invalid: {error}"))?,
        },
        "cron" => TimingInput::Cron {
            cron: serde_json::from_value(payload.clone())
                .map_err(|error| format!("cron selector is invalid: {error}"))?,
        },
        "rrule" => TimingInput::Rrule {
            rrule: payload
                .as_str()
                .ok_or_else(|| "rrule must be a string".to_string())?
                .to_string(),
        },
        _ => unreachable!("kind validated above"),
    };
    Ok(input)
}

impl TimingInput {
    /// Resolve the typed selector into a stored record and its first future
    /// occurrence. The client management API and cloud scheduler share this
    /// single implementation.
    pub fn into_record(
        self,
        id: impl Into<String>,
        title: impl Into<String>,
        prompt: impl Into<String>,
        accepted_at: DateTime<Utc>,
    ) -> Result<ScheduleRecord, AutomationError> {
        let id = id.into();
        let title = title.into();
        let prompt = prompt.into();
        validate_title(&title)?;
        validate_prompt(&prompt)?;
        if id.trim().is_empty() || id.len() > 128 || id.trim() != id {
            return Err(AutomationError::validation(
                "task id must be a non-empty trimmed string of at most 128 bytes",
            ));
        }
        let record = match self {
            Self::After { after_seconds } => {
                validate_after_seconds(after_seconds)?;
                let scheduled_at = add_seconds_bounded(accepted_at, after_seconds as i64)
                    .ok_or_else(|| AutomationError::validation("after target is out of range"))?;
                ScheduleRecord::After {
                    id,
                    title,
                    prompt,
                    after_seconds,
                    scheduled_at: format_instant(scheduled_at),
                }
            }
            Self::At { at } => {
                let instant = resolve_at_input(at, accepted_at)?;
                if instant <= accepted_at {
                    return Err(AutomationError::validation("at must be strictly future"));
                }
                ScheduleRecord::At {
                    id,
                    title,
                    prompt,
                    scheduled_at: format_instant(instant),
                }
            }
            Self::Every { every_seconds } => {
                validate_every_seconds(every_seconds)?;
                let scheduled_at = add_seconds_bounded(accepted_at, every_seconds as i64)
                    .ok_or_else(|| AutomationError::validation("every target is out of range"))?;
                ScheduleRecord::Every {
                    id,
                    title,
                    prompt,
                    every_seconds,
                    scheduled_at: format_instant(scheduled_at),
                }
            }
            Self::Daily { daily } => {
                let time = normalize_local_time(&daily.time)
                    .map_err(AutomationError::validation)?;
                let zone = parse_timezone(&daily.time_zone)
                    .map_err(AutomationError::validation)?;
                let time_value =
                    parse_normalized_local_time(&time).map_err(AutomationError::validation)?;
                let scheduled_at = next_calendar_occurrence(time_value, zone, None, accepted_at)
                    .ok_or_else(|| AutomationError::validation("daily schedule has no future occurrence"))?;
                ScheduleRecord::Daily {
                    id,
                    title,
                    prompt,
                    time,
                    time_zone: daily.time_zone.trim().to_string(),
                    scheduled_at: format_instant(scheduled_at),
                }
            }
            Self::Weekly { weekly } => {
                validate_weekdays(&weekly.weekdays)?;
                let time = normalize_local_time(&weekly.time)
                    .map_err(AutomationError::validation)?;
                let zone = parse_timezone(&weekly.time_zone)
                    .map_err(AutomationError::validation)?;
                let time_value =
                    parse_normalized_local_time(&time).map_err(AutomationError::validation)?;
                let scheduled_at = next_calendar_occurrence(
                    time_value,
                    zone,
                    Some(&weekly.weekdays),
                    accepted_at,
                )
                .ok_or_else(|| AutomationError::validation("weekly schedule has no future occurrence"))?;
                ScheduleRecord::Weekly {
                    id,
                    title,
                    prompt,
                    time,
                    time_zone: weekly.time_zone.trim().to_string(),
                    weekdays: weekly.weekdays,
                    scheduled_at: format_instant(scheduled_at),
                }
            }
            Self::Cron { cron } => {
                let parsed = Cron5::parse(&cron.expression)?;
                let zone = parse_timezone(&cron.time_zone)
                    .map_err(AutomationError::validation)?;
                let scheduled_at = parsed
                    .next_after(accepted_at, zone)
                    .ok_or_else(|| AutomationError::validation("cron expression has no future occurrence"))?;
                ScheduleRecord::Cron {
                    id,
                    title,
                    prompt,
                    expression: parsed.expression().to_string(),
                    time_zone: cron.time_zone.trim().to_string(),
                    scheduled_at: format_instant(scheduled_at),
                }
            }
            Self::Rrule { rrule } => {
                let parsed = RRule::parse(&rrule).map_err(AutomationError::validation)?;
                let scheduled_at = parsed
                    .next_after(accepted_at)
                    .ok_or_else(|| AutomationError::validation("rrule has no future occurrence"))?;
                ScheduleRecord::Rrule {
                    id,
                    title,
                    prompt,
                    rrule: parsed.raw,
                    scheduled_at: format_instant(scheduled_at),
                }
            }
        };
        record.validate()?;
        Ok(record)
    }
}

fn resolve_at_input(input: AtInput, accepted_at: DateTime<Utc>) -> Result<DateTime<Utc>, AutomationError> {
    match input {
        AtInput::Absolute(value) => parse_instant(&value),
        AtInput::Local(local) => {
            resolve_local_at_input(&local.date, &local.time, &local.time_zone, accepted_at)
                .map_err(AutomationError::validation)
        }
    }
}

pub fn validate_title(title: &str) -> Result<(), AutomationError> {
    if title.trim().is_empty() || title.trim() != title {
        return Err(AutomationError::validation(
            "title must be non-empty and trimmed",
        ));
    }
    if title.chars().count() > MAX_TITLE_CHARACTERS {
        return Err(AutomationError::validation(
            "title must be at most 120 characters",
        ));
    }
    Ok(())
}

pub fn validate_prompt(prompt: &str) -> Result<(), AutomationError> {
    if prompt.trim().is_empty() || prompt.trim() != prompt {
        return Err(AutomationError::validation(
            "prompt must be non-empty and trimmed",
        ));
    }
    if prompt.len() > MAX_PROMPT_BYTES {
        return Err(AutomationError::validation(
            "prompt exceeds the stored prompt size bound",
        ));
    }
    Ok(())
}

pub fn validate_after_seconds(value: u64) -> Result<(), AutomationError> {
    if value == 0 || value > MAX_SAFE_INTEGER {
        return Err(AutomationError::validation(
            "afterSeconds must be a positive safe integer",
        ));
    }
    Ok(())
}

pub fn validate_every_seconds(value: u64) -> Result<(), AutomationError> {
    if value < MIN_EVERY_SECONDS {
        return Err(AutomationError::validation(
            "everySeconds must be at least 60",
        ));
    }
    if value > MAX_SAFE_INTEGER / 1000 {
        return Err(AutomationError::validation(
            "everySeconds must be representable in safe integer milliseconds",
        ));
    }
    Ok(())
}

pub fn validate_weekdays(weekdays: &[u8]) -> Result<(), AutomationError> {
    if weekdays.is_empty() {
        return Err(AutomationError::validation(
            "weekdays must contain at least one ISO weekday",
        ));
    }
    let mut previous = 0_u8;
    for day in weekdays {
        if !(1..=7).contains(day) {
            return Err(AutomationError::validation(
                "weekdays must be ISO weekday numbers from 1 through 7",
            ));
        }
        if *day <= previous {
            return Err(AutomationError::validation(
                "weekdays must be unique and ascending",
            ));
        }
        previous = *day;
    }
    Ok(())
}

pub fn format_instant(instant: DateTime<Utc>) -> String {
    instant.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

/// Parse a canonical four-digit-year millisecond UTC instant.
pub fn parse_instant(value: &str) -> Result<DateTime<Utc>, AutomationError> {
    let parsed = DateTime::parse_from_rfc3339(value.trim())
        .map_err(|_| AutomationError::validation("scheduledAt must be an RFC 3339 instant"))?
        .with_timezone(&Utc);
    if parsed.year() < 1 || parsed.year() > 9999 {
        return Err(AutomationError::validation(
            "scheduledAt must use a four-digit UTC year",
        ));
    }
    if format_instant(parsed) != value {
        return Err(AutomationError::validation(
            "scheduledAt must be a canonical millisecond UTC instant",
        ));
    }
    Ok(parsed)
}

pub fn parse_accepted_at(value: &str) -> Result<DateTime<Utc>, AutomationError> {
    parse_instant(value)
}

#[allow(dead_code)]
fn _unused_date_helpers(date: NaiveDate) -> (u32, u32) {
    (date.year() as u32, date.month())
}

#[allow(dead_code)]
fn _unused_hour(value: DateTime<Utc>) -> u32 {
    value.hour()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utc(value: &str) -> DateTime<Utc> {
        parse_instant(value).expect("instant")
    }

    #[test]
    fn serializes_camel_case_stored_record_fields() {
        let record = ScheduleRecord::Cron {
            id: "deploy-check".to_string(),
            title: "Deploy check".to_string(),
            prompt: "Check the deployment.".to_string(),
            expression: "0 9 * * 1-5".to_string(),
            time_zone: "Asia/Shanghai".to_string(),
            scheduled_at: "2099-01-01T01:00:00.000Z".to_string(),
        };
        let value = serde_json::to_value(&record).expect("record json");
        assert_eq!(value["kind"], "cron");
        assert_eq!(value["timeZone"], "Asia/Shanghai");
        assert_eq!(value["scheduledAt"], "2099-01-01T01:00:00.000Z");
        let decoded: ScheduleRecord = serde_json::from_value(value).expect("decode");
        assert_eq!(decoded, record);
    }

    #[test]
    fn rejects_extra_fields_for_the_selected_kind() {
        let value = serde_json::json!({
            "id": "x", "kind": "at", "title": "t", "prompt": "p",
            "scheduledAt": "2099-01-01T00:00:00.000Z", "afterSeconds": 5
        });
        assert!(serde_json::from_value::<ScheduleRecord>(value).is_err());
    }

    #[test]
    fn timing_input_builds_first_future_occurrence() {
        let accepted_at = utc("2026-07-31T00:00:00.000Z");
        let record = TimingInput::Cron {
            cron: CronInput {
                expression: "0 9 * * 1-5".to_string(),
                time_zone: "Asia/Shanghai".to_string(),
            },
        }
        .into_record("daily-news", "Daily news", "Publish today's news", accepted_at)
        .expect("record");
        assert_eq!(record.scheduled_at(), "2026-07-31T01:00:00.000Z");
    }

    #[test]
    fn every_catches_up_to_latest_missed_occurrence() {
        let record = ScheduleRecord::Every {
            id: "poll".to_string(),
            title: "Poll".to_string(),
            prompt: "Poll".to_string(),
            every_seconds: 60,
            scheduled_at: "2099-01-01T00:00:00.000Z".to_string(),
        };
        let latest = record
            .latest_due_at_or_before(utc("2099-01-01T00:05:30.000Z"))
            .expect("latest")
            .expect("some");
        assert_eq!(format_instant(latest), "2099-01-01T00:05:00.000Z");
        let next = record
            .next_after(utc("2099-01-01T00:05:30.000Z"))
            .expect("next")
            .expect("some");
        assert_eq!(format_instant(next), "2099-01-01T00:06:00.000Z");
    }

    #[test]
    fn daily_uses_earlier_instant_for_dst_overlap() {
        let record = ScheduleRecord::Daily {
            id: "overlap".to_string(),
            title: "Overlap".to_string(),
            prompt: "Overlap".to_string(),
            time: "01:30:00.000".to_string(),
            time_zone: "America/New_York".to_string(),
            scheduled_at: "2026-10-31T05:30:00.000Z".to_string(),
        };
        let next = record
            .next_after(utc("2026-10-31T06:00:00.000Z"))
            .expect("next")
            .expect("some");
        // 2026-11-01 01:30 occurs twice; the earlier EDT instant is 05:30Z.
        assert_eq!(format_instant(next), "2026-11-01T05:30:00.000Z");
    }
}
