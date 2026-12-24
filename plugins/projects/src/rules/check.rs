use acloud::Error;
use acloud::prelude::*;

use super::{Action, RuleInput, Step, reach, web};
use crate::access::{Level, Visible};
use crate::issue::{comments, fields};
use crate::project::statuses;
use crate::search::{self, run};
use crate::{fail, input, names};

const EVENTS: [&str; 16] = [
    "created",
    "moved",
    "edited",
    "commented",
    "sprintStarted",
    "sprintCompleted",
    "released",
    "daily",
    "branched",
    "committed",
    "pullOpened",
    "pullMerged",
    "pullClosed",
    "buildPassed",
    "buildFailed",
    "deployed",
];
const SCOPES: [&str; 4] = ["issue", "parent", "children", "linked"];
const FIELDS: [&str; 13] = [
    "summary",
    "description",
    "type",
    "priority",
    "assignee",
    "labels",
    "parent",
    "sprint",
    "points",
    "startDate",
    "dueDate",
    "components",
    "fixVersions",
];
const MOST_STEPS: usize = 10;
const MOST_ACTIONS: usize = 10;
const MOST_LETTERS: usize = 1000;

pub fn inside(projects: &[i64]) -> Result<Visible> {
    let levels = crate::secrecy::of_projects(projects)?;
    Ok(Visible {
        open: levels.iter().map(|level| level.id.get()).collect(),
        ids: projects.to_vec(),
        levels: projects.iter().map(|id| (*id, Level::Admin)).collect(),
    })
}

fn query(projects: &[i64], text: &str) -> Result<String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(String::new());
    }
    if text.chars().count() > MOST_LETTERS || search::is_ordered(text)? {
        return Err(fail::invalid(
            "A condition has up to 1000 characters and no order.",
            "Eine Bedingung hat höchstens 1000 Zeichen und keine Sortierung.",
        ));
    }
    let visible = inside(projects)?;
    names::learning(|| run::every(text, &visible))?;
    Ok(text.to_owned())
}

fn person(project: i64, argument: &str) -> Result<String> {
    fields::assignee(project, argument).map_err(|_| {
        fail::invalid(
            "Choose a member who may edit.",
            "Bitte ein Mitglied wählen, das bearbeiten darf.",
        )
    })
}

fn words(project: i64, argument: &str) -> Result<String> {
    if argument.is_empty() || argument.chars().count() > MOST_LETTERS {
        return Err(fail::invalid(
            "Write up to 1000 characters.",
            "Bitte bis zu 1000 Zeichen schreiben.",
        ));
    }
    names::learning(|| comments::mentioned(project, argument))?;
    Ok(argument.to_owned())
}

fn label(argument: &str) -> Result<String> {
    let found = fields::labels(&[argument.to_owned()])?;
    let first = found.into_iter().next();
    first.ok_or_else(|| fail::invalid("A label is one word.", "Ein Label ist ein Wort."))
}

fn days(argument: &str) -> Result<String> {
    let days: Option<i64> = argument.parse().ok().filter(|n| (0..=3650).contains(n));
    let wrong = || fail::invalid("Name a number of days.", "Bitte eine Anzahl Tage angeben.");
    days.map(|n| n.to_string()).ok_or_else(wrong)
}

fn argument(project: i64, action: &Action) -> Result<String> {
    let argument = action.argument.trim();
    match action.kind.as_str() {
        "assign" if ["", "reporter"].contains(&argument) => Ok(argument.to_owned()),
        "notify" if ["assignee", "reporter", "watchers"].contains(&argument) => {
            Ok(argument.to_owned())
        }
        "assign" | "notify" => person(project, argument),
        "priority" => {
            let wrong = || fail::invalid("The priority is 1 to 5.", "Die Priorität ist 1 bis 5.");
            let priority = argument.parse().map_err(|_| wrong())?;
            fields::priority(priority).map(|p| p.to_string())
        }
        "label" | "unlabel" => label(argument),
        "comment" => words(project, argument),
        "subtask" => fields::summary(argument),
        "due" => days(argument),
        "web" => web::checked(argument),
        "flag" | "unflag" | "sprint" => Ok(String::new()),
        "move" => {
            let unknown = || fail::invalid("Choose a status.", "Bitte einen Status wählen.");
            let status = argument.parse().map_err(|_| unknown())?;
            statuses::one(project, status).map(|found| found.id.to_string())
        }
        _ => Err(fail::invalid("Unknown action.", "Unbekannte Aktion.")),
    }
}

fn step(projects: &[i64], step: &Step, is_first: bool) -> Result<Step> {
    if !SCOPES.contains(&step.scope.as_str()) || (is_first && step.otherwise) {
        return Err(unknown_step());
    }
    if step.actions.is_empty() || step.actions.len() > MOST_ACTIONS {
        return Err(fail::invalid(
            "Every step has one to ten actions.",
            "Jeder Schritt hat eine bis zehn Aktionen.",
        ));
    }
    let actions: Result<Vec<Action>> = step
        .actions
        .iter()
        .map(|action| {
            Ok(Action {
                kind: action.kind.clone(),
                argument: argument(projects[0], action)?,
            })
        })
        .collect();
    Ok(Step {
        scope: step.scope.clone(),
        query: query(projects, &step.query)?,
        otherwise: step.otherwise,
        actions: actions?,
    })
}

fn unknown_step() -> Error {
    fail::invalid(
        "This step is not possible.",
        "Dieser Schritt ist nicht möglich.",
    )
}

pub fn rule(project: i64, input: &RuleInput, kept: &[i64]) -> Result<RuleInput> {
    if !EVENTS.contains(&input.event.as_str()) {
        return Err(fail::invalid("Unknown event.", "Unbekanntes Ereignis."));
    }
    if input.steps.is_empty() || input.steps.len() > MOST_STEPS {
        return Err(fail::invalid(
            "A rule has one to ten steps.",
            "Eine Regel hat einen bis zehn Schritte.",
        ));
    }
    let others = reach::wanted(project, &input.projects, kept)?;
    let projects: Vec<i64> = std::iter::once(project).chain(others.clone()).collect();
    let to_status_id = input.to_status_id.filter(|_| input.event == "moved");
    if let Some(status) = to_status_id {
        statuses::one(project, status)?;
    }
    let field = input.field.clone().filter(|_| input.event == "edited");
    if field
        .as_ref()
        .is_some_and(|f| !FIELDS.contains(&f.as_str()))
    {
        return Err(fail::invalid("Unknown field.", "Unbekanntes Feld."));
    }
    let is_open = |one: &Step| one.query.trim().is_empty() && one.scope == "issue";
    let useless = |pair: &[Step]| pair[1].otherwise && is_open(&pair[0]);
    if input.steps.windows(2).any(useless) {
        return Err(fail::invalid(
            "The step before “Otherwise” needs a condition.",
            "Der Schritt vor „Sonst“ braucht eine Bedingung.",
        ));
    }
    let steps: Result<Vec<Step>> = input
        .steps
        .iter()
        .enumerate()
        .map(|(at, one)| step(&projects, one, at == 0))
        .collect();
    Ok(RuleInput {
        name: input::name(&input.name, 100)?,
        event: input.event.clone(),
        to_status_id,
        field,
        query: query(&projects, &input.query)?,
        steps: steps?,
        enabled: input.enabled,
        projects: others,
    })
}
