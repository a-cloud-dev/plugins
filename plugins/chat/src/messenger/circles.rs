use acloud::prelude::*;

use super::access;
use super::granting::{Given, end, give};
use super::tables::{Circle, Membership, NewCircle, NewSearched, Searched};
use super::tally;
use crate::context::Caller;
use crate::work;

const MOST_PEOPLE: i64 = 200;
const MOST_CIRCLES: usize = 50;
const ROOMS_AT_ONCE: usize = 5;
const ROOMS_WAITING: i64 = 200;

struct Acting<'a> {
    me: &'a str,
    room: &'a str,
    removes: bool,
}

fn gate(room: &str) -> Result<Searched> {
    let known = Searched::query().filter(Searched::ROOM.eq(room)).first()?;
    known.map_or_else(
        || {
            Searched::insert(NewSearched {
                room: room.to_owned(),
                upto: 0,
                open: false,
                settled: false,
            })
        },
        Ok,
    )
}

fn circles(room: &str) -> Result<Vec<Circle>> {
    Circle::query()
        .filter(Circle::ROOM.eq(room))
        .order_by("begins")
        .all()
}

fn begin_circle(room: &str, begins: i64) -> Result<Circle> {
    Circle::insert(NewCircle {
        room: room.to_owned(),
        begins,
        open: false,
    })
}

fn first_said(room: &str, from: i64, to: i64) -> Result<Option<i64>> {
    let found: Option<(i64,)> = acloud::db::statement(
        r#"SELECT "position" FROM "said" WHERE "room" = $1 AND "position" >= $2 AND "position" < $3
            AND "kind" = 'message' ORDER BY "position" LIMIT 1"#,
    )
    .bind(room.to_owned())
    .bind(from)
    .bind(to)
    .one()?;
    Ok(found.map(|(position,)| position))
}

fn cut(room: &str, inside: &[Membership]) -> Result<Vec<Circle>> {
    let mut all = circles(room)?;
    if all.is_empty() {
        all.push(begin_circle(room, 0)?);
    }
    let mut starts: Vec<i64> = inside.iter().map(|one| one.since).collect();
    starts.sort_unstable();
    starts.dedup();
    for start in starts {
        let last = all.last().map_or(0, |circle| circle.begins);
        if start > last && all.len() < MOST_CIRCLES && first_said(room, last, start)?.is_some() {
            all.push(begin_circle(room, start)?);
        }
    }
    Ok(all)
}

