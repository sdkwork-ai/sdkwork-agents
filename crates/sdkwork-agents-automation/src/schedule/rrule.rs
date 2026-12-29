//! Bounded RFC 5545 recurrence rules compatible with the Automation schedule
//! subset stored by the client (`DTSTART` line plus one `RRULE` line).
//!
//! Supported frequency values are `MINUTELY`, `HOURLY`, `DAILY`, `WEEKLY`,
//! `MONTHLY`, and `YEARLY`. Supported rule parts are `FREQ`, `INTERVAL`,
//! `COUNT`, `UNTIL`, `WKST`, `BYSECOND`, `BYMINUTE`, `BYHOUR`, `BYDAY`,
//! `BYMONTHDAY`, `BYYEARDAY`, `BYWEEKNO`, `BYMONTH`, and `BYSETPOS`.

use std::collections::BTreeSet;
use std::str::FromStr;

use chrono::{
    DateTime, Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Timelike, Utc,
    Weekday,
};
use chrono_tz::Tz;

use super::cron5::resolve_local;

const MAX_PERIODS_TO_SCAN: usize = 500_000;
const MAX_CANDIDATES_PER_PERIOD: usize = 10_080;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frequency {
    Minutely,
    Hourly,
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

impl Frequency {
    fn parse(value: &str) -> Result<Self, String> {
        match value {
            "MINUTELY" => Ok(Self::Minutely),
            "HOURLY" => Ok(Self::Hourly),
            "DAILY" => Ok(Self::Daily),
            "WEEKLY" => Ok(Self::Weekly),
            "MONTHLY" => Ok(Self::Monthly),
            "YEARLY" => Ok(Self::Yearly),
            _ => Err(format!("unsupported RRULE FREQ: {value}")),
        }
    }

    fn is_sub_daily(self) -> bool {
        matches!(self, Self::Minutely | Self::Hourly)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByDay {
    pub ordinal: Option<i32>,
    pub weekday: u8, // ISO Monday 1 through Sunday 7
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RRuleSpec {
    pub freq: Frequency,
    pub interval: u32,
    pub count: Option<u32>,
    pub until: Option<DateTime<Utc>>,
    pub wkst: u8,
    pub by_second: Option<Vec<u32>>,
    pub by_minute: Option<Vec<u32>>,
    pub by_hour: Option<Vec<u32>>,
    pub by_day: Option<Vec<ByDay>>,
    pub by_month_day: Option<Vec<i32>>,
    pub by_year_day: Option<Vec<i32>>,
    pub by_week_no: Option<Vec<i32>>,
    pub by_month: Option<Vec<u32>>,
    pub by_set_pos: Option<Vec<i32>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RRule {
    pub raw: String,
    pub dtstart_local: NaiveDateTime,
    pub zone: Option<Tz>,
    pub dtstart_utc: DateTime<Utc>,
    pub spec: RRuleSpec,
}

impl RRule {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let normalized = raw.replace("\r\n", "\n").replace('\r', "\n");
        let lines: Vec<&str> = normalized
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect();
        if lines.len() != 2 {
            return Err("rrule must contain exactly one DTSTART line and one RRULE line".to_string());
        }
        if !lines[0].starts_with("DTSTART") || !lines[1].starts_with("RRULE:") {
            return Err("rrule requires DTSTART followed by RRULE".to_string());
        }
        let (dtstart_local, zone) = parse_dtstart(lines[0])?;
        let dtstart_utc = match zone {
            Some(zone) => resolve_local(zone, dtstart_local)
                .ok_or_else(|| "rrule DTSTART does not exist in its time zone".to_string())?,
            None => Utc.from_utc_datetime(&dtstart_local),
        };
        if !(100..=9999).contains(&dtstart_utc.year()) {
            return Err("rrule DTSTART year must be between 0100 and 9999".to_string());
        }
        let spec = parse_rule(&lines[1]["RRULE:".len()..])?;
        if let Some(until) = spec.until {
            if until <= dtstart_utc {
                // An empty recurrence is allowed but must still be representable.
            }
        }
        if spec.freq.is_sub_daily()
            && (spec.by_second.is_some()
                || spec.by_minute.is_some()
                || spec.by_hour.is_some()
                || spec.by_day.is_some()
                || spec.by_month_day.is_some()
                || spec.by_year_day.is_some()
                || spec.by_week_no.is_some()
                || spec.by_month.is_some()
                || spec.by_set_pos.is_some())
        {
            return Err("minute and hour rules accept no BY parts".to_string());
        }
        let candidate_bound = candidate_count_bound(&spec);
        if candidate_bound > MAX_CANDIDATES_PER_PERIOD {
            return Err("rrule expands to more than 10080 candidates per period".to_string());
        }
        Ok(Self {
            raw: format!("{}\n{}", lines[0], lines[1]),
            dtstart_local,
            zone,
            dtstart_utc,
            spec,
        })
    }

    pub fn next_after(&self, after: DateTime<Utc>) -> Option<DateTime<Utc>> {
        if self.spec.freq.is_sub_daily() {
            return self.next_sub_daily(after);
        }
        if after < self.dtstart_utc {
            return self.occurrence_if_allowed(self.dtstart_utc);
        }
        let mut count = 1_u32; // DTSTART itself
        if self.spec.count == Some(1) {
            return None;
        }
        for index in 0..MAX_PERIODS_TO_SCAN {
            let candidates = self.period_candidates(index);
            if candidates.is_empty() {
                if let Some(until) = self.spec.until {
                    if self.period_start_after(index).map_or(false, |start| start > until) {
                        return None;
                    }
                }
                continue;
            }
            for candidate in &candidates {
                if *candidate <= self.dtstart_utc {
                    continue;
                }
                count += 1;
                if let Some(max) = self.spec.count {
                    if count > max {
                        return None;
                    }
                }
                if let Some(until) = self.spec.until {
                    if *candidate > until {
                        return None;
                    }
                }
                if *candidate > after {
                    return Some(*candidate);
                }
            }
            if let Some(until) = self.spec.until {
                if candidates.last().map_or(false, |last| *last > until) {
                    return None;
                }
            }
            if let Some(start) = self.period_start_after(index) {
                if start.year() > 9999 {
                    return None;
                }
            }
        }
        None
    }

    pub fn previous_at_or_before(&self, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
        if now < self.dtstart_utc {
            return None;
        }
        if self.spec.freq.is_sub_daily() {
            return self.previous_sub_daily(now);
        }
        if self.spec.count == Some(1) {
            return Some(self.dtstart_utc);
        }
        let mut count = 1_u32;
        let mut latest = Some(self.dtstart_utc);
        for index in 0..MAX_PERIODS_TO_SCAN {
            let candidates = self.period_candidates(index);
            let mut advanced_past = false;
            for candidate in &candidates {
                if *candidate <= self.dtstart_utc {
                    continue;
                }
                count += 1;
                if let Some(max) = self.spec.count {
                    if count > max {
                        return latest;
                    }
                }
                if let Some(until) = self.spec.until {
                    if *candidate > until {
                        return latest;
                    }
                }
                if *candidate > now {
                    advanced_past = true;
                    break;
                }
                latest = Some(*candidate);
            }
            if advanced_past {
                return latest;
            }
            if let Some(until) = self.spec.until {
                if candidates.last().map_or(false, |last| *last > until) {
                    return latest;
                }
            }
            if let Some(start) = self.period_start_after(index) {
                if start > now || start.year() > 9999 {
                    return latest;
                }
            }
        }
        latest
    }

    fn occurrence_if_allowed(&self, candidate: DateTime<Utc>) -> Option<DateTime<Utc>> {
        if let Some(until) = self.spec.until {
            if candidate > until {
                return None;
            }
        }
        Some(candidate)
    }

    fn next_sub_daily(&self, after: DateTime<Utc>) -> Option<DateTime<Utc>> {
        let step_seconds: i64 = match self.spec.freq {
            Frequency::Minutely => 60 * i64::from(self.spec.interval),
            Frequency::Hourly => 3600 * i64::from(self.spec.interval),
            _ => unreachable!("only sub-daily rules reach this path"),
        };
        let base = self.dtstart_utc;
        let candidate = if after < base {
            base
        } else {
            let delta_ms = (after - base).num_milliseconds();
            let step_ms = step_seconds * 1000;
            let periods = delta_ms / step_ms + 1;
            base.checked_add_signed(Duration::try_milliseconds(periods.checked_mul(step_ms)?)?)?
        };
        if let Some(count) = self.spec.count {
            let periods = ((candidate - base).num_milliseconds()) / (step_seconds * 1000);
            if periods + 1 > i64::from(count) {
                return None;
            }
        }
        if let Some(until) = self.spec.until {
            if candidate > until {
                return None;
            }
        }
        Some(candidate)
    }

    fn previous_sub_daily(&self, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
        let step_seconds: i64 = match self.spec.freq {
            Frequency::Minutely => 60 * i64::from(self.spec.interval),
            Frequency::Hourly => 3600 * i64::from(self.spec.interval),
            _ => unreachable!("only sub-daily rules reach this path"),
        };
        let base = self.dtstart_utc;
        let periods = (now - base).num_milliseconds() / (step_seconds * 1000);
        let periods = if let Some(count) = self.spec.count {
            periods.min(i64::from(count) - 1)
        } else {
            periods
        };
        if periods < 0 {
            return None;
        }
        let candidate = base.checked_add_signed(Duration::try_milliseconds(
            periods.checked_mul(step_seconds * 1000)?,
        )?)?;
        if let Some(until) = self.spec.until {
            if candidate > until {
                // Find the last step at or before UNTIL.
                let limited = (until - base).num_milliseconds() / (step_seconds * 1000);
                if limited < 0 {
                    return None;
                }
                let candidate = base.checked_add_signed(Duration::try_milliseconds(
                    limited.checked_mul(step_seconds * 1000)?,
                )?)?;
                return (candidate <= now && candidate <= until).then_some(candidate);
            }
        }
        Some(candidate)
    }

    fn period_start_after(&self, index: usize) -> Option<DateTime<Utc>> {
        let step = index as i64 * i64::from(self.spec.interval);
        match self.spec.freq {
            Frequency::Daily => {
                let date = self.dtstart_local.date() + Duration::days(step);
                Some(self.resolve_local_naive(date.and_time(self.dtstart_local.time()))?)
            }
            Frequency::Weekly => {
                let week_start = start_of_week(self.dtstart_local.date(), self.spec.wkst)
                    + Duration::weeks(step);
                Some(self.resolve_local_naive(week_start.and_hms_opt(0, 0, 0)?)?)
            }
            Frequency::Monthly => {
                let total = month_index(self.dtstart_local.year(), self.dtstart_local.month()) + step;
                let (year, month) = year_month_from_index(total)?;
                let date = NaiveDate::from_ymd_opt(i32::try_from(year).ok()?, month, 1)?;
                Some(self.resolve_local_naive(date.and_hms_opt(0, 0, 0)?)?)
            }
            Frequency::Yearly => {
                let year = i64::from(self.dtstart_local.year()) + step;
                let date = NaiveDate::from_ymd_opt(i32::try_from(year).ok()?, 1, 1)?;
                Some(self.resolve_local_naive(date.and_hms_opt(0, 0, 0)?)?)
            }
            _ => Some(self.dtstart_utc),
        }
    }

    fn resolve_local_naive(&self, local: NaiveDateTime) -> Option<DateTime<Utc>> {
        match self.zone {
            Some(zone) => resolve_local(zone, local),
            None => Some(Utc.from_utc_datetime(&local)),
        }
    }

    fn period_candidates(&self, index: usize) -> Vec<DateTime<Utc>> {
        let mut local_candidates: Vec<NaiveDateTime> = match self.spec.freq {
            Frequency::Daily => self.daily_candidates(index),
            Frequency::Weekly => self.weekly_candidates(index),
            Frequency::Monthly => self.monthly_candidates(index),
            Frequency::Yearly => self.yearly_candidates(index),
            Frequency::Minutely | Frequency::Hourly => Vec::new(),
        };
        local_candidates.sort();
        local_candidates.dedup();
        let mut utc: Vec<DateTime<Utc>> = local_candidates
            .into_iter()
            .filter_map(|local| self.resolve_local_naive(local))
            .collect();
        utc.sort();
        utc.dedup();
        if let Some(positions) = &self.spec.by_set_pos {
            let mut selected = Vec::new();
            for position in positions {
                let index = if *position > 0 {
                    usize::try_from(*position - 1).ok()
                } else {
                    usize::try_from(utc.len() as i64 + i64::from(*position)).ok()
                };
                if let Some(candidate) = index.and_then(|index| utc.get(index)).copied() {
                    selected.push(candidate);
                }
            }
            selected.sort();
            selected.dedup();
            utc = selected;
        }
        if let Some(until) = self.spec.until {
            utc.retain(|candidate| *candidate <= until);
        }
        utc
    }

    fn time_variants(&self, date: NaiveDate) -> Vec<NaiveDateTime> {
        let hours: Vec<u32> = self
            .spec
            .by_hour
            .clone()
            .unwrap_or_else(|| vec![self.dtstart_local.hour()]);
        let minutes: Vec<u32> = self
            .spec
            .by_minute
            .clone()
            .unwrap_or_else(|| vec![self.dtstart_local.minute()]);
        let seconds: Vec<u32> = self
            .spec
            .by_second
            .clone()
            .unwrap_or_else(|| vec![self.dtstart_local.second()]);
        let mut result = Vec::new();
        for hour in &hours {
            for minute in &minutes {
                for second in &seconds {
                    if let Some(time) = NaiveTime::from_hms_opt(*hour, *minute, *second) {
                        result.push(date.and_time(time));
                    }
                }
            }
        }
        result
    }

    fn daily_candidates(&self, index: usize) -> Vec<NaiveDateTime> {
        let step = (index as i64) * i64::from(self.spec.interval);
        let Some(date) = self.dtstart_local.date().checked_add_signed(Duration::days(step)) else {
            return Vec::new();
        };
        if !self.matches_month(date) || !self.matches_month_day(date) {
            return Vec::new();
        }
        if let Some(by_day) = &self.spec.by_day {
            if !by_day
                .iter()
                .filter(|entry| entry.ordinal.is_none())
                .any(|entry| entry.weekday == iso_weekday(date.weekday()))
            {
                return Vec::new();
            }
        }
        self.time_variants(date)
    }

    fn weekly_candidates(&self, index: usize) -> Vec<NaiveDateTime> {
        let week_start = start_of_week(self.dtstart_local.date(), self.spec.wkst)
            + Duration::weeks((index as i64) * i64::from(self.spec.interval));
        let weekdays: BTreeSet<u8> = match &self.spec.by_day {
            Some(by_day) => by_day
                .iter()
                .filter(|entry| entry.ordinal.is_none())
                .map(|entry| entry.weekday)
                .collect(),
            None => BTreeSet::from([iso_weekday(self.dtstart_local.date().weekday())]),
        };
        let mut result = Vec::new();
        for offset in 0..7_i64 {
            let Some(date) = week_start.checked_add_signed(Duration::days(offset)) else {
                continue;
            };
            if !weekdays.contains(&iso_weekday(date.weekday())) {
                continue;
            }
            if !self.matches_month(date) || !self.matches_month_day(date) {
                continue;
            }
            result.extend(self.time_variants(date));
        }
        result
    }

    fn monthly_candidates(&self, index: usize) -> Vec<NaiveDateTime> {
        let step = (index as i64) * i64::from(self.spec.interval);
        let total = month_index(self.dtstart_local.year(), self.dtstart_local.month()) + step;
        let Some((year, month)) = year_month_from_index(total) else {
            return Vec::new();
        };
        if let Some(months) = &self.spec.by_month {
            if !months.contains(&month) {
                return Vec::new();
            }
        }
        let Ok(year_i32) = i32::try_from(year) else {
            return Vec::new();
        };
        let Some(days_in_month) = days_in_month(year_i32, month) else {
            return Vec::new();
        };
        let mut dates: BTreeSet<NaiveDate> = BTreeSet::new();
        if let Some(month_days) = &self.spec.by_month_day {
            for day in month_days {
                if let Some(date) = resolve_month_day(year_i32, month, days_in_month, *day) {
                    dates.insert(date);
                }
            }
        } else if let Some(by_day) = &self.spec.by_day {
            for entry in by_day {
                for date in resolve_by_day_in_month(year_i32, month, days_in_month, *entry) {
                    dates.insert(date);
                }
            }
        } else if let Some(date) = NaiveDate::from_ymd_opt(
            year_i32,
            month,
            self.dtstart_local.day(),
        ) {
            if self.dtstart_local.day() <= days_in_month {
                dates.insert(date);
            }
        }
        let mut result = Vec::new();
        for date in dates {
            result.extend(self.time_variants(date));
        }
        result
    }

    fn yearly_candidates(&self, index: usize) -> Vec<NaiveDateTime> {
        let year = i64::from(self.dtstart_local.year())
            + (index as i64) * i64::from(self.spec.interval);
        let Ok(year) = i32::try_from(year) else {
            return Vec::new();
        };
        if !(1..=9999).contains(&year) {
            return Vec::new();
        }
        let months: Vec<u32> = self
            .spec
            .by_month
            .clone()
            .unwrap_or_else(|| vec![self.dtstart_local.month()]);
        let mut dates: BTreeSet<NaiveDate> = BTreeSet::new();
        if let Some(year_days) = &self.spec.by_year_day {
            let days_in_year = if is_leap_year(year) { 366 } else { 365 };
            for day in year_days {
                let resolved = if *day > 0 { *day } else { days_in_year + *day + 1 };
                if resolved >= 1 && resolved <= days_in_year {
                    if let Some(date) = NaiveDate::from_yo_opt(year, resolved as u32) {
                        if self.spec.by_month.as_ref().map_or(true, |months| {
                            months.contains(&date.month())
                        }) {
                            dates.insert(date);
                        }
                    }
                }
            }
        } else if let Some(weeks) = &self.spec.by_week_no {
            let weekdays: BTreeSet<u8> = match &self.spec.by_day {
                Some(by_day) => by_day.iter().map(|entry| entry.weekday).collect(),
                None => BTreeSet::from([iso_weekday(self.dtstart_local.weekday())]),
            };
            for week in weeks {
                let max_week = iso_weeks_in_year(year) as i32;
                let resolved = if *week > 0 { *week } else { max_week + *week + 1 };
                if resolved < 1 || resolved > max_week {
                    continue;
                }
                for date in dates_in_iso_week(year, resolved as u32) {
                    if weekdays.contains(&iso_weekday(date.weekday()))
                        && self.spec.by_month.as_ref().map_or(true, |months| {
                            months.contains(&date.month())
                        })
                    {
                        dates.insert(date);
                    }
                }
            }
        } else if self.spec.by_month_day.is_some() || self.spec.by_day.is_some() {
            for month in &months {
                let Some(days) = days_in_month(year, *month) else {
                    continue;
                };
                if let Some(month_days) = &self.spec.by_month_day {
                    for day in month_days {
                        if let Some(date) = resolve_month_day(year, *month, days, *day) {
                            dates.insert(date);
                        }
                    }
                }
                if let Some(by_day) = &self.spec.by_day {
                    for entry in by_day {
                        for date in resolve_by_day_in_year_or_month(year, *month, days, *entry) {
                            dates.insert(date);
                        }
                    }
                }
            }
        } else {
            for month in &months {
                if let Some(date) =
                    NaiveDate::from_ymd_opt(year, *month, self.dtstart_local.day())
                {
                    dates.insert(date);
                }
            }
        }
        let mut result = Vec::new();
        for date in dates {
            result.extend(self.time_variants(date));
        }
        result
    }

    fn matches_month(&self, date: NaiveDate) -> bool {
        self.spec
            .by_month
            .as_ref()
            .map_or(true, |months| months.contains(&date.month()))
    }

    fn matches_month_day(&self, date: NaiveDate) -> bool {
        let Some(month_days) = &self.spec.by_month_day else {
            return true;
        };
        let Some(days) = days_in_month(date.year(), date.month()) else {
            return false;
        };
        month_days.iter().any(|day| {
            resolve_month_day(date.year(), date.month(), days, *day)
                .map_or(false, |resolved| resolved == date)
        })
    }
}

fn parse_dtstart(line: &str) -> Result<(NaiveDateTime, Option<Tz>), String> {
    if let Some(value) = line.strip_prefix("DTSTART:") {
        let value = value.trim();
        if !value.ends_with('Z') {
            return Err("floating DTSTART and numeric offsets are not supported".to_string());
        }
        let value = &value[..value.len() - 1];
        if value.len() != 15 || value.as_bytes()[8] != b'T' {
            return Err("DTSTART must use YYYYMMDDTHHMMSS".to_string());
        }
        let local = NaiveDateTime::parse_from_str(value, "%Y%m%dT%H%M%S")
            .map_err(|_| "DTSTART is not a valid date-time".to_string())?;
        return Ok((local, None));
    }
    if let Some(rest) = line.strip_prefix("DTSTART;TZID=") {
        let Some((zone_name, value)) = rest.split_once(':') else {
            return Err("DTSTART TZID requires a zoned date-time".to_string());
        };
        if zone_name.is_empty() || value.is_empty() {
            return Err("DTSTART TZID requires a zone and date-time".to_string());
        }
        if !value.chars().all(|c| !c.is_whitespace()) || value.ends_with('Z') {
            return Err("DTSTART TZID date-time must be local wall time".to_string());
        }
        if value.len() != 15 || value.as_bytes()[8] != b'T' {
            return Err("DTSTART must use YYYYMMDDTHHMMSS".to_string());
        }
        let local = NaiveDateTime::parse_from_str(value, "%Y%m%dT%H%M%S")
            .map_err(|_| "DTSTART is not a valid date-time".to_string())?;
        let zone = Tz::from_str(zone_name).map_err(|_| "DTSTART TZID is invalid".to_string())?;
        return Ok((local, Some(zone)));
    }
    Err("DTSTART line is invalid".to_string())
}

fn parse_rule(rule: &str) -> Result<RRuleSpec, String> {
    let mut freq: Option<Frequency> = None;
    let mut interval: Option<u32> = None;
    let mut count: Option<u32> = None;
    let mut until: Option<DateTime<Utc>> = None;
    let mut wkst: Option<u8> = None;
    let mut by_second: Option<Vec<u32>> = None;
    let mut by_minute: Option<Vec<u32>> = None;
    let mut by_hour: Option<Vec<u32>> = None;
    let mut by_day: Option<Vec<ByDay>> = None;
    let mut by_month_day: Option<Vec<i32>> = None;
    let mut by_year_day: Option<Vec<i32>> = None;
    let mut by_week_no: Option<Vec<i32>> = None;
    let mut by_month: Option<Vec<u32>> = None;
    let mut by_set_pos: Option<Vec<i32>> = None;

    if rule.trim().is_empty() {
        return Err("RRULE content is empty".to_string());
    }
    for part in rule.split(';') {
        let Some((key, value)) = part.split_once('=') else {
            return Err("RRULE part must use KEY=VALUE".to_string());
        };
        if value.is_empty() {
            return Err(format!("RRULE {key} requires a value"));
        }
        match key {
            "FREQ" => {
                if freq.is_some() {
                    return Err("RRULE FREQ is duplicated".to_string());
                }
                freq = Some(Frequency::parse(value)?);
            }
            "INTERVAL" => {
                if interval.is_some() {
                    return Err("RRULE INTERVAL is duplicated".to_string());
                }
                let parsed = parse_positive_u32(value)?;
                interval = Some(parsed);
            }
            "COUNT" => {
                if count.is_some() {
                    return Err("RRULE COUNT is duplicated".to_string());
                }
                let parsed: u32 = value
                    .parse()
                    .map_err(|_| "RRULE COUNT must be an integer".to_string())?;
                if !(1..=1_000).contains(&parsed) {
                    return Err("RRULE COUNT must be between 1 and 1000".to_string());
                }
                count = Some(parsed);
            }
            "UNTIL" => {
                if until.is_some() {
                    return Err("RRULE UNTIL is duplicated".to_string());
                }
                until = Some(parse_until(value)?);
            }
            "WKST" => {
                if wkst.is_some() {
                    return Err("RRULE WKST is duplicated".to_string());
                }
                wkst = Some(parse_weekday(value)?);
            }
            "BYSECOND" => {
                if by_second.is_some() {
                    return Err("RRULE BYSECOND is duplicated".to_string());
                }
                let values = parse_int_list(value, 0, Some(59))?;
                if values.len() != 1 {
                    return Err("multiple BYSECOND values are not supported".to_string());
                }
                by_second = Some(values.into_iter().map(|v| v as u32).collect());
            }
            "BYMINUTE" => {
                if by_minute.is_some() {
                    return Err("RRULE BYMINUTE is duplicated".to_string());
                }
                by_minute = Some(parse_int_list(value, 0, Some(59))?.into_iter().map(|v| v as u32).collect());
            }
            "BYHOUR" => {
                if by_hour.is_some() {
                    return Err("RRULE BYHOUR is duplicated".to_string());
                }
                by_hour = Some(parse_int_list(value, 0, Some(23))?.into_iter().map(|v| v as u32).collect());
            }
            "BYDAY" => {
                if by_day.is_some() {
                    return Err("RRULE BYDAY is duplicated".to_string());
                }
                let parsed = parse_by_day(value)?;
                if parsed.is_empty() {
                    return Err("RRULE BYDAY requires at least one entry".to_string());
                }
                by_day = Some(parsed);
            }
            "BYMONTHDAY" => {
                if by_month_day.is_some() {
                    return Err("RRULE BYMONTHDAY is duplicated".to_string());
                }
                by_month_day = Some(parse_signed_list(value, 1, 31)?);
            }
            "BYYEARDAY" => {
                if by_year_day.is_some() {
                    return Err("RRULE BYYEARDAY is duplicated".to_string());
                }
                by_year_day = Some(parse_signed_list(value, 1, 366)?);
            }
            "BYWEEKNO" => {
                if by_week_no.is_some() {
                    return Err("RRULE BYWEEKNO is duplicated".to_string());
                }
                by_week_no = Some(parse_signed_list(value, 1, 53)?);
            }
            "BYMONTH" => {
                if by_month.is_some() {
                    return Err("RRULE BYMONTH is duplicated".to_string());
                }
                let values = parse_int_list(value, 1, Some(12))?;
                by_month = Some(values.into_iter().map(|v| v as u32).collect());
            }
            "BYSETPOS" => {
                if by_set_pos.is_some() {
                    return Err("RRULE BYSETPOS is duplicated".to_string());
                }
                let values = parse_signed_list(value, 1, 366)?;
                if values.len() > 31 {
                    return Err("RRULE BYSETPOS accepts at most 31 positions".to_string());
                }
                by_set_pos = Some(values);
            }
            other => return Err(format!("unsupported RRULE part: {other}")),
        }
    }
    let Some(freq) = freq else {
        return Err("RRULE FREQ is required".to_string());
    };
    if count.is_some() && until.is_some() {
        return Err("RRULE COUNT and UNTIL cannot coexist".to_string());
    }
    let wkst = wkst.unwrap_or(1);
    let spec = RRuleSpec {
        freq,
        interval: interval.unwrap_or(1),
        count,
        until,
        wkst,
        by_second,
        by_minute,
        by_hour,
        by_day,
        by_month_day,
        by_year_day,
        by_week_no,
        by_month,
        by_set_pos,
    };
    validate_rule_combinations(&spec)?;
    Ok(spec)
}

fn validate_rule_combinations(spec: &RRuleSpec) -> Result<(), String> {
    let has_ordinal_by_day = spec
        .by_day
        .as_ref()
        .map_or(false, |days| days.iter().any(|day| day.ordinal.is_some()));
    if spec.by_month_day.is_some()
        || has_ordinal_by_day
    {
        if !matches!(spec.freq, Frequency::Monthly | Frequency::Yearly) {
            return Err(
                "BYMONTHDAY and ordinal BYDAY require MONTHLY or YEARLY".to_string(),
            );
        }
    }
    if (spec.by_year_day.is_some() || spec.by_week_no.is_some())
        && spec.freq != Frequency::Yearly
    {
        return Err("BYYEARDAY and BYWEEKNO require YEARLY".to_string());
    }
    if has_ordinal_by_day && spec.by_week_no.is_some() {
        return Err("ordinal BYDAY cannot combine with BYWEEKNO".to_string());
    }
    if spec.by_set_pos.is_some()
        && spec.by_second.is_none()
        && spec.by_minute.is_none()
        && spec.by_hour.is_none()
        && spec.by_day.is_none()
        && spec.by_month_day.is_none()
        && spec.by_year_day.is_none()
        && spec.by_week_no.is_none()
        && spec.by_month.is_none()
    {
        return Err("BYSETPOS requires another BY part".to_string());
    }
    Ok(())
}

fn candidate_count_bound(spec: &RRuleSpec) -> usize {
    let mut bound = 1usize;
    for len in [
        spec.by_second.as_ref().map(Vec::len),
        spec.by_minute.as_ref().map(Vec::len),
        spec.by_hour.as_ref().map(Vec::len),
        spec.by_day.as_ref().map(Vec::len),
        spec.by_month_day.as_ref().map(Vec::len),
        spec.by_year_day.as_ref().map(Vec::len),
        spec.by_week_no.as_ref().map(Vec::len),
        spec.by_month.as_ref().map(Vec::len),
    ]
    .into_iter()
    .flatten()
    {
        bound = bound.saturating_mul(len);
    }
    bound
}

fn parse_positive_u32(value: &str) -> Result<u32, String> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err("RRULE interval must be a positive integer".to_string());
    }
    let parsed: u32 = value
        .parse()
        .map_err(|_| "RRULE interval is out of range".to_string())?;
    if parsed == 0 {
        return Err("RRULE interval must be positive".to_string());
    }
    Ok(parsed)
}

fn parse_until(value: &str) -> Result<DateTime<Utc>, String> {
    if value.len() != 16 || value.as_bytes()[8] != b'T' || !value.ends_with('Z') {
        return Err("RRULE UNTIL must be an absolute UTC date-time ending in Z".to_string());
    }
    let local = NaiveDateTime::parse_from_str(&value[..15], "%Y%m%dT%H%M%S")
        .map_err(|_| "RRULE UNTIL is not a valid date-time".to_string())?;
    let parsed = Utc.from_utc_datetime(&local);
    if !(100..=9999).contains(&parsed.year()) {
        return Err("RRULE UNTIL year must be between 0100 and 9999".to_string());
    }
    Ok(parsed)
}

fn parse_weekday(value: &str) -> Result<u8, String> {
    match value {
        "MO" => Ok(1),
        "TU" => Ok(2),
        "WE" => Ok(3),
        "TH" => Ok(4),
        "FR" => Ok(5),
        "SA" => Ok(6),
        "SU" => Ok(7),
        _ => Err(format!("invalid RRULE weekday: {value}")),
    }
}

fn parse_by_day(value: &str) -> Result<Vec<ByDay>, String> {
    let mut result = Vec::new();
    let mut seen = BTreeSet::new();
    for part in value.split(',') {
        if part.len() < 2 {
            return Err("RRULE BYDAY entry is invalid".to_string());
        }
        let (ordinal_text, weekday_text) = part.split_at(part.len() - 2);
        let weekday = parse_weekday(weekday_text)?;
        let ordinal = if ordinal_text.is_empty() {
            None
        } else {
            let parsed: i32 = ordinal_text
                .parse()
                .map_err(|_| "RRULE BYDAY ordinal is invalid".to_string())?;
            if parsed == 0 || !(-53..=53).contains(&parsed) {
                return Err("RRULE BYDAY ordinal is out of range".to_string());
            }
            Some(parsed)
        };
        let key = (ordinal, weekday);
        if !seen.insert(key) {
            return Err("RRULE BYDAY entries must be unique".to_string());
        }
        result.push(ByDay { ordinal, weekday });
    }
    Ok(result)
}

fn parse_int_list(value: &str, min: i32, max: Option<i32>) -> Result<Vec<i32>, String> {
    let mut values = Vec::new();
    let mut seen = BTreeSet::new();
    for part in value.split(',') {
        let parsed: i32 = part
            .parse()
            .map_err(|_| "RRULE list value must be an integer".to_string())?;
        if parsed < min || max.is_some_and(|maximum| parsed > maximum) {
            return Err("RRULE list value is out of range".to_string());
        }
        if !seen.insert(parsed) {
            return Err("RRULE list values must be unique".to_string());
        }
        values.push(parsed);
    }
    if values.is_empty() {
        return Err("RRULE list must not be empty".to_string());
    }
    Ok(values)
}

fn parse_signed_list(value: &str, magnitude_min: i32, magnitude_max: i32) -> Result<Vec<i32>, String> {
    let mut values = Vec::new();
    let mut seen = BTreeSet::new();
    for part in value.split(',') {
        let parsed: i32 = part
            .parse()
            .map_err(|_| "RRULE list value must be an integer".to_string())?;
        if parsed == 0 || parsed.abs() < magnitude_min || parsed.abs() > magnitude_max {
            return Err("RRULE list value is out of range".to_string());
        }
        if !seen.insert(parsed) {
            return Err("RRULE list values must be unique".to_string());
        }
        values.push(parsed);
    }
    if values.is_empty() {
        return Err("RRULE list must not be empty".to_string());
    }
    Ok(values)
}

fn iso_weekday(weekday: Weekday) -> u8 {
    weekday.number_from_monday() as u8
}

fn iso_weekday_to_chrono(weekday: u8) -> Option<Weekday> {
    match weekday {
        1 => Some(Weekday::Mon),
        2 => Some(Weekday::Tue),
        3 => Some(Weekday::Wed),
        4 => Some(Weekday::Thu),
        5 => Some(Weekday::Fri),
        6 => Some(Weekday::Sat),
        7 => Some(Weekday::Sun),
        _ => None,
    }
}

fn start_of_week(date: NaiveDate, wkst: u8) -> NaiveDate {
    let current = iso_weekday(date.weekday());
    let offset = (i64::from(current) - i64::from(wkst)).rem_euclid(7);
    date - Duration::days(offset)
}

fn month_index(year: i32, month: u32) -> i64 {
    i64::from(year) * 12 + i64::from(month) - 1
}

fn year_month_from_index(index: i64) -> Option<(i64, u32)> {
    if index < 0 {
        return None;
    }
    let year = index.div_euclid(12);
    let month = index.rem_euclid(12) + 1;
    (1..=9999).contains(&year).then_some((year, month as u32))
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u32) -> Option<u32> {
    if !(1..=12).contains(&month) {
        return None;
    }
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => return None,
    };
    Some(days)
}

fn resolve_month_day(year: i32, month: u32, days: u32, day: i32) -> Option<NaiveDate> {
    let resolved = if day > 0 {
        day
    } else {
        days as i32 + day + 1
    };
    if resolved < 1 || resolved > days as i32 {
        return None;
    }
    NaiveDate::from_ymd_opt(year, month, resolved as u32)
}

fn resolve_by_day_in_month(year: i32, month: u32, days: u32, entry: ByDay) -> Vec<NaiveDate> {
    let Some(weekday) = iso_weekday_to_chrono(entry.weekday) else {
        return Vec::new();
    };
    let matching: Vec<NaiveDate> = (1..=days)
        .filter_map(|day| NaiveDate::from_ymd_opt(year, month, day))
        .filter(|date| date.weekday() == weekday)
        .collect();
    match entry.ordinal {
        None => matching,
        Some(ordinal) if ordinal > 0 => matching
            .get((ordinal - 1) as usize)
            .copied()
            .into_iter()
            .collect(),
        Some(ordinal) => {
            let index = matching.len() as i32 + ordinal;
            if index < 0 {
                Vec::new()
            } else {
                matching.get(index as usize).copied().into_iter().collect()
            }
        }
    }
}

fn resolve_by_day_in_year_or_month(
    year: i32,
    month: u32,
    days: u32,
    entry: ByDay,
) -> Vec<NaiveDate> {
    resolve_by_day_in_month(year, month, days, entry)
}

fn iso_weeks_in_year(year: i32) -> u32 {
    NaiveDate::from_ymd_opt(year, 12, 28)
        .and_then(|date| date.iso_week().week().into())
        .unwrap_or(52)
}

fn dates_in_iso_week(year: i32, week: u32) -> Vec<NaiveDate> {
    let Some(first) = NaiveDate::from_isoywd_opt(year, week, Weekday::Mon) else {
        return Vec::new();
    };
    (0..7)
        .filter_map(|offset| first.checked_add_signed(Duration::days(offset)))
        .collect()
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
    fn weekly_by_day_uses_tzid_and_weekday_set() {
        let rule = RRule::parse(
            "DTSTART;TZID=Asia/Shanghai:20990101T090000\nRRULE:FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR",
        )
        .expect("rule");
        // 2099-01-01 is a Thursday 09:00 Shanghai = 01:00 UTC.
        assert_eq!(rule.dtstart_utc, utc("2099-01-01T01:00:00Z"));
        let next = rule
            .next_after(utc("2099-01-01T01:00:00Z"))
            .expect("next");
        assert_eq!(next, utc("2099-01-02T01:00:00Z"));
    }

    #[test]
    fn daily_rule_honours_count_and_interval() {
        let rule = RRule::parse(
            "DTSTART:20990101T000000Z\nRRULE:FREQ=DAILY;INTERVAL=2;COUNT=3",
        )
        .expect("rule");
        assert_eq!(rule.next_after(utc("2099-01-01T00:00:00Z")), Some(utc("2099-01-03T00:00:00Z")));
        assert_eq!(rule.next_after(utc("2099-01-03T00:00:00Z")), Some(utc("2099-01-05T00:00:00Z")));
        assert_eq!(rule.next_after(utc("2099-01-05T00:00:00Z")), None);
        assert_eq!(rule.previous_at_or_before(utc("2099-01-04T00:00:00Z")), Some(utc("2099-01-03T00:00:00Z")));
    }

    #[test]
    fn monthly_rule_handles_ordinal_by_day() {
        let rule = RRule::parse(
            "DTSTART:20990101T090000Z\nRRULE:FREQ=MONTHLY;BYDAY=1MO",
        )
        .expect("rule");
        let next = rule
            .next_after(utc("2099-01-31T09:00:00Z"))
            .expect("next");
        assert_eq!(next, utc("2099-02-02T09:00:00Z"));
    }

    #[test]
    fn rejects_invalid_rrule_shapes() {
        assert!(RRule::parse("DTSTART:20990101T090000\nRRULE:FREQ=DAILY").is_err());
        assert!(RRule::parse(
            "DTSTART:20990101T090000Z\nRRULE:FREQ=DAILY;BYSECOND=1,2"
        )
        .is_err());
        assert!(RRule::parse(
            "DTSTART:20990101T090000Z\nRRULE:FREQ=DAILY;COUNT=2;UNTIL=20991231T000000Z"
        )
        .is_err());
        assert!(RRule::parse(
            "DTSTART:20990101T090000Z\nRRULE:FREQ=HOURLY;BYHOUR=9"
        )
        .is_err());
    }
}
