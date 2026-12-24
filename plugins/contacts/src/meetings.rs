use std::collections::BTreeSet;

use acloud::ErrorKind;
use acloud::directory::{self, PartyKind};
use acloud::prelude::*;

use crate::books::Books;
use crate::calendar::{self, Dated};
use crate::{change, vcard};

const APP: &str = "contacts";
const DAY: i64 = 86_400;
const BACK: i64 = 180 * DAY;
const AHEAD: i64 = 210 * DAY;
const MOST_SHOWN: usize = 3;

#[acloud::data]
pub struct Meeting {
    pub uid: String,
    pub title: String,
    pub place: String,
    pub at: Timestamp,
    pub whole_day: bool,
}

#[acloud::data]
pub struct Meetings {
    pub coming: Vec<Meeting>,
    pub past: Vec<Meeting>,
}

fn dates(now: i64) -> Vec<Dated> {
    calendar::between(APP, now - BACK, now + AHEAD).unwrap_or_else(|error| {
        if !matches!(error.kind(), ErrorKind::Denied | ErrorKind::NotFound) {
            acloud::log::warn!("the calendar could not be read: {:?}", error.kind());
        }
        Vec::new()
    })
}

fn with_accounts(mut addresses: Vec<String>) -> Result<Vec<String>> {
    let asked: Vec<&str> = addresses.iter().map(String::as_str).collect();
    let known = directory::by_address(&asked)?.into_iter().flatten();
    let known = known.filter(|party| party.kind == PartyKind::User);
    let ids: Vec<String> = known.map(|party| party.id).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    addresses.extend(directory::accounts(&ids)?.into_iter().flatten());
    Ok(addresses)
}

fn is_same(address: &str, guest: &str) -> bool {
    let guest = guest.trim();
    let guest = guest.strip_prefix("mailto:").unwrap_or(guest);
    address.trim().eq_ignore_ascii_case(guest)
}

fn first_of_each<'a>(dates: impl Iterator<Item = &'a Dated>) -> Vec<Meeting> {
    let mut seen = BTreeSet::new();
    dates
        .filter(|one| seen.insert(one.uid.as_str()))
        .take(MOST_SHOWN)
        .map(|one| Meeting {
            uid: one.uid.clone(),
            title: one.title.clone(),
            place: one.place.clone(),
            at: Timestamp::from_unix_seconds(one.start),
            whole_day: one.whole_day,
        })
        .collect()
}

fn with(addresses: &[String], mut dates: Vec<Dated>, now: i64) -> Meetings {
    dates.retain(|one| {
        one.guests.iter().any(|guest| {
            addresses
                .iter()
                .any(|address| is_same(address, &guest.address))
        })
    });
    dates.sort_by_key(|one| one.start);
    let coming = first_of_each(dates.iter().filter(|one| one.end > now));
    let past = first_of_each(dates.iter().rev().filter(|one| one.end <= now));
    Meetings { coming, past }
}

pub fn meetings(books: &Books, id: Id) -> Result<Meetings> {
    let fields = vcard::fields(&change::one(books, id)?.node()?);
    let mut addresses: Vec<String> = fields.emails.into_iter().map(|one| one.value).collect();
    addresses.retain(|address| !address.trim().is_empty());
    let now = Timestamp::now().unix_seconds();
    let dates = if addresses.is_empty() {
        Vec::new()
    } else {
        dates(now)
    };
    let addresses = if dates.is_empty() {
        addresses
    } else {
        with_accounts(addresses)?
    };
    Ok(with(&addresses, dates, now))
}
