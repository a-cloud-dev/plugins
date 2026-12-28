use std::collections::BTreeMap;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::Value;

use super::history::Changes;
use super::{Loaded, archive, fields, load, watch};
use crate::access::Level;
use crate::input::nullable;
use crate::names::Names;
use crate::project::{gate, layout};
use crate::tables::{Issue, IssueType};
use crate::{dates, fail, rich, rules, secrecy, signals, teams};

#[acloud::data]
#[derive(Default, Clone)]
#[serde(rename_all = "camelCase", default)]
pub struct Patch {
    pub summary: Option<String>,
    #[serde(deserialize_with = "nullable")]
    pub description: Option<Option<Value>>,
    pub type_id: Option<i64>,
    pub priority: Option<i32>,
    #[serde(deserialize_with = "nullable")]
    pub assignee_id: Option<Option<String>>,
    pub reporter_id: Option<String>,
    #[serde(deserialize_with = "nullable")]
    pub parent_id: Option<Option<i64>>,
    pub labels: Option<Vec<String>>,
    pub flagged: Option<bool>,
    pub archived: Option<bool>,
    #[serde(deserialize_with = "nullable")]
    pub start_date: Option<Option<String>>,
    #[serde(deserialize_with = "nullable")]
    pub due_date: Option<Option<String>>,
    #[serde(deserialize_with = "nullable")]
    pub points: Option<Option<f64>>,
    #[serde(deserialize_with = "nullable")]
    pub original_estimate: Option<Option<i32>>,
    #[serde(deserialize_with = "nullable")]
    pub remaining_estimate: Option<Option<i32>>,
    pub component_ids: Option<Vec<i64>>,
    pub version_ids: Option<Vec<i64>>,
    pub affected_ids: Option<Vec<i64>>,
    pub resolution: Option<String>,
    pub values: Option<BTreeMap<String, Option<Value>>>,
    #[serde(deserialize_with = "nullable")]
    pub security_id: Option<Option<i64>>,
    #[serde(deserialize_with = "nullable")]
    pub team_id: Option<Option<i64>>,
}

fn text<T: ToString>(value: Option<T>) -> Option<String> {
    value.map(|v| v.to_string())
}

fn basics(issue: &mut Issue, patch: &Patch, changes: &mut Changes) -> Result<()> {
    if let Some(summary) = &patch.summary {
        let summary = fields::summary(summary)?;
        changes.note(
            "summary",
            Some(issue.summary.clone()),
            Some(summary.clone()),
        );
        issue.summary = summary;
    }
    if let Some(priority) = patch.priority {
        let priority = fields::priority(priority)?;
        changes.note("priority", text(Some(issue.priority)), text(Some(priority)));
        issue.priority = priority;
    }
    if let Some(flagged) = patch.flagged.filter(|f| *f != issue.flagged_at.is_some()) {
        let word = |on: bool| on.then(|| "on".to_owned());
        changes.note("flag", word(!flagged), word(flagged));
        issue.flagged_at = flagged.then(dates::now);
    }
    if let Some(labels) = &patch.labels {
        let labels = fields::labels(labels)?;
        let joined = |l: &[String]| Some(l.join(", "));
        changes.note("labels", joined(&issue.labels), joined(&labels));
        issue.labels = Json(labels);
    }
    if let Some(description) = &patch.description {
        let text = match description {
            Some(document) => rich::plain_text(document)?,
            None => String::new(),
        };
        if issue.description.as_deref() != description.as_ref() {
            changes.note("description", None, Some(String::new()));
        }
        issue.description = description.clone().map(Json);
        issue.description_text = text;
    }
    Ok(())
}

fn schedule(issue: &mut Issue, patch: &Patch, changes: &mut Changes) -> Result<()> {
    if let Some(start) = &patch.start_date {
        let start = fields::date(start.as_deref())?;
        changes.note("startDate", issue.start_date.clone(), start.clone());
        issue.start_date = start;
    }
    if let Some(due) = &patch.due_date {
        let due = fields::date(due.as_deref())?;
        changes.note("dueDate", issue.due_date.clone(), due.clone());
        issue.due_date = due;
    }
    if let Some(points) = patch.points {
        let points = points.map(fields::points).transpose()?;
        changes.note("points", text(issue.points), text(points));
        issue.points = points;
    }
    if let Some(estimate) = patch.original_estimate {
        let estimate = estimate.map(fields::minutes).transpose()?;
        changes.note(
            "originalEstimate",
            text(issue.original_estimate),
            text(estimate),
        );
        issue.original_estimate = estimate;
    }
    if let Some(estimate) = patch.remaining_estimate {
        let estimate = estimate.map(fields::minutes).transpose()?;
        changes.note(
            "remainingEstimate",
            text(issue.remaining_estimate),
            text(estimate),
        );
        issue.remaining_estimate = estimate;
    }
    Ok(())
}

fn summary_of(id: Option<i64>) -> Result<Option<String>> {
    match id {
        Some(id) => Ok(Issue::find(Id::from(id))?.map(|i| match i.security_id {
            Some(_) => "…".to_owned(),
            None => i.summary,
        })),
        None => Ok(None),
    }
}

fn childless(issue: i64) -> Result<()> {
    let children = Issue::query().filter(Issue::PARENT_ID.eq(issue)).count()?;
    if children == 0 {
        return Ok(());
    }
    Err(fail::invalid(
        "This issue has issues of its own. Move them first.",
        "Dieser Vorgang enthält eigene Vorgänge. Bitte zuerst diese verschieben.",
    ))
}

