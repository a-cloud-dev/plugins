use acloud::prelude::*;

use super::{GadgetView, view};
use crate::access;
use crate::search::{self, run};
use crate::tables::{Dashboard, Gadget, NewDashboard, NewGadget};
use crate::{dates, fail, input};

const GADGET_LIMIT: usize = 20;
const DASHBOARD_LIMIT: i64 = 30;

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct GadgetInput {
    pub title: String,
    pub kind: String,
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    pub group_by: Option<String>,
    #[serde(default)]
    pub across: Option<String>,
}

#[acloud::data]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum DashboardChange {
    Add {
        name: String,
    },
    Rename {
        id: i64,
        name: String,
    },
    Remove {
        id: i64,
    },
    AddGadget {
        #[serde(default)]
        dashboard: Option<i64>,
        gadget: GadgetInput,
    },
    AddGadgets {
        #[serde(default)]
        dashboard: Option<i64>,
        gadgets: Vec<GadgetInput>,
    },
    EditGadget {
        id: i64,
        gadget: GadgetInput,
    },
    MoveGadget {
        id: i64,
        by: i64,
    },
    RemoveGadget {
        id: i64,
    },
}

struct Checked {
    title: String,
    group_by: Option<String>,
    across: Option<String>,
}

fn group(wanted: Option<&str>) -> Result<Option<String>> {
    match wanted.unwrap_or("status") {
        word @ ("status" | "priority" | "assignee" | "type" | "project" | "sprint") => {
            Ok(Some(word.to_owned()))
        }
        _ => Err(fail::invalid(
            "Issues cannot be grouped by this field here.",
            "Nach diesem Feld lassen sich Vorgänge hier nicht gruppieren.",
        )),
    }
}

fn parted(wanted: Option<&str>) -> Result<Option<String>> {
    match wanted {
        Some(word) if run::SPREADS.contains(&word) => Ok(Some(word.to_owned())),
        _ => group(wanted),
    }
}

fn checked(input: &GadgetInput) -> Result<Checked> {
    let title = input::name(&input.title, 100)?;
    if input.kind != "note" {
        search::check(&input.query)?;
    } else if input.query.chars().count() > 2000 {
        return Err(fail::invalid(
            "A text has at most 2,000 characters.",
            "Ein Text hat höchstens 2.000 Zeichen.",
        ));
    }
    let (group_by, across) = match input.kind.as_str() {
        "list" | "trend" | "sprint" | "burndown" | "age" | "resolution" | "stays" | "releases"
        | "activity" | "note" => (None, None),
        "count" | "ring" => (parted(input.group_by.as_deref())?, None),
        "matrix" => (
            group(input.group_by.as_deref())?,
            group(Some(input.across.as_deref().unwrap_or("assignee")))?,
        ),
        _ => {
            return Err(fail::invalid(
                "Choose what the tile shows.",
                "Bitte wählen, was die Kachel zeigt.",
            ));
        }
    };
    Ok(Checked {
        title,
        group_by,
        across,
    })
}

fn owned(id: i64) -> Result<Dashboard> {
    Dashboard::find(Id::from(id))?
        .filter(|dashboard| dashboard.owner_id == access::person())
        .ok_or_else(fail::not_found)
}

fn own_gadget(id: i64) -> Result<Gadget> {
    Gadget::find(Id::from(id))?
        .filter(|gadget| gadget.user_id == access::person())
        .ok_or_else(fail::not_found)
}

fn insert(name: String) -> Result<Dashboard> {
    let made = Dashboard::insert(NewDashboard {
        owner_id: access::person(),
        name,
        created_at: dates::now(),
    })?;
    made.resource().register()?;
    Ok(made)
}

const ADOPT: &str = r#"UPDATE "gadget" SET "dashboard_id" = $1
  WHERE "user_id" = $2 AND "dashboard_id" IS NULL"#;

fn first() -> Result<Dashboard> {
    if let Some(found) = super::own()?.into_iter().next() {
        return Ok(found);
    }
    let made = insert(String::new())?;
    acloud::db::statement(ADOPT)
        .bind(made.id.get())
        .bind(access::person())
        .execute()?;
    Ok(made)
}

