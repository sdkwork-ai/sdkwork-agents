//! Calendar occurrence arithmetic for daily and weekly wall-clock schedules.

use chrono::{DateTime, Datelike, NaiveDate, NaiveTime, Utc};
use chrono_tz::Tz;

use super::cron5::resolve_local;

const MAX_SEARCH_DAYS: usize = 146_097;

pub(crate) fn parse_local_time(value: &str) -> Result<(u32, u32, u32, u32), String> {
    let parts: Vec<&str> = value.split(':').collect();
    if parts.len() != 3 {
        return Err("time must use HH:mm:ss with optional fractional seconds".to_string());
    }
    let hour = parse_component(parts[0], 2, "hour")?;
    let minute = parse_component(parts[1], 2, "minute")?;
    let second_part = parts[2];
    let (seconds_text, fraction_text) = match second_part.split_once('.') {
        Some((seconds, fraction)) => (seconds, Some(fraction)),
        None => (second_part, None),
    };
    let second = parse_component(seconds_text, 2, "second")?;
    let millis = match fraction_text {
        Some(fraction) => {
            if fraction.is_empty()
                || fraction.len() > 3
                || !fraction.bytes().all(|byte| byte.is_ascii_digit())
            {
                return Err(
                    "fractional seconds must contain one to three digits".to_string(),
                );
            }
            let padded = format!("{fraction:0<3}");
            padded
                .parse::<u32>()
                .map_err(|_| "fractional seconds are invalid".to_string())?
        }
        None => 0,
    };
    if hour > 23 || minute > 59 || second > 59 {
        return Err("time is out of range".to_string());
    }
    Ok((hour, minute, second, millis))
}

fn parse_component(value: &str, width: usize, label: &str) -> Result<u32, String> {
    if value.len() != width || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format!("{label} must be two digits"));
    }
    value
        .parse::<u32>()
        .map_err(|_| format!("{label} is invalid"))
}

pub(crate) fn normalize_local_time(value: &str) -> Result<String, String> {
    let (hour, minute, second, millis) = parse_local_time(value.trim())?;
    Ok(format!("{hour:02}:{minute:02}:{second:02}.{millis:03}"))
}

pub(crate) fn parse_normalized_local_time(value: &str) -> Result<NaiveTime, String> {
    if value.len() != 12 || value.as_bytes()[8] != b'.' {
        return Err("stored local time must be normalized to HH:mm:ss.SSS".to_string());
    }
    let (hour, minute, second, millis) = parse_local_time(value)?;
    NaiveTime::from_hms_milli_opt(hour, minute, second, millis)
        .ok_or_else(|| "stored local time is invalid".to_string())
}

pub(crate) fn parse_timezone(value: &str) -> Result<Tz, String> {
    value
        .trim()
        .parse::<Tz>()
        .map_err(|_| "timeZone must be a valid IANA timezone".to_string())
}

pub(crate) fn next_calendar_occurrence(
    time: NaiveTime,
    zone: Tz,
    weekdays: Option<&[u8]>,
    after: DateTime<Utc>,
) -> Option<DateTime<Utc>> {
    let local_after = after.with_timezone(&zone);
    let mut date = local_after.date_naive();
    for _ in 0..=MAX_SEARCH_DAYS {
        if weekdays.map_or(true, |days| {
            days.contains(&(date.weekday().number_from_monday() as u8))
        }) {
            let local = date.and_time(time);
            if let Some(candidate) = resolve_local(zone, local) {
                if candidate > after {
                    return Some(candidate);
                }
            }
        }
        date = date.succ_opt()?;
        if date.year() > 9999 {
            return None;
        }
    }
    None
}

pub(crate) fn previous_calendar_occurrence(
    time: NaiveTime,
    zone: Tz,
    weekdays: Option<&[u8]>,
    now: DateTime<Utc>,
) -> Option<DateTime<Utc>> {
    let local_now = now.with_timezone(&zone);
    let mut date = local_now.date_naive();
    for _ in 0..=MAX_SEARCH_DAYS {
        if weekdays.map_or(true, |days| {
            days.contains(&(date.weekday().number_from_monday() as u8))
        }) {
            let local = date.and_time(time);
            if let Some(candidate) = resolve_local(zone, local) {
                if candidate <= now {
                    return Some(candidate);
                }
            }
        }
        date = date.pred_opt()?;
        if date.year() < 1 {
            return None;
        }
    }
    None
}

pub(crate) fn add_seconds_bounded(instant: DateTime<Utc>, seconds: i64) -> Option<DateTime<Utc>> {
    let candidate = instant.checked_add_signed(chrono::Duration::try_seconds(seconds)?)?;
    if candidate.year() < 1 || candidate.year() > 9999 {
        return None;
    }
    Some(candidate)
}

/// Validate a local date/time input and resolve it to a future UTC instant.
pub(crate) fn resolve_local_at_input(
    date: &str,
    time: &str,
    time_zone: &str,
    accepted_at: DateTime<Utc>,
) -> Result<DateTime<Utc>, String> {
    let date = NaiveDate::parse_from_str(date.trim(), "%Y-%m-%d")
        .map_err(|_| "at.date must use YYYY-MM-DD".to_string())?;
    if date.year() < 1 {
        return Err("at.date is out of range".to_string());
    }
    let (hour, minute, second, millis) = parse_local_time(time.trim())?;
    let local = date
        .and_hms_milli_opt(hour, minute, second, millis)
        .ok_or_else(|| "at local time is invalid".to_string())?;
    let zone = parse_timezone(time_zone)?;
    let candidate = resolve_local(zone, local)
        .ok_or_else(|| "at local time does not exist in the time zone".to_string())?;
    if candidate <= accepted_at {
        return Err("at must be strictly future".to_string());
    }
    Ok(candidate)
}


