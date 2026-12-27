use acloud::prelude::*;
use acloud::sharing;

use crate::names::Names;
use crate::project::directory;
use crate::tables::{NewSavedPlan, SavedPlan};
use crate::{access, dates, fail, input, once};

const LONGEST_NAME: usize = 80;
const MOST_PROJECTS: usize = 20;
const MOST_PLANS: i64 = 50;

#[acloud::data]
pub struct PlanInput {
    pub name: Option<String>,
    pub projects: Option<String>,
}

#[acloud::data]
#[derive(Clone)]
#[serde(rename_all = "camelCase")]
pub struct SavedPlanView {
    pub id: i64,
    pub name: String,
    pub mine: bool,
    pub owner_name: String,
    pub partial: bool,
    #[serde(skip)]
    pub projects: Vec<i64>,
}

fn read() -> Result<Vec<SavedPlanView>> {
    let given = sharing::accessible("saved_plan", "view")?;
    let ids = given.iter().filter_map(|held| held.id.parse::<i64>().ok());
    let found = SavedPlan::query()
        .filter(SavedPlan::ID.is_in(ids.map(Id::from)))
        .order_by("name")
        .all()?;
    let person = access::person();
    let others = found.iter().filter(|held| held.owner_id != person);
    let names = Names::load(others.map(|held| held.owner_id.clone()))?;
    let open: Vec<i64> = directory::open()?.iter().map(|p| p.id).collect();
    let one = |held: SavedPlan| {
        let wanted = held.projects.0;
        let projects: Vec<i64> = open
            .iter()
            .filter(|id| wanted.contains(id))
            .copied()
            .collect();
        SavedPlanView {
            id: held.id.get(),
            mine: held.owner_id == person,
            owner_name: names.get(&held.owner_id).unwrap_or_default(),
            name: held.name,
            partial: projects.len() < wanted.len(),
            projects,
        }
    };
    Ok(found.into_iter().map(one).collect())
}

pub fn list() -> Result<Vec<SavedPlanView>> {
    once::of("plans".to_owned(), read)
}

pub fn one(id: i64) -> Result<SavedPlanView> {
    let found = list()?.into_iter().find(|plan| plan.id == id);
    found.ok_or_else(fail::not_found)
}

fn owned(id: i64) -> Result<SavedPlan> {
    SavedPlan::find(Id::from(id))?
        .filter(|held| held.owner_id == access::person())
        .ok_or_else(fail::not_found)
}

fn projects(keys: &str) -> Result<Vec<i64>> {
    let wanted: Vec<&str> = keys.split(',').collect();
    let open = directory::open()?;
    let held = open.iter().filter(|p| wanted.contains(&p.key.as_str()));
    let ids: Vec<i64> = held.take(MOST_PROJECTS).map(|p| p.id).collect();
    if ids.is_empty() {
        return Err(fail::invalid(
            "A plan needs at least one project.",
            "Ein Plan braucht mindestens ein Projekt.",
        ));
    }
    Ok(ids)
}

pub fn create(given: &PlanInput) -> Result<i64> {
    let held = SavedPlan::query().filter(SavedPlan::OWNER_ID.eq(access::person()));
    if held.count()? >= MOST_PLANS {
        return Err(fail::invalid(
            "You can have at most 50 plans.",
            "Du kannst höchstens 50 Pläne haben.",
        ));
    }
    let made = SavedPlan::insert(NewSavedPlan {
        owner_id: access::person(),
        name: input::name(given.name.as_deref().unwrap_or_default(), LONGEST_NAME)?,
        projects: Json(projects(given.projects.as_deref().unwrap_or_default())?),
        created_at: dates::now(),
    })?;
    made.resource().register()?;
    Ok(made.id.get())
}

pub fn change(id: i64, given: &PlanInput) -> Result<()> {
    let mut held = owned(id)?;
    if let Some(name) = &given.name {
        held.name = input::name(name, LONGEST_NAME)?;
    }
    if let Some(keys) = &given.projects {
        held.projects = Json(projects(keys)?);
    }
    held.update()?;
    Ok(())
}

pub fn remove(id: i64) -> Result<()> {
    let held = owned(id)?;
    held.resource().unregister()?;
    SavedPlan::delete(held.id)
}
