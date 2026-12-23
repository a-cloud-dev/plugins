use std::collections::{BTreeMap, HashMap};

use acloud::prelude::*;
use acloud::{live, search};

use crate::issue::create;
use crate::tables::{Activity, Issue, NewActivity, NewIssue, NewStatusLog, NewWatcher};
use crate::tables::{Project, Status, StatusLog, Watcher};
use crate::{access, dates, rank, rules, signals};

const SEARCH_AT_ONCE: usize = 200;

pub struct Ready {
    pub row: usize,
    pub level: i32,
    pub issue: NewIssue,
    pub parent: Option<usize>,
}

fn number(project: &Project, issues: &mut [Ready]) -> Result<()> {
    let count = issues.len() as i64;
    let last = create::reserve_numbers(project.id.get(), count)?;
    let mut rank = create::last_rank(project.id.get())?;
    for (number, issue) in (last - count + 1..).zip(issues) {
        let issue = &mut issue.issue;
        issue.number = number;
        issue.rank = rank::between(rank.as_deref(), None);
        rank = Some(issue.rank.clone());
    }
    Ok(())
}

fn insert(ready: Vec<Ready>) -> Result<Vec<Issue>> {
    let numbers: Vec<i64> = ready.iter().map(|one| one.issue.number).collect();
    let mut levels: BTreeMap<i32, Vec<Ready>> = BTreeMap::new();
    for one in ready {
        levels.entry(one.level).or_default().push(one);
    }
    let mut ids: HashMap<i64, i64> = HashMap::new();
    let mut stored = Vec::new();
    for level in levels.into_values() {
        let new = level.into_iter().map(|one| {
            let own = one.parent.and_then(|at| ids.get(&numbers[at]).copied());
            NewIssue {
                parent_id: own.or(one.issue.parent_id),
                ..one.issue
            }
        });
        let found = Issue::insert_all(new)?;
        ids.extend(found.iter().map(|issue| (issue.number, issue.id.get())));
        stored.extend(found);
    }
    Ok(stored)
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

pub fn all(project: &Project, statuses: &[Status], mut issues: Vec<Ready>) -> Result<()> {
    if issues.is_empty() {
        return Ok(());
    }
    number(project, &mut issues)?;
    let stored = insert(issues)?;
    history(statuses, &stored)?;
    announce(project, &stored)
}
