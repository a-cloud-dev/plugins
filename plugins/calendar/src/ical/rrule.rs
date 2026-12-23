use chrono::{NaiveDate, NaiveDateTime};

use super::model::{Frequency, NDay, RecurrenceRule, Weekday};
use super::time::{When, format_local, local_of, parse_local};
use acloud::{Error, Result};

const WEEKDAYS: [(&str, Weekday); 7] = [
    ("MO", Weekday::Mo),
    ("TU", Weekday::Tu),
    ("WE", Weekday::We),
    ("TH", Weekday::Th),
    ("FR", Weekday::Fr),
    ("SA", Weekday::Sa),
    ("SU", Weekday::Su),
];

const FREQUENCIES: [(&str, Frequency); 7] = [
    ("YEARLY", Frequency::Yearly),
    ("MONTHLY", Frequency::Monthly),
    ("WEEKLY", Frequency::Weekly),
    ("DAILY", Frequency::Daily),
    ("HOURLY", Frequency::Hourly),
    ("MINUTELY", Frequency::Minutely),
    ("SECONDLY", Frequency::Secondly),
];

fn bad(reason: &str) -> Error {
    super::invalid("recurrence", reason)
}

fn weekday(code: &str) -> Option<Weekday> {
    WEEKDAYS
        .iter()
        .find(|(name, _)| *name == code)
        .map(|(_, day)| *day)
}

fn weekday_code(day: Weekday) -> &'static str {
    WEEKDAYS
        .iter()
        .find(|(_, found)| *found == day)
        .map_or("MO", |(name, _)| name)
}

fn numbers<T: std::str::FromStr>(text: &str) -> Result<Vec<T>> {
    text.split(',')
        .map(|part| {
            part.trim_start_matches('+')
                .parse()
                .map_err(|_| bad("a number is invalid"))
        })
        .collect()
}

fn nday(text: &str) -> Result<NDay> {
    let split = text
        .len()
        .checked_sub(2)
        .ok_or_else(|| bad("a weekday is invalid"))?;
    let (nth, code) = text
        .split_at_checked(split)
        .ok_or_else(|| bad("a weekday is invalid"))?;
    let day = weekday(code).ok_or_else(|| bad("a weekday is invalid"))?;
    let nth_of_period = if nth.is_empty() {
        None
    } else {
        Some(
            nth.trim_start_matches('+')
                .parse()
                .map_err(|_| bad("a weekday is invalid"))?,
        )
    };
    Ok(NDay { day, nth_of_period })
}

fn until_local(value: &str, when: &When) -> Result<String> {
    let trimmed = value.trim_end_matches('Z');
    let parsed = NaiveDateTime::parse_from_str(trimmed, "%Y%m%dT%H%M%S")
        .or_else(|_| {
            NaiveDate::parse_from_str(trimmed, "%Y%m%d")
                .map(|date| date.and_hms_opt(0, 0, 0).unwrap_or_default())
        })
        .map_err(|_| bad("UNTIL is invalid"))?;
    if !value.ends_with('Z') {
        return Ok(format_local(parsed));
    }
    let zone = when.zone_name();
    let seconds = parsed.and_utc().timestamp();
    Ok(format_local(local_of(zone.as_deref(), seconds)))
}

pub fn parse(value: &str, when: &When) -> Result<RecurrenceRule> {
    let mut rule = RecurrenceRule {
        frequency: Frequency::Daily,
        interval: None,
        first_day_of_week: None,
        by_day: None,
        by_month_day: None,
        by_month: None,
        by_year_day: None,
        by_week_no: None,
        by_hour: None,
        by_minute: None,
        by_set_position: None,
        count: None,
        until: None,
    };
    let mut has_frequency = false;
    for part in value.split(';').filter(|part| !part.is_empty()) {
        let (key, text) = part
            .split_once('=')
            .ok_or_else(|| bad("a rule part has no value"))?;
        match key.to_ascii_uppercase().as_str() {
            "FREQ" => {
                rule.frequency = FREQUENCIES
                    .iter()
                    .find(|(name, _)| *name == text.to_ascii_uppercase())
                    .map(|(_, frequency)| *frequency)
                    .ok_or_else(|| bad("the frequency is invalid"))?;
                has_frequency = true;
            }
            "INTERVAL" => {
                rule.interval = Some(text.parse().map_err(|_| bad("INTERVAL is invalid"))?)
            }
            "COUNT" => rule.count = Some(text.parse().map_err(|_| bad("COUNT is invalid"))?),
            "UNTIL" => rule.until = Some(until_local(text, when)?),
            "WKST" => {
                rule.first_day_of_week = Some(weekday(text).ok_or_else(|| bad("WKST is invalid"))?)
            }
            "BYDAY" => rule.by_day = Some(text.split(',').map(nday).collect::<Result<_>>()?),
            "BYMONTHDAY" => rule.by_month_day = Some(numbers(text)?),
            "BYMONTH" => rule.by_month = Some(text.split(',').map(str::to_owned).collect()),
            "BYYEARDAY" => rule.by_year_day = Some(numbers(text)?),
            "BYWEEKNO" => rule.by_week_no = Some(numbers(text)?),
            "BYHOUR" => rule.by_hour = Some(numbers(text)?),
            "BYMINUTE" => rule.by_minute = Some(numbers(text)?),
            "BYSETPOS" => rule.by_set_position = Some(numbers(text)?),
            _ => {}
        }
    }
    has_frequency
        .then_some(rule)
        .ok_or_else(|| bad("the rule has no frequency"))
}

