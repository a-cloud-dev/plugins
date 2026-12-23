use acloud::Error;
use acloud::prelude::*;

use crate::access::{self, Level};
use crate::fail;
use crate::issue::create::start_status;
use crate::issue::history::Changes;
use crate::issue::watch;
use crate::names::Names;
use crate::tables::{CustomField, Issue, IssueComponent, IssueValue, IssueVersion};
use crate::tables::{Transition, Worklog};

const WHO: [&str; 4] = ["member", "assignee", "reporter", "admin"];
const ASSIGN: [&str; 4] = ["", "me", "reporter", "nobody"];
const OWN: &str = "field:";
const NEEDS: [(&str, &str, &str); 11] = [
    ("assignee", "Assignee", "Zugewiesen"),
    ("description", "Description", "Beschreibung"),
    ("labels", "Labels", "Labels"),
    ("parent", "Parent", "Elternvorgang"),
    ("points", "Story points", "Story Points"),
    ("dueDate", "Due date", "Fällig"),
    ("originalEstimate", "Estimate", "Schätzung"),
    ("components", "Components", "Komponenten"),
    ("fixVersions", "Fix versions", "Lösungsversionen"),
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
    pub needs: Vec<String>,
    pub assign: String,
}

fn own_field(need: &str) -> Option<i64> {
    need.strip_prefix(OWN)?.parse().ok()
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

fn refusal(who: &str) -> Error {
    match who {
        "assignee" => fail::invalid(
            "Only the assignee may take this step.",
            "Diesen Schritt darf nur die zugewiesene Person gehen.",
        ),
        "reporter" => fail::invalid(
            "Only the reporter may take this step.",
            "Diesen Schritt darf nur die meldende Person gehen.",
        ),
        _ => fail::invalid(
            "Only project administrators may take this step.",
            "Diesen Schritt dürfen nur Projektadministratoren gehen.",
        ),
    }
}

impl Gate {
    pub fn is_open(&self) -> bool {
        self.who == "member" && self.needs.is_empty() && self.assign.is_empty()
    }

    pub fn admits(&self, issue: &Issue) -> Result<bool> {
        let person = access::person();
        Ok(match self.who.as_str() {
            "assignee" => issue.assignee_id == Some(person),
            "reporter" => issue.reporter_id == Some(person),
            "admin" => access::may(issue.project_id, &person, Level::Admin)?,
            _ => true,
        })
    }

    pub fn pass(&self, issue: &mut Issue, changes: &mut Changes) -> Result<()> {
        if !self.admits(issue)? {
            return Err(refusal(&self.who));
        }
        demand(issue, &self.needs, &[])?;
        self.hand_over(issue, changes)
    }

    fn hand_over(&self, issue: &mut Issue, changes: &mut Changes) -> Result<()> {
        let to = match self.assign.as_str() {
            "me" => Some(access::person()),
            "reporter" => issue.reporter_id.clone(),
            "nobody" => None,
            _ => return Ok(()),
        };
        let names = Names::load(issue.assignee_id.iter().chain(&to).cloned())?;
        let name = |person: &Option<String>| names.of(person.as_deref());
        changes.note("assignee", name(&issue.assignee_id), name(&to));
        if let Some(person) = &to {
            watch::add(issue.id.get(), person)?;
        }
        issue.assignee_id = to;
        Ok(())
    }
}

pub fn enter(issue: &Issue) -> Result<()> {
    let start = start_status(issue.project_id, None)?;
    if start.id.get() == issue.status_id {
        return Ok(());
    }
    let ways = Transition::query()
        .filter(Transition::PROJECT_ID.eq(issue.project_id))
        .filter(Transition::TO_STATUS_ID.eq(issue.status_id))
        .all()?;
    let mut refused = None;
    for way in ways {
        let Some(gate) = way.gate else {
            return Ok(());
        };
        let answer = match gate.admits(issue)? {
            true => demand(issue, &gate.needs, &[]),
            false => Err(refusal(&gate.who)),
        };
        match answer {
            Ok(()) => return Ok(()),
            Err(error) => refused = refused.or(Some(error)),
        }
    }
    refused.map_or(Ok(()), Err)
}

fn checked(project: i64, gate: Gate) -> Result<Gate> {
    let who = match gate.who.as_str() {
        "" => "member",
        who => who,
    };
    let mut needs = gate.needs;
    needs.sort();
    needs.dedup();
    let own = own_names(project)?;
    let known = |need: &String| own.contains(need) || is_known(need);
    if !WHO.contains(&who) || !ASSIGN.contains(&gate.assign.as_str()) || !needs.iter().all(known) {
        return Err(fail::invalid(
            "This condition is not possible.",
            "Diese Bedingung ist nicht möglich.",
        ));
    }
    Ok(Gate {
        who: who.to_owned(),
        needs,
        assign: gate.assign,
    })
}

pub fn set(project: i64, transition: i64, gate: Gate) -> Result<()> {
    let found = Transition::find(Id::from(transition))?.filter(|t| t.project_id == project);
    let mut transition = found.ok_or_else(fail::not_found)?;
    let gate = checked(project, gate)?;
    transition.gate = (!gate.is_open()).then_some(acloud::http::Json(gate));
    transition.update().map(drop)
}
