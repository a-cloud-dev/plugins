use std::collections::{HashMap, HashSet};

use acloud::http::Json;
use acloud::prelude::*;
use acloud::{live, search};

use super::belongings;
use super::files::File;
use super::said::Said;
use super::work::Work;
use crate::issue::create;
use crate::tables::{Activity, Comment, Issue, IssueComponent, IssueValue, IssueVersion};
use crate::tables::{IssueAffected, NewIssueAffected};
use crate::tables::{NewActivity, NewIssue, NewIssueComponent, NewIssueValue, NewIssueVersion};
use crate::tables::{
    NewStatusLog, NewWatcher, Project, Status, StatusLog, Watcher, WebLink, Worklog,
};
use crate::{access, dates, rank, rules, signals};

const SEARCH_AT_ONCE: usize = 200;
const ROWS_AT_ONCE: usize = 5000;

pub struct Ready {
    pub row: usize,
    pub level: i32,
    pub start: i64,
    pub issue: NewIssue,
    pub comments: Vec<Said>,
    pub work: Vec<Work>,
    pub held: belongings::Held,
    pub files: Vec<File>,
}

fn placed(project: &Project, issues: &mut [Ready]) -> Result<()> {
    let mut rank = create::last_rank(project.id.get())?;
    for one in issues {
        one.issue.rank = rank::between(rank.as_deref(), None);
        rank = Some(one.issue.rank.clone());
    }
    Ok(())
}

pub struct Held {
    pub id: i64,
    pub kind: i64,
}

const HELD: &str = r#"SELECT "number", "id", "type_id" FROM "issue"
    WHERE "project_id" = $1 AND "number" BETWEEN $2 AND $3
    ORDER BY "number" LIMIT 5000"#;

pub fn held(project: i64, least: i64, most: i64) -> Result<HashMap<i64, Held>> {
    let mut found = HashMap::new();
    let mut from = least;
    loop {
        let rows: Vec<(i64, i64, i64)> = acloud::db::statement(HELD)
            .bind(project)
            .bind(from)
            .bind(most)
            .rows()?;
        let last = rows.last().map(|row| row.0);
        let is_full = rows.len() == ROWS_AT_ONCE;
        found.extend(
            rows.into_iter()
                .map(|(number, id, kind)| (number, Held { id, kind })),
        );
        match last.filter(|_| is_full) {
            Some(last) => from = last + 1,
            None => return Ok(found),
        }
    }
}

pub fn among(project: i64, numbers: &HashSet<i64>) -> Result<HashMap<i64, Held>> {
    let (Some(least), Some(most)) = (numbers.iter().min(), numbers.iter().max()) else {
        return Ok(HashMap::new());
    };
    held(project, *least, *most)
}

fn stays(statuses: &[Status], issue: &Issue, start: i64) -> Vec<NewStatusLog> {
    let entry = |status: i64, at: i64| {
        let found = statuses.iter().find(|held| held.id.get() == status);
        NewStatusLog {
            issue_id: issue.id.get(),
            status_id: status,
            category: found.map_or_else(String::new, |status| status.category.clone()),
            at,
        }
    };
    let moved = issue.resolved_at.unwrap_or(issue.updated_at);
    let was_elsewhere = issue.status_id != start && moved > issue.created_at;
    match was_elsewhere {
        true => vec![
            entry(start, issue.created_at),
            entry(issue.status_id, moved),
        ],
        false => vec![entry(issue.status_id, issue.created_at)],
    }
}

fn history(statuses: &[Status], issues: &[Issue], starts: &HashMap<i64, i64>) -> Result<()> {
    let person = access::person();
    Activity::insert_all(issues.iter().map(|issue| NewActivity {
        issue_id: issue.id.get(),
        actor_id: issue.reporter_id.clone().unwrap_or_else(|| person.clone()),
        at: issue.created_at,
        field: "created".to_owned(),
        old_value: None,
        new_value: None,
    }))?;
    StatusLog::insert_all(issues.iter().flat_map(|issue| {
        let start = starts.get(&issue.number).copied();
        stays(statuses, issue, start.unwrap_or(issue.status_id))
    }))?;
    Watcher::insert_all(issues.iter().flat_map(|issue| {
        let people = [Some(&person), issue.assignee_id.as_ref()];
        let people: HashSet<&String> = people.into_iter().flatten().collect();
        people.into_iter().map(|person| NewWatcher {
            issue_id: issue.id.get(),
            user_id: person.clone(),
        })
    }))?;
    Ok(())
}

fn belong(issues: &[(i64, belongings::Held)]) -> Result<()> {
    IssueComponent::insert_all(issues.iter().flat_map(|(issue, held)| {
        held.components.iter().map(|id| NewIssueComponent {
            issue_id: *issue,
            component_id: *id,
        })
    }))?;
    IssueVersion::insert_all(issues.iter().flat_map(|(issue, held)| {
        held.versions.iter().map(|id| NewIssueVersion {
            issue_id: *issue,
            version_id: *id,
        })
    }))?;
    IssueAffected::insert_all(issues.iter().flat_map(|(issue, held)| {
        held.affected.iter().map(|id| NewIssueAffected {
            issue_id: *issue,
            version_id: *id,
        })
    }))?;
    IssueValue::insert_all(issues.iter().flat_map(|(issue, held)| {
        held.values.iter().map(|(field, value)| NewIssueValue {
            issue_id: *issue,
            field_id: *field,
            value: Json(value.clone()),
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
    placed(project, &mut issues)?;
    let mut starts = HashMap::new();
    let mut rest = HashMap::new();
    let mut plain = Vec::new();
    for one in issues {
        starts.insert(one.issue.number, one.start);
        rest.insert(
            one.issue.number,
            (one.comments, one.work, one.held, one.files),
        );
        plain.push(one.issue);
    }
    let (person, now) = (access::person(), dates::now());
    let stored = Issue::insert_all(plain)?;
    let mut comments = Vec::new();
    let mut work = Vec::new();
    let mut held = Vec::new();
    let mut links = Vec::new();
    for issue in &stored {
        let id = issue.id.get();
        let Some((said, worked, belongings, files)) = rest.remove(&issue.number) else {
            continue;
        };
        comments.extend(said.into_iter().map(|one| one.comment(id, &person)));
        work.extend(worked.into_iter().map(|one| one.entry(id, &person)));
        links.extend(
            files
                .into_iter()
                .filter_map(|file| file.link(id, &person, now)),
        );
        held.push((id, belongings));
    }
    Comment::insert_all(comments)?;
    Worklog::insert_all(work)?;
    WebLink::insert_all(links)?;
    belong(&held)?;
    history(statuses, &stored, &starts)?;
    announce(project, &stored)
}
