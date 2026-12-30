use std::collections::BTreeSet;

use super::Value;
use crate::paper::{Check, Item, Kind};

const MOST_SHORT: usize = 500;
const MOST_LONG: usize = 10_000;
const MOST_WHOLE: usize = 15;
const MOST_PART: usize = 10;
const MOST_FILES: usize = 10;

pub type Wrong = &'static str;

fn is_mail(text: &str) -> bool {
    let Some((name, host)) = text.split_once('@') else {
        return false;
    };
    let is_plain = !text.chars().any(char::is_whitespace) && !host.contains('@');
    is_plain && !name.is_empty() && are_labels(host)
}

fn are_labels(host: &str) -> bool {
    host.contains('.') && host.split('.').all(|label| !label.is_empty())
}

fn is_link(text: &str) -> bool {
    let lower = text.to_lowercase();
    let bare = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
        .unwrap_or(&lower);
    let host = bare.split('/').next().unwrap_or_default();
    !bare.chars().any(char::is_whitespace) && are_labels(host)
}

fn is_phone(text: &str) -> bool {
    let rest = text.strip_prefix('+').unwrap_or(text);
    let is_sign =
        |sign: char| sign.is_ascii_digit() || sign.is_whitespace() || "()/.-".contains(sign);
    rest.chars().all(is_sign) && rest.chars().filter(char::is_ascii_digit).count() >= 5
}

fn is_like_mask(text: &str, mask: &str) -> bool {
    let fits = |(sign, wanted): (char, char)| match wanted {
        '9' => sign.is_ascii_digit(),
        'A' => sign.is_alphabetic(),
        _ => sign == wanted,
    };
    text.chars().count() == mask.chars().count() && text.chars().zip(mask.chars()).all(fits)
}

fn is_like(text: &str, check: &Check) -> bool {
    let is_letter =
        |sign: char| sign.is_alphabetic() || sign.is_whitespace() || "'-".contains(sign);
    match check.like.as_str() {
        "mail" => is_mail(text),
        "link" => is_link(text),
        "phone" => is_phone(text),
        "digits" => text.bytes().all(|byte| byte.is_ascii_digit()),
        "letters" => text.chars().all(is_letter),
        "has" => text.to_lowercase().contains(&check.mask.to_lowercase()),
        "mask" => is_like_mask(text, &check.mask),
        _ => true,
    }
}

fn wrong_like(check: &Check) -> Wrong {
    match check.like.as_str() {
        "mail" => "mail",
        "link" => "link",
        "phone" => "phone",
        "digits" => "digits",
        "letters" => "letters",
        "has" => "has",
        _ => "mask",
    }
}

fn outside(size: f64, check: &Check, wrongs: [Wrong; 2]) -> Option<Wrong> {
    let bound = |text: &str| text.parse::<f64>().ok();
    if bound(&check.low).is_some_and(|low| size < low) {
        return Some(wrongs[0]);
    }
    bound(&check.high)
        .is_some_and(|high| size > high)
        .then_some(wrongs[1])
}

fn counted(count: usize) -> f64 {
    f64::from(u32::try_from(count).unwrap_or(u32::MAX))
}

fn wrong_text(item: &Item, text: &str) -> Option<Wrong> {
    let letters = text.chars().count();
    let most = if item.kind == Kind::Short {
        MOST_SHORT
    } else {
        MOST_LONG
    };
    if letters > most {
        return Some("long");
    }
    outside(
        counted(letters),
        &item.check,
        ["letters.low", "letters.high"],
    )
    .or_else(|| (!is_like(text, &item.check)).then(|| wrong_like(&item.check)))
}

fn is_number(text: &str) -> bool {
    let digits = |part: &str, most: usize| {
        (1..=most).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_digit())
    };
    let plain = text.strip_prefix('-').unwrap_or(text);
    plain.split_once('.').map_or_else(
        || digits(plain, MOST_WHOLE),
        |(whole, part)| digits(whole, MOST_WHOLE) && digits(part, MOST_PART),
    )
}

fn wrong_number(item: &Item, text: &str) -> Option<Wrong> {
    let number = text.parse::<f64>().ok().filter(|_| is_number(text));
    let Some(number) = number else {
        return Some("number");
    };
    if item.check.whole && number.fract() != 0.0 {
        return Some("whole");
    }
    outside(number, &item.check, ["low", "high"])
}

