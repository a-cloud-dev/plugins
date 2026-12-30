use std::time::Duration;

use acloud::prelude::*;
use acloud::sharing::Resource;

use super::granting;
use super::tables::{NewOwed, Owed};
use crate::context::Caller;

const HANG: &str = "hang";
const EMPTY: &str = "empty";
const END: &str = "end";
const AT_ONCE: u32 = 50;
const OLD_AT_ONCE: i64 = 5;
const KEPT_DAYS: i64 = 30;

fn owe(thing: &Resource, step: &str, owed: NewOwed) -> Result<()> {
    Owed::insert(NewOwed {
        kind: thing.kind().to_owned(),
        thing: thing.id().to_owned(),
        step: step.to_owned(),
        ..owed
    })
    .map(drop)
}

fn by(person: &str) -> NewOwed {
    NewOwed {
        kind: String::new(),
        thing: String::new(),
        step: String::new(),
        room: String::new(),
        person: person.to_owned(),
        people: Json(Vec::new()),
        tried: None,
        since: Timestamp::now(),
    }
}

pub fn hang(caller: &Caller, thing: &Resource, people: &[String]) -> Result<()> {
    let owed = NewOwed {
        people: Json(people.to_vec()),
        ..by(&caller.id)
    };
    owe(thing, HANG, owed)
}

pub fn take_down(caller: &Caller, thing: &Resource) -> Result<()> {
    owe(thing, END, by(&caller.id))
}

pub fn retire(room: &str, thing: &Resource) -> Result<()> {
    let owed = NewOwed {
        room: room.to_owned(),
        ..by("")
    };
    owe(thing, EMPTY, owed)
}

pub fn is_emptying(room: &str) -> Result<bool> {
    let waiting = Owed::query()
        .filter(Owed::ROOM.eq(room))
        .filter(Owed::KIND.eq("searched"))
        .filter(Owed::STEP.eq(EMPTY));
    Ok(waiting.count()? > 0)
}

pub fn emptied(room: &str) -> Result<()> {
    acloud::db::statement(r#"UPDATE "owed" SET "step" = $2 WHERE "room" = $1 AND "step" = $3"#)
        .bind(room.to_owned())
        .bind(END.to_owned())
        .bind(EMPTY.to_owned())
        .execute()
        .map(drop)
}

fn done(owed: &Owed) -> Result<bool> {
    let owner = env!("CARGO_PKG_NAME");
    let thing = Resource::new(owner, &owed.kind, &owed.thing);
    if owed.step == END {
        return Ok(granting::end(&thing)? || !owed.person.is_empty());
    }
    if owed.kind == "conversation" {
        granting::open_to_all(&thing)?;
    } else {
        granting::lend(&thing, &owed.people.0)?;
    }
    Ok(true)
}

fn next(caller: &Caller, before: Option<Timestamp>) -> Result<Vec<Owed>> {
    let own = Owed::query().filter(Owed::PERSON.eq(caller.id.as_str()));
    let own = match before {
        Some(before) => own.filter(Owed::TRIED.lt(Some(before))),
        None => own.filter(Owed::TRIED.eq(None)),
    };
    let page = Page {
        offset: 0,
        limit: AT_ONCE,
    };
    own.order_by(Owed::ID).page(page).all()
}

fn paid(owed: Owed) -> Result<()> {
    let outcome = acloud::db::attempt(|| done(&owed));
    if matches!(outcome, Ok(true)) {
        Owed::delete(owed.id)?;
    } else {
        let tried = Some(Timestamp::now());
        Owed { tried, ..owed }.update()?;
    }
    acloud::db::save()?;
    outcome.map(drop)
}

fn paid_all(owed: Vec<Owed>) -> Result<()> {
    let mut outcome = Ok(());
    for one in owed {
        outcome = outcome.and(paid(one));
    }
    outcome
}

pub fn pay(caller: &Caller) -> Result<()> {
    paid_all(next(caller, None)?)
}

pub fn pay_for(caller: &Caller, thing: &Resource) -> Result<()> {
    let own = Owed::query()
        .filter(Owed::PERSON.eq(caller.id.as_str()))
        .filter(Owed::KIND.eq(thing.kind()))
        .filter(Owed::THING.eq(thing.id()));
    paid_all(own.all()?)
}

pub fn pay_again(caller: &Caller, pause: Duration) -> Result<()> {
    paid_all(next(caller, Some(Timestamp::now().minus(pause)))?)
}

pub fn pay_old(caller: &Caller) -> Result<()> {
    let old: Vec<(Id,)> = acloud::db::statement(
        r#"SELECT o."id" FROM "owed" o JOIN "membership" m ON m."room" = o."room" AND m."person" = $1
            WHERE o."step" = $2 AND o."person" = '' ORDER BY o."tried" NULLS FIRST, o."id" LIMIT $3"#,
    )
    .bind(caller.id.clone())
    .bind(END.to_owned())
    .bind(OLD_AT_ONCE)
    .rows()?;
    let ids = old.into_iter().map(|(id,)| id);
    paid_all(Owed::query().filter(Owed::ID.is_in(ids)).all()?)
}

pub fn forgotten(kind: &str, thing: &str) -> Result<()> {
    acloud::db::statement(r#"DELETE FROM "owed" WHERE "kind" = $1 AND "thing" = $2"#)
        .bind(kind.to_owned())
        .bind(thing.to_owned())
        .execute()
        .map(drop)
}

pub fn tidy() -> Result<()> {
    let limit = Timestamp::now().unix_seconds() - KEPT_DAYS * 86_400;
    acloud::db::statement(
        r#"DELETE FROM "owed" WHERE "person" = '' AND "since" < $1 AND "step" = $2"#,
    )
    .bind(Timestamp::from_unix_seconds(limit))
    .bind(END.to_owned())
    .execute()
    .map(drop)
}
