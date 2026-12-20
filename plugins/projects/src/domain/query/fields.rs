use chrono::{DateTime, Datelike, NaiveDate};

use super::QueryError;
use super::ast::{Func, Value};

const DAY: i64 = 86_400;

pub fn priority_of(text: &str) -> Result<i32, QueryError> {
    match text.to_lowercase().as_str() {
        "lowest" => Ok(1),
        "low" => Ok(2),
        "medium" => Ok(3),
        "high" => Ok(4),
        "highest" => Ok(5),
        other => other
            .parse::<i32>()
            .ok()
            .filter(|n| (1..=5).contains(n))
            .ok_or_else(|| QueryError::new(format!("unknown priority {text}"), 0)),
    }
}

pub fn category_of(text: &str) -> Result<&'static str, QueryError> {
    match text.to_lowercase().replace([' ', '_', '-'], "").as_str() {
        "todo" => Ok("todo"),
        "inprogress" | "progress" => Ok("progress"),
        "done" => Ok("done"),
        _ => Err(QueryError::new(
            format!("unknown status category {text}"),
            0,
        )),
    }
}

pub fn text_of(value: &Value) -> Result<&str, QueryError> {
    match value {
        Value::Text(text) => Ok(text),
        Value::Func(_) => Err(QueryError::new("a function does not fit this field", 0)),
    }
}

fn midnight(seconds: i64) -> i64 {
    seconds.div_euclid(DAY) * DAY
}

fn relative(text: &str, now: i64) -> Option<i64> {
    let sign = match text.chars().next()? {
        '-' => -1,
        '+' => 1,
        _ => return None,
    };
    let unit = text.chars().last()?;
    let amount: i64 = text.get(1..text.len() - 1)?.parse().ok()?;
    let seconds = match unit {
        'h' => 3_600,
        'd' => DAY,
        'w' => 7 * DAY,
        'm' => 30 * DAY,
        _ => return None,
    };
    Some(now + sign * amount.min(100_000) * seconds)
}

pub fn moment(value: &Value, now: i64) -> Result<i64, QueryError> {
    match value {
        Value::Func(Func::Now) => Ok(now),
        Value::Func(Func::StartOfDay) => Ok(midnight(now)),
        Value::Func(Func::EndOfDay) => Ok(midnight(now) + DAY - 1),
        Value::Func(Func::StartOfWeek) => {
            let date = DateTime::from_timestamp(now, 0).map(|d| d.date_naive());
            let back = date.map_or(0, |d| i64::from(d.weekday().num_days_from_monday()));
            Ok(midnight(now) - back * DAY)
        }
        Value::Func(Func::StartOfMonth) => {
            let date = DateTime::from_timestamp(now, 0).map(|d| d.date_naive());
            date.and_then(|d| NaiveDate::from_ymd_opt(d.year(), d.month(), 1))
                .and_then(|d| d.and_hms_opt(0, 0, 0))
                .map(|d| d.and_utc().timestamp())
                .ok_or_else(|| QueryError::new("date out of range", 0))
        }
        Value::Func(_) => Err(QueryError::new("this function does not give a date", 0)),
        Value::Text(text) => {
            if let Some(moment) = relative(text, now) {
                return Ok(moment);
            }
            NaiveDate::parse_from_str(text, "%Y-%m-%d")
                .ok()
                .and_then(|d| d.and_hms_opt(0, 0, 0))
                .map(|d| d.and_utc().timestamp())
                .ok_or_else(|| {
                    QueryError::new(format!("{text} is not a date, use YYYY-MM-DD or -7d"), 0)
                })
        }
    }
}

pub fn date_text(seconds: i64) -> String {
    DateTime::from_timestamp(seconds, 0)
        .map_or_else(String::new, |d| d.format("%Y-%m-%d").to_string())
}

pub const fn day_seconds() -> i64 {
    DAY
}
