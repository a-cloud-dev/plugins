use acloud::db;
use acloud::prelude::*;

const TODAY: &str = "SELECT to_char(now() AT TIME ZONE $1, 'YYYY-MM-DD')";
const MONTHS: [u32; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

pub fn today(zone: &str) -> Result<String> {
    let zone = if zone.is_empty() { "UTC" } else { zone };
    let found: Option<(String,)> = db::statement(TODAY).bind(zone.to_owned()).one()?;
    found
        .map(|(day,)| day)
        .ok_or_else(|| Error::internal("the database told no day"))
}

pub fn is_day(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let [year, month, day] = parts.as_slice() else {
        return false;
    };
    if (year.len(), month.len(), day.len()) != (4, 2, 2) {
        return false;
    }
    let (Ok(year), Ok(month), Ok(day)) = (
        year.parse::<u32>(),
        month.parse::<usize>(),
        day.parse::<u32>(),
    ) else {
        return false;
    };
    let is_leap = year.is_multiple_of(4) && !year.is_multiple_of(100) || year.is_multiple_of(400);
    let most = match MONTHS.get(month.wrapping_sub(1)) {
        Some(28) if is_leap => 29,
        Some(most) => *most,
        None => return false,
    };
    (1900..=2200).contains(&year) && (1..=most).contains(&day)
}
