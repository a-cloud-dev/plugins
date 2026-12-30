use acloud::db::statement;
use acloud::prelude::*;

use super::{GIVING, TAKEN, TALKING, UNSURE, WAITING, begin, let_go, soon};
use crate::connected::{self, FIRST_LOOK};
use crate::held;
use crate::hooks::boxes;
use crate::language::refuse as say_no;
use crate::office::{self, FAILED, LEAVING, NO_WAY, OFF, PASSWORD, SENT, UNREACHED};
use crate::store::tables::Parcel;
use crate::store::{self, Turn};
use crate::tables::Posting;
use crate::wishes;

const PAUSES: [i64; 4] = [60, 300, 900, 1800];

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Posted {
    Taken,
    Refused { said: String, by: Option<String> },
    Later(String),
    Broken,
    Password,
    NoWay,
}

fn note(mut parcel: Parcel, state: &str, error: &str) -> Result<()> {
    let status = match state {
        SENT | FAILED => state,
        _ => office::WAITING,
    };
    for one in &mut parcel.people.0 {
        status.clone_into(&mut one.status);
    }
    let person = parcel.person.clone();
    Parcel {
        state: state.to_owned(),
        error: error.to_owned(),
        ..parcel
    }
    .update()?;
    acloud::live::changed(boxes(&connected::person_of(&person)?))?;
    acloud::live::changed(boxes(&person))
}

pub fn give_up(turn: &Turn, parcel: Parcel, error: &str) -> Result<()> {
    office::withdrawn(turn, parcel.letter)?;
    held::hold_on(&parcel.person, &parcel.letter.to_string())?;
    note(parcel, FAILED, error)
}

fn refuse(turn: &Turn, one: &Posting, error: &str) -> Result<()> {
    if let Some(parcel) = Parcel::find(one.parcel.into())? {
        give_up(turn, parcel, error)?;
    }
    let_go(one)
}

fn end_all(is_every: bool, error: &str) -> Result<()> {
    let all = statement(
        "SELECT id, round, mailbox FROM posting WHERE state IN ('waiting', 'talking')
           AND ($1 OR due_at <= now() AND round > 0 AND until < now() - interval '1 hour')
         ORDER BY mailbox LIMIT 50",
    );
    for (id, round, mailbox) in all.bind(is_every).rows::<(i64, i64, i64)>()? {
        let turn = Turn::take(&connected::owner(mailbox.into()))?;
        let one = locked(id, round)?;
        if let Some(one) = one.filter(|one| [WAITING, TALKING].contains(&one.state.as_str())) {
            refuse(&turn, &one, error)?;
        }
    }
    Ok(())
}

pub(super) fn stop_all() -> Result<()> {
    end_all(true, OFF)
}

pub(super) fn give_up_the_late() -> Result<()> {
    end_all(false, UNREACHED)
}

fn set(one: &Posting, state: &str, tries: i32, wait: i64) -> Result<()> {
    statement("UPDATE posting SET state = $2, tries = $3, due_at = $4 WHERE id = $1")
        .bind(i64::from(one.id))
        .bind(state.to_owned())
        .bind(tries)
        .bind(soon(wait))
        .execute()
        .map(|_| ())
}

fn doubt(one: &Posting) -> Result<()> {
    if connected::lies_in_sent(one.letter)? {
        went(one)?;
        return let_go(one);
    }
    set(one, UNSURE, 0, 0)?;
    if let Some(parcel) = Parcel::find(one.parcel.into())? {
        note(parcel, office::UNSURE, "")?;
    }
    connected::look_soon(one.mailbox)
}

pub(super) fn doubt_the_silent() -> Result<()> {
    let silent = statement(
        "SELECT id FROM posting WHERE state = 'giving' AND due_at <= now()
         FOR UPDATE SKIP LOCKED",
    );
    for (id,) in silent.rows::<(i64,)>()? {
        doubt(&Posting::get(id.into())?)?;
    }
    Ok(())
}

