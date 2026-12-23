use std::collections::HashSet;

use acloud::prelude::*;

use super::plan::{self, Shift};
use super::saved;
use crate::names::Names;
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
    pub mine: bool,
    pub author: String,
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
    let held = PlanScenario::find(Id::from(id))?.ok_or_else(fail::not_found)?;
    if let Some(plan) = held.plan_id {
        saved::one(plan)?;
    }
    match held.owner_id == access::person() {
        true => Ok(held),
        false => Err(fail::not_found()),
    }
}

fn held(keys: &str, projects: &[i64]) -> Result<Vec<PlanScenario>> {
    let all = PlanScenario::query().order_by("id");
    match keys.parse::<i64>() {
        Ok(plan) => all.filter(PlanScenario::PLAN_ID.eq(Some(plan))).all(),
        Err(_) => all
            .filter(PlanScenario::OWNER_ID.eq(access::person()))
            .filter(PlanScenario::PLAN_ID.is_null())
            .filter(PlanScenario::PROJECTS.eq(scope(projects)))
            .all(),
    }
}

pub fn list(keys: &str, projects: &[i64], seen: &HashSet<i64>) -> Result<Vec<ScenarioView>> {
    let found = held(keys, projects)?;
    let person = access::person();
    let others = found.iter().filter(|one| one.owner_id != person);
    let names = Names::load(others.map(|one| one.owner_id.clone()))?;
    let one = |held: PlanScenario| {
        let mine = held.owner_id == person;
        let mut shifts = held.shifts.0;
        shifts.retain(|shift| mine || seen.contains(&shift.id));
        ScenarioView {
            id: held.id.get(),
            name: held.name,
            author: names.get(&held.owner_id).unwrap_or_default(),
            shifts,
            mine,
        }
    };
    Ok(found.into_iter().map(one).collect())
}

pub fn keep(given: ScenarioInput) -> Result<()> {
    let projects = plan::chosen(&given.projects)?;
    if held(&given.projects, &projects)?.len() >= MOST {
        return Err(fail::invalid(
            "At most 20 scenarios for one plan.",
            "Höchstens 20 Szenarien für einen Plan.",
        ));
    }
    PlanScenario::insert(NewPlanScenario {
        plan_id: given.projects.parse().ok(),
        owner_id: access::person(),
        name: input::name(&given.name, LONGEST_NAME)?,
        projects: scope(&projects),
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
    let held = PlanScenario::find(Id::from(id))?.ok_or_else(fail::not_found)?;
    let is_of_my_plan = match held.plan_id {
        Some(plan) => saved::one(plan)?.mine,
        None => false,
    };
    if !is_of_my_plan {
        owned(id)?;
    }
    PlanScenario::delete(held.id)
}
