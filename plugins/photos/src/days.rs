use acloud::db::statement;
use acloud::prelude::*;

pub const DAY: i64 = 86_400;
const YEARS_BACK: i64 = 100;
const DAYS_AROUND: i64 = 3;

pub fn from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let shifted = (month + 9) % 12;
    let of_year = (153 * shifted + 2) / 5 + day - 1;
    era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
}

pub fn wall_clock(
    (year, month, day): (i64, i64, i64),
    (hour, minute, second): (i64, i64, i64),
) -> Option<i64> {
    let is_moment = (1826..=2200).contains(&year)
        && (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && (0..24).contains(&hour)
        && (0..60).contains(&minute)
        && (0..=60).contains(&second);
    is_moment.then(|| from_civil(year, month, day) * DAY + hour * 3600 + minute * 60 + second)
}

pub fn parsed(text: &str) -> Option<i64> {
    let numbers: Vec<i64> = text
        .get(..19)?
        .split(|sign: char| !sign.is_ascii_digit())
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    let [year, month, day, hour, minute, second] = numbers[..] else {
        return None;
    };
    wall_clock((year, month, day), (hour, minute, second))
}

pub fn today() -> Result<i64> {
    let zone = me()?.time_zone.unwrap_or_else(|| "UTC".to_owned());
    let today: Option<(i64,)> =
        statement(r#"SELECT floor(extract(epoch FROM $1 AT TIME ZONE $2) / 86400)::bigint"#)
            .bind(Timestamp::now())
            .bind(zone)
            .one()?;
    today
        .map(|(day,)| day)
        .ok_or_else(|| Error::internal("no day"))
}

pub fn civil(day: i64) -> (i64, i64, i64) {
    let shifted = day + 719_468;
    let era = shifted.div_euclid(146_097);
    let of_era = shifted.rem_euclid(146_097);
    let of_years = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * of_years + of_years / 4 - of_years / 100);
    let part = (5 * of_year + 2) / 153;
    let month = if part < 10 { part + 3 } else { part - 9 };
    let year = of_years + era * 400 + i64::from(month <= 2);
    (year, month, of_year - (153 * part + 2) / 5 + 1)
}

pub fn years_ago(today: i64) -> Vec<i64> {
    let (year, month, day) = civil(today);
    (1..=YEARS_BACK)
        .flat_map(|back| {
            let then = from_civil(year - back, month, day);
            then - DAYS_AROUND..=then + DAYS_AROUND
        })
        .collect()
}
