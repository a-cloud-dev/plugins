use acloud::directory::{self, PartyKind};

use super::QueryError;
use super::ast::{Func, Value};
use crate::access;
use crate::dates::{self, DAY};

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
            .ok_or_else(|| {
                QueryError::new(
                    format!("unknown priority {text}"),
                    format!("Unbekannte Priorität {text}"),
                    0,
                )
            }),
    }
}

pub fn category_of(text: &str) -> Result<&'static str, QueryError> {
    match text.to_lowercase().replace([' ', '_', '-'], "").as_str() {
        "todo" => Ok("todo"),
        "inprogress" | "progress" => Ok("progress"),
        "done" => Ok("done"),
        _ => Err(QueryError::new(
            format!("unknown status category {text}"),
            format!("Unbekannte Statuskategorie {text}"),
            0,
        )),
    }
}

pub fn text_of(value: &Value) -> Result<&str, QueryError> {
    match value {
        Value::Text(text) => Ok(text),
        Value::Func(_) => Err(QueryError::new(
            "a function does not fit this field",
            "Eine Funktion passt nicht zu diesem Feld",
            0,
        )),
    }
}

pub fn number_of(value: &Value) -> Result<f64, QueryError> {
    text_of(value)?
        .parse::<f64>()
        .ok()
        .filter(|p| p.is_finite())
        .ok_or_else(|| QueryError::new("points must be a number", "Punkte sind eine Zahl", 0))
}

pub fn people_of(value: &Value) -> Result<Vec<String>, QueryError> {
    if matches!(value, Value::Func(Func::CurrentUser)) {
        return Ok(vec![access::person()]);
    }
    let name = text_of(value)?.to_owned();
    let lower = name.to_lowercase();
    let found = directory::find(&name, 50).unwrap_or_default();
    let mut ids: Vec<String> = found
        .into_iter()
        .filter(|p| p.kind == PartyKind::User && p.name.to_lowercase() == lower)
        .map(|p| p.id)
        .collect();
    ids.push(name);
    Ok(ids)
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
    let midnight = now.div_euclid(DAY) * DAY;
    match value {
        Value::Func(Func::Now) => Ok(now),
        Value::Func(Func::StartOfDay) => Ok(midnight),
        Value::Func(Func::EndOfDay) => Ok(midnight + DAY - 1),
        Value::Func(Func::StartOfWeek) => Ok(dates::start_of_week(now)),
        Value::Func(Func::StartOfMonth) => Ok(dates::start_of_month(now)),
        Value::Func(_) => Err(QueryError::new(
            "this function does not give a date",
            "Diese Funktion liefert kein Datum",
            0,
        )),
        Value::Text(text) => relative(text, now)
            .or_else(|| dates::parse_date(text))
            .ok_or_else(|| {
                QueryError::new(
                    format!("{text} is not a date, use YYYY-MM-DD or -7d"),
                    format!("{text} ist kein Datum, bitte JJJJ-MM-TT oder -7d verwenden"),
                    0,
                )
            }),
    }
}
