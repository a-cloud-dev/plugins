use acloud::prelude::*;

use super::{Loaded, held_by, history};
use crate::project::config;
use crate::project::rights::Right;
use crate::tables::Issue;
use crate::{dates, fail, signals};

const SUBTASK: i32 = 2;

pub fn below(issue: &Issue) -> Result<Vec<Issue>> {
    let types = config::types(issue.project_id)?;
    let subtasks: Vec<i64> = types
        .iter()
        .filter(|kind| kind.level == SUBTASK)
        .map(|kind| kind.id.get())
        .collect();
    let children = Issue::query()
        .filter(Issue::PARENT_ID.eq(issue.id.get()))
        .all()?;
    Ok(children
        .into_iter()
        .filter(|child| subtasks.contains(&child.type_id))
        .collect())
}

fn mark(mut issue: Issue, key: &str, archived: bool) -> Result<Issue> {
    if issue.archived_at.is_some() == archived {
        return Ok(issue);
    }
    let word = |on: bool| on.then(|| "on".to_owned());
    history::activity(issue.id.get(), "archive", word(!archived), word(archived))?;
    issue.archived_at = archived.then(dates::now);
    issue.updated_at = dates::now();
    let issue = issue.update()?;
    match archived {
        true => signals::issue_hidden(&issue)?,
        false => signals::issue_changed(&issue, key)?,
    }
    Ok(issue)
}

pub fn set(id: i64, archived: bool) -> Result<Loaded> {
    mark_all(held_by(id, Right::Archive)?.0, archived)
}

pub fn mark_all(loaded: Loaded, archived: bool) -> Result<Loaded> {
    let Loaded { issue, project } = loaded;
    for child in below(&issue)? {
        mark(child, &project.key, archived)?;
    }
    let issue = mark(issue, &project.key, archived)?;
    Ok(Loaded { issue, project })
}

pub fn refuse(issue: &Issue) -> Result<()> {
    if issue.archived_at.is_none() {
        return Ok(());
    }
    Err(fail::invalid(
        "This issue is archived. Restore it to change it.",
        "Dieser Vorgang ist archiviert. Zum Ändern bitte wiederherstellen.",
    ))
}
