use acloud::{Result, Timestamp};

use crate::fail;

pub const DAY: i64 = 86_400;

pub fn now() -> i64 {
    Timestamp::now().unix_seconds()
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let shifted = (month + 9) % 12;
    let of_year = (153 * shifted + 2) / 5 + day - 1;
    let of_day = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    era * 146_097 + of_day - 719_468
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let of_era = days - era * 146_097;
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

pub fn date_text(seconds: i64) -> String {
    let (year, month, day) = civil_from_days(seconds.div_euclid(DAY));
    format!("{year:04}-{month:02}-{day:02}")
}

pub fn month_of(seconds: i64) -> i64 {
    civil_from_days(seconds.div_euclid(DAY)).1
}

pub fn start_of_month(seconds: i64, shift: i64) -> i64 {
    let (year, month, _) = civil_from_days(seconds.div_euclid(DAY));
    let months = year * 12 + month - 1 + shift;
    days_from_civil(months.div_euclid(12), months.rem_euclid(12) + 1, 1) * DAY
}

pub fn start_of_week(seconds: i64) -> i64 {
    let day = seconds.div_euclid(DAY);
    (day - (day + 3).rem_euclid(7)) * DAY
}

pub fn parse_date(text: &str) -> Option<i64> {
    let mut parts = text.split('-');
    let (year, month, day) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() || year.len() != 4 || month.len() > 2 || day.len() > 2 {
        return None;
    }
    let number = |part: &str| {
        part.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| part.parse::<i64>().ok())
            .flatten()
    };
    let (year, month, day) = (number(year)?, number(month)?, number(day)?);
    let seconds = days_from_civil(year, month, day) * DAY;
    (civil_from_days(seconds / DAY) == (year, month, day)).then_some(seconds)
}

const YEAR_2200: i64 = 7_258_118_400;

pub fn is_usual(seconds: i64) -> bool {
    (0..YEAR_2200).contains(&seconds)
}

pub fn checked_date(text: &str) -> Result<String> {
    match parse_date(text) {
        Some(seconds) if is_usual(seconds) => Ok(date_text(seconds)),
        _ => Err(fail::invalid(
            "Use a date like 2026-12-31.",
            "Bitte ein Datum wie 2026-12-31 verwenden.",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_round_trip_and_impossible_ones_are_refused() {
        for text in ["1970-01-01", "2000-02-29", "2026-12-31"] {
            assert_eq!(parse_date(text).map(date_text), Some(text.to_owned()));
        }
        for text in ["2026-02-30", "2026-13-01", "yesterday", "26-01-01"] {
            assert_eq!(parse_date(text), None, "{text}");
        }
        assert_eq!(date_text(start_of_week(0)), "1969-12-29");
        assert_eq!(
            date_text(start_of_month(parse_date("2026-12-22").unwrap_or(0), 0)),
            "2026-12-01"
        );
    }
}
