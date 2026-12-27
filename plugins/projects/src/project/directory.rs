use std::collections::HashMap;

use acloud::prelude::*;

use crate::access::{Level, Visible};
use crate::names::Names;
use crate::project::rights::Rights;
use crate::tables::{Project, ProjectStar};
use crate::{access, input, once, own};

const DIRECTORY_LIMIT: usize = 500;

#[acloud::data]
#[derive(Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProjectView {
    pub id: i64,
    pub key: String,
    pub name: String,
    pub description: String,
    pub lead_id: Option<String>,
    pub lead_name: Option<String>,
    pub color: String,
    pub kind: String,
    pub created_at: i64,
    pub archived: bool,
    pub starred: bool,
    pub role: i32,
    pub rights: Rights,
    pub open_issues: Option<i64>,
}

fn open_counts(visible: &Visible) -> Result<HashMap<i64, i64>> {
    let rows: Vec<(i64, i64)> = acloud::db::statement(
        concat!(r#"SELECT "project_id", count(*) FROM "issue" i
           WHERE "resolved_at" IS NULL AND "archived_at" IS NULL
             AND "project_id" = ANY(cast(replace(replace(cast($1 -> 'projects' AS text), '[', '{'), ']', '}') AS bigint[]))"#, seen!("i", "$1"), r#"
           GROUP BY "project_id""#),
    )
    .bind(visible.sight())
    .rows()?;
    Ok(rows.into_iter().collect())
}

fn stars() -> Result<Vec<i64>> {
    if let Some(own) = own::held() {
        return Ok(own.stars);
    }
    let held = ProjectStar::query()
        .filter(ProjectStar::USER_ID.eq(access::person()))
        .all()?;
    Ok(held.into_iter().map(|star| star.project_id).collect())
}

fn views(
    projects: Vec<Project>,
    visible: &Visible,
    counts: Option<&HashMap<i64, i64>>,
) -> Result<Vec<ProjectView>> {
    let stars = stars()?;
    let leads = projects.iter().filter_map(|p| p.lead_id.clone());
    let names = Names::load(leads.filter(|_| counts.is_some()))?;
    Ok(projects
        .into_iter()
        .map(|p| {
            let id = p.id.get();
            ProjectView {
                id,
                lead_name: names.of(p.lead_id.as_deref()),
                starred: stars.contains(&id),
                rights: Rights::of(&p),
                role: visible.level(id).map_or(0, |l| l as i32),
                open_issues: counts.map(|counts| counts.get(&id).copied().unwrap_or(0)),
                archived: p.archived_at.is_some(),
                key: p.key,
                name: p.name,
                description: p.description,
                lead_id: p.lead_id,
                color: p.color,
                kind: p.kind,
                created_at: p.created_at,
            }
        })
        .collect())
}

pub fn all(visible: &Visible) -> Result<Vec<Project>> {
    if let Some(own) = own::held() {
        return Ok(own.projects);
    }
    Project::query()
        .filter(Project::ID.is_in(visible.ids.iter().map(|&id| Id::from(id))))
        .all()
}

pub fn open() -> Result<Vec<ProjectView>> {
    once::of("projects".to_owned(), || {
        found("", false, &Visible::load()?, None)
    })
}

pub fn list(text: &str, archived: bool) -> Result<Vec<ProjectView>> {
    let visible = Visible::load()?;
    found(text, archived, &visible, Some(&open_counts(&visible)?))
}

fn found(
    text: &str,
    archived: bool,
    visible: &Visible,
    counts: Option<&HashMap<i64, i64>>,
) -> Result<Vec<ProjectView>> {
    let text = text.trim();
    let mut found: Vec<Project> = all(visible)?
        .into_iter()
        .filter(|p| p.archived_at.is_some() == archived)
        .filter(|p| {
            text.is_empty()
                || input::contains(&p.name, text)
                || p.key.starts_with(&text.to_uppercase())
        })
        .collect();
    found.sort_by_key(|p| p.name.to_lowercase());
    found.truncate(DIRECTORY_LIMIT);
    views(found, visible, counts)
}

pub fn view(id: i64) -> Result<ProjectView> {
    let level = access::require(id, Level::Viewer)?;
    if once::active()
        && let Some(found) = open()?.into_iter().find(|p| p.id == id)
    {
        return Ok(found);
    }
    let visible = Visible {
        ids: vec![id],
        levels: vec![(id, level)],
        open: Vec::new(),
    };
    let counts = open_counts(&visible)?;
    views(vec![Project::get(Id::from(id))?], &visible, Some(&counts))?
        .pop()
        .ok_or_else(crate::fail::not_found)
}

pub fn resolve(reference: &str) -> Result<i64> {
    if once::active() {
        let key = reference.to_uppercase();
        let mut own = all(&Visible::load()?)?.into_iter();
        if let Some(found) = own.find(|p| p.key == key) {
            return Ok(found.id.get());
        }
    }
    let is_number = !reference.is_empty() && reference.bytes().all(|b| b.is_ascii_digit());
    let id = if is_number {
        reference.parse().ok()
    } else {
        Project::query()
            .filter(Project::KEY.eq(reference.to_uppercase()))
            .first()?
            .map(|p| p.id.get())
    };
    let id = id.ok_or_else(crate::fail::not_found)?;
    access::require(id, Level::Viewer)?;
    Ok(id)
}

pub fn led(id: i64) -> Result<ProjectView> {
    let mut found = view(id)?;
    found.lead_name = Names::load(found.lead_id.clone())?.of(found.lead_id.as_deref());
    Ok(found)
}
