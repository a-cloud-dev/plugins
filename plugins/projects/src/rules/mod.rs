mod act;
pub mod alone;
pub mod called;
mod check;
mod clock;
mod follow;
mod given;
mod log;
mod lookup;
mod make;
mod reach;
mod revalue;
mod run;
mod sums;
mod today;
pub mod web;
mod words;

use std::collections::BTreeMap;

use acloud::http::Json;
use acloud::prelude::*;

use crate::access::{self, Level};
use crate::issue::{Loaded, archive, load};
use crate::tables::{Issue, NewRule, Project, Rule};
use crate::work::jobs;
use crate::{dates, fail, names};

pub use follow::{condition, fits, follow, following, possible, translated};
pub use log::{RunView, runs};
pub use reach::leave;
pub use revalue::revalue;
pub use run::apply;
pub use today::{RunNow, begin, daily, finish, fitting, hourly, restatus};

const RULE_LIMIT: i64 = 50;
const ISSUES_AT_ONCE: usize = 500;

#[acloud::data]
pub struct RuleRun {
    pub issue: i64,
    pub event: String,
    #[serde(default)]
    pub fields: Vec<String>,
    #[serde(default)]
    pub by: String,
    #[serde(default)]
    pub rule: Option<i64>,
    #[serde(default)]
    pub told: BTreeMap<String, String>,
}

pub struct Turn<'a> {
    pub rule: i64,
    pub name: &'a str,
    pub by: &'a str,
    pub told: Option<&'a BTreeMap<String, String>>,
}

#[derive(Clone, Copy)]
pub struct Ground<'a> {
    pub project: &'a Project,
    pub issue: Option<&'a Issue>,
}

impl<'a> From<&'a Loaded> for Ground<'a> {
    fn from(loaded: &'a Loaded) -> Self {
        Self {
            project: &loaded.project,
            issue: Some(&loaded.issue),
        }
    }
}

impl<'a> From<&'a Project> for Ground<'a> {
    fn from(project: &'a Project) -> Self {
        Self {
            project,
            issue: None,
        }
    }
}

impl<'a> Turn<'a> {
    fn of(rule: &'a Rule, by: &'a str) -> Self {
        Self {
            rule: rule.id.get(),
            name: &rule.name,
            by,
            told: None,
        }
    }
}

#[acloud::data]
#[derive(Clone)]
pub struct Action {
    pub kind: String,
    #[serde(default)]
    pub argument: String,
}

#[acloud::data]
#[derive(Clone)]
pub struct Step {
    #[serde(default = "own_issue")]
    pub scope: String,
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    pub otherwise: bool,
    pub actions: Vec<Action>,
}

fn own_issue() -> String {
    "issue".to_owned()
}

fn early() -> i32 {
    6
}

fn world() -> String {
    "UTC".to_owned()
}

