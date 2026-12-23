use acloud::collections::{self, Filter, Kind};
use acloud::prelude::*;

use crate::mailbox::{self, Contact};
use crate::people::is_address;

const BOOK_HITS: u32 = 10;
const MOST: usize = 8;

fn unfolded(card: &str) -> String {
    card.replace("\r\n ", "")
        .replace("\r\n\t", "")
        .replace("\n ", "")
}

fn read(card: &str) -> Vec<Contact> {
    let card = unfolded(card);
    let mut name = String::new();
    let mut found = Vec::new();
    for line in card.lines() {
        let Some((head, value)) = line.split_once(':') else {
            continue;
        };
        let head = head.split(';').next().unwrap_or(head);
        let head = head.rsplit('.').next().unwrap_or(head);
        let value = value.trim().replace("\\,", ",").replace("\\;", ";");
        match head.to_ascii_uppercase().as_str() {
            "FN" => name = value,
            "EMAIL" if is_address(&value) => found.push(value),
            _ => {}
        }
    }
    found
        .into_iter()
        .map(|address| Contact {
            name: name.clone(),
            address,
        })
        .collect()
}

fn from_books(text: &str) -> Result<Vec<Contact>> {
    let books = collections::all(Kind::AddressBook)?;
    let ids: Vec<&str> = books.iter().map(|book| book.id.as_str()).collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let filter = Filter {
        text: Some(text.to_owned()),
        category: None,
    };
    let keys: Vec<collections::Key> = collections::entries(&ids, &filter, None, BOOK_HITS)?
        .items
        .into_iter()
        .map(|entry| entry.key)
        .collect();
    if keys.is_empty() {
        return Ok(Vec::new());
    }
    let cards = collections::get(&keys)?.items;
    Ok(cards.iter().flat_map(|card| read(&card.data)).collect())
}

pub fn has(address: &str) -> Result<bool> {
    let found = from_books(address)?;
    Ok(found
        .iter()
        .any(|one| one.address.eq_ignore_ascii_case(address)))
}

pub fn suggest(text: &str) -> Result<Vec<Contact>> {
    let text: String = text.trim().chars().take(60).collect();
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let mut found = mailbox::recent(&text, 20)?;
    found.extend(from_books(&text)?);
    let mut kept: Vec<Contact> = Vec::new();
    for one in found {
        let same = |known: &Contact| known.address.eq_ignore_ascii_case(&one.address);
        match kept.iter_mut().find(|known| same(known)) {
            Some(known) if known.name.is_empty() => known.name = one.name,
            Some(_) => {}
            None => kept.push(one),
        }
    }
    for one in &mut kept {
        if let Some((name, _)) = one.name.split_once('<') {
            one.name = name.trim().to_owned();
        }
    }
    kept.retain(|one| is_address(&one.address));
    let wanted = text.to_lowercase();
    kept.sort_by_key(|one| {
        let starts = |text: &str| text.to_lowercase().starts_with(&wanted);
        !(starts(&one.name) || starts(&one.address))
    });
    kept.truncate(MOST);
    Ok(kept)
}
