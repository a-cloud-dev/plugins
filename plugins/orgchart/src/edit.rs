use acloud::prelude::*;

use crate::access::Reach;
use crate::language::refuse;
use crate::state::{self, Look, Sitting};
use crate::tables::Planned;
use crate::text::{self, LINE, NAME, PHONE};
use crate::write::{self, Deed, Wanted};
use crate::{day, names, planned};

const MOST_TOGETHER: usize = 20;
const TEAM: &str = r#"SELECT "id" FROM "seat"
    WHERE "chart" = $1 AND "lead" = $2 AND "gone" = false ORDER BY "id" LIMIT 5000"#;

#[data]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Patch {
    pub title: Option<String>,
    pub department: Option<String>,
    pub place: Option<String>,
    pub lead: Option<i64>,
    pub second: Option<i64>,
    pub deputy: Option<i64>,
    #[serde(default)]
    pub roles: Option<Vec<String>>,
    pub holders: Option<Vec<Sitting>>,
}

#[data]
#[derive(Clone, Debug)]
pub struct Input {
    pub patch: Patch,
    #[serde(default)]
    pub day: String,
}

#[data]
pub struct Done {
    pub step: String,
    pub seat: i64,
    pub planned: Option<i64>,
}

#[data]
pub struct OwnInput {
    pub phone: String,
    pub place: String,
}

fn chosen(id: i64) -> Option<i64> {
    (id > 0).then_some(id)
}

fn sitting(one: &Sitting) -> Result<Sitting> {
    let name = text::line(&one.name, NAME)?;
    let since = one.since.trim();
    if one.person.is_none() && name.is_empty() {
        return Err(refuse(
            "A person needs a name",
            "Eine Person braucht einen Namen",
        ));
    }
    if !since.is_empty() && !day::is_day(since) {
        return Err(refuse(
            "The first day is not a date",
            "Der erste Tag ist kein Datum",
        ));
    }
    Ok(Sitting {
        person: one.person.clone(),
        name,
        address: text::line(&one.address, NAME * 2)?,
        phone: text::line(&one.phone, PHONE)?,
        place: text::line(&one.place, LINE)?,
        since: since.to_owned(),
    })
}

impl Patch {
    pub fn on(&self, look: &Look) -> Result<Look> {
        let mut next = look.clone();
        for (field, wanted) in [
            (&mut next.title, &self.title),
            (&mut next.department, &self.department),
            (&mut next.place, &self.place),
        ] {
            if let Some(wanted) = wanted {
                *field = text::line(wanted, LINE)?;
            }
        }
        for (field, wanted) in [
            (&mut next.lead, self.lead),
            (&mut next.second, self.second),
            (&mut next.deputy, self.deputy),
        ] {
            if let Some(wanted) = wanted {
                *field = chosen(wanted);
            }
        }
        if let Some(roles) = &self.roles {
            next.roles = text::roles(roles.iter())?;
        }
        if let Some(holders) = &self.holders {
            if holders.len() > MOST_TOGETHER {
                return Err(refuse(
                    "One position holds at most 20 people",
                    "Eine Position fasst höchstens 20 Personen",
                ));
            }
            next.holders = holders.iter().map(sitting).collect::<Result<_>>()?;
        }
        if next.holders.is_empty() && next.title.is_empty() {
            return Err(refuse(
                "An open position needs a title",
                "Eine offene Position braucht einen Titel",
            ));
        }
        Ok(next)
    }
}

fn check_reach(reach: &Reach, seat: i64, before: &Look, next: &Look) -> Result<()> {
    if seat > 0 {
        reach.require_change(seat)?;
    }
    if seat <= 0 || next.lead != before.lead {
        reach.require_lead(next.lead)?;
    }
    check_links(reach, seat, before, next)
}

