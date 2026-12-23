use std::time::Duration;

use acloud::prelude::*;

pub const DAY: Duration = Duration::from_secs(86_400);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    pub year: i64,
    pub month: u32,
    pub day: u32,
}

fn is_leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn days_in(year: i64, month: u32) -> u32 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Date {
    pub fn new(year: i64, month: u32, day: u32) -> Option<Self> {
        let fits = (1..=12).contains(&month) && (1..=days_in(year, month)).contains(&day);
        fits.then_some(Self { year, month, day })
    }

    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('-');
        let year = parts.next().filter(|year| year.len() == 4)?.parse().ok()?;
        let (month, day) = (two(parts.next()?)?, two(parts.next()?)?);
        parts.next().is_none().then_some(())?;
        Self::new(year, month, day)
    }

    pub fn of(at: Timestamp) -> Self {
        let shifted = at.unix_seconds().div_euclid(86_400) + 719_468;
        let era = shifted.div_euclid(146_097);
        let of_era = shifted.rem_euclid(146_097);
        let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
        let of_year = of_era - (365 * year + year / 4 - year / 100);
        let shifted_month = (5 * of_year + 2) / 153;
        let month = if shifted_month < 10 {
            shifted_month + 3
        } else {
            shifted_month - 9
        };
        Self {
            year: year + era * 400 + i64::from(month <= 2),
            month: month as u32,
            day: (of_year - (153 * shifted_month + 2) / 5 + 1) as u32,
        }
    }

    pub fn number(self) -> i64 {
        let year = self.year - i64::from(self.month <= 2);
        let era = year.div_euclid(400);
        let of_era = year.rem_euclid(400);
        let month = i64::from((self.month + 9) % 12);
        let of_year = (153 * month + 2) / 5 + i64::from(self.day) - 1;
        era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
    }

    pub fn start(self) -> Timestamp {
        Timestamp::from_unix_seconds(self.number() * 86_400)
    }
}

impl std::fmt::Display for Date {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(out, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

fn two(text: &str) -> Option<u32> {
    (text.len() == 2).then(|| text.parse().ok())?
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Yearly {
    pub year: Option<i64>,
    pub month: u32,
    pub day: u32,
}

impl Yearly {
    pub fn parse(text: &str) -> Option<Self> {
        if let Some(rest) = text.strip_prefix("--") {
            let (month, day) = rest.split_once('-')?;
            let found = Date::new(2000, two(month)?, two(day)?)?;
            return Some(Self {
                year: None,
                month: found.month,
                day: found.day,
            });
        }
        let found = Date::parse(text)?;
        Some(Self {
            year: Some(found.year),
            month: found.month,
            day: found.day,
        })
    }

    pub fn within(self, from: Date, to: Date) -> impl Iterator<Item = (Date, Option<i64>)> {
        (from.year..=to.year)
            .filter(move |year| self.year.is_none_or(|born| *year >= born))
            .filter_map(move |year| {
                let day = self.day.min(days_in(year, self.month));
                Date::new(year, self.month, day)
            })
            .filter(move |date| (from..=to).contains(date))
            .map(move |date| (date, self.year.map(|born| date.year - born)))
    }
}

pub fn normal(text: &str) -> Result<String> {
    let text = text.trim();
    let wrong = || Error::invalid("use a date such as 1990-04-12 or --04-12");
    let candidate = match text.len() {
        5 => format!("--{text}"),
        _ => text.to_owned(),
    };
    Yearly::parse(&candidate).ok_or_else(wrong)?;
    Ok(candidate)
}

pub fn stamp(at: Timestamp) -> String {
    let date = Date::of(at);
    let seconds = at.unix_seconds().rem_euclid(86_400);
    let (hours, minutes) = (seconds / 3600, seconds / 60 % 60);
    format!(
        "{:04}{:02}{:02}T{hours:02}{minutes:02}{:02}Z",
        date.year,
        date.month,
        date.day,
        seconds % 60
    )
}

#[cfg(test)]
mod tests {
    use super::{Date, Yearly, normal};

    fn day(text: &str) -> Date {
        Date::parse(text).expect("a date")
    }

    #[test]
    fn days_are_counted_both_ways() {
        for text in ["1970-01-01", "2000-02-29", "1899-12-31", "2026-12-23"] {
            assert_eq!(Date::of(day(text).start()).to_string(), text);
        }
        assert!(Date::parse("2026-02-29").is_none());
    }

    #[test]
    fn a_birthday_repeats_and_counts_the_age() {
        let born = Yearly::parse("1980-04-01").expect("a day");
        let found: Vec<_> = born.within(day("2026-01-01"), day("2027-12-31")).collect();
        assert_eq!(
            found,
            [(day("2026-04-01"), Some(46)), (day("2027-04-01"), Some(47))]
        );
    }

    #[test]
    fn leap_days_move_to_the_28th_and_nobody_is_born_early() {
        let leap = Yearly::parse("--02-29").expect("a day");
        let found: Vec<_> = leap.within(day("2026-02-01"), day("2026-03-31")).collect();
        assert_eq!(found, [(day("2026-02-28"), None)]);
        let later = Yearly::parse("2030-04-01").expect("a day");
        assert_eq!(
            later.within(day("2026-01-01"), day("2026-12-31")).count(),
            0
        );
    }

    #[test]
    fn dates_are_taken_with_and_without_a_year() {
        assert_eq!(normal("04-12").ok().as_deref(), Some("--04-12"));
        assert_eq!(normal(" 1990-04-12").ok().as_deref(), Some("1990-04-12"));
        assert!(normal("12.4.1990").is_err());
    }
}
