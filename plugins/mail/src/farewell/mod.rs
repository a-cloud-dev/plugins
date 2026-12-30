mod call;
mod note;

use acloud::db::statement;
use acloud::prelude::*;

use crate::gate;
use crate::mailbox::{self, Contact};
use crate::office::{self, Post};
use crate::proof::{Outcome, Proof};
use crate::store;
use crate::subscriptions::{self, WayOut};
use crate::tables::Farewell;

pub use call::{Internet, call};
use note::Note;
pub use note::read as note;

pub const WAITING: &str = "waiting";
pub const DONE: &str = "done";
pub const FAILED: &str = "failed";

const LEASE: i64 = 600;
const PAUSES: [i64; 3] = [300, 3600, 21_600];
const GRACE: i64 = 3 * 86_400;

#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    Yes,
    No,
    Later,
}

#[data]
#[derive(Clone)]
pub struct Goodbye {
    pub id: i64,
    pub link: String,
}

fn soon(seconds: i64) -> Timestamp {
    Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() + seconds)
}

pub fn to(person: &str, address: &str) -> Result<Option<Farewell>> {
    Farewell::query()
        .filter(Farewell::PERSON.eq(person.to_owned()))
        .filter(Farewell::ADDRESS.eq(address.to_lowercase()))
        .first()
}

pub fn of(person: &str) -> Result<Vec<Farewell>> {
    Farewell::query()
        .filter(Farewell::PERSON.eq(person.to_owned()))
        .all()
}

impl Farewell {
    pub fn is_ignored(&self, last_at: Timestamp) -> bool {
        self.state == DONE && last_at.unix_seconds() > self.asked_at.unix_seconds() + GRACE
    }
}

fn write(person: &str, own: &[Contact], note: Note) -> Result<()> {
    let held = store::addresses(person)?;
    let reached = |address: &&String| {
        let mut own = own.iter();
        own.any(|one| one.address.eq_ignore_ascii_case(address))
    };
    let from = held.iter().find(reached).or(held.first());
    office::write_to(&Post {
        person,
        from: from.ok_or_else(Error::not_found)?,
        to: &note.to,
        subject: note.subject,
        text: note.text,
        parent: None,
        is_automatic: false,
        is_signed: false,
    })
}

pub fn at_once(
    press: Option<String>,
    by_mail: Option<String>,
    proof: Option<&Proof>,
) -> Option<String> {
    proof.filter(|proof| proof.dkim == Outcome::Pass && !proof.is_forged())?;
    press.or_else(|| by_mail.filter(|link| note(link).is_some()))
}

fn say(person: &str, address: &str, own: &[Contact], way: &WayOut) -> Result<()> {
    if !way.at_once {
        return Err(Error::invalid("this sender takes no request"));
    }
    let note = note(&way.link);
    let state = if note.is_some() { DONE } else { WAITING };
    let written = statement(
        "INSERT INTO farewell (person, address, link, state, attempts, asked_at, next_at)
         VALUES ($1, $2, $3, $4, 0, now(), now())
         ON CONFLICT (person, address) DO UPDATE SET link = excluded.link, state = excluded.state,
           attempts = 0, asked_at = excluded.asked_at, next_at = excluded.next_at
         WHERE farewell.state <> $5",
    )
    .bind(person.to_owned())
    .bind(address.to_lowercase())
    .bind(way.link.clone())
    .bind(state.to_owned())
    .bind(WAITING.to_owned())
    .execute()?;
    store::forget_ways(person, address)?;
    match note {
        Some(note) if written > 0 => write(person, own, note),
        Some(_) => Ok(()),
        None => gate::call(gate::FAREWELLS),
    }
}

pub fn from_message(person: &str, message: &str) -> Result<()> {
    let letter = mailbox::letter(message)?;
    let way = subscriptions::way_out(&letter)?.ok_or_else(Error::not_found)?;
    let own = [letter.to, letter.cc].concat();
    say(person, &letter.from.address, &own, &way)
}

pub fn from_address(person: &str, address: &str) -> Result<()> {
    let way = subscriptions::known(person, address)?.ok_or_else(Error::not_found)?;
    say(person, address, &[], &way)
}

pub fn next() -> Result<Option<Goodbye>> {
    let claimed = statement(
        "UPDATE farewell SET attempts = attempts + 1, next_at = $1 WHERE id =
           (SELECT id FROM farewell WHERE state = $2 AND next_at <= now() ORDER BY next_at LIMIT 1
            FOR UPDATE SKIP LOCKED) RETURNING id, link",
    )
    .bind(soon(LEASE))
    .bind(WAITING.to_owned())
    .one::<(i64, String)>()?;
    Ok(claimed.map(|(id, link)| Goodbye { id, link }))
}

pub fn settle(id: i64, reply: Reply) -> Result<()> {
    let found = Farewell::query().filter(Farewell::ID.eq(id)).first()?;
    let Some(row) = found.filter(|row| row.state == WAITING) else {
        return Ok(());
    };
    let tried = usize::try_from(row.attempts.max(1) - 1)?;
    let (state, next_at) = match (reply, PAUSES.get(tried)) {
        (Reply::Yes, _) => (DONE, row.next_at),
        (Reply::Later, Some(pause)) => (WAITING, soon(*pause)),
        (Reply::Later, None) | (Reply::No, _) => (FAILED, row.next_at),
    };
    let person = row.person.clone();
    Farewell {
        state: state.to_owned(),
        next_at,
        ..row
    }
    .update()?;
    acloud::live::changed(crate::hooks::boxes(&person))
}
