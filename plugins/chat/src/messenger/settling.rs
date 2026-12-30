use std::collections::HashSet;
use std::time::Duration;

use acloud::prelude::*;
use acloud::search;

use super::balance::Work;
use super::circles::{self, first_said};
use super::tables::{Away, Membership, Searched};
use super::{access, owing, tally};
use crate::context::Caller;
use crate::work;

const MOST_PEOPLE: i64 = 200;
const FEW_ENOUGH: i64 = 190;
const ROOMS_AT_ONCE: usize = 5;
const ROOMS_ASKED: i64 = 50;
const EMPTIED_AT_ONCE: i64 = 900;
const MOST_ROUNDS: usize = 60;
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
            ON CONFLICT ("room") DO UPDATE SET "settled" = false, "stirred" = excluded."stirred",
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

fn joined(gate: &Searched) -> Result<Vec<Membership>> {
    let inside = || {
        Membership::query()
            .filter(Membership::ROOM.eq(gate.room.as_str()))
            .filter(Membership::STATE.eq("join"))
    };
    let most = if gate.open { MOST_PEOPLE } else { FEW_ENOUGH };
    if access::talk(&gate.room)?.encrypted || inside().count()? > most {
        return Ok(Vec::new());
    }
    inside().all()
}

fn away(room: &str) -> Result<HashSet<String>> {
    let found = Away::query().filter(Away::ROOM.eq(room)).all()?;
    Ok(found.into_iter().map(|one| one.person).collect())
}

fn emptied(room: &str) -> Result<bool> {
    let mut before = i64::MAX;
    for _ in 0..MOST_ROUNDS {
        let next: Vec<(String, i64)> = acloud::db::statement(
            r#"SELECT "event", "position" FROM "said" WHERE "room" = $1 AND "kind" = 'message'
                AND "position" < $2 ORDER BY "position" DESC LIMIT $3"#,
        )
        .bind(room.to_owned())
        .bind(before)
        .bind(EMPTIED_AT_ONCE)
        .rows()?;
        let Some((_, last)) = next.last() else {
            return Ok(true);
        };
        before = *last;
        let events: Vec<String> = next.into_iter().map(|(event, _)| event).collect();
        search::remove(&events)?;
        acloud::db::save()?;
    }
    Ok(false)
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
    let mut places = if inside.is_empty() {
        circles::closing(&gate)?
    } else {
        circles::wanted(&gate, &inside)?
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
        r#"UPDATE "searched" SET "settled" = $2, "refused" = $3, "takes" = false, "stirred" = ''
            WHERE "room" = $1"#,
    )
    .bind(room.to_owned())
    .bind(work.is_whole)
    .bind((!work.is_whole).then_some(refused))
    .execute()?;
    if work.is_behind {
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
    let compared = acloud::db::attempt(|| compare(caller, room, false))?;
    acloud::db::save()?;
    if matches!(compared, Compared::Even) {
        return Ok(());
    }
    let is_empty = emptied(room)?;
    if is_empty {
        owing::emptied(room)?;
    }
    behind(room, 0)?;
    acloud::db::attempt(|| compare(caller, room, true))?;
    acloud::db::save()?;
    if is_empty {
        return Ok(());
    }
    Err(Error::conflict("problem.searchLate"))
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

pub fn even_out(caller: &Caller) -> Result<()> {
    acloud::db::save()?;
    let (mut done, mut at) = (Ok(()), String::new());
    while let Some(room) = next(caller, &at)? {
        done = done.and(settle(caller, &room));
        at = room;
    }
    done.and(owing::pay(caller))
}

fn come_back(caller: &Caller) -> Result<()> {
    let back: Vec<(String,)> =
        acloud::db::statement(r#"DELETE FROM "away" WHERE "person" = $1 RETURNING "room""#)
            .bind(caller.id.clone())
            .rows()?;
    back.iter().try_for_each(|(room,)| mark(room, "", false))
}

pub fn even_out_some(caller: &Caller) -> Result<()> {
    come_back(caller)?;
    let mut done = even_out(caller);
    let waiting: Vec<(String,)> = acloud::db::statement(
        r#"SELECT m."room" FROM "membership" m LEFT JOIN "searched" s ON s."room" = m."room"
            WHERE m."person" = $1 AND m."state" = 'join' AND NOT coalesce(s."settled", false)
                AND (s."tried" IS NULL OR s."tried" < $2)
            ORDER BY s."tried" NULLS FIRST, m."id" LIMIT $3"#,
    )
    .bind(caller.id.clone())
    .bind(Timestamp::now().minus(PAUSE))
    .bind(ROOMS_ASKED)
    .rows()?;
    let mut turns = 0;
    for (room,) in waiting {
        if !is_able(&room)? {
            continue;
        }
        tried(&room)?;
        turns += 1;
        done = done.and(settle(caller, &room));
        if turns == ROOMS_AT_ONCE {
            break;
        }
    }
    owing::pay_again(caller, PAUSE)?;
    owing::pay_old(caller)?;
    done
}

fn is_able(room: &str) -> Result<bool> {
    let Some(gate) = gate(room)? else {
        return Ok(true);
    };
    let now = Timestamp::now();
    if gate.refused.is_some_and(|at| at.plus(PATIENCE) < now) || circles::are_held(&gate)? {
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
        .execute()?;
    acloud::db::save()
}
