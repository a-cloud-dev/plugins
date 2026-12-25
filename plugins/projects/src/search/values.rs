use acloud::directory::{self, PartyKind};

use super::QueryError;
use super::ast::{Func, Value};
use crate::dates::{self, DAY};
use crate::{access, names, zone};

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
        Value::Empty => Err(QueryError::new(
            "empty does not fit here",
            "empty passt hier nicht",
            0,
        )),
        Value::Func(..) => Err(QueryError::new(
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
        .ok_or_else(|| {
            QueryError::new(
                "a number is expected here",
                "Hier wird eine Zahl erwartet",
                0,
            )
        })
}

fn candidates(name: &str) -> acloud::Result<Vec<(String, String)>> {
    if access::is_acting() {
        return names::alike(name);
    }
    let found = directory::find(crate::input::to_find(name), 50)?.into_iter();
    let people = found.filter(|party| party.kind == PartyKind::User);
    let people: Vec<_> = people.map(|party| (party.id, party.name)).collect();
    let named = people
        .iter()
        .filter(|(_, held)| held.eq_ignore_ascii_case(name));
    for (id, name) in named {
        names::met(id, name)?;
    }
    Ok(people)
}

fn at_address(text: String) -> Result<Vec<String>, QueryError> {
    if names::must_be_written_out() {
        return Err(QueryError::new(
            format!("write the name of the person instead of {text}"),
            format!("Bitte den Namen der Person statt {text} schreiben"),
            0,
        ));
    }
    let found = names::at_address(&text).ok().flatten();
    Ok(vec![found.map_or(text, |party| party.id)])
}

pub fn people_of(value: &Value) -> Result<Vec<String>, QueryError> {
    if matches!(value, Value::Func(Func::CurrentUser, _)) {
        return Ok(vec![access::person()]);
    }
    let name = text_of(value)?.to_owned();
    if name.contains('@') {
        return at_address(name);
    }
    let lower = name.to_lowercase();
    let mut ids: Vec<String> = candidates(&name)
        .unwrap_or_default()
        .into_iter()
        .filter(|(_, name)| name.to_lowercase() == lower)
        .map(|(id, _)| id)
        .collect();
    ids.push(name);
    Ok(ids)
}

fn relative(text: &str, now: i64) -> Option<i64> {
    let (sign, text) = match text.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, text.strip_prefix('+').unwrap_or(text)),
    };
    let unit = text.chars().last()?;
    let amount: u32 = text.strip_suffix(unit)?.parse().ok()?;
    let amount = sign * i64::from(amount.min(100_000));
    let seconds = match unit {
        'm' => 60,
        'h' => 3_600,
        'd' => DAY,
        'w' => 7 * DAY,
        'M' => return Some(dates::months_on(now, amount)),
        'y' => return Some(dates::months_on(now, amount * 12)),
        _ => return None,
    };
    Some(now + amount * seconds)
}

fn started(func: Func, now: i64, shift: i64) -> Option<(i64, bool)> {
    let day = now.div_euclid(DAY) * DAY;
    let week = dates::start_of_week(now);
    let month = |by: i64| dates::start_of_month(now, by);
    let year = |by: i64| dates::start_of_month(now, by * 12 - dates::month_of(now) + 1);
    Some(match func {
        Func::Now => (now, false),
        Func::StartOfDay => (day + shift * DAY, false),
        Func::EndOfDay => (day + (shift + 1) * DAY, true),
        Func::StartOfWeek => (week + shift * 7 * DAY, false),
        Func::EndOfWeek => (week + (shift + 1) * 7 * DAY, true),
        Func::StartOfMonth => (month(shift), false),
        Func::EndOfMonth => (month(shift + 1), true),
        Func::StartOfYear => (year(shift), false),
        Func::EndOfYear => (year(shift + 1), true),
        _ => return None,
    })
}

pub fn minutes_of(value: &Value) -> Result<f64, QueryError> {
    let text = text_of(value)?;
    let mut total = 0.0;
    for part in text.split_whitespace() {
        let digits = part.trim_end_matches(|c: char| c.is_ascii_alphabetic());
        let each = match &part[digits.len()..] {
            "" | "m" => 1.0,
            "h" => 60.0,
            "d" => 480.0,
            "w" => 2_400.0,
            _ => return Err(bad_length(text)),
        };
        let amount: f64 = digits.parse().map_err(|_| bad_length(text))?;
        total += amount * each;
    }
    Ok(total)
}

fn bad_length(text: &str) -> QueryError {
    QueryError::new(
        format!("{text} is not a length of time, use 2h or 1d 4h"),
        format!("{text} ist keine Dauer, bitte 2h oder 1d 4h verwenden"),
        0,
    )
}

fn bad_date(text: &str) -> QueryError {
    QueryError::new(
        format!("{text} is not a date, use YYYY-MM-DD or -7d"),
        format!("{text} ist kein Datum, bitte JJJJ-MM-TT oder -7d verwenden"),
        0,
    )
}

fn by_function(func: Func, argument: &str, now: i64) -> Result<i64, QueryError> {
    let (now, argument) = match relative(argument, now) {
        Some(moved) if argument.ends_with(['M', 'y']) => (moved, ""),
        _ => (now, argument),
    };
    let steps = argument.trim_start_matches('+').parse::<i64>().ok();
    let shift = steps.unwrap_or(0).clamp(-10_000, 10_000);
    let (at, is_end) = started(func, now, shift).ok_or_else(|| {
        QueryError::new(
            "this function does not give a date",
            "Diese Funktion liefert kein Datum",
            0,
        )
    })?;
    let at = if is_end { at - 1 } else { at };
    if argument.is_empty() || steps.is_some() {
        return Ok(at);
    }
    relative(argument, at).ok_or_else(|| bad_date(argument))
}

pub fn instant(value: &Value, now: i64) -> Result<i64, QueryError> {
    Ok(moment(value, now)? - zone::offset())
}

pub fn moment(value: &Value, now: i64) -> Result<i64, QueryError> {
    match value {
        Value::Func(func, arguments) => {
            by_function(*func, arguments.first().map_or("", String::as_str), now)
        }
        value => {
            let text = text_of(value)?;
            relative(text, now)
                .or_else(|| dates::parse_moment(text))
                .ok_or_else(|| bad_date(text))
        }
    }
}