fn wrong_day(check: &Check, text: &str) -> Option<Wrong> {
    if !check.low.is_empty() && text < check.low.as_str() {
        return Some("day.low");
    }
    (!check.high.is_empty() && text > check.high.as_str()).then_some("day.high")
}

fn wrong_place(value: &Value) -> Option<Wrong> {
    let place = value.place.as_ref()?;
    let needed = [&place.street, &place.postcode, &place.city];
    let is_open = needed.iter().any(|part| part.trim().is_empty());
    is_open.then_some("place")
}

pub fn wrong_with(item: &Item, value: &Value) -> Option<Wrong> {
    if value.is_empty() {
        return (item.needed && item.has_choice()).then_some("needed");
    }
    let is_open = |row: &str| value.lines.get(row).is_none_or(Vec::is_empty);
    if item.kind == Kind::Grid
        && item.needed
        && item.has_choice()
        && item.rows.iter().any(|row| is_open(&row.id))
    {
        return Some("needed.rows");
    }
    let text = value.text.as_deref().unwrap_or_default().trim();
    match item.kind {
        Kind::Short | Kind::Long => wrong_text(item, text),
        Kind::Number => wrong_number(item, text),
        Kind::Date | Kind::Time => wrong_day(&item.check, text),
        Kind::Many => {
            let count = value.picks.len() + usize::from(value.other.is_some());
            outside(counted(count), &item.check, ["count.low", "count.high"])
        }
        Kind::Address => wrong_place(value),
        _ => None,
    }
}

fn is_day(text: &str) -> bool {
    text.len() == 10 && text.parse::<chrono::NaiveDate>().is_ok()
}

fn is_time(text: &str) -> bool {
    let Some((hour, minute)) = text.split_once(':') else {
        return false;
    };
    let below = |part: &str, end: u8| part.len() == 2 && part.parse::<u8>().is_ok_and(|n| n < end);
    below(hour, 24) && below(minute, 60)
}

fn are_picks(item: &Item, picks: &[String], is_several: bool) -> bool {
    let unique: BTreeSet<&String> = picks.iter().collect();
    unique.len() == picks.len()
        && (is_several || picks.len() <= 1)
        && picks.iter().all(|pick| item.option_text(pick).is_some())
}

fn has_only(value: &Value, part: impl Fn(&mut Value)) -> bool {
    let mut rest = value.clone();
    part(&mut rest);
    rest == Value::default()
}

pub fn is_sound(item: &Item, value: &Value) -> bool {
    if value.is_empty() {
        return true;
    }
    let text = value.text.as_deref().unwrap_or_default().trim();
    let is_own = |own: &String| item.other && own.chars().count() <= MOST_SHORT;
    match item.kind {
        Kind::Short | Kind::Long | Kind::Number => has_only(value, |rest| rest.text = None),
        Kind::Date => has_only(value, |rest| rest.text = None) && is_day(text),
        Kind::Time => has_only(value, |rest| rest.text = None) && is_time(text),
        Kind::One | Kind::Many | Kind::Drop => {
            let is_several = item.kind == Kind::Many;
            let is_double = !is_several && value.other.is_some() && !value.picks.is_empty();
            let is_plain = has_only(value, |rest| {
                rest.picks.clear();
                rest.other = None;
            });
            is_plain
                && !is_double
                && value.other.as_ref().is_none_or(is_own)
                && are_picks(item, &value.picks, is_several)
        }
        Kind::Scale | Kind::Stars => {
            let low = if item.kind == Kind::Stars {
                1
            } else {
                item.low
            };
            has_only(value, |rest| rest.number = None)
                && value.number.is_some_and(|n| (low..=item.high).contains(&n))
        }
        Kind::Grid => {
            let is_row = |id: &String| item.rows.iter().any(|row| row.id == *id);
            has_only(value, |rest| rest.lines.clear())
                && value
                    .lines
                    .iter()
                    .all(|(row, picks)| is_row(row) && are_picks(item, picks, item.many))
        }
        Kind::Address => {
            let is_short = |part: &str| part.chars().count() <= MOST_SHORT;
            has_only(value, |rest| rest.place = None)
                && value
                    .place
                    .as_ref()
                    .is_some_and(|place| place.parts().into_iter().all(is_short))
        }
        Kind::File => has_only(value, |rest| rest.files.clear()) && value.files.len() <= MOST_FILES,
        Kind::Text | Kind::Picture | Kind::Section => false,
    }
}
