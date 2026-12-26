use std::collections::{BTreeMap, BTreeSet};

use acloud::prelude::*;

use super::{Happened, Repository, keys, sources, way};
use crate::tables::{CodeItem, FormerKey, Issue, NewCodeItem, Project};
use crate::{dates, input, rules};

const TITLE_LETTERS: usize = 200;
const REFERENCE_LETTERS: usize = 400;
const LONGEST_ADDRESS: usize = 2000;

fn short(text: &str, letters: usize) -> String {
    let clean = text.chars().filter(|letter| !letter.is_control());
    clean.take(letters).collect()
}

fn address(text: &str) -> String {
    let is_sound = text.starts_with("https://")
        && text.len() <= LONGEST_ADDRESS
        && !text.chars().any(|c| c.is_whitespace() || c.is_control());
    if is_sound {
        text.to_owned()
    } else {
        String::new()
    }
}

fn event_of(kind: &str, state: &str) -> Option<&'static str> {
    Some(match (kind, state) {
        ("branch", "open") => "branched",
        ("commit", _) => "committed",
        ("pull", "open") => "pullOpened",
        ("pull", "merged") => "pullMerged",
        ("pull", "closed") => "pullClosed",
        ("build", "passed") => "buildPassed",
        ("build", "failed") => "buildFailed",
        ("deploy", "passed") => "deployed",
        _ => return None,
    })
}

fn issues(project: i64, numbers: &BTreeSet<i64>) -> Result<BTreeMap<i64, Issue>> {
    let wanted: Vec<i64> = numbers.iter().copied().collect();
    let former = FormerKey::query()
        .filter(FormerKey::PROJECT_ID.eq(project))
        .filter(FormerKey::NUMBER.is_in(wanted.clone()))
        .all()?;
    let mut found: BTreeMap<i64, Issue> = Issue::query()
        .filter(Issue::PROJECT_ID.eq(project))
        .filter(Issue::NUMBER.is_in(wanted))
        .all()?
        .into_iter()
        .map(|issue| (issue.number, issue))
        .collect();
    for key in former {
        if let Some(issue) = Issue::find(Id::from(key.issue_id))? {
            found.insert(key.number, issue);
        }
    }
    found.retain(|_, issue| issue.archived_at.is_none());
    Ok(found)
}

pub fn keep(issue: &Issue, one: &Happened) -> Result<bool> {
    let reference = short(&one.reference, REFERENCE_LETTERS);
    let held = CodeItem::query()
        .filter(CodeItem::ISSUE_ID.eq(issue.id.get()))
        .filter(CodeItem::KIND.eq(one.kind.to_owned()))
        .filter(CodeItem::REFERENCE.eq(reference.clone()))
        .first()?;
    let now = dates::now();
    let at = one.at.unwrap_or(now).min(now);
    let title = short(&one.title, TITLE_LETTERS);
    match held {
        Some(item) if one.state == "gone" => CodeItem::delete(item.id).map(|()| false),
        Some(item) if at < item.at => Ok(false),
        Some(mut item) => {
            let is_changed = item.state != one.state;
            item.title = title;
            item.url = address(&one.url);
            one.state.clone_into(&mut item.state);
            item.at = at;
            item.update()?;
            Ok(is_changed)
        }
        None if one.state == "gone" => Ok(false),
        None => {
            CodeItem::insert(NewCodeItem {
                issue_id: issue.id.get(),
                kind: one.kind.to_owned(),
                reference,
                title,
                url: address(&one.url),
                state: one.state.to_owned(),
                author: short(&one.author, TITLE_LETTERS),
                at,
            })?;
            Ok(true)
        }
    }
}

fn of_commit(project: i64, commit: &str) -> Result<Vec<i64>> {
    if commit.is_empty() {
        return Ok(Vec::new());
    }
    let held = CodeItem::query()
        .filter(CodeItem::KIND.eq("commit".to_owned()))
        .filter(CodeItem::REFERENCE.eq(commit.to_owned()))
        .all()?;
    let ids: Vec<Id> = held.iter().map(|item| Id::from(item.issue_id)).collect();
    let issues = Issue::query()
        .filter(Issue::ID.is_in(ids))
        .filter(Issue::PROJECT_ID.eq(project))
        .all()?;
    Ok(issues.into_iter().map(|issue| issue.number).collect())
}

fn numbers(project: &Project, repository: &str, one: &Happened) -> Result<BTreeSet<i64>> {
    let mut found = keys::numbers(&one.names, &project.key);
    found.extend(of_commit(project.id.get(), &one.commit)?);
    found.extend(way::since(project.id.get(), repository, one)?);
    Ok(found)
}

type Named<'a> = (&'a Happened, BTreeSet<i64>);
type Steps = [(String, String)];

fn named<'a>(project: &Project, repository: &str, all: &'a [Happened]) -> Result<Vec<Named<'a>>> {
    let id = project.id.get();
    let mut named = Vec::new();
    for one in all {
        if !way::is_replaced(id, one)? {
            named.push((one, numbers(project, repository, one)?));
        }
    }
    Ok(named)
}

pub fn hear(
    project: Id,
    source: &str,
    told: &Repository<'_>,
    all: &[Happened],
    steps: &Steps,
) -> Result<()> {
    let Some(project) = Project::find(project)?.filter(|p| p.archived_at.is_none()) else {
        return Ok(());
    };
    let id = project.id.get();
    let repository = input::within(told.name, TITLE_LETTERS);
    sources::heard(id, source, &repository, &address(told.page))?;
    way::remember(id, &repository, steps)?;
    let named = named(&project, &repository, all)?;
    let mut has_ended = false;
    for one in all {
        way::arrived(id, one)?;
        has_ended |= way::ended(id, one)?;
    }
    if has_ended {
        acloud::live::changed(&Project::item(id))?;
    }
    let numbers: BTreeSet<i64> = named.iter().flat_map(|(_, found)| found).copied().collect();
    if numbers.is_empty() {
        return Ok(());
    }
    let issues = issues(id, &numbers)?;
    let mut touched = BTreeSet::from([id]);
    for (one, numbers) in named {
        for issue in numbers.iter().filter_map(|number| issues.get(number)) {
            touched.insert(issue.project_id);
            if keep(issue, one)?
                && let Some(event) = event_of(one.kind, one.state)
            {
                rules::queue_heard(issue, event)?;
            }
        }
    }
    touched
        .into_iter()
        .try_for_each(|project| acloud::live::changed(&Project::item(project)))
}
