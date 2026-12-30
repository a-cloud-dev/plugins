use acloud::prelude::*;

use crate::access::Reach;
use crate::planned;
use crate::state::{self, Look, Looks, Sitting};

#[data]
pub struct Named {
    pub seat: i64,
    pub label: String,
    pub title: String,
}

#[data]
pub struct Waiting {
    pub id: i64,
    pub day: String,
    pub by: String,
    pub problem: String,
    pub may_cancel: bool,
}

#[data]
pub struct Card {
    pub seat: i64,
    pub title: String,
    pub department: String,
    pub place: String,
    pub roles: Vec<String>,
    pub holders: Vec<Sitting>,
    pub lead: Option<Named>,
    pub second: Option<Named>,
    pub deputy: Option<Named>,
    pub stands_in: Vec<Named>,
    pub may_change: bool,
    pub is_own: bool,
    pub mine: Option<i32>,
    pub may_own: bool,
    pub waiting: Vec<Waiting>,
}

const STANDS_IN: &str = r#"SELECT "id" FROM "seat"
    WHERE "chart" = $1 AND "deputy" = $2 AND "gone" = false ORDER BY "id" LIMIT 20"#;

const WAITING: &str = r#"SELECT "id", "day", "by", "by_name", "problem" FROM "planned"
    WHERE "chart" = $1 AND "seat" = $2 ORDER BY "day", "id" LIMIT 100"#;

type WaitingRow = (Id, String, String, String, String);

pub fn named(looks: &Looks, id: Option<i64>) -> Option<Named> {
    let id = id?;
    let look = looks.get(&id).filter(|look| !look.gone)?;
    Some(Named {
        seat: id,
        label: look.label(),
        title: look.title.clone(),
    })
}

pub fn veiled(reach: &Reach, seat: i64, mut look: Look) -> Look {
    let see = |field: &str| reach.may_see(field, seat);
    if !see("deputy") {
        look.deputy = None;
    }
    if !see("place") {
        look.place.clear();
    }
    for one in &mut look.holders {
        for (field, text) in [
            ("place", &mut one.place),
            ("phone", &mut one.phone),
            ("address", &mut one.address),
            ("since", &mut one.since),
        ] {
            if !see(field) {
                text.clear();
            }
        }
    }
    look
}

fn stands_in(reach: &Reach, seat: i64) -> Result<Vec<i64>> {
    let rows: Vec<(Id,)> = acloud::db::statement(STANDS_IN)
        .bind(reach.chart.id)
        .bind(seat)
        .rows()?;
    let ids = rows.into_iter().map(|(id,)| id.get());
    Ok(ids.filter(|id| reach.may_see("deputy", *id)).collect())
}

fn waiting(reach: &Reach, seat: i64) -> Result<Vec<Waiting>> {
    if !reach.may_change(seat) {
        return Ok(Vec::new());
    }
    let rows: Vec<WaitingRow> = acloud::db::statement(WAITING)
        .bind(reach.chart.id)
        .bind(seat)
        .rows()?;
    let shown = rows
        .into_iter()
        .map(|(id, day, by, by_name, problem)| Waiting {
            id: id.get(),
            day,
            may_cancel: planned::may_cancel(reach, &by),
            by: by_name,
            problem,
        });
    Ok(shown.collect())
}

pub fn of(reach: &Reach, seat: i64) -> Result<Card> {
    let look = veiled(reach, seat, state::one(reach.chart.id, seat)?);
    let deputies = stands_in(reach, seat)?;
    let mut asked = deputies.clone();
    asked.extend([look.lead, look.second, look.deputy].into_iter().flatten());
    let others = state::some(reach.chart.id, &asked)?;
    let is_own = reach.own == Some(seat);
    let known = deputies.into_iter();
    let is_me = |one: &Sitting| one.person.as_ref() == Some(&reach.me.id);
    let mine = look.holders.iter().position(is_me);
    Ok(Card {
        seat,
        lead: named(&others, look.lead),
        second: named(&others, look.second),
        deputy: named(&others, look.deputy),
        stands_in: known.filter_map(|id| named(&others, Some(id))).collect(),
        title: look.title,
        department: look.department,
        place: look.place,
        roles: look.roles,
        mine: mine.and_then(|at| i32::try_from(at).ok()),
        holders: look.holders,
        may_change: reach.may_change(seat),
        is_own,
        may_own: is_own && (reach.chart.own_details || reach.may_change(seat)),
        waiting: waiting(reach, seat)?,
    })
}
