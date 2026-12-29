pub mod affected;
pub mod archive;
pub mod attach;
pub mod bulk;
pub mod catalogue;
pub mod comments;
pub mod copy;
pub mod create;
pub mod detail;
pub mod extras;
pub mod fields;
pub mod given;
pub mod history;
pub mod links;
pub mod more;
pub mod movement;
pub mod own_values;
pub mod pack;
pub mod patch;
pub mod picks;
pub mod reactions;
pub mod relocate;
pub mod resolution;
pub mod restatus;
pub mod rows;
pub mod votes;
pub mod watch;
pub mod worklogs;

use acloud::prelude::*;

use crate::access::{self, Level};
use crate::project::rights::{self, Right};
use crate::tables::{Issue, Project};
use crate::{fail, secrecy};

pub struct Loaded {
    pub issue: Issue,
    pub project: Project,
}

pub fn load(id: i64, need: Level) -> Result<Loaded> {
    let loaded = held(id, need)?;
    if need >= Level::Member {
        archive::refuse(&loaded.issue)?;
    }
    Ok(loaded)
}

pub fn held(id: i64, need: Level) -> Result<Loaded> {
    let issue = Issue::find(Id::from(id))?.ok_or_else(fail::not_found)?;
    let (project, _) = access::project(issue.project_id, need)?;
    if !secrecy::sees(&issue)? {
        return Err(fail::not_found());
    }
    Ok(Loaded { issue, project })
}

pub fn held_by(id: i64, right: Right) -> Result<(Loaded, Level)> {
    let loaded = held(id, Level::Viewer)?;
    let level = rights::require(&loaded.project, right)?;
    Ok((loaded, level))
}

pub fn unchecked(id: i64) -> Result<Loaded> {
    let issue = Issue::find(Id::from(id))?.ok_or_else(fail::not_found)?;
    let project = Project::get(Id::from(issue.project_id))?;
    Ok(Loaded { issue, project })
}

pub fn parse_key(text: &str) -> Option<(String, i64)> {
    let (project, number) = text.trim().rsplit_once('-')?;
    let project = project.to_uppercase();
    let number: i64 = number.parse().ok().filter(|n| *n >= 1)?;
    let plain = !project.is_empty() && project.bytes().all(|b| b.is_ascii_alphanumeric());
    plain.then_some((project, number))
}

fn once_called(key: &str) -> Result<Option<(Issue, Project)>> {
    let Some((prefix, number)) = parse_key(key) else {
        return Ok(None);
    };
    let old = format!("{prefix}-{number}");
    let held = Issue::query().filter(Issue::OLD_KEY.eq(old));
    for issue in held.order_by_desc("id").all()? {
        let is_open = access::level(issue.project_id)?.is_some();
        if is_open && secrecy::sees(&issue)? {
            let project = Project::get(Id::from(issue.project_id))?;
            return Ok(Some((issue, project)));
        }
    }
    Ok(None)
}

pub fn find_by_key(key: &str) -> Result<Option<(Issue, Project)>> {
    match called(key)? {
        Some(found) => Ok(Some(found)),
        None => once_called(key),
    }
}

fn called(key: &str) -> Result<Option<(Issue, Project)>> {
    let Some((prefix, number)) = parse_key(key) else {
        return Ok(None);
    };
    let Some(project) = Project::query().filter(Project::KEY.eq(prefix)).first()? else {
        return Ok(None);
    };
    if access::level(project.id.get())?.is_none() {
        return Ok(None);
    }
    let issue = Issue::query()
        .filter(Issue::PROJECT_ID.eq(project.id.get()))
        .filter(Issue::NUMBER.eq(number))
        .first()?;
    match issue {
        Some(issue) => Ok(secrecy::sees(&issue)?.then_some((issue, project))),
        None => Ok(relocate::find(project.id.get(), number)?.map(|l| (l.issue, l.project))),
    }
}

pub fn by_key(key: &str) -> Result<i64> {
    let found = find_by_key(key)?.ok_or_else(fail::not_found)?;
    Ok(found.0.id.get())
}
