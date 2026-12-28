pub mod boards;
pub mod change;
pub mod config;
mod defaults;
pub mod directory;
pub mod drawing;
mod examples;
pub mod gate;
pub mod layout;
pub mod members;
pub mod offers;
pub mod own_fields;
pub mod passing;
pub mod rights;
pub mod shape;
pub mod sharing;
pub mod statuses;
pub mod templates;
pub mod workdays;
pub mod workflow;

use acloud::prelude::*;
use acloud::sharing::Grantee;

use crate::access::{self, ALL, Level};
use crate::tables::{NewProject, Project, ProjectStar};
use crate::{dates, fail, input, signals};

const COLORS: [&str; 8] = [
    "#1a73e8", "#188038", "#9334e6", "#e8710a", "#12858d", "#d01884", "#4f5bd5", "#b06000",
];

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct CreateProject {
    pub key: String,
    pub name: String,
    pub kind: String,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub lead_id: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub examples: bool,
    #[serde(default)]
    pub like: Option<String>,
    #[serde(default)]
    pub language: Option<String>,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct UpdateProject {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub lead_id: Option<String>,
    #[serde(default)]
    pub archived: Option<bool>,
    #[serde(default)]
    pub rights: Option<rights::Rights>,
    #[serde(default)]
    pub days_off: Option<workdays::DaysOff>,
}

fn key_of(text: &str) -> Result<String> {
    let starts_well = text.starts_with(|c: char| c.is_ascii_uppercase());
    let plain = text
        .bytes()
        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
    if !(2..=10).contains(&text.len()) || !starts_well || !plain {
        return Err(fail::invalid(
            "Use 2 to 10 letters or digits, starting with a letter.",
            "Bitte 2 bis 10 Buchstaben oder Ziffern verwenden, beginnend mit einem Buchstaben.",
        ));
    }
    Ok(text.to_owned())
}

fn lead_of(lead: Option<String>, creator: &str) -> Result<String> {
    let lead = lead.unwrap_or_else(|| creator.to_owned());
    if lead != creator && acloud::people(std::slice::from_ref(&lead))?.is_empty() {
        return Err(fail::invalid(
            "This person does not exist.",
            "Diese Person gibt es nicht.",
        ));
    }
    Ok(lead)
}

fn next_color() -> Result<String> {
    let made = usize::try_from(Project::query().count()?).unwrap_or(0);
    Ok(COLORS[made % COLORS.len()].to_owned())
}

fn checked(input: CreateProject, creator: &str) -> Result<NewProject> {
    Ok(NewProject {
        key: key_of(&input.key.trim().to_uppercase())?,
        name: input::name(&input.name, 80)?,
        description: input::short(input.description.as_deref().unwrap_or(""), 4000)?,
        lead_id: Some(lead_of(input.lead_id, creator)?),
        color: match input.color.as_deref() {
            Some(color) => input::color(color)?,
            None => next_color()?,
        },
        kind: match input.kind.as_str() {
            "scrum" => "scrum",
            _ => "kanban",
        }
        .to_owned(),
        issue_counter: 0,
        created_by: creator.to_owned(),
        created_at: dates::now(),
        archived_at: None,
        rights: None,
        follows_id: None,
        days_off: None,
        drawing: None,
    })
}

pub fn create(input: CreateProject) -> Result<Project> {
    let creator = access::person();
    let like = input.like.clone().filter(|key| !key.is_empty());
    let with_examples = like.is_none() && input.examples;
    let template = templates::of(&input.kind).ok_or_else(|| {
        fail::invalid("There is no such template.", "Diese Vorlage gibt es nicht.")
    })?;
    let tongue = fail::Tongue::of(input.language.as_deref());
    let new = checked(input, &creator)?;
    let lead = new.lead_id.clone().unwrap_or_else(|| creator.clone());
    let project = fail::named(
        Project::insert(new),
        "A project with this key already exists.",
        "Ein Projekt mit diesem Schlüssel gibt es schon.",
    )?;
    let mut members = vec![(Grantee::User(creator.clone()), ALL)];
    if lead != creator {
        members.push((Grantee::User(lead), ALL));
    }
    project.resource().register_shared(&members)?;
    defaults::seed(&project, tongue, template)?;
    if let Some(key) = like {
        sharing::begin(&project, directory::resolve(&key)?)?;
    }
    if with_examples {
        match template.examples.is_empty() {
            true => examples::fill(&project, tongue)?,
            false => defaults::examples(project.id.get(), tongue, template)?,
        }
    }
    Ok(project)
}

pub fn update(id: i64, input: UpdateProject) -> Result<Project> {
    let (mut project, _) = access::project(id, Level::Admin)?;
    if let Some(name) = input.name {
        project.name = input::name(&name, 80)?;
    }
    if let Some(description) = input.description {
        project.description = input::short(&description, 4000)?;
    }
    if let Some(color) = input.color {
        project.color = input::color(&color)?;
    }
    if let Some(lead) = input.lead_id {
        project.lead_id = Some(lead_of(Some(lead), &access::person())?);
    }
    if let Some(rights) = input.rights {
        project.rights = Some(rights.checked()?);
    }
    if let Some(days) = input.days_off {
        project.days_off = Some(days.checked()?);
    }
    if let Some(archived) = input.archived {
        project.archived_at = archived.then(dates::now);
    }
    project.update()?;
    signals::project_changed(&project)?;
    Ok(project)
}

pub fn remove(id: i64) -> Result<()> {
    let (project, _) = access::project(id, Level::Admin)?;
    sharing::release(project.id.get())?;
    crate::code::sources::close_all(project.id.get())?;
    crate::rules::called::close_all(project.id.get())?;
    signals::project_removed(&project)?;
    project.resource().unregister()?;
    crate::issue::attach::release_of_project(project.id.get())?;
    db_delete(project.id.get())?;
    Ok(())
}

fn db_delete(project: i64) -> Result<()> {
    acloud::db::statement(r#"DELETE FROM "issue" WHERE "project_id" = $1"#)
        .bind(project)
        .execute()?;
    acloud::db::statement(r#"DELETE FROM "project" WHERE "id" = $1"#)
        .bind(project)
        .execute()?;
    Ok(())
}

pub fn star(id: i64, starred: bool) -> Result<()> {
    access::require(id, Level::Viewer)?;
    let person = access::person();
    let existing = ProjectStar::query()
        .filter(ProjectStar::PROJECT_ID.eq(id))
        .filter(ProjectStar::USER_ID.eq(person.clone()))
        .first()?;
    match (existing, starred) {
        (None, true) => {
            ProjectStar::insert(crate::tables::NewProjectStar {
                project_id: id,
                user_id: person,
            })?;
        }
        (Some(row), false) => ProjectStar::delete(row.id)?,
        _ => {}
    }
    Ok(())
}
