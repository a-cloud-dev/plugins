use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gridcraft_engine::core::region;
use gridcraft_engine::numfmt::NumberFormat;

thread_local! {
    static CODES: RefCell<HashMap<String, Option<Rc<str>>>> = RefCell::default();
}

const SHORT: &[&str] = &["m/d/yyyy", "mm-dd-yy", "m/d/yy", "mm/dd/yyyy"];

pub(super) fn localised(plain: &str) -> Option<Rc<str>> {
    CODES.with_borrow_mut(|codes| {
        if let Some(known) = codes.get(plain) {
            return known.clone();
        }
        let date = NumberFormat::parse(plain).is_date();
        let found = date.then(|| Rc::from(code(plain)));
        codes.insert(plain.to_string(), found.clone());
        found
    })
}

fn code(code: &str) -> String {
    let german = region::lookup("de-DE");
    let plain = code.trim_end_matches(";@");
    if SHORT.contains(&plain) {
        return german.short_date.to_string();
    }
    match plain {
        "m/d/yyyy h:mm" | "m/d/yy h:mm" => german.datetime.to_string(),
        "[$-F800]dddd, mmmm dd, yyyy" | "dddd, mmmm d, yyyy" => "dddd, d. mmmm yyyy".to_string(),
        "d-mmm-yy" => "dd. mmm yy".to_string(),
        "d-mmm" => "dd. mmm".to_string(),
        "mmm-yy" => "mmm yy".to_string(),
        "h:mm" => german.short_time.to_string(),
        "h:mm:ss" => german.long_time.to_string(),
        _ => plain.to_string(),
    }
}

fn word(english: &str) -> Option<&'static str> {
    let german = region::lookup("de-DE");
    let lists = [
        (&region::EN_US.months[..], &german.months[..]),
        (&region::EN_US.months_abbr[..], &german.months_abbr[..]),
        (&region::EN_US.weekdays[..], &german.weekdays[..]),
        (&region::EN_US.weekdays_abbr[..], &german.weekdays_abbr[..]),
    ];
    lists.iter().find_map(|(from, to)| {
        let at = from.iter().position(|name| *name == english)?;
        to.get(at).copied()
    })
}

pub(super) fn names(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(|c: char| c.is_ascii_alphabetic()) {
        let (before, from) = rest.split_at(start);
        let end = from
            .find(|c: char| !c.is_ascii_alphabetic())
            .unwrap_or(from.len());
        let (found, after) = from.split_at(end);
        out.push_str(before);
        out.push_str(word(found).unwrap_or(found));
        rest = after;
    }
    out.push_str(rest);
    out
}

fn month(word: &str) -> Option<usize> {
    let german = region::lookup("de-DE");
    let word = word.trim_end_matches('.').to_lowercase();
    if word.chars().count() < 3 {
        return None;
    }
    german
        .months
        .iter()
        .position(|name| name.to_lowercase().starts_with(&word))
        .map(|at| at + 1)
}

fn year(text: &str) -> Option<u32> {
    let value: u32 = text.parse().ok()?;
    match text.len() {
        2 if value < 30 => Some(2000 + value),
        2 => Some(1900 + value),
        4 => Some(value),
        _ => None,
    }
}

fn valid(day: &str, month: usize) -> Option<u32> {
    let day: u32 = day.parse().ok()?;
    ((1..=31).contains(&day) && (1..=12).contains(&month)).then_some(day)
}

fn numbers(text: &str) -> Option<String> {
    let (date, time) = text.split_once(' ').unwrap_or((text, ""));
    let sign = date
        .find(['.', '/', '-'])
        .and_then(|at| date.get(at..=at))?;
    let mut parts = date.split(sign);
    let day = parts.next()?;
    let month: usize = parts.next()?.parse().ok()?;
    let day = valid(day, month)?;
    let last = parts.next().unwrap_or_default();
    if parts.next().is_some() || !time.is_empty() && !time.contains(':') {
        return None;
    }
    if last.is_empty() {
        let short = region::EN_US.months_abbr.get(month - 1)?;
        return time.is_empty().then(|| format!("{day}-{short}"));
    }
    let year = year(last)?;
    Some(
        format!("{month}/{day}/{year} {time}")
            .trim_end()
            .to_string(),
    )
}

fn words(text: &str) -> Option<String> {
    let mut parts = text.split_whitespace();
    let day = parts.next()?.strip_suffix('.')?;
    let month = month(parts.next()?)?;
    let day = valid(day, month)?;
    let short = region::EN_US.months_abbr.get(month - 1)?;
    let Some(last) = parts.next() else {
        return Some(format!("{day}-{short}"));
    };
    let year = year(last)?;
    parts
        .next()
        .is_none()
        .then(|| format!("{day}-{short}-{year}"))
}

pub(super) fn typed(text: &str) -> Option<String> {
    numbers(text).or_else(|| words(text))
}

pub(super) fn edited(text: &str) -> Option<String> {
    let (date, time) = text.split_once(' ').unwrap_or((text, ""));
    let mut parts = date.split('/').map(str::parse::<u32>);
    let (Some(Ok(month)), Some(Ok(day)), Some(Ok(year)), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return None;
    };
    Some(
        format!("{day:02}.{month:02}.{year} {time}")
            .trim_end()
            .to_string(),
    )
}
