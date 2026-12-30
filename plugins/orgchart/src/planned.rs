use acloud::prelude::*;
use acloud::{ErrorKind, db};

use crate::access::{self, Reach, Who};
use crate::history::{Difference, Room, brief, differences, links};
use crate::hooks::work;
use crate::language::refuse;
use crate::later::Later;
use crate::state::{self, Look, Looks};
use crate::tables::{Chart, NewPlanned, Planned};
use crate::write::{self, Deed, Wanted};
use crate::{day, edit};

const MOST_WAITING: i64 = 200;
const AT_ONCE: u32 = 20;
const CHARTS: &str = r#"SELECT DISTINCT "chart" FROM "planned" WHERE "problem" = ''"#;
const AHEAD: &str = r#"SELECT "id", "day", "seat", "patch", "by", "by_name", "problem" FROM
    (SELECT *, sum(300 + octet_length("patch"::text)) OVER (ORDER BY "day", "id") AS "size"
     FROM "planned" WHERE "chart" = $1 AND ("day", "id") > ($2, $3)) AS "sized"
    WHERE "size" <= 400000 ORDER BY "day", "id""#;

type Row = (Id, String, Option<Id>, Json<Later>, String, String, String);

#[data]
pub struct Due {
    pub chart: i64,
}

pub fn add(reach: &Reach, seat: Option<i64>, on: &str, patch: Later) -> Result<Planned> {
    if !day::is_day(on) {
        return Err(refuse("This is not a date", "Das ist kein Datum"));
    }
    let waiting = Planned::query().filter(Planned::CHART.eq(reach.chart.id));
    if waiting.count()? >= MOST_WAITING {
        return Err(refuse(
            "At most 200 changes can wait for their day",
            "Höchstens 200 Änderungen können auf ihren Tag warten",
        ));
    }
    let row = Planned::insert(NewPlanned {
        chart: reach.chart.id,
        day: on.to_owned(),
        seat: seat.map(Id::from),
        patch: Json(patch),
        by: reach.me.id.clone(),
        by_name: reach.me.name.clone(),
        made_at: Timestamp::now(),
        problem: String::new(),
    })?;
    acloud::live::changed(&reach.chart)?;
    Ok(row)
}

pub fn may_cancel(reach: &Reach, by: &str) -> bool {
    reach.may_edit() || reach.me.id == by
}

fn may_see(reach: &Reach, seat: Option<i64>, by: &str) -> bool {
    may_cancel(reach, by) || seat.is_some_and(|seat| reach.may_change(seat))
}

pub fn cancel(reach: &Reach, id: Id) -> Result<()> {
    let row = Planned::get(id)?;
    let seat = row.seat.map(Id::get);
    if row.chart != reach.chart.id || !may_see(reach, seat, &row.by) {
        return Err(Error::not_found());
    }
    if !may_cancel(reach, &row.by) {
        return Err(refuse(
            "Only its author or whoever may edit the whole chart calls this off",
            "Das sagt nur ab, wer es geplant hat oder das ganze Organigramm bearbeiten darf",
        ));
    }
    Planned::delete(id)?;
    acloud::live::changed(&reach.chart)
}

fn begin(chart: &Chart, row: &Planned) -> Result<()> {
    let by = Who {
        id: row.by.clone(),
        name: row.by_name.clone(),
    };
    let reach = access::of_person(chart.id, &by)?;
    let seat = row.seat.map(Id::get);
    let before = match seat {
        Some(seat) => state::one(chart.id, seat)?,
        None => Look::default(),
    };
    let look = row.patch.on(&before)?;
    edit::check(&reach, seat, &before, &look)?;
    let deed = Deed::of("planned", by.id, by.name);
    let seat = seat.unwrap_or(0);
    write::apply(chart, &deed, vec![Wanted { seat, look }])?;
    Planned::delete(row.id)
}

