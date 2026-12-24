use std::collections::BTreeMap;

use acloud::prelude::*;

use super::{Action, Rule, Step, Turn, check, listens, met, reach, web};
use crate::access::{self, Level};
use crate::search::run as found;
use crate::tables::{NewRuleLog, Project, RuleLog};
use crate::work::jobs;
use crate::{dates, fail, signals};

pub const SCOPE: &str = "once";
pub const MADE: [&str; 2] = ["sprintCreated", "versionCreated"];
const BROAD: [&str; 6] = [
    "daily",
    "hourly",
    "called",
    "sprintStarted",
    "sprintCompleted",
    "released",
];
const POSSIBLE: [&str; 3] = ["create", "notify", "web"];

pub type Told = BTreeMap<String, String>;

#[acloud::data]
pub struct Happened {
    pub event: String,
    pub project: i64,
    pub by: String,
    #[serde(default)]
    pub told: Told,
    #[serde(default)]
    pub rule: Option<i64>,
}

pub fn is_broad(event: &str) -> bool {
    BROAD.contains(&event) || MADE.contains(&event)
}

pub fn is_possible(action: &Action) -> bool {
    POSSIBLE.contains(&action.kind.as_str())
        && !["assignee", "reporter", "watchers"].contains(&action.argument.trim())
}

pub fn is_alone(step: &Step) -> bool {
    step.scope == SCOPE
}

pub fn announce(project: i64, event: &str, told: &[(&str, &str)]) -> Result<()> {
    if !listens(project, event)? {
        return Ok(());
    }
    met(&[])?;
    let word = |(name, value): &(&str, &str)| ((*name).to_owned(), (*value).to_owned());
    jobs::RUN_ONCE.enqueue(&Happened {
        event: event.to_owned(),
        project,
        by: access::person(),
        told: told.iter().map(word).collect(),
        rule: None,
    })
}

impl Turn<'_> {
    fn tell(&self, project: &Project, to: &str) -> Result<()> {
        let to = match to {
            "initiator" if self.by.is_empty() => {
                return Err(fail::invalid(
                    "Nobody started this run.",
                    "Diesen Lauf hat niemand ausgelöst.",
                ));
            }
            "initiator" => self.by,
            person => person,
        };
        if !access::may(project.id.get(), to, Level::Viewer)? {
            return Ok(());
        }
        signals::tell_once(self.name, &self.about(project), project, to)
    }

    fn about(&self, project: &Project) -> String {
        let told = |name: &str| self.told.and_then(|told| told.get(name)).cloned();
        let named = told("sprint").or_else(|| told("version"));
        named.unwrap_or_else(|| project.name.clone())
    }

    fn act_alone(&self, project: &Project, action: &Action) -> Result<()> {
        match action.kind.as_str() {
            "create" => self.create_alone(project, &action.argument),
            "notify" => self.tell(project, &action.argument),
            "web" => web::queue(self, project, action),
            _ => Err(fail::not_found()),
        }
    }
}

fn is_wanted(rule: &Rule, project: i64) -> Result<bool> {
    if rule.query.is_empty() {
        return Ok(true);
    }
    let wanted = found::Wanted {
        query: &rule.query,
        offset: 0,
        limit: 1,
    };
    let (_, total) = found::ids(&wanted, &check::inside(&[project])?)?;
    Ok(total > 0)
}

fn steps(rule: &Rule, turn: &Turn, project: &Project) -> Result<Vec<String>> {
    if !is_wanted(rule, project.id.get())? {
        return Ok(Vec::new());
    }
    let mut done = Vec::new();
    let steps = rule.steps.0.iter().filter(|step| is_alone(step));
    for action in steps.flat_map(|step| &step.actions) {
        turn.act_alone(project, action)?;
        done.push(action.kind.clone());
    }
    done.dedup();
    Ok(done)
}

pub fn once(rule: &Rule, turn: Turn, project: i64) -> Result<()> {
    if !rule.steps.0.iter().any(is_alone) {
        return Ok(());
    }
    let project = Project::get(Id::from(project))?;
    let done = access::acting_as(&rule.created_by, || steps(rule, &turn, &project));
    let (outcome, detail) = match done {
        Ok(done) if done.is_empty() => ("none", String::new()),
        Ok(done) => ("done", done.join(",")),
        Err(error) if error.kind().status() < 500 => ("failed", error.message().to_owned()),
        Err(error) => return Err(error),
    };
    RuleLog::insert(NewRuleLog {
        project_id: rule.project_id,
        rule_id: rule.id.get(),
        issue_id: None,
        gone: turn.about(&project),
        at: dates::now(),
        outcome: outcome.to_owned(),
        detail,
    })
    .map(drop)
}

pub fn hear(happened: &Happened) -> Result<()> {
    let Some(project) = Project::find(Id::from(happened.project))? else {
        return Ok(());
    };
    if project.archived_at.is_some() {
        return Ok(());
    }
    let own = Rule::query()
        .filter(Rule::PROJECT_ID.eq(happened.project))
        .order_by("id")
        .all()?;
    let rules = own
        .into_iter()
        .chain(reach::from_elsewhere(happened.project)?)
        .filter(|rule| rule.enabled && rule.event == happened.event)
        .filter(|rule| happened.rule.is_none_or(|id| rule.id.get() == id));
    for rule in rules {
        if reach::of(&rule)?.contains(&happened.project) {
            let turn = Turn {
                told: Some(&happened.told),
                ..Turn::of(&rule, &happened.by)
            };
            once(&rule, turn, happened.project)?;
        }
    }
    Ok(())
}
