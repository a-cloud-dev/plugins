use acloud::prelude::*;
use acloud::sharing::Resource;

use super::tables::{Circle, Membership, NewCircle, Searched};
use super::{granting, owing};

const MOST_CIRCLES: usize = 50;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Gate,
    Circle,
}

pub struct Place {
    pub kind: Kind,
    pub thing: Resource,
    pub begins: i64,
    pub is_open: bool,
    pub people: Vec<String>,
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

pub fn first_said(room: &str, from: i64, to: i64) -> Result<Option<i64>> {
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

fn at_gate(gate: &Searched, people: Vec<String>) -> Place {
    Place {
        kind: Kind::Gate,
        thing: gate.resource(),
        begins: 0,
        is_open: gate.open,
        people,
    }
}

fn at_circle(circle: &Circle, people: Vec<String>) -> Place {
    Place {
        kind: Kind::Circle,
        thing: circle.resource(),
        begins: circle.begins,
        is_open: circle.open,
        people,
    }
}

pub fn closing(gate: &Searched) -> Result<Vec<Place>> {
    let all = circles(&gate.room)?;
    let all = all.iter().map(|circle| at_circle(circle, Vec::new()));
    Ok([at_gate(gate, Vec::new())].into_iter().chain(all).collect())
}

pub fn are_held(gate: &Searched) -> Result<bool> {
    for place in closing(gate)?.iter().filter(|place| place.is_open) {
        if !granting::may_give(&place.thing)? {
            return Ok(false);
        }
    }
    Ok(true)
}

pub fn wanted(gate: &Searched, inside: &[Membership]) -> Result<Vec<Place>> {
    let all = cut(&gate.room, inside)?;
    let next = all.iter().skip(1).map(|circle| circle.begins);
    let ends: Vec<i64> = next.chain([i64::MAX]).collect();
    let everybody = inside.iter().map(|one| one.person.clone()).collect();
    let mut places = vec![at_gate(gate, everybody)];
    for (circle, ends) in all.iter().zip(ends) {
        let first = first_said(&gate.room, circle.begins, ends)?;
        let people = inside
            .iter()
            .filter(|one| first.is_none_or(|first| one.since <= first))
            .map(|one| one.person.clone())
            .collect();
        places.push(at_circle(circle, people));
    }
    Ok(places)
}

impl Place {
    pub fn set_open(&mut self, is_open: bool) -> Result<()> {
        self.is_open = is_open;
        let text = match self.kind {
            Kind::Gate => r#"UPDATE "searched" SET "open" = $2 WHERE "id" = $1"#,
            Kind::Circle => r#"UPDATE "circle" SET "open" = $2 WHERE "id" = $1"#,
        };
        acloud::db::statement(text)
            .bind(self.thing.id().parse::<i64>()?)
            .bind(is_open)
            .execute()
            .map(drop)
    }

    pub fn renew(&mut self, room: &str) -> Result<()> {
        owing::retire(room, &self.thing)?;
        let text = match self.kind {
            Kind::Gate => {
                r#"UPDATE "searched" SET "id" = DEFAULT, "open" = false WHERE "id" = $1 RETURNING "id""#
            }
            Kind::Circle => {
                r#"UPDATE "circle" SET "id" = DEFAULT, "open" = false WHERE "id" = $1 RETURNING "id""#
            }
        };
        let made: Option<(i64,)> = acloud::db::statement(text)
            .bind(self.thing.id().parse::<i64>()?)
            .one()?;
        let (id,) = made.ok_or_else(Error::not_found)?;
        self.thing = Resource::new(self.thing.owner(), self.thing.kind(), id);
        self.is_open = false;
        Ok(())
    }
}

pub fn closed(kind: &str, id: &str) -> Result<()> {
    let shut = match kind {
        "searched" => r#"UPDATE "searched" SET "open" = false, "settled" = false WHERE "id" = $1"#,
        "circle" => {
            r#"WITH shut AS (UPDATE "circle" SET "open" = false WHERE "id" = $1 RETURNING "room")
                UPDATE "searched" SET "settled" = false WHERE "room" IN (SELECT "room" FROM shut)"#
        }
        _ => return Ok(()),
    };
    acloud::db::statement(shut)
        .bind(id.parse::<i64>()?)
        .execute()?;
    owing::forgotten(kind, id)
}