fn why(error: &Error) -> String {
    let plain = match error.kind() {
        ErrorKind::NotFound | ErrorKind::Denied => refuse(
            "Whoever planned this may no longer do it, or the position is gone",
            "Wer das geplant hat, darf es nicht mehr, oder die Stelle gibt es nicht mehr",
        ),
        _ => return error.message().to_string(),
    };
    plain.message().to_string()
}

pub fn due() -> Result<()> {
    let charts: Vec<(Id,)> = db::statement(CHARTS).rows()?;
    charts.into_iter().try_for_each(|(id,)| {
        let due = Due { chart: id.get() };
        work::BEGIN.key(format!("due-{id}")).enqueue(&due)
    })
}

pub fn begin_some(due: &Due) -> Result<()> {
    let found = Chart::query().filter(Chart::ID.eq(Id::from(due.chart)));
    let Some(chart) = found.first()? else {
        return Ok(());
    };
    write::lock(chart.id)?;
    let today = day::today(&chart.zone)?;
    let rows = Planned::query()
        .filter(Planned::CHART.eq(chart.id))
        .filter(Planned::PROBLEM.eq(String::new()))
        .filter(Planned::DAY.le(today))
        .order_by("day")
        .page(Page {
            offset: 0,
            limit: AT_ONCE,
        })
        .all()?;
    let last = rows.last().map(|row| row.id);
    let is_more = rows.len() == AT_ONCE as usize;
    for row in rows {
        if let Err(error) = db::attempt(|| begin(&chart, &row)) {
            let problem = why(&error);
            Planned { problem, ..row }.update()?;
            acloud::live::changed(&chart)?;
        }
    }
    match last.filter(|_| is_more) {
        Some(last) => work::BEGIN
            .key(format!("due-{}-{last}", chart.id))
            .enqueue(due),
        None => Ok(()),
    }
}

#[data]
pub struct Ahead {
    pub id: i64,
    pub seat: Option<i64>,
    pub day: String,
    pub label: String,
    pub by: String,
    pub problem: String,
    pub may_cancel: bool,
    pub differences: Vec<Difference>,
}

fn rows_of(reach: &Reach) -> Result<Vec<Row>> {
    let mut rows: Vec<Row> = Vec::new();
    loop {
        let (day, id) = rows
            .last()
            .map_or((String::new(), Id::from(0)), |row| (row.1.clone(), row.0));
        let part: Vec<Row> = db::statement(AHEAD)
            .bind(reach.chart.id)
            .bind(day)
            .bind(id)
            .rows()?;
        if part.is_empty() {
            rows.retain(|row| may_see(reach, row.2.map(Id::get), &row.4));
            return Ok(rows);
        }
        rows.extend(part);
    }
}

fn shown(reach: &Reach, row: Row, looks: &Looks, room: &mut Room) -> Option<Ahead> {
    let (id, day, seat, patch, by, by_name, problem) = row;
    let seat = seat.map(Id::get);
    let nothing = Look::default();
    let before = match seat {
        Some(seat) => looks.get(&seat)?,
        None => &nothing,
    };
    let after = patch.on(before).unwrap_or_else(|_| before.clone());
    Some(Ahead {
        id: id.get(),
        seat,
        day,
        label: brief(if seat.is_some() { before } else { &after }.label()),
        by: by_name,
        problem,
        may_cancel: may_cancel(reach, &by),
        differences: room.take(differences(before, &after, looks)),
    })
}

pub fn ahead(reach: &Reach) -> Result<Vec<Ahead>> {
    let rows = rows_of(reach)?;
    let of_patch = |row: &Row| [row.2.map(Id::get), row.3.lead, row.3.second, row.3.deputy];
    let mut asked: Vec<i64> = rows.iter().flat_map(of_patch).flatten().collect();
    let named = state::some(reach.chart.id, &asked)?;
    asked.extend(links(named.values()));
    let looks = state::some(reach.chart.id, &asked)?;
    let mut room = Room::default();
    let all = rows.into_iter();
    Ok(all
        .filter_map(|row| shown(reach, row, &looks, &mut room))
        .collect())
}