fn save_circle(circle: &Circle, open: bool) -> Result<()> {
    acloud::db::statement(r#"UPDATE "circle" SET "open" = $2 WHERE "id" = $1"#)
        .bind(circle.id)
        .bind(open)
        .execute()
        .map(drop)
}

fn renewed(circle: Circle) -> Result<Circle> {
    let (room, begins) = (circle.room.clone(), circle.begins);
    acloud::db::statement(r#"DELETE FROM "circle" WHERE "id" = $1"#)
        .bind(circle.id)
        .execute()?;
    begin_circle(&room, begins)
}

fn give_circle(
    acting: &Acting<'_>,
    circle: Circle,
    ends: i64,
    inside: &[Membership],
) -> Result<Given> {
    let first = first_said(acting.room, circle.begins, ends)?;
    let people: Vec<String> = inside
        .iter()
        .filter(|one| first.is_none_or(|first| one.since <= first))
        .map(|one| one.person.clone())
        .collect();
    let mut circle = circle;
    let mut given = give(&circle.resource(), circle.open, &people, acting.me)?;
    if given == Given::Refused && acting.removes {
        circle = renewed(circle)?;
        given = give(&circle.resource(), false, &people, acting.me)?;
        given = if given == Given::Whole {
            Given::Fresh
        } else {
            given
        };
    }
    let is_open = given != Given::Closed;
    if is_open != circle.open {
        save_circle(&circle, is_open)?;
    }
    Ok(match given {
        Given::Partly if !circle.open => Given::Fresh,
        given => given,
    })
}

fn close(room: &str) -> Result<()> {
    let gate = gate(room)?;
    if gate.open {
        end(&gate.resource())?;
    }
    for circle in circles(room)?.iter().filter(|circle| circle.open) {
        end(&circle.resource())?;
        save_circle(circle, false)?;
    }
    if !gate.open && gate.settled {
        return Ok(());
    }
    Searched {
        upto: 0,
        open: false,
        settled: true,
        ..gate
    }
    .update()?;
    queue(room)
}

fn queue(room: &str) -> Result<()> {
    work::FIND.key(room).enqueue(&room.to_owned())
}

fn settled(acting: &Acting<'_>) -> Result<()> {
    let room = acting.room;
    tally::hold(room)?;
    let inside = || {
        Membership::query()
            .filter(Membership::ROOM.eq(room))
            .filter(Membership::STATE.eq("join"))
    };
    let is_kept = (1..=MOST_PEOPLE).contains(&inside().count()?);
    if access::talk(room)?.encrypted || !is_kept {
        return close(room);
    }
    let inside = inside().all()?;
    let mut gate = gate(room)?;
    let (mut is_whole, mut upto) = (true, gate.upto);
    let all = cut(room, &inside)?;
    let ends: Vec<i64> = all
        .iter()
        .skip(1)
        .map(|circle| circle.begins)
        .chain([i64::MAX])
        .collect();
    for (circle, ends) in all.into_iter().zip(ends) {
        let begins = circle.begins;
        match give_circle(acting, circle, ends, &inside)? {
            Given::Whole | Given::Closed => {}
            Given::Fresh => upto = upto.min(begins - 1).max(0),
            Given::Partly | Given::Refused => is_whole = false,
        }
    }
    let people: Vec<String> = inside.iter().map(|one| one.person.clone()).collect();
    let mut given = give(&gate.resource(), gate.open, &people, acting.me)?;
    if given == Given::Refused && acting.removes {
        acloud::db::statement(r#"DELETE FROM "searched" WHERE "id" = $1"#)
            .bind(gate.id)
            .execute()?;
        gate = self::gate(room)?;
        given = give(&gate.resource(), false, &people, acting.me)?;
    }
    let is_open = given != Given::Closed;
    if !gate.open {
        upto = 0;
    }
    let is_behind = is_open && (!gate.open || upto < gate.upto);
    Searched {
        upto,
        open: is_open,
        settled: is_whole && matches!(given, Given::Whole | Given::Fresh),
        ..gate
    }
    .update()?;
    if is_behind && first_said(room, upto + 1, i64::MAX)?.is_some() {
        return queue(room);
    }
    Ok(())
}

pub fn settle(caller: &Caller, room: &str) -> Result<()> {
    settled(&Acting {
        me: &caller.id,
        room,
        removes: false,
    })
}

pub fn shown_out(caller: &Caller, room: &str) -> Result<()> {
    settled(&Acting {
        me: &caller.id,
        room,
        removes: true,
    })
}

pub fn unsettle(room: &str) -> Result<()> {
    acloud::db::statement(r#"UPDATE "searched" SET "settled" = false WHERE "room" = $1"#)
        .bind(room.to_owned())
        .execute()
        .map(drop)
}

pub fn settle_some(caller: &Caller) -> Result<()> {
    let waiting: Vec<(String,)> = acloud::db::statement(
        r#"SELECT m."room" FROM "membership" m
            JOIN "conversation" t ON t."room" = m."room" AND NOT t."encrypted"
            LEFT JOIN "searched" s ON s."room" = m."room"
            WHERE m."person" = $1 AND m."state" = 'join' AND NOT coalesce(s."settled", false)
            ORDER BY m."id" LIMIT $2"#,
    )
    .bind(caller.id.clone())
    .bind(ROOMS_WAITING)
    .rows()?;
    if waiting.is_empty() {
        return Ok(());
    }
    let minute = usize::try_from(Timestamp::now().unix_seconds() / 60).unwrap_or(0);
    let turn = minute * ROOMS_AT_ONCE % waiting.len();
    let next = waiting.iter().cycle().skip(turn);
    let next = next.take(waiting.len().min(ROOMS_AT_ONCE));
    let mut rooms: Vec<String> = next.map(|(room,)| room.clone()).collect();
    rooms.sort();
    rooms.iter().try_for_each(|room| settle(caller, room))
}

pub fn closed(kind: &str, id: &str) -> Result<()> {
    let shut = match kind {
        "searched" => r#"UPDATE "searched" SET "open" = false, "settled" = false WHERE "id" = $1"#,
        "circle" => r#"UPDATE "circle" SET "open" = false WHERE "id" = $1"#,
        _ => return Ok(()),
    };
    acloud::db::statement(shut)
        .bind(id.parse::<i64>()?)
        .execute()
        .map(drop)
}
