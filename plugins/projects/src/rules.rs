use acloud::prelude::*;

use crate::access::{self, Level};
use crate::issue::patch::{self, Patch};
use crate::issue::{comments, fields, unchecked};
use crate::tables::{Issue, NewRule, Rule};
use crate::work::jobs;
use crate::{dates, fail, input};

const RULE_LIMIT: i64 = 50;

#[acloud::data]
pub struct RuleRun {
    pub issue: i64,
    pub event: String,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct RuleInput {
    pub name: String,
    pub event: String,
    #[serde(default)]
    pub to_status_id: Option<i64>,
    pub action: String,
    pub argument: String,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct RuleView {
    pub id: i64,
    pub name: String,
    pub event: String,
    pub to_status_id: Option<i64>,
    pub action: String,
    pub argument: String,
}

fn listens(project: i64, event: &str) -> Result<bool> {
    let found = Rule::query()
        .filter(Rule::PROJECT_ID.eq(project))
        .filter(Rule::EVENT.eq(event.to_owned()))
        .count()?;
    Ok(found > 0)
}

pub fn queue(issue: &Issue, event: &str) -> Result<()> {
    if !listens(issue.project_id, event)? {
        return Ok(());
    }
    enqueue(issue, event)
}

pub fn queue_all(project: i64, issues: &[Issue], event: &str) -> Result<()> {
    if !listens(project, event)? {
        return Ok(());
    }
    issues.iter().try_for_each(|issue| enqueue(issue, event))
}

fn enqueue(issue: &Issue, event: &str) -> Result<()> {
    jobs::RUN_RULES.enqueue(&RuleRun {
        issue: issue.id.get(),
        event: event.to_owned(),
    })
}

fn view(rule: Rule) -> RuleView {
    RuleView {
        id: rule.id.get(),
        name: rule.name,
        event: rule.event,
        to_status_id: rule.to_status_id,
        action: rule.action,
        argument: rule.argument,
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

fn argument(project: i64, action: &str, argument: &str) -> Result<String> {
    let argument = argument.trim();
    match action {
        "assign" => fields::assignee(project, argument).map_err(|_| {
            fail::invalid(
                "Choose a member who may edit.",
                "Bitte ein Mitglied wählen, das bearbeiten darf.",
            )
        }),
        "priority" => argument
            .parse()
            .ok()
            .filter(|p| (1..=5).contains(p))
            .map(|p: i32| p.to_string())
            .ok_or_else(|| fail::invalid("The priority is 1 to 5.", "Die Priorität ist 1 bis 5.")),
        "label" if argument.chars().count() <= 50 && !argument.contains(char::is_whitespace) => {
            if argument.is_empty() {
                Err(label_error())
            } else {
                Ok(argument.to_owned())
            }
        }
        "label" => Err(label_error()),
        "comment" if !argument.is_empty() && argument.chars().count() <= 1000 => {
            Ok(argument.to_owned())
        }
        "comment" => Err(fail::invalid(
            "Write up to 1000 characters.",
            "Bitte bis zu 1000 Zeichen schreiben.",
        )),
        _ => Err(fail::invalid("Unknown action.", "Unbekannte Aktion.")),
    }
}

fn label_error() -> acloud::Error {
    fail::invalid("A label is one word.", "Ein Label ist ein Wort.")
}

fn checked(project: i64, input: &RuleInput) -> Result<NewRule> {
    let name = input::name(&input.name, 100)?;
    if input.event != "created" && input.event != "moved" {
        return Err(fail::invalid(
            "A rule runs on created or moved.",
            "Eine Regel läuft beim Anlegen oder beim Verschieben.",
        ));
    }
    if let Some(status) = input.to_status_id {
        if input.event != "moved" {
            return Err(fail::invalid(
                "Only rules for moved issues name a status.",
                "Nur Regeln für verschobene Vorgänge nennen einen Status.",
            ));
        }
        crate::project::change::status_of(project, status)?;
    }
    Ok(NewRule {
        project_id: project,
        name,
        event: input.event.clone(),
        to_status_id: input.to_status_id,
        action: input.action.clone(),
        argument: argument(project, &input.action, &input.argument)?,
        created_by: access::person(),
        created_at: dates::now(),
    })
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
    Ok(view(Rule::insert(checked(project, input)?)?))
}

pub fn remove(id: i64) -> Result<()> {
    let rule = Rule::find(Id::from(id))?.ok_or_else(fail::not_found)?;
    access::require(rule.project_id, Level::Admin)?;
    Rule::delete(rule.id)
}

fn run(rule: &Rule, issue: i64) -> Result<()> {
    let mut loaded = unchecked(issue)?;
    let wanted = match rule.action.as_str() {
        "assign" => Patch {
            assignee_id: Some(Some(rule.argument.clone())),
            ..Patch::default()
        },
        "priority" => Patch {
            priority: rule.argument.parse().ok(),
            ..Patch::default()
        },
        "label" => {
            let mut labels = loaded.issue.labels.0.clone();
            labels.push(rule.argument.clone());
            Patch {
                labels: Some(labels),
                ..Patch::default()
            }
        }
        _ => return comment(&loaded, &rule.argument),
    };
    patch::apply(&mut loaded, &wanted)
}

fn comment(loaded: &crate::issue::Loaded, text: &str) -> Result<()> {
    let body = acloud::serde_json::json!({
        "type": "doc",
        "content": [{"type": "paragraph", "content": [{"type": "text", "text": text}]}]
    });
    comments::write(loaded, &body, None).map(drop)
}

pub fn apply(wanted: &RuleRun) -> Result<()> {
    let Some(issue) = Issue::find(Id::from(wanted.issue))? else {
        return Ok(());
    };
    let rules = Rule::query()
        .filter(Rule::PROJECT_ID.eq(issue.project_id))
        .filter(Rule::EVENT.eq(wanted.event.clone()))
        .order_by("id")
        .all()?;
    for rule in rules {
        let fits = rule.to_status_id.is_none_or(|s| s == issue.status_id);
        if fits && access::may(issue.project_id, &rule.created_by, Level::Member)? {
            let outcome = access::acting_as(&rule.created_by, || run(&rule, wanted.issue));
            match outcome {
                Err(error) if error.kind().status() < 500 => {
                    acloud::log::warn!("rule {} was not applied: {}", rule.id, error.message());
                }
                other => other?,
            }
        }
    }
    Ok(())
}
