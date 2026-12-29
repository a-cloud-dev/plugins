use std::collections::BTreeMap;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::Value;

use super::{Loaded, affected, fields, history, own_values, resolution, watch};
use crate::access::{self, Level};
use crate::input::nullable;
use crate::project::{layout, workflow};
use crate::tables::{CustomField, Issue, IssueComponent, IssueVersion, NewIssue, Project};
use crate::tables::{NewIssueComponent, NewIssueVersion, Status};
use crate::{dates, fail, rank, rich, rules, secrecy, signals, teams};

#[acloud::data]
#[derive(Default, Clone)]
#[serde(rename_all = "camelCase", default)]
pub struct Draft {
    pub type_id: i64,
    pub summary: String,
    pub description: Option<Value>,
    pub priority: Option<i32>,
    #[serde(deserialize_with = "nullable")]
    pub assignee_id: Option<Option<String>>,
    pub parent_id: Option<i64>,
    pub sprint_id: Option<i64>,
    pub status_id: Option<i64>,
    pub labels: Vec<String>,
    pub start_date: Option<String>,
    pub due_date: Option<String>,
    pub points: Option<f64>,
    pub component_ids: Vec<i64>,
    pub version_ids: Vec<i64>,
    pub affected_ids: Vec<i64>,
    pub original_estimate: Option<i32>,
    pub values: BTreeMap<String, Option<Value>>,
    #[serde(deserialize_with = "nullable")]
    pub security_id: Option<Option<i64>>,
    pub team_id: Option<i64>,
}

pub fn start_status(project: i64, kind: Option<i64>, wanted: Option<i64>) -> Result<Status> {
    if let Some(id) = wanted {
        return crate::project::statuses::one(project, id);
    }
    let mut statuses = crate::project::config::statuses(project)?;
    if let Some(kind) = kind {
        let mut fitting = Vec::new();
        for status in &statuses {
            fitting.push(workflow::has_status(project, kind, status.id.get())?);
        }
        let mut fitting = fitting.into_iter();
        statuses.retain(|_| fitting.next().unwrap_or(true));
    }
    let first_todo = statuses.iter().position(|s| s.category == "todo");
    statuses
        .into_iter()
        .nth(first_todo.unwrap_or(0))
        .ok_or_else(|| {
            fail::invalid(
                "The project has no status.",
                "Das Projekt hat keinen Status.",
            )
        })
}

pub fn reserve_numbers(project: i64, count: i64) -> Result<i64> {
    let found: Option<(i64,)> = acloud::db::statement(
        r#"UPDATE "project" SET "issue_counter" = "issue_counter" + $2
           WHERE "id" = $1 RETURNING "issue_counter""#,
    )
    .bind(project)
    .bind(count)
    .one()?;
    found.map(|(n,)| n).ok_or_else(fail::not_found)
}

