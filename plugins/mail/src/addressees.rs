use acloud::ErrorKind;
use acloud::log;
use acloud::prelude::*;

use crate::contacts;
use crate::mailbox::{self, Contact};
use crate::people::is_address;

const BOOK_HITS: u32 = 10;
const MOST: usize = 8;
const AT_ONCE: usize = 50;

fn unless_missing<T>(answer: Result<Vec<T>>) -> Result<Vec<T>> {
    match answer {
        Err(error) if error.kind() != ErrorKind::Internal => {
            log::info!("no address books: {error}");
            Ok(Vec::new())
        }
        answer => answer,
    }
}

fn from_books(text: &str) -> Result<Vec<Contact>> {
    let found = unless_missing(contacts::find(text, BOOK_HITS))?.into_iter();
    let people = found.map(|one| Contact {
        name: one.name,
        address: one.address,
    });
    Ok(people.collect())
}

pub fn in_books(addresses: &[String]) -> Result<Vec<String>> {
    let mut found = Vec::new();
    for some in addresses.chunks(AT_ONCE) {
        found.extend(unless_missing(contacts::known(some))?);
    }
    Ok(found)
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
