use std::cmp::Ordering;
use std::slice;

use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::search::{self, Entry};
use acloud::{Subject, Timestamp, live, me};

use crate::tables::{ImportRun, Issue, Project};
use crate::{access, fail, input, quiet, secrecy};

const TITLE_BYTES: usize = 300;
const LONGEST_TEXT: usize = 2000;

#[event("An issue was created or changed.")]
pub const ITEM_CHANGED: Event<Issue>;

#[event("An issue was removed.")]
pub const ITEM_REMOVED: Event<Issue>;

#[event("A project was removed with all its issues.")]
pub const PROJECT_REMOVED: Event<Project>;

pub fn path(project_key: &str, number: i64) -> String {
    format!("/{project_key}/issues/{project_key}-{number}")
}

fn told(issue: &Issue) -> String {
    let old = issue
        .old_key
        .iter()
        .flat_map(|key| key.chars().chain([' ']));
    old.chain(issue.description_text.chars())
        .take(LONGEST_TEXT)
        .collect()
}

pub fn entry(issue: &Issue, project_key: &str) -> Entry {
    Entry {
        id: issue.id.to_string(),
        about: vec![Subject::from(&Project::item(issue.project_id))],
        title: input::within(
            &format!("{project_key}-{} {}", issue.number, issue.summary),
            TITLE_BYTES,
        ),
        text: told(issue),
        path: path(project_key, issue.number),
        changed_at: Timestamp::from_unix_seconds(issue.updated_at),
    }
}

pub fn issue_changed(issue: &Issue, project_key: &str) -> Result<()> {
    ITEM_CHANGED.publish(issue)?;
    live::changed(&Project::item(issue.project_id))?;
    if issue.security_id.is_some() {
        return search::remove(&[issue.id.to_string()]);
    }
    search::put(&[entry(issue, project_key)])
}

pub fn issue_hidden(issue: &Issue) -> Result<()> {
    ITEM_CHANGED.publish(issue)?;
    live::changed(&Project::item(issue.project_id))?;
    search::remove(&[issue.id.to_string()])
}

pub fn issue_removed(issue: &Issue) -> Result<()> {
    ITEM_REMOVED.publish(issue)?;
    live::changed(&Project::item(issue.project_id))?;
    search::remove(&[issue.id.to_string()])
}

pub fn project_changed(project: &Project) -> Result<()> {
    live::changed(&project.resource())
}

pub fn members_changed(project: i64) -> Result<()> {
    live::changed(&Project::item(project))
}

pub fn project_removed(project: &Project) -> Result<()> {
    let ids: Vec<(i64,)> =
        acloud::db::statement(r#"SELECT "id" FROM "issue" WHERE "project_id" = $1"#)
            .bind(project.id.get())
            .rows()?;
    for chunk in ids.chunks(200) {
        let ids: Vec<String> = chunk.iter().map(|(id,)| id.to_string()).collect();
        search::remove(&ids)?;
    }
    PROJECT_REMOVED.publish(project)?;
    live::changed(&project.resource())
}

#[derive(Clone, Copy)]
pub enum Kind {
    Assigned,
    Mentioned,
    Commented,
    Changed,
}

impl Kind {
    fn word(self) -> &'static str {
        match self {
            Self::Assigned => "assigned",
            Self::Mentioned => "mentioned",
            Self::Commented => "commented",
            Self::Changed => "changed",
        }
    }

    fn told(self) -> &'static str {
        match self {
            _ if !access::is_acting() => self.word(),
            Self::Assigned => "assigned_by_rule",
            _ => "changed_by_rule",
        }
    }
}

pub fn notify(kind: Kind, issue: &Issue, project_key: &str, to: &[String]) -> Result<()> {
    let actor = me()?;
    let is_known = |id: &&String| match kind {
        Kind::Changed | Kind::Commented => access::is_cause(id),
        Kind::Assigned | Kind::Mentioned => false,
    };
    let others = to.iter().filter(|id| **id != actor.id && !is_known(id));
    let recipients: Vec<String> = others.cloned().collect();
    let recipients = quiet::listening(kind.word(), issue.project_id, &recipients)?;
    let recipients = secrecy::only_who_see(issue, recipients)?;
    if recipients.is_empty() {
        return Ok(());
    }
    Notification::new(
        kind.told(),
        &Project::item(issue.project_id),
        path(project_key, issue.number),
    )
    .argument("actor", actor.name)
    .argument("key", format!("{project_key}-{}", issue.number))
    .argument("summary", issue.summary.clone())
    .send(&recipients)?;
    Ok(())
}