fn join<T: ToString>(items: &[T]) -> String {
    items
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

pub fn format(rule: &RecurrenceRule, when: &When) -> Result<String> {
    let name = FREQUENCIES
        .iter()
        .find(|(_, found)| *found == rule.frequency)
        .map_or("DAILY", |(name, _)| name);
    let mut parts = vec![format!("FREQ={name}")];
    if let Some(interval) = rule.interval.filter(|interval| *interval > 1) {
        parts.push(format!("INTERVAL={interval}"));
    }
    if let Some(day) = rule.first_day_of_week {
        parts.push(format!("WKST={}", weekday_code(day)));
    }
    if let Some(days) = &rule.by_day {
        let texts: Vec<String> = days
            .iter()
            .map(|day| {
                format!(
                    "{}{}",
                    day.nth_of_period
                        .map_or(String::new(), |nth| nth.to_string()),
                    weekday_code(day.day)
                )
            })
            .collect();
        parts.push(format!("BYDAY={}", texts.join(",")));
    }
    let lists: [(&str, Option<String>); 7] = [
        ("BYMONTHDAY", rule.by_month_day.as_deref().map(join)),
        (
            "BYMONTH",
            rule.by_month.as_deref().map(|months| months.join(",")),
        ),
        ("BYYEARDAY", rule.by_year_day.as_deref().map(join)),
        ("BYWEEKNO", rule.by_week_no.as_deref().map(join)),
        ("BYHOUR", rule.by_hour.as_deref().map(join)),
        ("BYMINUTE", rule.by_minute.as_deref().map(join)),
        ("BYSETPOS", rule.by_set_position.as_deref().map(join)),
    ];
    for (key, value) in lists {
        if let Some(value) = value.filter(|value| !value.is_empty()) {
            parts.push(format!("{key}={value}"));
        }
    }
    if let Some(count) = rule.count {
        parts.push(format!("COUNT={count}"));
    }
    if let Some(until) = &rule.until {
        parts.push(format!("UNTIL={}", when.until_value(parse_local(until)?)));
    }
    Ok(parts.join(";"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn berlin() -> When {
        When::Zoned(
            "Europe/Berlin".into(),
            parse_local("2026-03-02T09:00:00").unwrap(),
        )
    }

    #[test]
    fn a_rule_round_trips() {
        let text = "FREQ=MONTHLY;INTERVAL=2;BYDAY=2TU,-1FR;BYMONTH=3,6;COUNT=12";
        let rule = parse(text, &berlin()).unwrap();
        assert_eq!(rule.by_day.as_ref().unwrap()[1].nth_of_period, Some(-1));
        assert_eq!(format(&rule, &berlin()).unwrap(), text);
    }

    #[test]
    fn until_is_shown_in_the_event_zone_and_written_in_utc() {
        let rule = parse("FREQ=DAILY;UNTIL=20260310T075959Z", &berlin()).unwrap();
        assert_eq!(rule.until.as_deref(), Some("2026-03-10T08:59:59"));
        assert_eq!(
            format(&rule, &berlin()).unwrap(),
            "FREQ=DAILY;UNTIL=20260310T075959Z"
        );
        let all_day = When::Date(NaiveDate::from_ymd_opt(2026, 3, 2).unwrap());
        let by_date = parse("FREQ=DAILY;UNTIL=20260310", &all_day).unwrap();
        assert_eq!(
            format(&by_date, &all_day).unwrap(),
            "FREQ=DAILY;UNTIL=20260310"
        );
    }

    #[test]
    fn broken_rules_are_refused_and_unknown_parts_ignored() {
        assert!(parse("COUNT=3", &berlin()).is_err());
        assert!(parse("FREQ=SOMETIMES", &berlin()).is_err());
        assert!(parse("FREQ=WEEKLY;BYDAY=XX", &berlin()).is_err());
        assert!(parse("FREQ=WEEKLY;BYSECOND=5;RSCALE=GREGORIAN", &berlin()).is_ok());
    }
}
