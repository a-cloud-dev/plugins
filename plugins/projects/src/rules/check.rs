use acloud::Error;
use acloud::prelude::*;

use super::given::{self, MOST_LETTERS};
use super::{Action, RuleInput, Step, alone, clock, reach};
use crate::access::{Level, Visible};
use crate::project::statuses;
use crate::search::{self, run};
use crate::{fail, input, names};

const EVENTS: [&str; 26] = [
    "sprintCreated",
    "versionCreated",
    "unlinked",
    "attached",
    "relocated",
    "called",
    "created",
    "moved",
    "edited",
    "commented",
    "linked",
    "logged",
    "manual",
    "hourly",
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
const SCOPES: [&str; 5] = ["once", "issue", "parent", "children", "linked"];
const FIELDS: [&str; 21] = [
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
    "affectedVersions",
    "resolution",
    "reporter",
    "team",
    "flag",
    "originalEstimate",
    "remainingEstimate",
    "fields",
];
const TOGETHER: [&str; 17] = [
    "created",
    "moved",
    "edited",
    "commented",
    "linked",
    "unlinked",
    "logged",
    "attached",
    "relocated",
    "branched",
    "committed",
    "pullOpened",
    "pullMerged",
    "pullClosed",
    "buildPassed",
    "buildFailed",
    "deployed",
];
const MOST_STEPS: usize = 10;
const MOST_ACTIONS: usize = 10;

pub fn inside(projects: &[i64]) -> Result<Visible> {
    let levels = crate::secrecy::of_projects(projects)?;
    Ok(Visible {
        open: levels.iter().map(|level| level.id.get()).collect(),
        ids: projects.to_vec(),
        levels: projects.iter().map(|id| (*id, Level::Admin)).collect(),
    })
}

pub fn query(projects: &[i64], text: &str) -> Result<String> {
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
    let last = step.actions.len() - 1;
    if step
        .actions
        .iter()
        .take(last)
        .any(|one| one.kind == "delete")
    {
        return Err(fail::invalid(
            "Deleting comes last in a step.",
            "Löschen steht am Ende eines Schritts.",
        ));
    }
    let actions: Result<Vec<Action>> = step
        .actions
        .iter()
        .map(|action| {
            Ok(Action {
                kind: action.kind.clone(),
                argument: given::checked(projects[0], &action.kind, action.argument.trim())?,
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

fn lone(event: &str, step: &Step) -> Result<()> {
    if !alone::is_alone(step) {
        return match alone::MADE.contains(&event) {
            true => Err(unknown_step()),
            false => Ok(()),
        };
    }
    let is_plain = step.query.trim().is_empty() && !step.otherwise;
    if is_plain && alone::is_broad(event) && step.actions.iter().all(alone::is_possible) {
        return Ok(());
    }
    Err(fail::invalid(
        "A step that runs once creates an issue, notifies a person or sends a web request.",
        "Ein Schritt, der einmal läuft, legt einen Vorgang an, benachrichtigt eine Person oder sendet eine Web-Anfrage.",
    ))
}

fn unknown_step() -> Error {
    fail::invalid(
        "This step is not possible.",
        "Dieser Schritt ist nicht möglich.",
    )
}

fn also(input: &RuleInput) -> Result<Vec<String>> {
    let mut also = input.also.clone();
    also.sort_unstable();
    also.dedup();
    also.retain(|event| *event != input.event);
    let is_together = |event: &str| TOGETHER.contains(&event);
    if also.is_empty() || (is_together(&input.event) && also.iter().all(|one| is_together(one))) {
        return Ok(also);
    }
    Err(fail::invalid(
        "These events do not go together in one rule.",
        "Diese Ereignisse passen nicht zusammen in eine Regel.",
    ))
}

fn days(input: &RuleInput) -> Result<Vec<i32>> {
    if input.event != "daily" {
        return Ok(Vec::new());
    }
    let mut days = input.days.clone();
    days.sort_unstable();
    days.dedup();
    if days.iter().all(|day| (0..7).contains(day)) {
        return Ok(days);
    }
    Err(fail::invalid(
        "Choose days of the week.",
        "Bitte Wochentage wählen.",
    ))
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
    let also = also(input)?;
    let on = |event: &str| input.event == event || also.iter().any(|one| one == event);
    let to_status_id = input.to_status_id.filter(|_| on("moved"));
    if let Some(status) = to_status_id {
        statuses::one(project, status)?;
    }
    let field = input.field.clone().filter(|_| on("edited"));
    if field
        .as_ref()
        .is_some_and(|f| !FIELDS.contains(&f.as_str()))
    {
        return Err(fail::invalid("Unknown field.", "Unbekanntes Feld."));
    }
    let is_open = |one: &Step| {
        one.query.trim().is_empty() && ["issue", alone::SCOPE].contains(&one.scope.as_str())
    };
    let useless = |pair: &[Step]| pair[1].otherwise && is_open(&pair[0]);
    if input.steps.windows(2).any(useless) {
        return Err(fail::invalid(
            "The step before “Otherwise” needs a condition.",
            "Der Schritt vor „Sonst“ braucht eine Bedingung.",
        ));
    }
    input
        .steps
        .iter()
        .try_for_each(|one| lone(&input.event, one))?;
    let (hour, zone) = clock::checked(input.hour, &input.zone)?;
    let steps: Result<Vec<Step>> = input
        .steps
        .iter()
        .enumerate()
        .map(|(at, one)| step(&projects, one, at == 0))
        .collect();
    Ok(RuleInput {
        name: input::name(&input.name, 100)?,
        event: input.event.clone(),
        also,
        to_status_id,
        field,
        query: query(&projects, &input.query)?,
        days: days(input)?,
        hour,
        zone,
        steps: steps?,
        enabled: input.enabled,
        projects: others,
    })
}
