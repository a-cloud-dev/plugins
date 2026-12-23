use acloud::prelude::*;

use crate::access::{self, Level, Visible};
use crate::fail;
use crate::tables::{NewQuiet, Quiet};

const KINDS: [&str; 8] = [
    "assigned",
    "mentioned",
    "commented",
    "changed",
    "due",
    "rule",
    "approval",
    "added",
];
const MOST_PROJECTS: usize = 200;

#[acloud::data]
#[derive(Default)]
#[serde(default)]
pub struct Choices {
    pub kinds: Vec<String>,
    pub projects: Vec<i64>,
}

fn of(person: String) -> Result<Vec<Quiet>> {
    Quiet::query().filter(Quiet::USER_ID.eq(person)).all()
}

pub fn mine() -> Result<Choices> {
    let visible = Visible::load()?;
    let mut held = Choices::default();
    for quiet in of(access::person())? {
        held.kinds.extend(quiet.kind);
        let project = quiet.project_id;
        held.projects
            .extend(project.filter(|id| visible.level(*id).is_some()));
    }
    Ok(held)
}

pub fn choose(wanted: &Choices) -> Result<Choices> {
    let known = wanted
        .kinds
        .iter()
        .all(|kind| KINDS.contains(&kind.as_str()));
    if !known || wanted.projects.len() > MOST_PROJECTS {
        return Err(fail::invalid(
            "Unknown notification.",
            "Unbekannte Benachrichtigung.",
        ));
    }
    let person = access::person();
    let add = |kind: Option<String>, project_id: Option<i64>| {
        Quiet::insert(NewQuiet {
            user_id: person.clone(),
            kind,
            project_id,
        })
    };
    for old in of(person.clone())? {
        Quiet::delete(old.id)?;
    }
    let (mut kinds, mut projects) = (wanted.kinds.clone(), wanted.projects.clone());
    kinds.sort_unstable();
    kinds.dedup();
    projects.sort_unstable();
    projects.dedup();
    for kind in kinds {
        add(Some(kind), None)?;
    }
    for project in projects {
        access::require(project, Level::Viewer)?;
        add(None, Some(project))?;
    }
    mine()
}

pub fn listening(kind: &str, project: i64, people: &[String]) -> Result<Vec<String>> {
    if people.is_empty() {
        return Ok(Vec::new());
    }
    let quiet: Vec<String> = Quiet::query()
        .filter(Quiet::USER_ID.is_in(people.to_vec()))
        .all()?
        .into_iter()
        .filter(|q| q.kind.as_deref() == Some(kind) || q.project_id == Some(project))
        .map(|q| q.user_id)
        .collect();
    let mut left = people.to_vec();
    left.retain(|person| !quiet.contains(person));
    Ok(left)
}