fn check_links(reach: &Reach, seat: i64, before: &Look, next: &Look) -> Result<()> {
    for (now, held) in [(next.second, before.second), (next.deputy, before.deputy)] {
        let Some(id) = now.filter(|_| now != held) else {
            continue;
        };
        if id == seat {
            return Err(refuse(
                "A position cannot stand in for itself",
                "Eine Position kann nicht für sich selbst einstehen",
            ));
        }
        state::one(reach.chart.id, id)?;
    }
    Ok(())
}

pub fn create(reach: &Reach, input: &Input) -> Result<Done> {
    let nothing = Look::default();
    let mut look = input.patch.on(&nothing)?;
    check_reach(reach, 0, &nothing, &look)?;
    names::resolve(&mut look, &[])?;
    let deed = Deed::mine("added")?;
    let made = write::apply(&reach.chart, &deed, vec![Wanted { seat: 0, look }])?;
    Ok(Done {
        step: deed.step,
        seat: made.first().copied().unwrap_or(0),
        planned: None,
    })
}

pub fn change(reach: &Reach, seat: i64, input: &Input) -> Result<Done> {
    write::lock(reach.chart.id)?;
    let before = state::one(reach.chart.id, seat)?;
    let mut look = input.patch.on(&before)?;
    check_reach(reach, seat, &before, &look)?;
    names::resolve(&mut look, &before.holders)?;
    if !input.day.is_empty() && input.day > day::today(&reach.chart.zone)? {
        write::check(
            &reach.chart,
            &[Wanted {
                seat,
                look: look.clone(),
            }],
        )?;
        let mut patch = input.patch.clone();
        patch.holders = patch.holders.map(|_| look.holders.clone());
        let row: Planned = planned::add(reach, seat, &input.day, patch)?;
        return Ok(Done {
            step: String::new(),
            seat,
            planned: Some(row.id.get()),
        });
    }
    let is_move = before.lead != look.lead;
    let deed = Deed::mine(if is_move { "moved" } else { "changed" })?;
    write::apply(&reach.chart, &deed, vec![Wanted { seat, look }])?;
    Ok(Done {
        step: deed.step,
        seat,
        planned: None,
    })
}

fn team(chart: Id, seat: i64) -> Result<Vec<i64>> {
    let rows: Vec<(Id,)> = acloud::db::statement(TEAM).bind(chart).bind(seat).rows()?;
    Ok(rows.into_iter().map(|(id,)| id.get()).collect())
}

pub fn remove(reach: &Reach, seat: i64) -> Result<Done> {
    write::lock(reach.chart.id)?;
    let before = state::one(reach.chart.id, seat)?;
    reach.require_change(seat)?;
    let left = state::some(reach.chart.id, &team(reach.chart.id, seat)?)?;
    let lead = before.lead;
    let mut wanted: Vec<Wanted> = left
        .into_iter()
        .map(|(seat, look)| Wanted {
            seat,
            look: Look { lead, ..look },
        })
        .collect();
    let look = Look {
        gone: true,
        holders: Vec::new(),
        ..before
    };
    wanted.push(Wanted { seat, look });
    let deed = Deed::mine("removed")?;
    write::apply(&reach.chart, &deed, wanted)?;
    Ok(Done {
        step: deed.step,
        seat,
        planned: None,
    })
}

pub fn own_details(reach: &Reach, input: &OwnInput) -> Result<Done> {
    let own = reach.own.ok_or_else(Error::not_found)?;
    if !reach.chart.own_details && !reach.may_change(own) {
        return Err(Error::denied());
    }
    write::lock(reach.chart.id)?;
    let before = state::one(reach.chart.id, own)?;
    let mut look = before.clone();
    for one in &mut look.holders {
        if one.person.as_ref() == Some(&reach.me.id) {
            one.phone = text::line(&input.phone, PHONE)?;
            one.place = text::line(&input.place, LINE)?;
        }
    }
    let deed = Deed::mine("changed")?;
    write::apply(&reach.chart, &deed, vec![Wanted { seat: own, look }])?;
    Ok(Done {
        step: deed.step,
        seat: own,
        planned: None,
    })
}
