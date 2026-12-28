use acloud::prelude::*;

use crate::mime;

const EARLIEST: i64 = 315_532_800;
const DAY: i64 = 86_400;

fn of_line(envelope: &str) -> Option<i64> {
    let words: Vec<&str> = envelope.split_whitespace().collect();
    let time = words
        .iter()
        .position(|word| word.matches(':').count() == 2)?;
    let (month, day) = (words.get(time.checked_sub(2)?)?, words.get(time - 1)?);
    let zone = words[time + 1..]
        .iter()
        .find(|word| word.starts_with(['+', '-']));
    let year = words[time + 1..]
        .iter()
        .find(|word| word.len() == 4 && word.bytes().all(|byte| byte.is_ascii_digit()))?;
    let date = format!(
        "{day} {month} {year} {} {}",
        words[time],
        zone.unwrap_or(&"+0000")
    );
    mime::moment(&date)
}

fn received(head: &[u8]) -> Option<i64> {
    let line = mime::uppermost(head, "Received")?;
    let (_, date) = line.rsplit_once(';')?;
    mime::moment(date.trim())
}

pub fn read(head: &[u8], own: Option<i64>, line: &str, now: Timestamp) -> Option<Timestamp> {
    let is_sound = |at: &i64| (EARLIEST..=now.unix_seconds()).contains(at);
    let written = of_line(line).filter(is_sound);
    let own = own
        .filter(is_sound)
        .filter(|at| written.is_none_or(|written| *at <= written + DAY));
    let at = received(head).filter(is_sound).or(own).or(written)?;
    Some(Timestamp::from_unix_seconds(at))
}
