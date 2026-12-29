mod filing;
mod outlet;
mod settling;

use acloud::blobs;
use acloud::db::statement;
use acloud::prelude::*;
use acloud::secrets;

use crate::abroad::Load;
use crate::connected::{self, OUTLET_PORTS, is_allowed, outlet_key};
use crate::gate;
use crate::office::{self, OFF, PASSWORD, TOO_MANY};
use crate::store::tables::Parcel;
use crate::store::{self, Turn};
use crate::tables::{Connected, NewPosting, Posting};

pub use filing::{copy_of, file, filed, found, unfiled};
pub use outlet::{hand_in, is_there};
pub use settling::{Posted, again, give_up, leave_it, settle};

const WAITING: &str = "waiting";
const GIVING: &str = "giving";
const UNSURE: &str = "unsure";
const TAKEN: &str = "taken";
const FILED: &str = "filed";
const LEASE: i64 = 600;
const LAST_WORD: i64 = 900;
const LIFETIME: i64 = 7200;

#[data]
#[derive(Clone)]
pub struct Departing {
    pub round: i64,
    pub mailbox: i64,
    pub server: String,
    pub login: String,
    pub load: Load,
}

fn soon(seconds: i64) -> Timestamp {
    Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() + seconds)
}

fn obstacle(row: &Connected, people: usize) -> Result<Option<&'static str>> {
    if !is_allowed()? {
        return Ok(Some(OFF));
    }
    if !secrets::is_set(&outlet_key(row.id, OUTLET_PORTS[0]))? {
        return Ok(Some(PASSWORD));
    }
    let is_fine = office::may_post(&connected::owner(row.id), people)?;
    Ok((!is_fine).then_some(TOO_MANY))
}

pub fn begin(turn: &Turn, parcel: Parcel) -> Result<()> {
    let Some(row) = connected::of(&parcel.person)? else {
        return Ok(());
    };
    let people = parcel.people.0.iter().map(|one| one.address.clone());
    let people: Vec<String> = people.collect();
    if let Some(error) = obstacle(&row, people.len())? {
        return give_up(turn, parcel, error);
    }
    let held = store::contents(&parcel.person, &[parcel.letter])?;
    let held = held.first().ok_or_else(Error::not_found)?;
    let envelope = held.shape.envelope.as_deref();
    let name = envelope.and_then(|envelope| envelope.id.clone());
    office::settled(turn, &parcel)?;
    let blob = office::shared(blobs::get(&held.blob)?)?;
    blob.keep()?;
    Posting::insert(NewPosting {
        mailbox: row.id.into(),
        parcel: parcel.id.into(),
        letter: parcel.letter,
        size: i64::try_from(blob.size)?,
        blob: blob.id,
        name: name.ok_or_else(|| Error::invalid("a mail without a name"))?,
        people: Json(people),
        state: WAITING.to_owned(),
        round: 0,
        tries: 0,
        due_at: Timestamp::now(),
        until: soon(LIFETIME),
    })?;
    gate::call(gate::POSTERS)
}

pub fn next() -> Result<Option<Departing>> {
    settling::doubt_the_silent()?;
    if !is_allowed()? {
        settling::stop_all()?;
        return Ok(None);
    }
    let claimed = statement(
        "UPDATE posting SET round = round + 1, due_at = $1 WHERE id =
           (SELECT id FROM posting WHERE state = 'waiting' AND due_at <= now() ORDER BY due_at
            LIMIT 1 FOR UPDATE SKIP LOCKED) RETURNING id",
    )
    .bind(soon(LEASE))
    .one::<(i64,)>()?;
    let Some((id,)) = claimed else {
        return Ok(None);
    };
    let one = Posting::get(id.into())?;
    let row = Connected::get(one.mailbox.into())?;
    Ok(Some(Departing {
        round: one.round,
        mailbox: one.mailbox,
        login: connected::outlet_login(&row),
        server: row.outlet,
        load: Load {
            errand: id,
            sender: row.address,
            domain: String::new(),
            to: one.people.0,
            size: u64::try_from(one.size)?,
        },
    }))
}

pub fn piece(id: i64, round: i64, start: u64, size: u32) -> Result<Vec<u8>> {
    let held = statement(
        "UPDATE posting SET due_at = $3 WHERE id = $1 AND round = $2 AND state = 'waiting'
         RETURNING blob",
    )
    .bind(id)
    .bind(round)
    .bind(soon(LEASE))
    .one::<(String,)>()?;
    let (blob,) = held.ok_or_else(|| Error::conflict("somebody else sends this mail"))?;
    blobs::get(&blob)?.read(start, size)
}

pub fn may_finish(id: i64, round: i64) -> Result<bool> {
    if !is_allowed()? {
        return Ok(false);
    }
    let given = statement(
        "UPDATE posting SET state = 'giving', due_at = $3
         WHERE id = $1 AND round = $2 AND state = 'waiting'",
    )
    .bind(id)
    .bind(round)
    .bind(soon(LAST_WORD));
    Ok(given.execute()? > 0)
}

fn let_go(one: &Posting) -> Result<()> {
    Posting::delete(one.id)?;
    store::release(&one.blob)
}

pub fn clear(mailbox: Id) -> Result<()> {
    let all = Posting::query().filter(Posting::MAILBOX.eq(i64::from(mailbox)));
    all.all()?.iter().try_for_each(let_go)
}

pub fn sweep() -> Result<()> {
    let old =
        statement("SELECT id FROM posting WHERE until < now() - interval '30 days' LIMIT 200")
            .rows::<(i64,)>()?;
    for (id,) in old {
        let_go(&Posting::get(id.into())?)?;
    }
    Ok(())
}