pub fn tell(rule: &str, issue: &Issue, project_key: &str, to: &[String]) -> Result<()> {
    let to = quiet::listening("rule", issue.project_id, to)?;
    let to = secrecy::only_who_see(issue, to)?;
    if to.is_empty() {
        return Ok(());
    }
    Notification::new(
        "rule",
        &Project::item(issue.project_id),
        path(project_key, issue.number),
    )
    .argument("rule", rule)
    .argument("key", format!("{project_key}-{}", issue.number))
    .argument("summary", issue.summary.clone())
    .send(&to)?;
    Ok(())
}

pub fn tell_once(rule: &str, about: &str, project: &Project, to: &str) -> Result<()> {
    let to = quiet::listening("rule", project.id.get(), &[to.to_owned()])?;
    if to.is_empty() {
        return Ok(());
    }
    let address = format!("/{}/summary", project.key);
    Notification::new("rule_once", &project.resource(), address)
        .argument("rule", rule)
        .argument("about", about)
        .send(&to)?;
    Ok(())
}

pub fn ask_approval(project: i64, key: &str, release: &str, to: &[String]) -> Result<()> {
    let actor = me()?;
    let to: Vec<String> = to.iter().filter(|id| **id != actor.id).cloned().collect();
    let to = quiet::listening("approval", project, &to)?;
    if to.is_empty() {
        return Ok(());
    }
    let address = format!("/{key}/releases");
    Notification::new("approval", &Project::item(project), address)
        .argument("actor", actor.name)
        .argument("release", release)
        .send(&to)?;
    Ok(())
}

pub fn welcome(project: &Project, person: &str) -> Result<()> {
    let actor = me()?;
    if actor.id == person {
        return Ok(());
    }
    let to = quiet::listening("added", project.id.get(), &[person.to_owned()])?;
    if to.is_empty() {
        return Ok(());
    }
    let address = format!("/{}/summary", project.key);
    Notification::new("added", &project.resource(), address)
        .argument("actor", actor.name)
        .argument("project", project.name.clone())
        .send(&to)?;
    Ok(())
}

pub fn due_kind(date: &str, today: &str) -> &'static str {
    match date.cmp(today) {
        Ordering::Less => "due_past",
        Ordering::Equal => "due_today",
        Ordering::Greater => "due_tomorrow",
    }
}

pub fn remind(issue: &Issue, project_key: &str, to: &str, date: &str, today: &str) -> Result<()> {
    let to = quiet::listening("due", issue.project_id, &[to.to_owned()])?;
    if to.is_empty() {
        return Ok(());
    }
    Notification::new(
        due_kind(date, today),
        &Project::item(issue.project_id),
        path(project_key, issue.number),
    )
    .argument("key", format!("{project_key}-{}", issue.number))
    .argument("summary", issue.summary.clone())
    .key(format!("due-{}-{date}", issue.id))
    .send(&to)?;
    Ok(())
}

fn import_told(kind: &str, run: &ImportRun, (name, words): (&str, String)) -> Result<()> {
    let project = Project::get(Id::from(run.project_id))?;
    let to = quiet::listening("import", run.project_id, slice::from_ref(&run.user_id))?;
    if to.is_empty() {
        return Ok(());
    }
    let address = format!("/{}/issues", project.key);
    Notification::new(kind, &project.resource(), address)
        .argument("file", run.name.clone())
        .argument(name, words)
        .key(format!("import-{}", run.id))
        .send(&to)?;
    Ok(())
}

fn grouped(count: i64, mark: char) -> String {
    let digits = count.to_string();
    let mut told = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            told.push(mark);
        }
        told.push(digit);
    }
    told
}

pub fn import_done(run: &ImportRun) -> Result<()> {
    let (issues, items) = match run.created {
        1 => ("issue", "Vorgang"),
        _ => ("issues", "Vorgänge"),
    };
    let count = fail::pick(
        &format!("{} {issues}", grouped(run.created, ',')),
        &format!("{} {items}", grouped(run.created, '.')),
    );
    import_told("import_done", run, ("count", count))
}

pub fn import_failed(run: &ImportRun) -> Result<()> {
    import_told("import_failed", run, ("reason", run.reason.clone()))
}