fn add(name: &str) -> Result<i64> {
    let name = input::name(name, 80)?;
    first()?;
    let held = Dashboard::query()
        .filter(Dashboard::OWNER_ID.eq(access::person()))
        .count()?;
    if held >= DASHBOARD_LIMIT {
        return Err(fail::invalid(
            "You can have at most 30 dashboards.",
            "Du kannst höchstens 30 Dashboards haben.",
        ));
    }
    Ok(insert(name)?.id.get())
}

fn held(dashboard: &Dashboard) -> Result<Vec<Gadget>> {
    Gadget::query()
        .filter(Gadget::DASHBOARD_ID.eq(Some(dashboard.id.get())))
        .order_by("position")
        .order_by("id")
        .all()
}

pub fn add_gadget(dashboard: Option<i64>, input: &GadgetInput) -> Result<GadgetView> {
    let dashboard = dashboard.map_or_else(first, owned)?;
    let gadgets = held(&dashboard)?;
    if gadgets.len() >= GADGET_LIMIT {
        return Err(fail::invalid(
            "A dashboard holds at most 20 tiles.",
            "Ein Dashboard hat höchstens 20 Kacheln.",
        ));
    }
    let Checked {
        title,
        group_by,
        across,
    } = checked(input)?;
    Gadget::insert(NewGadget {
        user_id: access::person(),
        dashboard_id: Some(dashboard.id.get()),
        title,
        kind: input.kind.clone(),
        query: input.query.clone(),
        group_by,
        across,
        position: gadgets.last().map_or(0, |last| last.position + 1),
        created_at: dates::now(),
    })
    .map(view)
}

fn edit(id: i64, input: &GadgetInput) -> Result<()> {
    let mut gadget = own_gadget(id)?;
    let Checked {
        title,
        group_by,
        across,
    } = checked(input)?;
    gadget.title = title;
    gadget.kind.clone_from(&input.kind);
    gadget.query.clone_from(&input.query);
    gadget.group_by = group_by;
    gadget.across = across;
    gadget.update()?;
    Ok(())
}

fn shift(id: i64, by: i64) -> Result<()> {
    let dashboard = own_gadget(id)?.dashboard_id.map_or_else(first, owned)?;
    let mut gadgets = held(&dashboard)?;
    let Some(from) = gadgets.iter().position(|gadget| gadget.id.get() == id) else {
        return Err(fail::not_found());
    };
    let last = gadgets.len() as i64 - 1;
    let moved = gadgets.remove(from);
    gadgets.insert((from as i64 + by.signum()).clamp(0, last) as usize, moved);
    for (position, mut gadget) in (0..).zip(gadgets) {
        if gadget.position != position {
            gadget.position = position;
            gadget.update()?;
        }
    }
    Ok(())
}

pub fn remove_gadget(id: i64) -> Result<()> {
    Gadget::delete(own_gadget(id)?.id)
}

pub fn apply(change: DashboardChange) -> Result<Option<i64>> {
    match change {
        DashboardChange::Add { name } => return add(&name).map(Some),
        DashboardChange::Rename { id, name } => {
            let mut dashboard = owned(id)?;
            dashboard.name = input::name(&name, 80)?;
            dashboard.update()?;
        }
        DashboardChange::Remove { id } => {
            let dashboard = owned(id)?;
            dashboard.resource().unregister()?;
            Dashboard::delete(dashboard.id)?;
        }
        DashboardChange::AddGadget { dashboard, gadget } => {
            add_gadget(dashboard, &gadget)?;
        }
        DashboardChange::AddGadgets { dashboard, gadgets } => {
            for gadget in &gadgets {
                add_gadget(dashboard, gadget)?;
            }
        }
        DashboardChange::EditGadget { id, gadget } => edit(id, &gadget)?,
        DashboardChange::MoveGadget { id, by } => shift(id, by)?,
        DashboardChange::RemoveGadget { id } => remove_gadget(id)?,
    }
    Ok(None)
}
