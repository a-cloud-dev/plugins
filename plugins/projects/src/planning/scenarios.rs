use acloud::prelude::*;

use super::plan::{self, Shift};
use crate::tables::{NewPlanScenario, PlanScenario};
use crate::{access, dates, fail, input};

const LONGEST_NAME: usize = 80;
const MOST: usize = 20;

#[acloud::data]
pub struct ScenarioInput {
    pub name: String,
    #[serde(default)]
    pub projects: String,
    pub shifts: Vec<Shift>,
}

#[acloud::data]
pub struct ScenarioView {
    pub id: i64,
    pub name: String,
    pub shifts: Vec<Shift>,
}

impl From<PlanScenario> for ScenarioView {
    fn from(held: PlanScenario) -> Self {
        Self {
            id: held.id.get(),
            name: held.name,
            shifts: held.shifts.0,
        }
    }
}

fn scope(projects: &[i64]) -> String {
    let mut ids = projects.to_vec();
    ids.sort_unstable();
    let ids: Vec<String> = ids.iter().map(ToString::to_string).collect();
    ids.join(",")
}

fn checked(shifts: Vec<Shift>) -> Result<Vec<Shift>> {
    plan::not_too_many(&shifts)?;
    if shifts.is_empty() {
        return Err(fail::invalid(
            "Move something first, then keep it.",
            "Verschiebe zuerst etwas, dann kannst du es behalten.",
        ));
    }
    let one = |shift: Shift| {
        Ok(Shift {
            id: shift.id,
            start: dates::checked_date(&shift.start)?,
            end: dates::checked_date(&shift.end)?,
        })
    };
    shifts.into_iter().map(one).collect()
}

fn owned(id: i64) -> Result<PlanScenario> {
    PlanScenario::find(Id::from(id))?
        .filter(|held| held.owner_id == access::person())
        .ok_or_else(fail::not_found)
}

fn mine(projects: &str) -> Result<Vec<PlanScenario>> {
    PlanScenario::query()
        .filter(PlanScenario::OWNER_ID.eq(access::person()))
        .filter(PlanScenario::PROJECTS.eq(projects.to_owned()))
        .order_by("id")
        .all()
}

pub fn list(projects: &[i64]) -> Result<Vec<ScenarioView>> {
    let found = mine(&scope(projects))?.into_iter();
    Ok(found.map(ScenarioView::from).collect())
}

pub fn keep(given: ScenarioInput) -> Result<()> {
    let projects = scope(&plan::chosen(&given.projects)?);
    if mine(&projects)?.len() >= MOST {
        return Err(fail::invalid(
            "At most 20 scenarios for one plan.",
            "Höchstens 20 Szenarien für einen Plan.",
        ));
    }
    PlanScenario::insert(NewPlanScenario {
        owner_id: access::person(),
        name: input::name(&given.name, LONGEST_NAME)?,
        projects,
        shifts: Json(checked(given.shifts)?),
        changed_at: dates::now(),
    })?;
    Ok(())
}

pub fn change(id: i64, given: ScenarioInput) -> Result<()> {
    let mut held = owned(id)?;
    held.name = input::name(&given.name, LONGEST_NAME)?;
    held.shifts = Json(checked(given.shifts)?);
    held.changed_at = dates::now();
    held.update()?;
    Ok(())
}

pub fn remove(id: i64) -> Result<()> {
    PlanScenario::delete(owned(id)?.id)
}
