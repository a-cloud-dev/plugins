use acloud::prelude::*;

use crate::access;
use crate::tables::Rule;
use crate::zone::{self, Clock};
use crate::{dates, fail};

const LONGEST_ZONE: usize = 64;
const THERE: &str = r#"SELECT to_char(to_timestamp($1) AT TIME ZONE $2, 'YYYY-MM-DD'),
  cast(to_char(to_timestamp($1) AT TIME ZONE $2, 'HH24') AS bigint)"#;

struct Local {
    date: String,
    hour: i64,
}

fn there(zone: &str) -> Result<Local> {
    crate::once::of(format!("clock:{zone}"), || {
        let found: Option<(String, i64)> = acloud::db::statement(THERE)
            .bind(zone::here().now)
            .bind(zone.to_owned())
            .one()?;
        found.ok_or_else(fail::not_found)
    })
    .map(|(date, hour)| Local { date, hour })
}

impl Rule {
    pub fn as_maker<T>(&self, work: impl FnOnce() -> T) -> Result<T> {
        let clock = Clock::at(zone::here().now, &self.zone)?;
        Ok(zone::within(clock, || {
            access::acting_as(&self.created_by, work)
        }))
    }
}

pub fn checked(hour: i32, zone: &str) -> Result<(i32, String)> {
    let is_plain = |c: char| c.is_ascii_alphanumeric() || "/_+-".contains(c);
    let fits = !zone.is_empty() && zone.len() <= LONGEST_ZONE && zone.chars().all(is_plain);
    let wrong = || {
        fail::invalid(
            "Choose an hour of the day and a time zone.",
            "Bitte eine Stunde des Tages und eine Zeitzone wählen.",
        )
    };
    if !fits || !(0..24).contains(&hour) {
        return Err(wrong());
    }
    there(zone).map_err(|_| wrong())?;
    Ok((hour, zone.to_owned()))
}

pub fn already(hour: i32, zone: &str) -> Result<Option<String>> {
    let now = there(zone)?;
    Ok((now.hour >= i64::from(hour)).then_some(now.date))
}

pub fn due(rule: &mut Rule) -> Result<bool> {
    let Some(date) = already(rule.hour, &rule.zone)? else {
        return Ok(false);
    };
    if rule.ran_on.as_ref() == Some(&date) {
        return Ok(false);
    }
    let day = dates::parse_date(&date).map(dates::weekday);
    rule.ran_on = Some(date);
    Ok(rule.days.0.is_empty() || day.is_some_and(|day| rule.days.0.contains(&day)))
}
