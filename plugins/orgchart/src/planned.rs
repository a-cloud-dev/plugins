use acloud::db;
use acloud::prelude::*;

use crate::access::Reach;
use crate::day;
use crate::edit::Patch;
use crate::history::{Difference, differences};
use crate::language::refuse;
use crate::state;
use crate::tables::{Chart, NewPlanned, Planned};
use crate::write::{self, Deed, Wanted};

const MOST_WAITING: i64 = 500;
const CHARTS: &str = r#"SELECT DISTINCT "chart" FROM "planned" WHERE "problem" = ''"#;

pub fn add(reach: &Reach, seat: i64, on: &str, patch: Patch) -> Result<Planned> {
    if !day::is_day(on) {
        return Err(refuse("This is not a date", "Das ist kein Datum"));
    }
    let waiting = Planned::query().filter(Planned::CHART.eq(reach.chart.id));
    if waiting.count()? >= MOST_WAITING {
        return Err(refuse(
            "At most 500 changes can wait for their day",
            "Höchstens 500 Änderungen können auf ihren Tag warten",
        ));
    }
    let row = Planned::insert(NewPlanned {
        chart: reach.chart.id,
        day: on.to_owned(),
        seat: Id::from(seat),
        patch: Json(patch),
        by: reach.me.id.clone(),
        by_name: reach.me.name.clone(),
        made_at: Timestamp::now(),
        problem: String::new(),
    })?;
    acloud::live::changed(&reach.chart)?;
    Ok(row)
}

pub fn cancel(reach: &Reach, id: Id) -> Result<()> {
    let row = Planned::get(id)?;
    if row.chart != reach.chart.id {
        return Err(Error::not_found());
    }
    reach.require_change(row.seat.get())?;
    Planned::delete(id)?;
    acloud::live::changed(&reach.chart)
}

pub fn of_chart(chart: Id) -> Result<Vec<Planned>> {
    Planned::query()
        .filter(Planned::CHART.eq(chart))
        .order_by("day")
        .all()
}

fn begin(chart: &Chart, row: &Planned) -> Result<()> {
    let seat = row.seat.get();
    write::lock(chart.id)?;
    let before = state::one(chart.id, seat)?;
    let look = row.patch.on(&before)?;
    let deed = Deed::of("planned", row.by.clone(), row.by_name.clone());
    write::apply(chart, &deed, vec![Wanted { seat, look }])?;
    Planned::delete(row.id)
}

pub fn due() -> Result<()> {
    let charts: Vec<(Id,)> = db::statement(CHARTS).rows()?;
    for (id,) in charts {
        let chart = Chart::get(id)?;
        let today = day::today(&chart.zone)?;
        let rows = of_chart(id)?.into_iter();
        for row in rows.filter(|row| row.day <= today && row.problem.is_empty()) {
            if let Err(error) = db::attempt(|| begin(&chart, &row)) {
                let problem = error.message().to_string();
                Planned { problem, ..row }.update()?;
                acloud::live::changed(&chart)?;
            }
        }
    }
    Ok(())
}

#[data]
pub struct Ahead {
    pub id: i64,
    pub seat: i64,
    pub day: String,
    pub label: String,
    pub by: String,
    pub problem: String,
    pub differences: Vec<Difference>,
}

pub fn ahead(reach: &Reach) -> Result<Vec<Ahead>> {
    let rows = of_chart(reach.chart.id)?;
    let of_patch = |row: &Planned| {
        let patch = &row.patch;
        let seats = [Some(row.seat.get()), patch.lead, patch.second, patch.deputy];
        seats.into_iter().flatten()
    };
    let mut asked: Vec<i64> = rows.iter().flat_map(of_patch).collect();
    let named = state::some(reach.chart.id, &asked)?;
    let links = named.values();
    asked.extend(
        links
            .flat_map(|look| [look.lead, look.second, look.deputy])
            .flatten(),
    );
    let looks = state::some(reach.chart.id, &asked)?;
    let shown = rows.into_iter().filter_map(|row| {
        let seat = row.seat.get();
        let before = looks.get(&seat).filter(|_| reach.may_change(seat))?;
        let after = row.patch.on(before).unwrap_or_else(|_| before.clone());
        Some(Ahead {
            id: row.id.get(),
            seat,
            day: row.day,
            label: before.label(),
            by: row.by_name,
            problem: row.problem,
            differences: differences(before, &after, &looks),
        })
    });
    Ok(shown.collect())
}