fn hierarchy(issue: &mut Issue, patch: &Patch, changes: &mut Changes) -> Result<()> {
    let project = issue.project_id;
    if patch.type_id.is_none() && patch.parent_id.is_none() {
        return Ok(());
    }
    let kind = fields::kind(project, patch.type_id.unwrap_or(issue.type_id))?;
    let parent = patch.parent_id.unwrap_or(issue.parent_id);
    if let Some(parent) = parent {
        fields::parent(project, parent, kind.level, Some(issue.id.get()))?;
    }
    if kind.id.get() != issue.type_id {
        let old = IssueType::get(Id::from(issue.type_id))?;
        if old.level != kind.level {
            childless(issue.id.get())?;
        }
        changes.note("type", Some(old.name), Some(kind.name.clone()));
        issue.type_id = kind.id.get();
    }
    if parent != issue.parent_id {
        changes.note("parent", summary_of(issue.parent_id)?, summary_of(parent)?);
        issue.parent_id = parent;
    }
    Ok(())
}

fn assignment(issue: &mut Issue, patch: &Patch, changes: &mut Changes) -> Result<bool> {
    let Some(wanted) = &patch.assignee_id else {
        return Ok(false);
    };
    if *wanted == issue.assignee_id {
        return Ok(false);
    }
    let person = match wanted {
        Some(person) => Some(fields::assignee(issue.project_id, person)?),
        None => None,
    };
    let names = Names::load(issue.assignee_id.iter().chain(&person).cloned())?;
    changes.note(
        "assignee",
        names.of(issue.assignee_id.as_deref()),
        names.of(person.as_deref()),
    );
    issue.assignee_id = person;
    Ok(true)
}

fn reporter(issue: &mut Issue, patch: &Patch, changes: &mut Changes) -> Result<()> {
    let wanted = patch.reporter_id.as_ref();
    let Some(person) = wanted.filter(|person| issue.reporter_id.as_ref() != Some(*person)) else {
        return Ok(());
    };
    let person = fields::assignee(issue.project_id, person)?;
    let names = Names::load(issue.reporter_id.iter().chain([&person]).cloned())?;
    changes.note(
        "reporter",
        names.of(issue.reporter_id.as_deref()),
        names.get(&person),
    );
    issue.reporter_id = Some(person);
    Ok(())
}

fn team(issue: &mut Issue, patch: &Patch, changes: &mut Changes) -> Result<()> {
    let Some(wanted) = patch.team_id.filter(|wanted| *wanted != issue.team_id) else {
        return Ok(());
    };
    let team = teams::known(wanted)?;
    changes.note(
        "team",
        teams::name_of(issue.team_id)?,
        teams::name_of(team)?,
    );
    issue.team_id = team;
    Ok(())
}

fn tell(issue: &Issue, key: &str, reassigned: bool) -> Result<()> {
    if reassigned {
        let Some(person) = &issue.assignee_id else {
            return Ok(());
        };
        watch::add(issue.id.get(), person)?;
        let to = std::slice::from_ref(person);
        return signals::notify(signals::Kind::Assigned, issue, key, to);
    }
    signals::notify(
        signals::Kind::Changed,
        issue,
        key,
        &watch::of(issue.id.get())?,
    )
}

pub fn rewrite(issue: &mut Issue, patch: &Patch, changes: &mut Changes) -> Result<bool> {
    basics(issue, patch, changes)?;
    schedule(issue, patch, changes)?;
    hierarchy(issue, patch, changes)?;
    let reassigned = assignment(issue, patch, changes)?;
    reporter(issue, patch, changes)?;
    team(issue, patch, changes)?;
    secrecy::change(issue, patch.security_id, changes)?;
    Ok(reassigned)
}

pub fn apply(loaded: &mut Loaded, patch: &Patch) -> Result<()> {
    let mut issue = Issue::get(loaded.issue.id)?;
    let mut changes = Changes::default();
    let needs = layout::needs(patch.type_id.unwrap_or(issue.type_id))?;
    let before = gate::missing(&issue, &needs)?;
    let reassigned = rewrite(&mut issue, patch, &mut changes)?;
    secrecy::still_seen(&issue)?;
    super::resolution::set(&mut issue, patch.resolution.as_ref(), &mut changes)?;
    super::catalogue::apply(&issue, patch, &mut changes)?;
    gate::demand(&issue, &needs, &before)?;
    if changes.is_empty() {
        return Ok(());
    }
    issue.updated_at = dates::now();
    issue.update()?;
    let fields = changes.fields();
    if fields.iter().any(|field| field == "security") {
        secrecy::pass_on(&issue, &loaded.project.key)?;
    }
    changes.save(issue.id.get())?;
    tell(&issue, &loaded.project.key, reassigned)?;
    signals::issue_changed(&issue, &loaded.project.key)?;
    rules::queue_edit(&issue, fields)?;
    loaded.issue = issue;
    Ok(())
}

pub fn update(id: i64, patch: &Patch) -> Result<Loaded> {
    if let Some(archived) = patch.archived {
        return archive::set(id, archived);
    }
    let mut loaded = load(id, Level::Member)?;
    apply(&mut loaded, patch)?;
    Ok(loaded)
}
