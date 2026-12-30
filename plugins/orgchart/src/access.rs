use std::collections::HashSet;

use acloud::prelude::*;
use acloud::{ErrorKind, Standing, db, directory};

use crate::language::refuse;
use crate::tables::{Chart, Holder};
use crate::{tree, write};

const NO_GROUP: &str = "0";

pub enum Part {
    All,
    Below { own: i64, seats: HashSet<i64> },
    Nothing,
}

#[derive(Clone)]
pub struct Who {
    pub id: String,
    pub name: String,
}

pub struct Reach {
    pub chart: Chart,
    pub me: Who,
    pub may_share: bool,
    pub part: Part,
    pub own: Option<i64>,
}

pub fn is_administrator() -> Result<bool> {
    match directory::members(NO_GROUP, None, 1) {
        Err(error) if error.kind() == ErrorKind::Denied => Ok(false),
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
        _ => Ok(true),
    }
}

pub fn open(id: Id) -> Result<Reach> {
    let me = me()?;
    let actions = Chart::item(id).my_actions()?;
    let me = Who {
        id: me.id,
        name: me.name,
    };
    reach(id, me, &actions)
}

pub fn locked(id: Id) -> Result<Reach> {
    if !Chart::item(id).can("view")? {
        return Err(Error::not_found());
    }
    write::lock(id)?;
    open(id)
}

pub fn of_person(id: Id, who: &Who) -> Result<Reach> {
    if matches!(
        acloud::standing_of(&[&who.id])?.first(),
        Some(Standing::Away | Standing::Gone)
    ) {
        return Err(refuse(
            "Whoever planned this has no account here any more",
            "Wer das geplant hat, hat hier kein Konto mehr",
        ));
    }
    let item = Chart::item(id);
    let asked = [who.id.clone()];
    let mut actions = Vec::new();
    for action in ["view", "edit"] {
        if !item.who_may(action, &asked)?.is_empty() {
            actions.push(action.to_owned());
        }
    }
    reach(id, who.clone(), &actions)
}

fn reach(id: Id, me: Who, actions: &[String]) -> Result<Reach> {
    let may = |action: &str| actions.iter().any(|one| one == action);
    if !may("view") {
        return Err(Error::not_found());
    }
    let chart = Chart::get(id)?;
    let own = own_seat(chart.id, &me.id)?;
    let part = match own {
        _ if may("edit") => Part::All,
        Some(own) if chart.leads_edit => below(chart.id, own)?,
        _ => Part::Nothing,
    };
    Ok(Reach {
        chart,
        me,
        may_share: may("share"),
        part,
        own,
    })
}

fn below(chart: Id, own: i64) -> Result<Part> {
    let seats = tree::below(&tree::leads(chart)?, own);
    Ok(if seats.is_empty() {
        Part::Nothing
    } else {
        Part::Below { own, seats }
    })
}

pub fn own_seat(chart: Id, person: &str) -> Result<Option<i64>> {
    let found = Holder::query()
        .filter(Holder::CHART.eq(chart))
        .filter(Holder::PERSON.eq(person.to_owned()))
        .first()?;
    Ok(found.map(|holder| holder.seat.get()))
}

pub fn visible() -> Result<Vec<Chart>> {
    Chart::query().allowed_to("view")?.order_by("name").all()
}

pub fn exists_any() -> Result<bool> {
    let found: Option<(Id,)> = db::statement(r#"SELECT "id" FROM "chart" LIMIT 1"#).one()?;
    Ok(found.is_some())
}

pub fn not_yours() -> Error {
    refuse(
        "You may not change this position",
        "Diese Stelle darfst du nicht ändern",
    )
}

impl Reach {
    pub fn may_edit(&self) -> bool {
        matches!(self.part, Part::All)
    }

    pub fn may_change(&self, seat: i64) -> bool {
        match &self.part {
            Part::All => true,
            Part::Below { seats, .. } => seats.contains(&seat),
            Part::Nothing => false,
        }
    }

    pub fn may_lead(&self, lead: Option<i64>) -> bool {
        match (&self.part, lead) {
            (Part::All, _) => true,
            (Part::Below { own, seats }, Some(lead)) => lead == *own || seats.contains(&lead),
            _ => false,
        }
    }

    pub fn require_change(&self, seat: i64) -> Result<()> {
        self.may_change(seat).then_some(()).ok_or_else(not_yours)
    }

    pub fn require_lead(&self, lead: Option<i64>) -> Result<()> {
        self.may_lead(lead).then_some(()).ok_or_else(not_yours)
    }

    pub fn require_edit(&self) -> Result<()> {
        self.may_edit().then_some(()).ok_or_else(Error::denied)
    }

    pub fn require_share(&self) -> Result<()> {
        self.may_share.then_some(()).ok_or_else(Error::denied)
    }

    pub fn may_see(&self, field: &str, seat: i64) -> bool {
        !self.chart.hidden.0.iter().any(|one| one == field)
            || self.may_change(seat)
            || self.own == Some(seat)
    }
}
