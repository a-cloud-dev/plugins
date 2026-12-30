use std::collections::BTreeSet;

use acloud::prelude::*;
use acloud::serde_json;

use super::{Head, Item, Kind};
use crate::language::refuse;

pub const MOST_ITEMS: usize = 200;
const MOST_OPTIONS: usize = 100;
const MOST_ROWS: usize = 20;
const MOST_BYTES: usize = 200 * 1024;
const MOST_ID: usize = 12;
pub const END: &str = "end";
pub const OTHER: &str = "other";
const TITLE: usize = 500;
const TEXT: usize = 5000;
const SHORT: usize = 200;
const MOST_POINTS: u32 = 1000;

fn too_long() -> Error {
    refuse(
        "One of the texts is too long. Shorten it.",
        "Einer der Texte ist zu lang. Kürze ihn.",
    )
}

fn too_many() -> Error {
    refuse(
        "A form holds 200 parts at most, a question 100 choices and 20 rows.",
        "Ein Formular fasst höchstens 200 Teile, eine Frage 100 Antworten und 20 Zeilen.",
    )
}

fn broken() -> Error {
    refuse(
        "This change could not be read. Load the page again.",
        "Diese Änderung war nicht lesbar. Lade die Seite neu.",
    )
}

fn fits(text: &str, most: usize) -> bool {
    text.chars().count() <= most
}

fn is_id(id: &str) -> bool {
    let plain = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
    !id.is_empty() && id.len() <= MOST_ID && id.bytes().all(plain)
}

fn are_ids<'a>(mut ids: impl Iterator<Item = &'a String>) -> bool {
    let mut seen = BTreeSet::new();
    ids.all(|id| is_id(id) && seen.insert(id))
}

fn is_reference(id: &str) -> bool {
    id.is_empty() || is_id(id)
}

pub fn is_colour(colour: &str) -> bool {
    let digits = colour.strip_prefix('#').unwrap_or_default();
    colour.is_empty() || (digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()))
}

pub fn check_head(head: &Head) -> Result<()> {
    if !fits(&head.title, SHORT) || !fits(&head.intro, TEXT) {
        return Err(too_long());
    }
    if !is_colour(&head.colour) || head.position > 100 {
        return Err(broken());
    }
    Ok(())
}

fn check_texts(item: &Item) -> Result<()> {
    let check = &item.check;
    let words = item.options.iter().map(|one| &one.text);
    let mut short = words
        .chain(item.rows.iter().map(|one| &one.text))
        .chain([&item.low_words, &item.high_words, &check.words])
        .chain([&check.low, &check.high, &check.like, &check.mask]);
    let long = [&item.hint, &item.praise, &item.correction];
    let mut right = item.right.iter();
    let is_fine = fits(&item.title, TITLE)
        && long.iter().all(|text| fits(text, TEXT))
        && short.all(|text| fits(text, SHORT))
        && right.all(|text| fits(text, SHORT));
    if is_fine { Ok(()) } else { Err(too_long()) }
}

fn is_scale_sound(item: &Item) -> bool {
    match item.kind {
        Kind::Scale => item.low <= 1 && (2..=10).contains(&item.high),
        Kind::Stars => (3..=10).contains(&item.high),
        _ => true,
    }
}

fn check_item(item: &Item) -> Result<()> {
    if item.options.len() > MOST_OPTIONS || item.rows.len() > MOST_ROWS {
        return Err(too_many());
    }
    if item.when.any.len() > MOST_OPTIONS || item.right.len() > MOST_OPTIONS {
        return Err(too_many());
    }
    check_texts(item)?;
    let has_sound_ids = is_id(&item.id)
        && item.id != END
        && are_ids(item.options.iter().map(|one| &one.id))
        && item.options.iter().all(|one| one.id != OTHER)
        && are_ids(item.rows.iter().map(|one| &one.id))
        && item.options.iter().all(|one| is_reference(&one.goto))
        && is_reference(&item.when.item)
        && is_reference(&item.next)
        && item.when.any.iter().all(|id| is_id(id));
    if !has_sound_ids || !is_scale_sound(item) || item.points > MOST_POINTS {
        return Err(broken());
    }
    Ok(())
}

pub fn check_items(items: &[Item]) -> Result<()> {
    if items.len() > MOST_ITEMS {
        return Err(too_many());
    }
    if !are_ids(items.iter().map(|item| &item.id)) {
        return Err(broken());
    }
    items.iter().try_for_each(check_item)?;
    if serde_json::to_vec(items)?.len() > MOST_BYTES {
        return Err(refuse(
            "The form is too large. Shorten texts or make a second form.",
            "Das Formular ist zu groß. Kürze Texte oder lege ein zweites an.",
        ));
    }
    Ok(())
}
