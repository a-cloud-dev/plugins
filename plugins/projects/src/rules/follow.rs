use std::collections::{BTreeSet, HashMap};

use acloud::prelude::*;

use super::given::{self, Filling, Making};
use super::{Action, Turn, check};
use crate::access::{self, Visible};
use crate::fail;
use crate::search::run;
use crate::tables::Issue;

type Pairs = HashMap<i64, i64>;

const MOST_ACTIONS: usize = 10;
const NOT_IN_A_STEP: [&str; 5] = ["move", "archive", "delete", "clone", "web"];

pub fn within(issue: &Issue, key: &str, query: &str, visible: &Visible) -> Result<bool> {
    let text = format!("key = {key}-{} AND ({query})", issue.number);
    Ok(!run::every(&text, visible)?.is_empty())
}

pub fn fits(issue: &Issue, key: &str, query: &str) -> Result<bool> {
    within(issue, key, query, &check::inside(&[issue.project_id])?)
}

pub fn fitting_of(issues: &[&Issue], key: &str, query: &str) -> Result<BTreeSet<i64>> {
    let projects: BTreeSet<i64> = issues.iter().map(|one| one.project_id).collect();
    let visible = check::inside(&projects.into_iter().collect::<Vec<_>>())?;
    let keys: Vec<String> = issues
        .iter()
        .map(|one| format!("{key}-{}", one.number))
        .collect();
    let text = format!("key IN ({}) AND ({query})", keys.join(", "));
    Ok(run::every(&text, &visible)?.into_iter().collect())
}

pub fn condition(project: i64, query: &str) -> Result<String> {
    check::query(&[project], query)
}

pub fn following(project: i64, actions: &[Action]) -> Result<Vec<Action>> {
    let refused = |action: &Action| NOT_IN_A_STEP.contains(&action.kind.as_str());
    if actions.len() > MOST_ACTIONS || actions.iter().any(refused) {
        return Err(fail::invalid(
            "A step has at most ten actions, and none that moves, copies, archives or deletes.",
            "Ein Schritt hat höchstens zehn Aktionen und keine, die verschiebt, kopiert, archiviert oder löscht.",
        ));
    }
    let kept = |action: &Action| {
        Ok(Action {
            kind: action.kind.clone(),
            argument: given::checked(project, &action.kind, action.argument.trim())?,
        })
    };
    actions.iter().map(kept).collect()
}

pub fn possible(project: i64, actions: &[Action]) -> Vec<Action> {
    let holds = |action: &&Action| given::checked(project, &action.kind, &action.argument).is_ok();
    actions.iter().filter(holds).cloned().collect()
}

fn translate(action: &Action, kinds: &Pairs, fields: &Pairs) -> Option<String> {
    let argument = &action.argument;
    match action.kind.as_str() {
        "component" | "version" => None,
        "type" => Some(kinds.get(&argument.parse().ok()?)?.to_string()),
        "value" => {
            let given: Filling = given::read(argument).ok()?;
            let field = *fields.get(&given.field)?;
            given::kept(&Filling { field, ..given }).ok()
        }
        "create" => {
            let given: Making = given::read(argument).ok()?;
            let kind = *kinds.get(&given.kind)?;
            given::kept(&Making { kind, ..given }).ok()
        }
        _ => Some(argument.clone()),
    }
}

pub fn translated(actions: &[Action], kinds: &Pairs, fields: &Pairs) -> Vec<Action> {
    let own = |action: &Action| {
        Some(Action {
            kind: action.kind.clone(),
            argument: translate(action, kinds, fields)?,
        })
    };
    actions.iter().filter_map(own).collect()
}

pub fn follow(issue: i64, step: &str, actions: &[Action]) -> Result<()> {
    let by = access::person();
    let turn = Turn {
        rule: 0,
        name: step,
        by: &by,
        told: None,
    };
    actions
        .iter()
        .try_for_each(|action| turn.act(issue, action))
}