fn yes() -> bool {
    true
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct RuleInput {
    pub name: String,
    pub event: String,
    #[serde(default)]
    pub to_status_id: Option<i64>,
    #[serde(default)]
    pub field: Option<String>,
    #[serde(default)]
    pub query: String,
    pub steps: Vec<Step>,
    #[serde(default)]
    pub days: Vec<i32>,
    #[serde(default = "early")]
    pub hour: i32,
    #[serde(default = "world")]
    pub zone: String,
    #[serde(default = "yes")]
    pub enabled: bool,
    #[serde(default)]
    pub projects: Vec<i64>,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct RuleView {
    pub id: i64,
    pub name: String,
    pub event: String,
    pub to_status_id: Option<i64>,
    pub field: Option<String>,
    pub query: String,
    pub steps: Vec<Step>,
    pub days: Vec<i32>,
    pub hour: i32,
    pub zone: String,
    pub enabled: bool,
    pub projects: Vec<i64>,
    pub home: Option<String>,
}

const LISTENING: &str = r#"SELECT count(*) FROM "rule" r
  WHERE r."event" = $2 AND r."enabled" AND (r."project_id" = $1
    OR r."id" IN (SELECT o."rule_id" FROM "rule_project" o WHERE o."project_id" = $1))"#;

fn listens(project: i64, event: &str) -> Result<bool> {
    if access::is_acting() {
        return Ok(false);
    }
    crate::once::of(format!("listens:{project}:{event}"), || {
        let found: Option<(i64,)> = acloud::db::statement(LISTENING)
            .bind(project)
            .bind(event.to_owned())
            .one()?;
        Ok(found.is_some_and(|(count,)| count > 0))
    })
}

pub fn queue(issue: &Issue, event: &str) -> Result<()> {
    queue_all(issue.project_id, std::slice::from_ref(issue), event)
}

pub fn queue_heard(issue: &Issue, event: &str) -> Result<()> {
    if !listens(issue.project_id, event)? {
        return Ok(());
    }
    enqueue(issue, event, Vec::new())
}

pub fn queue_all(project: i64, issues: &[Issue], event: &str) -> Result<()> {
    if !listens(project, event)? {
        return Ok(());
    }
    met(issues)?;
    issues
        .iter()
        .try_for_each(|issue| enqueue(issue, event, Vec::new()))
}

fn met(issues: &[Issue]) -> Result<()> {
    let people = |issue: &Issue| {
        issue
            .assignee_id
            .iter()
            .chain(&issue.reporter_id)
            .cloned()
            .collect::<Vec<_>>()
    };
    let by = Some(access::person()).filter(|person| !person.is_empty());
    names::remember_all(issues.iter().flat_map(people).chain(by))
}

pub fn queue_many(
    project: i64,
    event: &str,
    issues: impl Fn() -> Result<Vec<Issue>>,
) -> Result<()> {
    if !listens(project, event)? {
        return Ok(());
    }
    let mut found = issues()?;
    found.truncate(ISSUES_AT_ONCE);
    met(&found)?;
    found
        .iter()
        .try_for_each(|issue| enqueue(issue, event, Vec::new()))
}

pub fn queue_edit(issue: &Issue, fields: Vec<String>) -> Result<()> {
    if fields.is_empty() || !listens(issue.project_id, "edited")? {
        return Ok(());
    }
    met(std::slice::from_ref(issue))?;
    enqueue(issue, "edited", fields)
}

fn enqueue(issue: &Issue, event: &str, fields: Vec<String>) -> Result<()> {
    jobs::RUN_RULES.enqueue(&RuleRun {
        issue: issue.id.get(),
        event: event.to_owned(),
        fields,
        by: access::person(),
        rule: None,
        told: BTreeMap::new(),
    })
}

pub fn pick(issue: i64, rule: i64) -> Result<()> {
    let loaded = load(issue, Level::Member)?;
    archive::refuse(&loaded.issue)?;
    let project = loaded.project.id.get();
    let found = Rule::find(Id::from(rule))?
        .filter(|rule| rule.enabled && rule.event == "manual")
        .ok_or_else(fail::not_found)?;
    let id = found.id.get();
    let reaches = found.project_id == project
        || reach::others(&[id])?
            .values()
            .flatten()
            .any(|p| *p == project);
    if !reaches {
        return Err(fail::not_found());
    }
    met(std::slice::from_ref(&loaded.issue))?;
    jobs::RUN_RULES.enqueue(&RuleRun {
        issue,
        event: "manual".to_owned(),
        fields: Vec::new(),
        by: access::person(),
        rule: Some(id),
        told: BTreeMap::new(),
    })
}

fn view(rule: Rule, projects: Vec<i64>, home: Option<String>) -> RuleView {
    RuleView {
        id: rule.id.get(),
        name: rule.name,
        event: rule.event,
        to_status_id: rule.to_status_id,
        field: rule.field,
        query: rule.query,
        steps: rule.steps.0,
        days: rule.days.0,
        hour: rule.hour,
        zone: rule.zone,
        enabled: rule.enabled,
        projects,
        home,
    }
}

pub fn list(project: i64) -> Result<Vec<RuleView>> {
    access::require(project, Level::Admin)?;
    let own = Rule::query()
        .filter(Rule::PROJECT_ID.eq(project))
        .order_by("id")
        .all()?;
    let ids: Vec<i64> = own.iter().map(|rule| rule.id.get()).collect();
    let mut others = reach::others(&ids)?;
    let mut shown: Vec<RuleView> = own
        .into_iter()
        .map(|rule| {
            let projects = others.remove(&rule.id.get()).unwrap_or_default();
            view(rule, projects, None)
        })
        .collect();
    for rule in reach::from_elsewhere(project)? {
        let home = reach::name_of(rule.project_id)?;
        shown.push(view(rule, Vec::new(), Some(home)));
    }
    Ok(shown)
}

pub fn add(project: i64, input: &RuleInput) -> Result<RuleView> {
    access::require(project, Level::Admin)?;
    let count = Rule::query().filter(Rule::PROJECT_ID.eq(project)).count()?;
    if count >= RULE_LIMIT {
        return Err(fail::invalid(
            "A project holds at most 50 rules.",
            "Ein Projekt hat höchstens 50 Regeln.",
        ));
    }
    let checked = check::rule(project, input, &[])?;
    let made = Rule::insert(NewRule {
        project_id: project,
        name: checked.name,
        event: checked.event,
        to_status_id: checked.to_status_id,
        created_by: access::person(),
        created_at: dates::now(),
        enabled: checked.enabled,
        field: checked.field,
        query: checked.query,
        steps: Json(checked.steps),
        days: Json(checked.days),
        ran_on: clock::already(checked.hour, &checked.zone)?,
        hour: checked.hour,
        zone: checked.zone,
    })?;
    reach::set(made.id.get(), &checked.projects)?;
    Ok(view(made, checked.projects, None))
}

fn owned(id: i64) -> Result<Rule> {
    let rule = Rule::find(Id::from(id))?.ok_or_else(fail::not_found)?;
    access::require(rule.project_id, Level::Admin)?;
    Ok(rule)
}

pub fn change(id: i64, input: &RuleInput) -> Result<RuleView> {
    let mut rule = owned(id)?;
    let kept = if input.enabled {
        Vec::new()
    } else {
        reach::others(&[id])?.remove(&id).unwrap_or_default()
    };
    let checked = check::rule(rule.project_id, input, &kept)?;
    if checked.event != called::EVENT {
        called::close(id)?;
    }
    rule.name = checked.name;
    rule.event = checked.event;
    rule.to_status_id = checked.to_status_id;
    rule.field = checked.field;
    rule.query = checked.query;
    rule.steps = Json(checked.steps);
    rule.days = Json(checked.days);
    rule.ran_on = clock::already(checked.hour, &checked.zone)?;
    rule.hour = checked.hour;
    rule.zone = checked.zone;
    rule.enabled = checked.enabled;
    rule.created_by = access::person();
    rule.update()?;
    reach::set(id, &checked.projects)?;
    Ok(view(rule, checked.projects, None))
}

pub fn remove(id: i64) -> Result<()> {
    let rule = owned(id)?;
    called::close(id)?;
    Rule::delete(rule.id)
}
