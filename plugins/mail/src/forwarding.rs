use std::collections::BTreeSet;

use acloud::prelude::*;

use crate::filters;
use crate::jobs::{Passing, work};
use crate::language::{german, refuse, say};
use crate::office::{self, Post};
use crate::people::{Me, is_address};
use crate::tables::{Destination, NewDestination};

const MOST: usize = 10;
const MOST_TRIES: i32 = 5;
const PAUSE: i64 = 60;
const LIFETIME: i64 = 7 * 86_400;

#[data]
pub struct ForwardRow {
    pub id: Id,
    pub address: String,
    pub confirmed: bool,
    pub everything: bool,
}

fn own(person: &str) -> Result<Vec<Destination>> {
    Destination::query()
        .filter(Destination::PERSON.eq(person.to_owned()))
        .order_by(Destination::ID)
        .all()
}

pub fn all(person: &str) -> Result<Vec<ForwardRow>> {
    let rows = own(person)?.into_iter().map(|row| ForwardRow {
        id: row.id,
        address: row.address,
        confirmed: row.confirmed,
        everything: row.everything,
    });
    Ok(rows.collect())
}

pub fn confirmed(person: &str) -> Result<Vec<String>> {
    let rows = own(person)?.into_iter().filter(|row| row.confirmed);
    Ok(rows.map(|row| row.address).collect())
}

fn code() -> Result<String> {
    let drawn = Uuid::random().to_string().replace('-', "");
    let end = drawn.len().saturating_sub(12);
    let number = u64::from_str_radix(&drawn[end..], 16);
    let number = number.map_err(|_| Error::internal("no number was drawn"))?;
    Ok(format!("{:09}", number % 1_000_000_000))
}

fn ask(me: &Me, address: &str, code: &str) -> Result<()> {
    let from = me.identities.first().ok_or_else(Error::not_found)?;
    let subject = say(
        "Code to forward mail to you",
        "Code zum Weiterleiten von E-Mails an dich",
    );
    let words = say(
        "wants to forward mail to this address. If you agree, pass on this code:",
        "möchte E-Mails an diese Adresse weiterleiten. Wenn du einverstanden bist, gib diesen Code weiter:",
    );
    let end = say(
        "If you do not know this person, do nothing. Without the code no mail is forwarded.",
        "Wenn du diese Person nicht kennst, tu nichts. Ohne den Code wird keine E-Mail weitergeleitet.",
    );
    let text = format!("{} {words}\n\n{code}\n\n{end}\n", from.address);
    office::write_to(&Post {
        person: &me.id,
        from: &from.address,
        to: address,
        subject: subject.to_owned(),
        text,
        parent: None,
        is_automatic: true,
        is_signed: true,
    })
}

pub fn add(me: &Me, address: &str) -> Result<()> {
    let address = address.trim().to_lowercase();
    if !is_address(&address) || !address.is_ascii() {
        return Err(refuse(
            "This is no mail address.",
            "Das ist keine Mailadresse.",
        ));
    }
    if me.identities.is_empty() {
        return Err(refuse(
            "You have no mail address yet.",
            "Du hast noch keine Mailadresse.",
        ));
    }
    if me.is(&address) {
        return Err(refuse(
            "This is your own address.",
            "Das ist deine eigene Adresse.",
        ));
    }
    let held = own(&me.id)?;
    let now = Timestamp::now().unix_seconds();
    let code = code()?;
    match held.iter().position(|row| row.address == address) {
        Some(at) if held[at].confirmed => return Ok(()),
        Some(at) if now - held[at].asked_at.unix_seconds() < PAUSE => {
            return Err(refuse(
                "A code has just been sent. Wait a minute.",
                "Gerade ging ein Code raus. Warte eine Minute.",
            ));
        }
        Some(at) => {
            let row = held.into_iter().nth(at).ok_or_else(Error::not_found)?;
            Destination {
                code: code.clone(),
                tries: 0,
                asked_at: Timestamp::now(),
                ..row
            }
            .update()?;
        }
        None if held.len() >= MOST => {
            return Err(refuse(
                "Ten addresses are the most.",
                "Mehr als zehn Adressen gehen nicht.",
            ));
        }
        None => {
            Destination::insert(NewDestination {
                person: me.id.clone(),
                address: address.clone(),
                code: code.clone(),
                tries: 0,
                asked_at: Timestamp::now(),
                confirmed: false,
                everything: false,
                german: german(),
            })?;
        }
    }
    ask(me, &address, &code)
}

fn get(person: &str, id: Id) -> Result<Destination> {
    let found = Destination::find(id)?.filter(|row| row.person == person);
    found.ok_or_else(Error::not_found)
}

pub fn confirm(person: &str, id: Id, code: &str) -> Result<bool> {
    let row = get(person, id)?;
    if row.confirmed {
        return Ok(true);
    }
    let age = Timestamp::now().unix_seconds() - row.asked_at.unix_seconds();
    if row.tries >= MOST_TRIES || age > LIFETIME {
        return Err(refuse(
            "This code is no longer valid. Send a new one.",
            "Dieser Code gilt nicht mehr. Schick einen neuen.",
        ));
    }
    let is_right = row.code == code.trim();
    let tries = row.tries + 1;
    Destination {
        confirmed: is_right,
        tries,
        ..row
    }
    .update()?;
    Ok(is_right)
}

pub fn set_everything(person: &str, id: Id, on: bool) -> Result<()> {
    let row = get(person, id)?;
    if on && !row.confirmed {
        return Err(Error::invalid("the address is not confirmed"));
    }
    Destination {
        everything: on,
        ..row
    }
    .update()?;
    Ok(())
}

pub fn delete(person: &str, id: Id) -> Result<()> {
    let row = get(person, id)?;
    let uses = |filter: &filters::Filter| filter.actions.0.forward == row.address;
    if filters::own(person)?.iter().any(uses) {
        return Err(refuse(
            "A filter still forwards to this address. Change the filter first.",
            "Ein Filter leitet noch an diese Adresse weiter. Ändere erst den Filter.",
        ));
    }
    Destination::delete(row.id)
}

pub struct Forwarder {
    person: String,
    rows: Vec<Destination>,
    wanted: BTreeSet<(i64, String)>,
}

impl Forwarder {
    pub fn load(person: &str) -> Result<Self> {
        let mut rows = own(person)?;
        rows.retain(|row| row.confirmed);
        Ok(Self {
            person: person.to_owned(),
            rows,
            wanted: BTreeSet::new(),
        })
    }

    pub fn note(&mut self, letter: &str, address: &str) {
        if let Ok(letter) = letter.parse() {
            self.wanted.insert((letter, address.to_owned()));
        }
    }

    pub fn note_everything(&mut self, letter: &str) {
        let to = self.rows.iter().filter(|row| row.everything);
        let to: Vec<String> = to.map(|row| row.address.clone()).collect();
        for address in to {
            self.note(letter, &address);
        }
    }

    pub fn send(self) -> Result<()> {
        for (letter, to) in self.wanted {
            let Some(row) = self.rows.iter().find(|row| row.address == to) else {
                continue;
            };
            work::FORWARD.enqueue(&Passing {
                person: self.person.clone(),
                letter,
                to,
                german: row.german,
            })?;
        }
        Ok(())
    }
}
