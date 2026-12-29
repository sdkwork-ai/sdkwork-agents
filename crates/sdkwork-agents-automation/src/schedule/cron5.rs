//! Five-field Vixie cron parsing and timezone-aware occurrence evaluation.
//!
//! The client Automation schedule stores exactly five fields:
//! `minute hour day-of-month month day-of-week`. Supported atoms are `*`, a
//! value, an inclusive range, a star or range step, and comma-separated lists.
//! Names, macros, seconds fields, and `value/step` are rejected.
//!
//! Day-of-month and day-of-week follow Vixie semantics: when both fields are
//! restricted either set may match; when either field starts with `*`, both
//! sets must match.

use std::collections::BTreeSet;
use std::str::FromStr;

use chrono::{DateTime, Datelike, NaiveDate, TimeZone, Utc};
use chrono_tz::Tz;

use crate::error::AutomationError;

const MAX_SEARCH_DAYS: usize = 146_097; // one 400-year Gregorian cycle

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cron5 {
    pub expression: String,
    minutes: BTreeSet<u32>,
    hours: BTreeSet<u32>,
    days_of_month: BTreeSet<u32>,
    months: BTreeSet<u32>,
    days_of_week: BTreeSet<u32>,
    dom_restricted: bool,
    dow_restricted: bool,
}

impl Cron5 {
    pub fn parse(expression: &str) -> Result<Self, AutomationError> {
        let canonical = normalize_whitespace(expression);
        let fields: Vec<&str> = canonical.split(' ').collect();
        if fields.len() != 5 {
            return Err(AutomationError::validation(
                "cron expression must contain exactly five fields",
            ));
        }
        let minutes = parse_field(fields[0], 0, 59, false)?;
        let hours = parse_field(fields[1], 0, 23, false)?;
        let days_of_month = parse_field(fields[2], 1, 31, false)?;
        let months = parse_field(fields[3], 1, 12, false)?;
        let days_of_week = parse_field(fields[4], 0, 7, true)?;
        let dom_restricted = !fields[2].starts_with('*');
        let dow_restricted = !fields[4].starts_with('*');
        Ok(Self {
            expression: canonical,
            minutes,
            hours,
            days_of_month,
            months,
            days_of_week,
            dom_restricted,
            dow_restricted,
        })
    }

    pub fn expression(&self) -> &str {
        &self.expression
    }

    pub fn next_after(&self, after: DateTime<Utc>, zone: Tz) -> Option<DateTime<Utc>> {
        let local_after = after.with_timezone(&zone);
        let mut date = local_after.date_naive();
        for _ in 0..=MAX_SEARCH_DAYS {
            if self.matches_date(date) {
                if let Some(candidate) = self.first_candidate_after(date, zone, after) {
                    return Some(candidate);
                }
            }
            date = date.succ_opt()?;
            if date.year() > 9999 {
                return None;
            }
        }
        None
    }

    pub fn previous_at_or_before(&self, now: DateTime<Utc>, zone: Tz) -> Option<DateTime<Utc>> {
        let local_now = now.with_timezone(&zone);
        let mut date = local_now.date_naive();
        for _ in 0..=MAX_SEARCH_DAYS {
            if self.matches_date(date) {
                if let Some(candidate) = self.last_candidate_at_or_before(date, zone, now) {
                    return Some(candidate);
                }
            }
            date = date.pred_opt()?;
            if date.year() < 1 {
                return None;
            }
        }
        None
    }

    fn matches_date(&self, date: NaiveDate) -> bool {
        if !self.months.contains(&date.month()) {
            return false;
        }
        let dom_match = self.days_of_month.contains(&date.day());
        let dow = date.weekday().num_days_from_sunday();
        let dow_match = self.days_of_week.contains(&dow);
        if self.dom_restricted && self.dow_restricted {
            dom_match || dow_match
        } else {
            dom_match && dow_match
        }
    }

    fn first_candidate_after(
        &self,
        date: NaiveDate,
        zone: Tz,
        after: DateTime<Utc>,
    ) -> Option<DateTime<Utc>> {
        let mut best: Option<DateTime<Utc>> = None;
        for hour in &self.hours {
            for minute in &self.minutes {
                let local = date.and_hms_opt(*hour, *minute, 0)?;
                if let Some(candidate) = resolve_local(zone, local) {
                    if candidate > after
                        && best.map_or(true, |current| candidate < current)
                    {
                        best = Some(candidate);
                    }
                }
            }
        }
        best
    }

    fn last_candidate_at_or_before(
        &self,
        date: NaiveDate,
        zone: Tz,
        now: DateTime<Utc>,
    ) -> Option<DateTime<Utc>> {
        let mut best: Option<DateTime<Utc>> = None;
        for hour in self.hours.iter().rev() {
            for minute in self.minutes.iter().rev() {
                let local = date.and_hms_opt(*hour, *minute, 0)?;
                if let Some(candidate) = resolve_local(zone, local) {
                    if candidate <= now
                        && best.map_or(true, |current| candidate > current)
                    {
                        best = Some(candidate);
                    }
                }
            }
        }
        best
    }
}

