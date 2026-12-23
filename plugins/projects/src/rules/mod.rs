mod act;
mod check;
mod run;

use acloud::http::Json;
use acloud::prelude::*;

use crate::access::{self, Level};
use crate::tables::{Issue, NewRule, Rule};
use crate::work::jobs;
use crate::{dates, fail};

pub use run::{apply, daily};

const RULE_LIMIT: i64 = 50;
const ISSUES_AT_ONCE: usize = 500;
const RUNS_SHOWN: i64 = 100;

#[acloud::data]
pub struct RuleRun {
    pub issue: i64,
    pub event: String,
    #[serde(default)]
    pub fields: Vec<String>,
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
    #[serde(default = "yes")]
    pub enabled: bool,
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
    pub enabled: bool,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct RunView {
    pub id: i64,
    pub rule_id: i64,
    pub key: String,
    pub at: i64,
    pub outcome: String,
    pub detail: String,
}

fn listens(project: i64, event: &str) -> Result<bool> {
    if access::is_acting() {
        return Ok(false);
    }
    crate::once::of(format!("listens:{project}:{event}"), || {
        let found = Rule::query()
            .filter(Rule::PROJECT_ID.eq(project))
            .filter(Rule::EVENT.eq(event.to_owned()))
            .filter(Rule::ENABLED.eq(true))
            .count()?;
        Ok(found > 0)
    })
}

pub fn queue(issue: &Issue, event: &str) -> Result<()> {
    queue_all(issue.project_id, std::slice::from_ref(issue), event)
}

pub fn queue_all(project: i64, issues: &[Issue], event: &str) -> Result<()> {
    if !listens(project, event)? {
        return Ok(());
    }
    issues
        .iter()
        .try_for_each(|issue| enqueue(issue, event, Vec::new()))
}

pub fn queue_many(
    project: i64,
    event: &str,
    issues: impl Fn() -> Result<Vec<Issue>>,
) -> Result<()> {
    if !listens(project, event)? {
        return Ok(());
    }
    let found = issues()?;
    let first = found.iter().take(ISSUES_AT_ONCE);
    first
        .into_iter()
        .try_for_each(|issue| enqueue(issue, event, Vec::new()))
}

pub fn queue_edit(issue: &Issue, fields: Vec<String>) -> Result<()> {
    if fields.is_empty() || !listens(issue.project_id, "edited")? {
        return Ok(());
    }
    enqueue(issue, "edited", fields)
}

fn enqueue(issue: &Issue, event: &str, fields: Vec<String>) -> Result<()> {
    jobs::RUN_RULES.enqueue(&RuleRun {
        issue: issue.id.get(),
        event: event.to_owned(),
        fields,
    })
}

fn view(rule: Rule) -> RuleView {
    RuleView {
        id: rule.id.get(),
        name: rule.name,
        event: rule.event,
        to_status_id: rule.to_status_id,
        field: rule.field,
        query: rule.query,
        steps: rule.steps.0,
        enabled: rule.enabled,
    }
}

pub fn list(project: i64) -> Result<Vec<RuleView>> {
    access::require(project, Level::Admin)?;
    Ok(Rule::query()
        .filter(Rule::PROJECT_ID.eq(project))
        .order_by("id")
        .all()?
        .into_iter()
        .map(view)
        .collect())
}

const RUNS: &str = concat!(
    r#"SELECT l."id", l."rule_id", concat(p."key", '-', i."number"), l."at",
    l."outcome", l."detail"
  FROM "rule_log" l JOIN "issue" i ON i."id" = l."issue_id" JOIN "project" p ON p."id" = i."project_id"
  WHERE l."project_id" = $1 AND i."project_id" = $1"#,
    seen!("i", "$3"),
    r#" ORDER BY l."at" DESC, l."id" DESC LIMIT $2"#
);

pub fn runs(project: i64) -> Result<Vec<RunView>> {
    access::require(project, Level::Admin)?;
    let found: Vec<(i64, i64, String, i64, String, String)> = acloud::db::statement(RUNS)
        .bind(project)
        .bind(RUNS_SHOWN)
        .bind(access::sight()?)
        .rows()?;
    Ok(found
        .into_iter()
        .map(|(id, rule_id, key, at, outcome, detail)| RunView {
            id,
            rule_id,
            key,
            at,
            outcome,
            detail,
        })
        .collect())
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
    let checked = check::rule(project, input)?;
    Ok(view(Rule::insert(NewRule {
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
    })?))
}

fn owned(id: i64) -> Result<Rule> {
    let rule = Rule::find(Id::from(id))?.ok_or_else(fail::not_found)?;
    access::require(rule.project_id, Level::Admin)?;
    Ok(rule)
}

pub fn change(id: i64, input: &RuleInput) -> Result<RuleView> {
    let mut rule = owned(id)?;
    let checked = check::rule(rule.project_id, input)?;
    rule.name = checked.name;
    rule.event = checked.event;
    rule.to_status_id = checked.to_status_id;
    rule.field = checked.field;
    rule.query = checked.query;
    rule.steps = Json(checked.steps);
    rule.enabled = checked.enabled;
    rule.created_by = access::person();
    rule.update()?;
    Ok(view(rule))
}

pub fn remove(id: i64) -> Result<()> {
    Rule::delete(owned(id)?.id)
}
