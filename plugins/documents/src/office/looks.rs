use std::collections::BTreeMap;

use acloud::prelude::*;

use super::pack::{Seen, told, walk};
use crate::pdf::Trouble;

const FIRST_DAY: f64 = 25_569.0;
const LATER: f64 = 1_462.0;
const DAY: f64 = 86_400.0;
const LAST_DAY: f64 = 2_958_465.0;
const CLOSE: f64 = 1e6;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Look {
    #[default]
    Plain,
    Day,
    Hour,
    Share,
    Sum(Option<char>),
}

#[derive(Default)]
pub struct Looks(Vec<Look>);

fn built_in(number: usize) -> Look {
    match number {
        14..=17 | 22 | 27..=36 | 50..=58 => Look::Day,
        18..=21 | 45..=47 => Look::Hour,
        9 | 10 => Look::Share,
        2 | 4 | 39 | 40 | 43 | 44 => Look::Sum(None),
        _ => Look::Plain,
    }
}

fn bare(code: &str) -> String {
    let (mut bare, mut is_said, mut is_apart) = (String::new(), false, false);
    for one in code.split(';').next().unwrap_or_default().chars() {
        match one {
            '"' => is_said = !is_said,
            '[' => is_apart = true,
            ']' => is_apart = false,
            _ if !is_said && !is_apart => bare.extend(one.to_lowercase()),
            _ => {}
        }
    }
    bare
}

fn read(code: &str) -> Look {
    let bare = bare(code);
    if bare.contains('%') {
        return Look::Share;
    }
    if bare.contains('0') && (bare.contains("0.00") || bare.contains("0.0#")) {
        let sign = code.chars().find(|one| matches!(one, '€' | '$' | '£'));
        let is_euro = code.contains("EUR");
        return Look::Sum(sign.or(is_euro.then_some('€')));
    }
    if bare.contains(['y', 'd', 'j', 't']) {
        return Look::Day;
    }
    if bare.contains('h') || bare.contains("ss") {
        return Look::Hour;
    }
    Look::Plain
}

fn sum(value: f64, sign: Option<char>) -> String {
    let cents = format!("{:.2}", value.abs());
    let (whole, part) = cents.split_once('.').unwrap_or((&cents, "00"));
    let (between, point) = if sign == Some('€') {
        ('.', ',')
    } else {
        (',', '.')
    };
    let mut shown = String::new();
    if value < 0.0 {
        shown.push('-');
    }
    for (at, digit) in whole.chars().enumerate() {
        if at > 0 && (whole.len() - at).is_multiple_of(3) {
            shown.push(between);
        }
        shown.push(digit);
    }
    shown.push(point);
    shown.push_str(part);
    if let Some(sign) = sign {
        shown.push(' ');
        shown.push(sign);
    }
    shown
}

fn day(value: f64, is_later: bool) -> Option<String> {
    let days = value + if is_later { LATER } else { 0.0 };
    if !(1.0..LAST_DAY).contains(&days) {
        return None;
    }
    let time = Timestamp::from_unix_seconds(((days.floor() - FIRST_DAY) * DAY) as i64);
    time.to_string().get(..10).map(str::to_owned)
}

impl Looks {
    pub fn of(bytes: &[u8]) -> Result<Self, Trouble> {
        let (mut own, mut looks, mut is_inside) = (BTreeMap::new(), Vec::new(), false);
        walk(bytes, |seen| match seen {
            Seen::Open(b"numFmt", tag) => {
                let number = told(tag, b"numFmtId").and_then(|id| id.parse::<usize>().ok());
                own.extend(number.zip(told(tag, b"formatCode").map(|code| read(&code))));
            }
            Seen::Open(b"cellXfs", _) => is_inside = true,
            Seen::Close(b"cellXfs") => is_inside = false,
            Seen::Open(b"xf", tag) if is_inside => {
                let number = told(tag, b"numFmtId").and_then(|id| id.parse().ok());
                let number = number.unwrap_or_default();
                let look = own.get(&number).copied();
                looks.push(look.unwrap_or_else(|| built_in(number)));
            }
            _ => {}
        })?;
        Ok(Self(looks))
    }

    pub fn shown(&self, held: &str, look: usize, is_later: bool) -> String {
        let Ok(value) = held.parse::<f64>() else {
            return held.to_owned();
        };
        let plain = || format!("{}", (value * CLOSE).round() / CLOSE);
        match self.0.get(look).copied().unwrap_or_default() {
            Look::Plain => plain(),
            Look::Hour => String::new(),
            Look::Share => format!("{} %", (value * 100.0 * CLOSE).round() / CLOSE),
            Look::Sum(sign) => sum(value, sign),
            Look::Day => day(value, is_later).unwrap_or_else(plain),
        }
    }
}