pub fn last_rank(project: i64) -> Result<Option<String>> {
    let found: Option<(Option<String>,)> =
        acloud::db::statement(r#"SELECT max("rank") FROM "issue" WHERE "project_id" = $1"#)
            .bind(project)
            .one()?;
    Ok(found.and_then(|(rank,)| rank))
}

fn prepare(project: &Project, draft: &Draft) -> Result<(NewIssue, Status)> {
    let id = project.id.get();
    let kind = fields::kind(id, draft.type_id)?;
    if let Some(parent) = draft.parent_id {
        fields::parent(id, parent, kind.level, None)?;
    }
    if let Some(sprint) = draft.sprint_id {
        fields::sprint(id, sprint)?;
    }
    let assignee = match draft.assignee_id.iter().flatten().next() {
        Some(person) => Some(fields::assignee(id, person)?),
        None => None,
    };
    let description_text = match &draft.description {
        Some(document) => rich::plain_text(document)?,
        None => String::new(),
    };
    let status = start_status(id, Some(draft.type_id), draft.status_id)?;
    Ok((
        assembled(id, draft, assignee, description_text, &status)?,
        status,
    ))
}

fn assembled(
    project: i64,
    draft: &Draft,
    assignee: Option<String>,
    description_text: String,
    status: &Status,
) -> Result<NewIssue> {
    let done = status.category == "done";
    let now = dates::now();
    let new = NewIssue {
        project_id: project,
        number: 0,
        type_id: draft.type_id,
        summary: fields::summary(&draft.summary)?,
        description: draft.description.clone().map(Json),
        description_text,
        status_id: status.id.get(),
        resolution: resolution::usual(done),
        priority: fields::priority(draft.priority.unwrap_or(3))?,
        assignee_id: assignee,
        reporter_id: Some(access::person()),
        start_date: fields::date(draft.start_date.as_deref())?,
        due_date: fields::date(draft.due_date.as_deref())?,
        points: draft.points.map(fields::points).transpose()?,
        original_estimate: draft.original_estimate.map(fields::minutes).transpose()?,
        remaining_estimate: None,
        parent_id: draft.parent_id,
        sprint_id: draft.sprint_id,
        rank: String::new(),
        labels: Json(fields::labels(&draft.labels)?),
        created_at: now,
        updated_at: now,
        resolved_at: done.then_some(now),
        flagged_at: None,
        archived_at: None,
        security_id: secrecy::at_birth(
            project,
            (draft.type_id, draft.parent_id),
            draft.security_id,
        )?,
        team_id: teams::known(draft.team_id)?,
        old_key: None,
    };
    Ok(new)
}

fn link_catalogue(issue: &Issue, draft: &Draft) -> Result<()> {
    for (id, _) in fields::components(issue.project_id, &draft.component_ids)? {
        IssueComponent::insert(NewIssueComponent {
            issue_id: issue.id.get(),
            component_id: id,
        })?;
    }
    for (id, _) in fields::versions(issue.project_id, &draft.version_ids)? {
        IssueVersion::insert(NewIssueVersion {
            issue_id: issue.id.get(),
            version_id: id,
        })?;
    }
    affected::set(issue, &draft.affected_ids, &mut history::Changes::default())?;
    own_values::set(issue, &draft.values, &mut history::Changes::default())
}

fn placed(project: &Project, draft: &Draft) -> Result<(Issue, Status)> {
    let (mut new, status) = prepare(project, draft)?;
    new.number = reserve_numbers(project.id.get(), 1)?;
    new.rank = rank::between(last_rank(project.id.get())?.as_deref(), None);
    let issue = Issue::insert(new)?;
    link_catalogue(&issue, draft)?;
    Ok((issue, status))
}

fn announce(project: &Project, issue: &Issue, status: &Status) -> Result<()> {
    history::activity(issue.id.get(), "created", None, None)?;
    history::entered(issue.id.get(), status)?;
    watch::add(issue.id.get(), &access::person())?;
    if let Some(assignee) = &issue.assignee_id {
        watch::add(issue.id.get(), assignee)?;
        signals::notify(
            signals::Kind::Assigned,
            issue,
            &project.key,
            std::slice::from_ref(assignee),
        )?;
    }
    signals::issue_changed(issue, &project.key)?;
    rules::queue(issue, "created")
}

pub fn insert(project: &Project, draft: &Draft) -> Result<Issue> {
    let (issue, status) = placed(project, draft)?;
    announce(project, &issue, &status)?;
    Ok(issue)
}

pub fn begun(project: &Project, draft: &Draft) -> Result<Draft> {
    let start = layout::start(draft.type_id)?;
    let keeper = fields::keeper(project.id.get(), &draft.component_ids)?;
    let person = match start.assignee.as_deref() {
        _ if keeper.is_some() => keeper,
        Some("lead") => project.lead_id.clone(),
        Some(_) => Some(access::person()),
        None => None,
    };
    let able = match person {
        Some(person) if draft.assignee_id.is_none() => {
            access::may(project.id.get(), &person, Level::Member)?.then_some(person)
        }
        _ => None,
    };
    let labels = match draft.labels.is_empty() {
        true => start.labels,
        false => draft.labels.clone(),
    };
    let mut values = draft.values.clone();
    for (field, value) in start.values {
        if CustomField::find(Id::from(field.parse::<i64>().unwrap_or(0)))?.is_some() {
            values.entry(field).or_insert(Some(value));
        }
    }
    Ok(Draft {
        values,
        priority: draft.priority.or(start.priority),
        assignee_id: draft.assignee_id.clone().or(able.map(Some)),
        labels,
        ..draft.clone()
    })
}

pub fn create(project: i64, draft: &Draft) -> Result<Loaded> {
    let (project, _) = access::project(project, Level::Member)?;
    let draft = &begun(&project, draft)?;
    let (issue, status) = placed(&project, draft)?;
    layout::complete(&issue)?;
    if draft.status_id.is_some() {
        workflow::enter(&issue)?;
    }
    announce(&project, &issue, &status)?;
    Ok(Loaded { issue, project })
}

pub fn plain(project: i64, draft: &Draft, status: &Status) -> Result<NewIssue> {
    let text = match &draft.description {
        Some(document) => rich::plain_text(document)?,
        None => String::new(),
    };
    assembled(
        project,
        draft,
        draft.assignee_id.clone().flatten(),
        text,
        status,
    )
}
