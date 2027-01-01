use acloud::prelude::*;

use crate::access::{self, Reach};
use crate::language::refuse;
use crate::later::Later;
use crate::state::{self, Look, Sitting};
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

pub fn chosen(id: i64) -> Option<i64> {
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
            fits(holders.len())?;
            next.holders = holders.iter().map(sitting).collect::<Result<_>>()?;
        }
        whole(next)
    }
}

fn fits(count: usize) -> Result<()> {
    if count > MOST_TOGETHER {
        return Err(refuse(
            "One position holds at most 20 people",
            "Eine Stelle fasst höchstens 20 Personen",
        ));
    }
    Ok(())
}

pub fn whole(look: Look) -> Result<Look> {
    fits(look.holders.len())?;
    if look.holders.is_empty() && look.title.is_empty() {
        return Err(refuse(
            "An open position needs a title",
            "Eine offene Stelle braucht einen Titel",
        ));
    }
    Ok(look)
}

fn correct(before: &Look, next: &Look) -> Look {
    let mut allowed = Look {
        place: next.place.clone(),
        lead: next.lead,
        second: next.second,
        deputy: next.deputy,
        ..before.clone()
    };
    for (one, wanted) in allowed.holders.iter_mut().zip(&next.holders) {
        one.phone.clone_from(&wanted.phone);
        one.place.clone_from(&wanted.place);
    }
    allowed
}

pub fn check(reach: &Reach, seat: Option<i64>, before: &Look, next: &Look) -> Result<()> {
    if !reach.may_edit() {
        let seat = seat.ok_or_else(access::not_yours)?;
        reach.require_change(seat)?;
        if correct(before, next) != *next {
            return Err(refuse(
                "Only those who may edit the whole chart change people, titles, departments and roles",
                "Personen, Titel, Abteilungen und Rollen ändert nur, wer das ganze Organigramm bearbeiten darf",
            ));
        }
    }
    if next.lead != before.lead {
        reach.require_lead(next.lead)?;
    }
    for (now, held) in [(next.second, before.second), (next.deputy, before.deputy)] {
        let Some(id) = now.filter(|_| now != held) else {
            continue;
        };
        if Some(id) == seat {
            return Err(refuse(
                "A position cannot stand in for itself",
                "Eine Stelle kann nicht für sich selbst einstehen",
            ));
        }
        reach.require_lead(Some(id))?;
        state::one(reach.chart.id, id)?;
    }
    Ok(())
}

fn is_ahead(reach: &Reach, day: &str) -> Result<bool> {
    Ok(!day.is_empty() && day > day::today(&reach.chart.zone)?.as_str())
}

fn plan(reach: &Reach, day: &str, before: &Look, wanted: Wanted) -> Result<Done> {
    let seat = (wanted.seat > 0).then_some(wanted.seat);
    let later = Later::between(before, &wanted.look);
    write::check(&reach.chart, &[wanted])?;
    let row = planned::add(reach, seat, day, later)?;
    Ok(Done {
        step: String::new(),
        seat: seat.unwrap_or(0),
        planned: Some(row.id.get()),
    })
}

pub fn create(reach: &Reach, input: &Input) -> Result<Done> {
    let nothing = Look::default();
    let mut look = input.patch.on(&nothing)?;
    check(reach, None, &nothing, &look)?;
    names::resolve(&mut look, &[])?;
    let wanted = Wanted { seat: 0, look };
    if is_ahead(reach, &input.day)? {
        return plan(reach, &input.day, &nothing, wanted);
    }
    let deed = Deed::mine("added")?;
    let made = write::apply(&reach.chart, &deed, vec![wanted])?;
    Ok(Done {
        step: deed.step,
        seat: made.first().copied().unwrap_or(0),
        planned: None,
    })
}

pub fn change(reach: &Reach, seat: i64, input: &Input) -> Result<Done> {
    let before = state::one(reach.chart.id, seat)?;
    let mut look = input.patch.on(&before)?;
    check(reach, Some(seat), &before, &look)?;
    names::resolve(&mut look, &before.holders)?;
    let is_move = before.lead != look.lead;
    let wanted = Wanted { seat, look };
    if is_ahead(reach, &input.day)? {
        return plan(reach, &input.day, &before, wanted);
    }
    let deed = Deed::mine(if is_move { "moved" } else { "changed" })?;
    write::apply(&reach.chart, &deed, vec![wanted])?;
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
    let before = state::one(reach.chart.id, seat)?;
    if !reach.may_edit() {
        return Err(access::not_yours());
    }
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
