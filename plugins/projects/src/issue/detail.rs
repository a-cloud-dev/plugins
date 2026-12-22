use std::collections::BTreeMap;

use acloud::prelude::*;
use acloud::serde_json::Value;

use super::attach::{AttachmentView, visible_file};
use super::comments::{self, CommentView};
use super::links::{self, LinkView};
use super::rows::{self, IssueRow};
use super::worklogs::{self, WorklogView};
use super::{Loaded, catalogue, load, watch};
use crate::access::{self, Level};
use crate::dates;
use crate::names::Names;
use crate::project::config::{self, TransitionView};
use crate::tables::{Activity, Attachment, Issue, IssueValue, IssueView, NewIssueView};

const ACTIVITY_LIMIT: usize = 300;

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct Who {
    pub id: String,
    pub name: String,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct ActivityView {
    pub id: i64,
    pub actor_id: String,
    pub actor_name: Option<String>,
    pub at: i64,
    pub field: String,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct Detail {
    pub issue: IssueRow,
    pub description: Option<Value>,
    pub resolution: Option<String>,
    pub original_estimate: Option<i32>,
    pub remaining_estimate: Option<i32>,
    pub time_spent: i64,
    pub worklogs: Vec<WorklogView>,
    pub component_ids: Vec<i64>,
    pub version_ids: Vec<i64>,
    pub values: BTreeMap<String, Value>,
    pub links: Vec<LinkView>,
    pub watchers: Vec<Who>,
    pub watching: bool,
    pub attachments: Vec<AttachmentView>,
    pub subtasks: Vec<IssueRow>,
    pub comments: Vec<CommentView>,
    pub activity: Vec<ActivityView>,
    pub transitions: Vec<TransitionView>,
    pub may_edit: bool,
    pub reporter_name: Option<String>,
}

fn values(issue: i64) -> Result<BTreeMap<String, Value>> {
    Ok(IssueValue::query()
        .filter(IssueValue::ISSUE_ID.eq(issue))
        .all()?
        .into_iter()
        .map(|v| (v.field_id.to_string(), v.value.0))
        .collect())
}

fn activity(issue: i64) -> Result<Vec<ActivityView>> {
    let mut found = Activity::query()
        .filter(Activity::ISSUE_ID.eq(issue))
        .order_by_desc("id")
        .page(acloud::http::Page {
            offset: 0,
            limit: 200,
        })
        .all()?;
    found.truncate(ACTIVITY_LIMIT);
    let names = Names::load(found.iter().map(|a| a.actor_id.clone()))?;
    Ok(found
        .into_iter()
        .map(|a| ActivityView {
            id: a.id.get(),
            actor_name: names.get(&a.actor_id),
            actor_id: a.actor_id,
            at: a.at,
            field: a.field,
            old_value: a.old_value,
            new_value: a.new_value,
        })
        .collect())
}

fn attachments(issue: i64) -> Result<Vec<AttachmentView>> {
    let found = Attachment::query()
        .filter(Attachment::ISSUE_ID.eq(issue))
        .order_by("id")
        .all()?;
    let names = Names::load(found.iter().map(|a| a.added_by.clone()))?;
    let mut views = Vec::new();
    for attachment in found {
        let file = visible_file(&attachment.file_id)?;
        views.push(AttachmentView {
            id: attachment.id.get(),
            accessible: file.is_some(),
            size: file.as_ref().map(|f| f.size),
            name: file.map(|f| f.name),
            added_by: names.get(&attachment.added_by),
            file_id: attachment.file_id,
            created_at: attachment.created_at,
        });
    }
    Ok(views)
}

fn subtasks(issue: i64) -> Result<Vec<IssueRow>> {
    let ids: Vec<i64> = Issue::query()
        .filter(Issue::PARENT_ID.eq(issue))
        .order_by("rank")
        .all()?
        .into_iter()
        .map(|i| i.id.get())
        .collect();
    rows::load(&ids)
}

fn next_statuses(issue: &Issue) -> Result<Vec<TransitionView>> {
    let mut found: Vec<TransitionView> = config::transitions(issue.project_id)?
        .into_iter()
        .filter(|t| t.from_status_id.is_none_or(|s| s == issue.status_id))
        .filter(|t| t.to_status_id != issue.status_id)
        .collect();
    found.sort_by_key(|t| t.to_status_id);
    Ok(found)
}

fn people(issue: &Issue) -> Result<(Vec<Who>, bool, Option<String>)> {
    let ids = watch::of(issue.id.get())?;
    let names = Names::load(ids.iter().chain(&issue.reporter_id).cloned())?;
    let watching = ids.contains(&access::person());
    let watchers = ids
        .into_iter()
        .map(|id| Who {
            name: names.get(&id).unwrap_or_default(),
            id,
        })
        .collect();
    Ok((watchers, watching, names.of(issue.reporter_id.as_deref())))
}

pub fn of(loaded: &Loaded) -> Result<Detail> {
    let issue = &loaded.issue;
    let id = issue.id.get();
    let may_edit = access::level(loaded.project.id.get())? >= Some(Level::Member);
    let (worklogs, time_spent) = worklogs::list(id)?;
    let (watchers, watching, reporter_name) = people(issue)?;
    Ok(Detail {
        issue: rows::one(id)?,
        description: issue.description.as_ref().map(|d| d.0.clone()),
        resolution: issue.resolution.clone(),
        original_estimate: issue.original_estimate,
        remaining_estimate: issue.remaining_estimate,
        time_spent,
        worklogs,
        component_ids: catalogue::components_of(id)?,
        version_ids: catalogue::versions_of(id)?,
        values: values(id)?,
        links: links::list(id)?,
        watchers,
        watching,
        attachments: attachments(id)?,
        subtasks: subtasks(id)?,
        comments: comments::list(id)?,
        activity: activity(id)?,
        transitions: next_statuses(issue)?,
        may_edit,
        reporter_name,
    })
}

pub fn show(id: i64) -> Result<Detail> {
    of(&load(id, Level::Viewer)?)
}

pub fn viewed(issue: i64) -> Result<()> {
    load(issue, Level::Viewer)?;
    let person = access::person();
    let existing = IssueView::query()
        .filter(IssueView::USER_ID.eq(person.clone()))
        .filter(IssueView::ISSUE_ID.eq(issue))
        .first()?;
    match existing {
        Some(mut view) => {
            view.viewed_at = dates::now();
            view.update().map(drop)
        }
        None => IssueView::insert(NewIssueView {
            user_id: person,
            issue_id: issue,
            viewed_at: dates::now(),
        })
        .map(drop),
    }
}
