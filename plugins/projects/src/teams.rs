use acloud::http::Json;
use acloud::prelude::*;

use crate::input::nullable;
use crate::issue::detail::Who;
use crate::names::Names;
use crate::tables::{NewTeam, Team};
use crate::{access, dates, fail, input};

const LONGEST_NAME: usize = 80;
const MOST_TEAMS: i64 = 300;
const MOST_PEOPLE: usize = 100;
const HIGHEST_PACE: f64 = 10_000.0;

#[acloud::data]
#[derive(Default)]
#[serde(default)]
pub struct TeamInput {
    pub name: Option<String>,
    pub people: Option<Vec<String>>,
    #[serde(deserialize_with = "nullable")]
    pub pace: Option<Option<f64>>,
}

#[acloud::data]
pub struct TeamView {
    pub id: i64,
    pub name: String,
    pub people: Vec<Who>,
    pub pace: Option<f64>,
    pub mine: bool,
}

#[acloud::data]
pub struct TeamName {
    pub id: i64,
    pub name: String,
}

fn may_change(team: &Team, person: &str) -> bool {
    let is_left = team.owner_id.is_none() && team.people.is_empty();
    is_left || team.owner_id.as_deref() == Some(person) || team.people.iter().any(|p| p == person)
}

pub fn list() -> Result<Vec<TeamView>> {
    let found = Team::query().order_by("name").all()?;
    let names = Names::load(found.iter().flat_map(|team| team.people.0.clone()))?;
    let person = access::person();
    let one = |team: Team| TeamView {
        id: team.id.get(),
        mine: may_change(&team, &person),
        people: team
            .people
            .0
            .into_iter()
            .map(|id| Who {
                name: names.get(&id).unwrap_or_default(),
                id,
            })
            .collect(),
        name: team.name,
        pace: team.pace,
    };
    Ok(found.into_iter().map(one).collect())
}

pub fn names() -> Result<Vec<TeamName>> {
    let found = Team::query().order_by("name").all()?;
    let one = |team: Team| TeamName {
        id: team.id.get(),
        name: team.name,
    };
    Ok(found.into_iter().map(one).collect())
}

pub fn name_of(id: Option<i64>) -> Result<Option<String>> {
    match id {
        Some(id) => Ok(Team::find(Id::from(id))?.map(|team| team.name)),
        None => Ok(None),
    }
}

pub fn known(id: Option<i64>) -> Result<Option<i64>> {
    match id {
        Some(id) if Team::find(Id::from(id))?.is_none() => Err(fail::invalid(
            "There is no such team.",
            "Dieses Team gibt es nicht.",
        )),
        id => Ok(id),
    }
}

fn people(wanted: &[String]) -> Result<Json<Vec<String>>> {
    let mut people = wanted.to_vec();
    people.sort();
    people.dedup();
    if people.len() > MOST_PEOPLE {
        return Err(fail::invalid(
            "A team has at most 100 people.",
            "Ein Team hat höchstens 100 Personen.",
        ));
    }
    if acloud::people(&people)?.len() < people.len() {
        return Err(fail::invalid(
            "This person does not exist.",
            "Diese Person gibt es nicht.",
        ));
    }
    Ok(Json(people))
}

fn pace(wanted: Option<f64>) -> Result<Option<f64>> {
    match wanted {
        Some(pace) if !(pace > 0.0 && pace <= HIGHEST_PACE) => Err(fail::invalid(
            "The pace is a number above 0.",
            "Das Tempo ist eine Zahl über 0.",
        )),
        pace => Ok(pace),
    }
}

fn taken<T>(result: Result<T>) -> Result<T> {
    fail::named(
        result,
        "A team with this name already exists.",
        "Ein Team mit diesem Namen gibt es schon.",
    )
}

pub fn create(given: &TeamInput) -> Result<i64> {
    if Team::query().count()? >= MOST_TEAMS {
        return Err(fail::invalid(
            "There can be at most 300 teams.",
            "Es kann höchstens 300 Teams geben.",
        ));
    }
    let made = taken(Team::insert(NewTeam {
        name: input::name(given.name.as_deref().unwrap_or_default(), LONGEST_NAME)?,
        people: people(given.people.as_deref().unwrap_or_default())?,
        pace: pace(given.pace.flatten())?,
        owner_id: Some(access::person()),
        created_at: dates::now(),
    }))?;
    Ok(made.id.get())
}

fn held(id: i64) -> Result<Team> {
    let team = Team::find(Id::from(id))?.ok_or_else(fail::not_found)?;
    if may_change(&team, &access::person()) {
        return Ok(team);
    }
    Err(fail::denied(
        "Only the people of a team can change it.",
        "Nur die Personen eines Teams können es ändern.",
    ))
}

pub fn change(id: i64, given: &TeamInput) -> Result<()> {
    let mut team = held(id)?;
    if let Some(name) = &given.name {
        team.name = input::name(name, LONGEST_NAME)?;
    }
    if let Some(wanted) = &given.people {
        let new: Vec<String> = wanted
            .iter()
            .filter(|person| !team.people.contains(person))
            .cloned()
            .collect();
        people(&new)?;
        team.people = Json(wanted.clone());
    }
    if let Some(wanted) = given.pace {
        team.pace = pace(wanted)?;
    }
    taken(team.update()).map(drop)
}

pub fn remove(id: i64) -> Result<()> {
    let team = held(id)?;
    acloud::db::statement(r#"UPDATE "issue" SET "team_id" = NULL WHERE "team_id" = $1"#)
        .bind(id)
        .execute()?;
    Team::delete(team.id)
}
