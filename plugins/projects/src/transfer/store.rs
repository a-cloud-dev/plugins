use std::collections::{HashMap, HashSet};

use acloud::prelude::*;
use acloud::{live, search};

use super::said::Said;
use crate::issue::create;
use crate::tables::{Activity, Comment, Issue, NewActivity, NewIssue, NewStatusLog, NewWatcher};
use crate::tables::{Project, Status, StatusLog, Watcher};
use crate::{access, dates, rank, rules, signals};

const SEARCH_AT_ONCE: usize = 200;

pub struct Ready {
    pub row: usize,
    pub level: i32,
    pub issue: NewIssue,
    pub comments: Vec<Said>,
}

fn placed(project: &Project, issues: &mut [Ready], first: i64) -> Result<()> {
    let mut rank = create::last_rank(project.id.get())?;
    for one in issues {
        one.issue.number = first + one.row as i64;
        one.issue.rank = rank::between(rank.as_deref(), None);
        rank = Some(one.issue.rank.clone());
    }
    Ok(())
}

pub fn numbered(project: i64, numbers: HashSet<i64>) -> Result<HashMap<i64, Issue>> {
    if numbers.is_empty() {
        return Ok(HashMap::new());
    }
    let found = Issue::query()
        .filter(Issue::PROJECT_ID.eq(project))
        .filter(Issue::NUMBER.is_in(numbers))
        .all()?;
    Ok(found
        .into_iter()
        .map(|issue| (issue.number, issue))
        .collect())
}

fn history(statuses: &[Status], issues: &[Issue]) -> Result<()> {
    let person = access::person();
    let now = dates::now();
    let category = |id: i64| {
        let found = statuses.iter().find(|status| status.id.get() == id);
        found.map_or_else(String::new, |status| status.category.clone())
    };
    Activity::insert_all(issues.iter().map(|issue| NewActivity {
        issue_id: issue.id.get(),
        actor_id: person.clone(),
        at: now,
        field: "created".to_owned(),
        old_value: None,
        new_value: None,
    }))?;
    StatusLog::insert_all(issues.iter().map(|issue| NewStatusLog {
        issue_id: issue.id.get(),
        status_id: issue.status_id,
        category: category(issue.status_id),
        at: now,
    }))?;
    Watcher::insert_all(issues.iter().map(|issue| NewWatcher {
        issue_id: issue.id.get(),
        user_id: person.clone(),
    }))?;
    let assigned = |issue: &Issue| issue.assignee_id.clone().filter(|id| *id != person);
    Watcher::insert_all(issues.iter().filter_map(|issue| {
        Some(NewWatcher {
            issue_id: issue.id.get(),
            user_id: assigned(issue)?,
        })
    }))?;
    Ok(())
}

fn announce(project: &Project, issues: &[Issue]) -> Result<()> {
    for issue in issues {
        signals::ITEM_CHANGED.publish(issue)?;
    }
    live::changed(&project.resource())?;
    for chunk in issues.chunks(SEARCH_AT_ONCE) {
        let entries: Vec<_> = chunk
            .iter()
            .map(|issue| signals::entry(issue, &project.key))
            .collect();
        search::put(&entries)?;
    }
    rules::queue_all(project.id.get(), issues, "created")
}

pub fn all(
    project: &Project,
    statuses: &[Status],
    mut issues: Vec<Ready>,
    first: i64,
) -> Result<()> {
    if issues.is_empty() {
        return Ok(());
    }
    placed(project, &mut issues, first)?;
    let mut said: HashMap<i64, Vec<Said>> = HashMap::new();
    let mut plain = Vec::new();
    for one in issues {
        if !one.comments.is_empty() {
            said.insert(one.issue.number, one.comments);
        }
        plain.push(one.issue);
    }
    let stored = Issue::insert_all(plain)?;
    let comments = stored.iter().flat_map(|issue| {
        let held = said.remove(&issue.number).unwrap_or_default();
        held.into_iter().map(|one| one.comment(issue.id.get()))
    });
    Comment::insert_all(comments.collect::<Vec<_>>())?;
    history(statuses, &stored)?;
    announce(project, &stored)
}
