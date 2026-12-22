use acloud::prelude::*;
use acloud::{live, search};

use crate::issue::create;
use crate::tables::{Activity, Issue, NewActivity, NewIssue, NewStatusLog, NewWatcher};
use crate::tables::{Project, Status, StatusLog, Watcher};
use crate::{access, dates, rank, rules, signals};

const SEARCH_AT_ONCE: usize = 200;

fn numbered(project: &Project, mut issues: Vec<NewIssue>) -> Result<Vec<NewIssue>> {
    let count = issues.len() as i64;
    let last = create::reserve_numbers(project.id.get(), count)?;
    let mut rank = create::last_rank(project.id.get())?;
    for (number, issue) in (last - count + 1..).zip(&mut issues) {
        issue.number = number;
        issue.rank = rank::between(rank.as_deref(), None);
        rank = Some(issue.rank.clone());
    }
    Ok(issues)
}

fn history(status: &Status, issues: &[Issue]) -> Result<()> {
    let person = access::person();
    let now = dates::now();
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
        status_id: status.id.get(),
        category: status.category.clone(),
        at: now,
    }))?;
    Watcher::insert_all(issues.iter().map(|issue| NewWatcher {
        issue_id: issue.id.get(),
        user_id: person.clone(),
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

pub fn all(project: &Project, status: &Status, issues: Vec<NewIssue>) -> Result<()> {
    if issues.is_empty() {
        return Ok(());
    }
    let stored = Issue::insert_all(numbered(project, issues)?)?;
    history(status, &stored)?;
    announce(project, &stored)
}
