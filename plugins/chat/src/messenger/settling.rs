use std::collections::HashSet;
use std::time::Duration;

use acloud::db::{attempt, save};
use acloud::log::warn;
use acloud::prelude::*;
use acloud::sharing::Resource;

use super::balance::Work;
use super::circles::{self, first_said};
use super::emptying::emptied;
use super::tables::{Away, Membership, Searched};
use super::{access, owing, tally};
use crate::context::Caller;
use crate::work;

const MOST_PEOPLE: i64 = 200;
const FEW_ENOUGH: i64 = 190;
const ROOMS_AT_ONCE: usize = 5;
const ROOMS_ASKED: i64 = 50;
const PAUSE: Duration = Duration::from_secs(300);
const PATIENCE: Duration = Duration::from_secs(86_400);

enum Compared {
    Even,
    Exposed,
}

pub fn mark(room: &str, by: &str, takes: bool) -> Result<()> {
    acloud::db::statement(
        r#"INSERT INTO "searched" ("room", "upto", "open", "settled", "takes", "stirred")
            VALUES ($1, 0, false, false, $3, $2)
            ON CONFLICT ("room") DO UPDATE SET "settled" = false, 
                "stirred" = coalesce(nullif(excluded."stirred", ''), "searched"."stirred"),
                "takes" = "searched"."takes" OR excluded."takes", "tried" = NULL"#,
    )
    .bind(room.to_owned())
    .bind(by.to_owned())
    .bind(takes)
    .execute()
    .map(drop)
}

fn gate(room: &str) -> Result<Option<Searched>> {
    Searched::query().filter(Searched::ROOM.eq(room)).first()
}

struct Inside {
    people: Vec<Membership>,
    is_crowded: bool,
}

fn joined(gate: &Searched) -> Result<Inside> {
    let inside = || {
        Membership::query()
            .filter(Membership::ROOM.eq(gate.room.as_str()))
            .filter(Membership::STATE.eq("join"))
    };
    let most = if gate.crowded {
        FEW_ENOUGH
    } else {
        MOST_PEOPLE
    };
    let is_crowded = inside().count()? > most;
    let people = if is_crowded || access::talk(&gate.room)?.encrypted {
        Vec::new()
    } else {
        inside().all()?
    };
    Ok(Inside { people, is_crowded })
}

fn away(room: &str) -> Result<HashSet<String>> {
    let found = Away::query().filter(Away::ROOM.eq(room)).all()?;
    Ok(found.into_iter().map(|one| one.person).collect())
}

fn compare(caller: &Caller, room: &str, was_emptied: bool) -> Result<Compared> {
    tally::hold(room)?;
    let Some(gate) = gate(room)?.filter(|gate| !gate.settled) else {
        return Ok(Compared::Even);
    };
    if gate.takes && !was_emptied && owing::is_emptying(room)? {
        return Ok(Compared::Exposed);
    }
    let inside = joined(&gate)?;
    let mut places = if inside.people.is_empty() {
        circles::closing(&gate)?
    } else {
        circles::wanted(&gate, &inside.people)?
    };
    let now = Timestamp::now();
    let mut work = Work {
        me: &caller.id,
        room,
        away: away(room)?,
        takes: gate.takes,
        may_renew: gate.takes || gate.refused.is_some_and(|at| at.plus(PATIENCE) < now),
        upto: gate.upto,
        is_behind: false,
        is_whole: true,
        is_exposed: false,
    };
    let mut held = Vec::with_capacity(places.len());
    for place in &mut places {
        held.push(match place.is_open {
            true => work.take(place)?,
            false => None,
        });
    }
    if work.is_exposed {
        return Ok(Compared::Exposed);
    }
    for (place, held) in places.iter_mut().zip(held) {
        work.give(place, held)?;
    }
    let refused = gate.refused.unwrap_or(now);
    acloud::db::statement(
        r#"UPDATE "searched" SET "settled" = $2, "refused" = $3, "takes" = false, "stirred" = '',
                "crowded" = $4
            WHERE "room" = $1"#,
    )
    .bind(room.to_owned())
    .bind(work.is_whole)
    .bind((!work.is_whole).then_some(refused))
    .bind(inside.is_crowded)
    .execute()?;
    if work.is_behind || gate.takes {
        behind(room, work.upto)?;
    }
    Ok(Compared::Even)
}