/// Resolve a local wall-clock time in a zone. Missing times are skipped;
/// ambiguous overlaps choose the earlier instant, matching the client rule.
pub(crate) fn resolve_local(zone: Tz, local: chrono::NaiveDateTime) -> Option<DateTime<Utc>> {
    match zone.from_local_datetime(&local) {
        chrono::LocalResult::Single(value) => Some(value.with_timezone(&Utc)),
        chrono::LocalResult::Ambiguous(first, second) => {
            let first = first.with_timezone(&Utc);
            let second = second.with_timezone(&Utc);
            Some(first.min(second))
        }
        chrono::LocalResult::None => None,
    }
}

pub(crate) fn normalize_whitespace(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn parse_field(
    field: &str,
    minimum: u32,
    maximum: u32,
    normalize_sunday: bool,
) -> Result<BTreeSet<u32>, AutomationError> {
    if field.is_empty() {
        return Err(AutomationError::validation("cron field must not be empty"));
    }
    let mut values = BTreeSet::new();
    for part in field.split(',') {
        if part.is_empty() {
            return Err(AutomationError::validation("cron list contains an empty item"));
        }
        let (base, step) = match part.split_once('/') {
            Some((base, step)) => {
                if base == "*" || base.contains('-') {
                    (base, Some(parse_step(step)?))
                } else {
                    return Err(AutomationError::validation(
                        "cron value followed by a step is not supported",
                    ));
                }
            }
            None => (part, None),
        };
        let step = step.unwrap_or(1);
        if base == "*" {
            let mut value = minimum;
            while value <= maximum {
                values.insert(normalize_value(value, normalize_sunday));
                value += step;
            }
            continue;
        }
        if let Some((left, right)) = base.split_once('-') {
            let left = parse_number(left, minimum, maximum, "cron range start")?;
            let right = parse_number(right, minimum, maximum, "cron range end")?;
            if left > right {
                return Err(AutomationError::validation("cron range start exceeds end"));
            }
            let mut value = left;
            while value <= right {
                values.insert(normalize_value(value, normalize_sunday));
                value += step;
            }
            continue;
        }
        let value = parse_number(base, minimum, maximum, "cron value")?;
        values.insert(normalize_value(value, normalize_sunday));
    }
    if values.is_empty() {
        return Err(AutomationError::validation("cron field matches no value"));
    }
    Ok(values)
}

fn parse_step(step: &str) -> Result<u32, AutomationError> {
    if step.is_empty() || !step.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(AutomationError::validation("cron step must be a positive integer"));
    }
    let value = u32::from_str(step)
        .map_err(|_| AutomationError::validation("cron step is out of range"))?;
    if value == 0 {
        return Err(AutomationError::validation("cron step must be positive"));
    }
    Ok(value)
}

fn parse_number(
    value: &str,
    minimum: u32,
    maximum: u32,
    label: &str,
) -> Result<u32, AutomationError> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(AutomationError::validation(format!("{label} must be numeric")));
    }
    let parsed = u32::from_str(value)
        .map_err(|_| AutomationError::validation(format!("{label} is out of range")))?;
    if parsed < minimum || parsed > maximum {
        return Err(AutomationError::validation(format!(
            "{label} must be between {minimum} and {maximum}"
        )));
    }
    Ok(parsed)
}

fn normalize_value(value: u32, normalize_sunday: bool) -> u32 {
    if normalize_sunday && value == 7 {
        0
    } else {
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utc(value: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(value)
            .expect("instant")
            .with_timezone(&Utc)
    }

    #[test]
    fn cron_uses_five_fields_and_iana_zone() {
        let cron = Cron5::parse("0 9 * * 1-5").expect("cron");
        let zone = Tz::from_str("Asia/Shanghai").expect("zone");
        let next = cron
            .next_after(utc("2026-07-31T00:00:00Z"), zone)
            .expect("occurrence");
        assert_eq!(next, utc("2026-07-31T01:00:00Z"));
    }

    #[test]
    fn cron_rejects_six_fields_and_value_step() {
        assert!(Cron5::parse("0 0 9 * * *").is_err());
        assert!(Cron5::parse("5/2 * * * *").is_err());
    }

    #[test]
    fn cron_keeps_vixie_day_or_semantics() {
        let cron = Cron5::parse("0 0 1 * 1").expect("cron");
        let zone = Tz::from_str("UTC").expect("zone");
        // 2026-06-01 is a Monday and also the first of the month.
        let next = cron
            .next_after(utc("2026-06-02T00:00:00Z"), zone)
            .expect("occurrence");
        // Next match: 2026-06-08 (Monday) before 2026-07-01 (dom).
        assert_eq!(next, utc("2026-06-08T00:00:00Z"));
    }

    #[test]
    fn cron_skips_nonexistent_dst_local_time() {
        let cron = Cron5::parse("30 2 * * *").expect("cron");
        let zone = Tz::from_str("America/New_York").expect("zone");
        let next = cron
            .next_after(utc("2026-03-08T06:59:59Z"), zone)
            .expect("occurrence");
        // 02:30 does not exist on 2026-03-08 in New York; the next day matches.
        assert_eq!(next, utc("2026-03-09T06:30:00Z"));
    }

    #[test]
    fn cron_previous_at_or_before_matches_latest_due() {
        let cron = Cron5::parse("0 9 * * *").expect("cron");
        let zone = Tz::from_str("Asia/Shanghai").expect("zone");
        let previous = cron
            .previous_at_or_before(utc("2026-07-31T05:00:00Z"), zone)
            .expect("previous");
        assert_eq!(previous, utc("2026-07-31T01:00:00Z"));
    }
}
