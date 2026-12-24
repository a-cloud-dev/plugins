use std::collections::{BTreeMap, BTreeSet};

use acloud::prelude::*;
use acloud::serde_json::Value;
use acloud::webhooks;

use super::alone::Happened;
use super::{RuleRun, owned, reach, today};
use crate::code::sources::Opened;
use crate::issue::parse_key;
use crate::tables::{Issue, Project, Rule};
use crate::work::jobs;
use crate::{fail, input};

pub const EVENT: &str = "called";
const HOOK: &str = "rule";
const MOST_ISSUES: usize = 100;
const MOST_WORDS: usize = 30;
const LETTERS: usize = 2000;

pub fn open(id: i64) -> Result<Opened> {
    let rule = owned(id)?;
    if rule.event != EVENT {
        return Err(fail::invalid(
            "Only a rule that is called from outside has an address.",
            "Nur eine Regel, die von außen aufgerufen wird, hat eine Adresse.",
        ));
    }
    let hook = webhooks::open(HOOK, id)?;
    Ok(Opened {
        url: hook.url,
        secret: hook.secret,
    })
}

pub fn close(id: i64) -> Result<()> {
    webhooks::close(HOOK, id)
}

pub fn close_all(project: i64) -> Result<()> {
    Rule::query()
        .filter(Rule::PROJECT_ID.eq(project))
        .filter(Rule::EVENT.eq(EVENT.to_owned()))
        .all()?
        .iter()
        .try_for_each(|rule| close(rule.id.get()))
}

fn keys(report: &Value) -> Option<BTreeSet<String>> {
    let named = report.get("issues").or_else(|| report.get("issue"))?;
    let all = match named {
        Value::Array(all) => all.iter().filter_map(Value::as_str).collect(),
        one => one.as_str().map(|one| vec![one]).unwrap_or_default(),
    };
    Some(
        all.into_iter()
            .take(MOST_ISSUES)
            .map(str::to_owned)
            .collect(),
    )
}

fn named(keys: &BTreeSet<String>, projects: &[i64]) -> Result<Vec<i64>> {
    let mut found = Vec::new();
    for (prefix, number) in keys.iter().filter_map(|key| parse_key(key)) {
        let project = Project::query().filter(Project::KEY.eq(prefix)).first()?;
        let Some(project) = project.filter(|one| projects.contains(&one.id.get())) else {
            continue;
        };
        let issue = Issue::query()
            .filter(Issue::PROJECT_ID.eq(project.id.get()))
            .filter(Issue::NUMBER.eq(number))
            .first()?;
        found.extend(issue.map(|issue| issue.id.get()));
    }
    Ok(found)
}

fn told(report: &Value) -> BTreeMap<String, String> {
    let text = |value: &Value| match value {
        Value::String(text) => Some(input::within(text, LETTERS)),
        Value::Number(_) | Value::Bool(_) => Some(value.to_string()),
        _ => None,
    };
    let words = report.as_object().into_iter().flatten();
    words
        .filter_map(|(name, value)| Some((name.clone(), text(value)?)))
        .take(MOST_WORDS)
        .collect()
}

pub fn hear(id: Id, report: &Value) -> Result<()> {
    let found = Rule::find(id)?.filter(|rule| rule.enabled && rule.event == EVENT);
    let Some(rule) = found else {
        return Ok(());
    };
    let home = Project::get(Id::from(rule.project_id))?;
    if home.archived_at.is_some() {
        return Ok(());
    }
    let projects = reach::of(&rule)?;
    let issues = match keys(report) {
        Some(keys) => named(&keys, &projects)?,
        None if rule.query.is_empty() || projects.is_empty() => Vec::new(),
        None => today::reached(&rule, &projects)?,
    };
    let told = told(report);
    jobs::RUN_ONCE.enqueue(&Happened {
        event: EVENT.to_owned(),
        project: rule.project_id,
        by: String::new(),
        told: told.clone(),
        rule: Some(id.get()),
    })?;
    issues.into_iter().try_for_each(|issue| {
        jobs::RUN_RULES.enqueue(&RuleRun {
            issue,
            event: EVENT.to_owned(),
            fields: Vec::new(),
            by: String::new(),
            rule: Some(id.get()),
            told: told.clone(),
        })
    })
}
