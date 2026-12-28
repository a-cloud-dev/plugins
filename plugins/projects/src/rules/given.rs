use acloud::prelude::*;
use acloud::serde::de::DeserializeOwned;
use acloud::serde_json::{self, Value};

use super::web;
use crate::issue::{comments, fields, find_by_key, links, own_values};
use crate::project::{config, statuses};
use crate::tables::{CustomField, IssueType};
use crate::{fail, names, rich};

pub const MOST_LETTERS: usize = 1000;
const PEOPLE: [&str; 3] = ["assignee", "reporter", "initiator"];

#[acloud::data]
pub struct Tie {
    pub kind: String,
    pub key: String,
}

#[acloud::data]
pub struct Making {
    #[serde(rename = "typeId")]
    pub kind: i64,
    pub summary: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub tie: String,
}

#[acloud::data]
pub struct Spending {
    pub minutes: i32,
    #[serde(default)]
    pub note: String,
}

#[acloud::data]
pub struct Filling {
    pub field: i64,
    pub value: Value,
}

fn incomplete() -> acloud::Error {
    fail::invalid(
        "This action is not complete.",
        "Diese Aktion ist nicht vollständig.",
    )
}

pub fn read<T: DeserializeOwned>(argument: &str) -> Result<T> {
    serde_json::from_str(argument).map_err(|_| incomplete())
}

pub fn kept<T: acloud::serde::Serialize>(given: &T) -> Result<String> {
    serde_json::to_string(given).map_err(acloud::Error::internal)
}

fn person(project: i64, argument: &str) -> Result<String> {
    fields::assignee(project, argument).map_err(|_| {
        fail::invalid(
            "Choose a member who may edit.",
            "Bitte ein Mitglied wählen, das bearbeiten darf.",
        )
    })
}

fn within(text: &str) -> Result<String> {
    if text.is_empty() || text.chars().count() > MOST_LETTERS {
        return Err(fail::invalid(
            "Write up to 1000 characters.",
            "Bitte bis zu 1000 Zeichen schreiben.",
        ));
    }
    Ok(text.to_owned())
}

fn comment(project: i64, argument: &str) -> Result<String> {
    let text = within(argument)?;
    names::learning(|| comments::mentioned(project, &rich::mentions(&text)))?;
    Ok(text)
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

fn number<T: std::str::FromStr>(argument: &str) -> Result<T> {
    argument.parse().map_err(|_| incomplete())
}

fn standing_kind(project: i64, id: i64) -> Result<IssueType> {
    let kind = fields::kind(project, id)?;
    if kind.level < 2 {
        return Ok(kind);
    }
    Err(fail::invalid(
        "Subtasks are created with “Create an issue below”.",
        "Unteraufgaben entstehen mit „Vorgang darunter anlegen“.",
    ))
}

fn tie(argument: &str) -> Result<String> {
    let given: Tie = read(argument)?;
    links::known(&given.kind)?;
    let (issue, project) = find_by_key(given.key.trim())?
        .ok_or_else(|| fail::invalid("Unknown issue.", "Unbekannter Vorgang."))?;
    let key = format!("{}-{}", project.key, issue.number);
    kept(&Tie { key, ..given })
}

fn making(project: i64, argument: &str) -> Result<String> {
    let given: Making = read(argument)?;
    standing_kind(project, given.kind)?;
    if !given.tie.is_empty() {
        links::known(&given.tie)?;
    }
    if !given.description.is_empty() {
        within(&given.description)?;
    }
    let summary = fields::summary(&given.summary)?;
    kept(&Making { summary, ..given })
}

fn spending(argument: &str) -> Result<String> {
    let given: Spending = read(argument)?;
    if (1..=1440).contains(&given.minutes) && given.note.chars().count() <= 500 {
        return kept(&given);
    }
    Err(fail::invalid(
        "Log between 1 minute and 24 hours, with up to 500 characters.",
        "Bitte zwischen 1 Minute und 24 Stunden erfassen, mit höchstens 500 Zeichen.",
    ))
}

fn filling(project: i64, argument: &str) -> Result<String> {
    let given: Filling = read(argument)?;
    let field = CustomField::find(Id::from(given.field))?
        .filter(|field| field.project_id == project)
        .ok_or_else(|| fail::invalid("Unknown field.", "Unbekanntes Feld."))?;
    if !given.value.is_null() {
        own_values::fits(&field, &given.value)?;
    }
    kept(&given)
}

fn standing(project: i64, kind: &str, argument: &str) -> Result<Option<String>> {
    let found = match kind {
        "flag" | "unflag" | "sprint" | "archive" | "clone" | "delete" => String::new(),
        "priority" => {
            let wrong = || fail::invalid("The priority is 1 to 5.", "Die Priorität ist 1 bis 5.");
            fields::priority(argument.parse().map_err(|_| wrong())?)?.to_string()
        }
        "move" => {
            let unknown = || fail::invalid("Choose a status.", "Bitte einen Status wählen.");
            let status = argument.parse().map_err(|_| unknown())?;
            statuses::one(project, status)?.id.to_string()
        }
        "type" => {
            let id: i64 = number(argument)?;
            config::types(project)?
                .iter()
                .find(|kind| kind.id.get() == id)
                .ok_or_else(incomplete)?
                .id
                .to_string()
        }
        "component" => {
            let found = fields::components(project, &[number(argument)?])?;
            found.first().ok_or_else(incomplete)?.0.to_string()
        }
        "version" => {
            let found = fields::versions(project, &[number(argument)?])?;
            found.first().ok_or_else(incomplete)?.0.to_string()
        }
        "resolution" => crate::issue::resolution::known(argument).ok_or_else(incomplete)?,
        _ => return Ok(None),
    };
    Ok(Some(found))
}

pub fn checked(project: i64, kind: &str, argument: &str) -> Result<String> {
    if let Some(found) = standing(project, kind, argument)? {
        return Ok(found);
    }
    match kind {
        "assign" if ["", "reporter", "initiator"].contains(&argument) => Ok(argument.to_owned()),
        "notify" if argument == "watchers" => Ok(argument.to_owned()),
        "notify" | "watch" if PEOPLE.contains(&argument) => Ok(argument.to_owned()),
        "assign" | "notify" | "watch" => person(project, argument),
        "label" | "unlabel" => label(argument),
        "comment" => comment(project, argument),
        "describe" => within(argument),
        "summary" | "subtask" => fields::summary(argument),
        "points" if argument.contains('{') => within(argument),
        "points" => fields::points(number(argument)?).map(|points| points.to_string()),
        "start" | "due" => days(argument),
        "web" => web::checked(argument),
        "link" => tie(argument),
        "create" => making(project, argument),
        "log" => spending(argument),
        "value" => filling(project, argument),
        _ => Err(fail::invalid("Unknown action.", "Unbekannte Aktion.")),
    }
}