fn try_again(turn: &Turn, one: &Posting, said: &str) -> Result<()> {
    if Timestamp::now() >= one.until {
        return refuse(turn, one, said);
    }
    let place = usize::try_from(one.tries).unwrap_or(0);
    let pause = PAUSES[place.min(PAUSES.len() - 1)];
    set(one, WAITING, one.tries.saturating_add(1), pause)
}

pub(super) fn went(one: &Posting) -> Result<()> {
    let parcel = Parcel::find(one.parcel.into())?;
    let Some(parcel) = parcel else {
        return Ok(());
    };
    wishes::sent(&parcel.person, parcel.letter)?;
    note(parcel, SENT, "")
}

fn locked(id: i64, round: i64) -> Result<Option<Posting>> {
    let locked = statement("SELECT id FROM posting WHERE id = $1 AND round = $2 FOR UPDATE")
        .bind(id)
        .bind(round)
        .one::<(i64,)>()?;
    locked.map_or(Ok(None), |(id,)| Posting::find(id.into()))
}

pub fn settle(parting: &super::Departing, posted: &Posted) -> Result<()> {
    let turn = Turn::take(&connected::owner(parting.mailbox.into()))?;
    let Some(one) = locked(parting.load.errand, parting.round)? else {
        return Ok(());
    };
    match (posted, one.state.as_str()) {
        (Posted::Taken, GIVING | UNSURE) if connected::lies_in_sent(one.letter)? => {
            went(&one)?;
            let_go(&one)
        }
        (Posted::Taken, GIVING | UNSURE) => {
            set(&one, TAKEN, 0, FIRST_LOOK)?;
            went(&one)?;
            connected::look_soon(one.mailbox)
        }
        (Posted::Broken, GIVING) => doubt(&one),
        (_, UNSURE) => Ok(()),
        (Posted::Refused { said, by }, _) => match by {
            Some(address) => refuse(&turn, &one, &format!("{address}: {said}")),
            None => refuse(&turn, &one, said),
        },
        (Posted::Password, _) => refuse(&turn, &one, PASSWORD),
        (Posted::NoWay, _) => refuse(&turn, &one, NO_WAY),
        (Posted::Later(said), _) => try_again(&turn, &one, said),
        (Posted::Broken | Posted::Taken, _) => try_again(&turn, &one, UNREACHED),
    }
}

fn of(parcel: Id) -> Result<Option<Posting>> {
    let found = Posting::query().filter(Posting::PARCEL.eq(i64::from(parcel)));
    found.first()
}

pub fn again(person: &str, parcel: Id) -> Result<()> {
    if !connected::is_connected(person) {
        return Err(Error::not_found());
    }
    let turn = Turn::take(person)?;
    let found = Parcel::find(parcel)?.filter(|one| one.person == person);
    let found = found.ok_or_else(Error::not_found)?;
    if ![FAILED, office::UNSURE].contains(&found.state.as_str()) {
        return Err(say_no(
            "This message is already on its way.",
            "Diese Nachricht ist schon unterwegs.",
        ));
    }
    if store::contents(person, &[found.letter])?.is_empty() {
        return Err(say_no(
            "This message was changed or deleted since. Send it from the drafts.",
            "Diese Nachricht wurde seitdem geändert oder gelöscht. Schick sie aus den Entwürfen.",
        ));
    }
    if let Some(before) = of(parcel)? {
        let_go(&before)?;
    }
    note(found, LEAVING, "")?;
    begin(&turn, Parcel::get(parcel)?)
}

pub fn leave_it(parcel: Id) -> Result<()> {
    statement("UPDATE parcel SET error = '' WHERE id = $1")
        .bind(i64::from(parcel))
        .execute()?;
    match of(parcel)?.filter(|one| one.state == UNSURE) {
        Some(one) => let_go(&one),
        None => Ok(()),
    }
}