fn behind(room: &str, upto: i64) -> Result<()> {
    acloud::db::statement(r#"UPDATE "searched" SET "upto" = $2 WHERE "room" = $1"#)
        .bind(room.to_owned())
        .bind(upto)
        .execute()?;
    if first_said(room, upto + 1, i64::MAX)?.is_none() {
        return owing::emptied(room);
    }
    work::FIND.key(room).enqueue(&room.to_owned())
}

fn settle(caller: &Caller, room: &str) -> Result<()> {
    let compared = attempt(|| compare(caller, room, false))?;
    save()?;
    if matches!(compared, Compared::Even) {
        return Ok(());
    }
    attempt(|| behind(room, 0))?;
    save()?;
    let is_empty = emptied(room)?;
    if is_empty {
        attempt(|| owing::emptied(room))?;
    }
    attempt(|| compare(caller, room, true))?;
    save()?;
    if !is_empty {
        warn!("the search of a large chat is still being cleared");
    }
    Ok(())
}

fn noted(outcome: Result<()>) {
    if let Err(why) = outcome {
        warn!("the search is not settled yet, it is tried again: {why}");
    }
}

fn next(caller: &Caller, after: &str) -> Result<Option<String>> {
    let next = Searched::query()
        .filter(Searched::STIRRED.eq(caller.id.as_str()))
        .filter(Searched::SETTLED.eq(false))
        .filter(Searched::ROOM.gt(after))
        .order_by(Searched::ROOM)
        .first()?;
    Ok(next.map(|gate| gate.room))
}

fn settle_stirred(caller: &Caller) -> Result<()> {
    let mut at = String::new();
    while let Some(room) = attempt(|| next(caller, &at))? {
        noted(settle(caller, &room));
        at = room;
    }
    Ok(())
}

pub fn even_out(caller: &Caller) -> Result<()> {
    save()?;
    noted(settle_stirred(caller));
    noted(owing::pay(caller));
    Ok(())
}

pub fn even_out_in(caller: &Caller, room: &str, thing: &Resource) -> Result<()> {
    save()?;
    noted(settle(caller, room));
    noted(owing::pay_for(caller, thing));
    Ok(())
}

pub fn wrote(caller: &Caller, room: &str) -> Result<()> {
    let Some(gate) = gate(room)? else {
        return mark(room, &caller.id, false);
    };
    let rested = Timestamp::now().minus(PAUSE);
    if gate.settled || gate.tried.is_some_and(|at| at > rested) || !is_able(room)? {
        return Ok(());
    }
    acloud::db::statement(r#"UPDATE "searched" SET "stirred" = $2, "tried" = $3 WHERE "room" = $1"#)
        .bind(room.to_owned())
        .bind(caller.id.clone())
        .bind(Timestamp::now())
        .execute()
        .map(drop)
}

fn come_back(caller: &Caller) -> Result<()> {
    let back: Vec<(String,)> =
        acloud::db::statement(r#"DELETE FROM "away" WHERE "person" = $1 RETURNING "room""#)
            .bind(caller.id.clone())
            .rows()?;
    back.iter().try_for_each(|(room,)| mark(room, "", false))
}

fn waiting(caller: &Caller) -> Result<Vec<(String,)>> {
    acloud::db::statement(
        r#"SELECT m."room" FROM "membership" m LEFT JOIN "searched" s ON s."room" = m."room"
            WHERE m."person" = $1 AND m."state" = 'join' AND NOT coalesce(s."settled", false)
                AND (s."tried" IS NULL OR s."tried" < $2)
            ORDER BY s."tried" NULLS FIRST, m."id" LIMIT $3"#,
    )
    .bind(caller.id.clone())
    .bind(Timestamp::now().minus(PAUSE))
    .bind(ROOMS_ASKED)
    .rows()
}

fn settle_waiting(caller: &Caller) -> Result<()> {
    let mut turns = 0;
    for (room,) in attempt(|| waiting(caller))? {
        if turns == ROOMS_AT_ONCE {
            break;
        }
        if attempt(|| is_able(&room))? {
            attempt(|| tried(&room))?;
            save()?;
            noted(settle(caller, &room));
            turns += 1;
        }
    }
    Ok(())
}

pub fn even_out_some(caller: &Caller) -> Result<()> {
    noted(attempt(|| come_back(caller)));
    even_out(caller)?;
    noted(settle_waiting(caller));
    noted(owing::pay_again(caller, PAUSE));
    noted(owing::pay_old(caller));
    Ok(())
}

fn is_able(room: &str) -> Result<bool> {
    let Some(gate) = gate(room)? else {
        return Ok(true);
    };
    let now = Timestamp::now();
    let is_late = gate.refused.is_some_and(|at| at.plus(PATIENCE) < now);
    if gate.takes || is_late || circles::are_held(&gate)? {
        return Ok(true);
    }
    acloud::db::statement(
        r#"UPDATE "searched" SET "refused" = coalesce("refused", $2) WHERE "room" = $1"#,
    )
    .bind(room.to_owned())
    .bind(now)
    .execute()?;
    Ok(false)
}

fn tried(room: &str) -> Result<()> {
    if gate(room)?.is_none() {
        mark(room, "", false)?;
    }
    acloud::db::statement(r#"UPDATE "searched" SET "tried" = $2 WHERE "room" = $1"#)
        .bind(room.to_owned())
        .bind(Timestamp::now())
        .execute()
        .map(drop)
}
