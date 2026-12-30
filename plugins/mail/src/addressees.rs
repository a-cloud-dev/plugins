use acloud::ErrorKind;
use acloud::log;
use acloud::prelude::*;

use crate::contacts::{self, Person};
use crate::mailbox::{self, Contact, Suggested};
use crate::people::is_address;

const BOOK_HITS: u32 = 10;
const COLLEAGUES: u32 = 8;
const MOST: usize = 8;
const AT_ONCE: usize = 50;

fn unless_missing<T: Default>(answer: Result<T>) -> Result<T> {
    match answer {
        Err(error) if error.kind() != ErrorKind::Internal => {
            log::info!("a directory does not answer: {error}");
            Ok(T::default())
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

pub fn in_books(addresses: &[String]) -> Result<Option<Vec<String>>> {
    let mut found = Vec::new();
    for some in addresses.chunks(AT_ONCE) {
        let Some(known) = unless_missing(contacts::known(some).map(Some))? else {
            return Ok(None);
        };
        found.extend(known);
    }
    Ok(Some(found))
}

pub fn wrote(to: &[Contact]) -> Result<()> {
    for some in to.chunks(AT_ONCE) {
        let people: Vec<Person> = some
            .iter()
            .map(|one| Person {
                name: one.name.clone(),
                address: one.address.clone(),
            })
            .collect();
        unless_missing(contacts::wrote(&people))?;
    }
    Ok(())
}

pub fn heard(address: &str, text: &str) -> Result<()> {
    unless_missing(contacts::heard(address, text))
}

pub fn suggest(text: &str) -> Result<Vec<Suggested>> {
    let text: String = text.trim().chars().take(60).collect();
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let mut found = mailbox::recent(&text, 20)?;
    let books = from_books(&text)?;
    found.extend(mailbox::colleagues(&text, COLLEAGUES)?);
    found.extend(books);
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
    let groups = unless_missing(mailbox::groups(&text))?;
    kept.truncate(MOST.saturating_sub(groups.len()));
    let people = kept.into_iter().map(Suggested::from);
    Ok(people.chain(groups).collect())
}
