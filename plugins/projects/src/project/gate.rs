use acloud::prelude::*;

use super::passing;
use super::shape::Shape;
use crate::rules::Action;
use crate::tables::{Comment, CustomField, Issue, IssueComponent, IssueValue, IssueVersion};
use crate::tables::{StatusLog, Transition, Worklog};
use crate::{access, fail};

const OWN: &str = "field:";
const NEEDS: [(&str, &str, &str); 12] = [
    ("assignee", "Assignee", "Zugewiesen"),
    ("description", "Description", "Beschreibung"),
    ("labels", "Labels", "Labels"),
    ("parent", "Parent", "Elternvorgang"),
    ("points", "Story points", "Story Points"),
    ("dueDate", "Due date", "Fällig"),
    ("originalEstimate", "Estimate", "Schätzung"),
    ("components", "Components", "Komponenten"),
    ("fixVersions", "Fix versions", "Lösungsversionen"),
    ("comment", "A comment", "Ein Kommentar"),
    ("worklog", "Logged work", "Erfasste Arbeit"),
    (
        "children",
        "All issues below done",
        "Alle Vorgänge darunter erledigt",
    ),
];

#[acloud::data]
#[derive(Clone, Default)]
#[serde(default)]
pub struct Gate {
    pub who: String,
    pub people: Vec<String>,
    pub except: String,
    pub query: String,
    pub told: String,
    pub needs: Vec<String>,
    pub shapes: Vec<Shape>,
    pub assign: String,
    pub actions: Vec<Action>,
}

fn own_field(need: &str) -> Option<i64> {
    need.strip_prefix(OWN)?.parse().ok()
}

fn entered(issue: &Issue) -> Result<i64> {
    let last = StatusLog::query()
        .filter(StatusLog::ISSUE_ID.eq(issue.id.get()))
        .order_by_desc("id")
        .first()?;
    Ok(last.map_or(issue.created_at, |log| log.at))
}

fn has_rows(issue: &Issue, need: &str) -> Result<bool> {
    let id = issue.id.get();
    let count = match need {
        "components" => IssueComponent::query()
            .filter(IssueComponent::ISSUE_ID.eq(id))
            .count()?,
        "fixVersions" => IssueVersion::query()
            .filter(IssueVersion::ISSUE_ID.eq(id))
            .count()?,
        "comment" => Comment::query()
            .filter(Comment::ISSUE_ID.eq(id))
            .filter(Comment::AUTHOR_ID.eq(access::person()))
            .filter(Comment::CREATED_AT.ge(entered(issue)?))
            .count()?,
        "worklog" => Worklog::query().filter(Worklog::ISSUE_ID.eq(id)).count()?,
        "children" => {
            let below = Issue::query()
                .filter(Issue::PARENT_ID.eq(id))
                .filter(Issue::ARCHIVED_AT.is_null())
                .all()?;
            return Ok(below.iter().all(|child| child.resolved_at.is_some()));
        }
        need => IssueValue::query()
            .filter(IssueValue::ISSUE_ID.eq(id))
            .filter(IssueValue::FIELD_ID.eq(own_field(need).unwrap_or_default()))
            .count()?,
    };
    Ok(count > 0)
}

fn is_met(issue: &Issue, need: &str) -> Result<bool> {
    Ok(match need {
        "assignee" => issue.assignee_id.is_some(),
        "description" => !issue.description_text.trim().is_empty(),
        "labels" => !issue.labels.is_empty(),
        "parent" => issue.parent_id.is_some(),
        "points" => issue.points.is_some(),
        "dueDate" => issue.due_date.is_some(),
        "originalEstimate" => issue.original_estimate.is_some(),
        other => return has_rows(issue, other),
    })
}

pub fn names_of(need: &str) -> Result<Option<(String, String)>> {
    if let Some(id) = own_field(need) {
        let field = CustomField::find(Id::from(id))?;
        return Ok(field.map(|field| (field.name.clone(), field.name)));
    }
    let known = NEEDS.iter().find(|(id, ..)| *id == need);
    Ok(known.map(|(_, english, german)| ((*english).to_owned(), (*german).to_owned())))
}

pub fn missing(issue: &Issue, needs: &[String]) -> Result<Vec<String>> {
    let mut found = Vec::new();
    for need in needs {
        if !is_met(issue, need)? {
            found.push(need.clone());
        }
    }
    Ok(found)
}

pub fn demand(issue: &Issue, needs: &[String], excused: &[String]) -> Result<()> {
    let mut names = Vec::new();
    for need in missing(issue, needs)? {
        if !excused.contains(&need) {
            names.extend(names_of(&need)?);
        }
    }
    if names.is_empty() {
        return Ok(());
    }
    let (english, german): (Vec<String>, Vec<String>) = names.into_iter().unzip();
    Err(fail::invalid(
        &format!("Needed first: {}.", english.join(", ")),
        &format!("Vorher nötig: {}.", german.join(", ")),
    ))
}

pub fn is_known(need: &str) -> bool {
    NEEDS.iter().any(|(id, ..)| *id == need)
}

pub fn own_names(project: i64) -> Result<Vec<String>> {
    Ok(CustomField::query()
        .filter(CustomField::PROJECT_ID.eq(project))
        .all()?
        .into_iter()
        .map(|field| format!("{OWN}{}", field.id.get()))
        .collect())
}

pub fn set(project: i64, transition: i64, gate: Gate) -> Result<()> {
    let found = Transition::find(Id::from(transition))?.filter(|t| t.project_id == project);
    let mut transition = found.ok_or_else(fail::not_found)?;
    let gate = passing::checked(project, gate)?;
    transition.gate = (!gate.is_open()).then_some(acloud::http::Json(gate));
    transition.update().map(drop)
}
