use std::collections::BTreeMap;

use acloud::prelude::*;
use acloud::serde_json::Value;

use super::attach::{self, AttachmentView};
use super::comments::{self, CommentView};
use super::extras::{self, GoalName, RuleName};
use super::links::{self, LinkView};
use super::rows::{self, IssueRow};
use super::worklogs::{self, WorklogView};
use super::{Loaded, load, watch};
use crate::access::{self, Level};
use crate::code::{self, CodeView};
use crate::dates;
use crate::names::Names;
use crate::project::config::TransitionView;
use crate::project::workflow;
use crate::tables::{Activity, Issue, IssueValue, IssueView, NewIssueView};
use crate::web_links::{self, Place, WebLinkView};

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
    pub affected_ids: Vec<i64>,
    pub values: BTreeMap<String, Value>,
    pub links: Vec<LinkView>,
    pub web_links: Vec<WebLinkView>,
    pub code: Vec<CodeView>,
    pub has_source: bool,
    pub watchers: Vec<Who>,
    pub watching: bool,
    pub votes: i64,
    pub voted: bool,
    pub attachments: Vec<AttachmentView>,
    pub subtasks: Vec<IssueRow>,
    pub comments: Vec<CommentView>,
    pub activity: Vec<ActivityView>,
    pub transitions: Vec<TransitionView>,
    pub may_edit: bool,
    pub reporter_name: Option<String>,
    pub goals: Vec<GoalName>,
    pub sprint_name: Option<String>,
    pub rules: Vec<RuleName>,
}

pub fn values(issue: i64) -> Result<BTreeMap<String, Value>> {
    Ok(IssueValue::query()
        .filter(IssueValue::ISSUE_ID.eq(issue))
        .all()?
        .into_iter()
        .map(|v| (v.field_id.to_string(), v.value.0))
        .collect())
}

impl ActivityView {
    pub fn of(change: &Activity, names: &Names) -> Self {
        Self {
            id: change.id.get(),
            actor_name: names.get(&change.actor_id),
            actor_id: change.actor_id.clone(),
            at: change.at,
            field: change.field.clone(),
            old_value: change.old_value.clone(),
            new_value: change.new_value.clone(),
        }
    }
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
    let found = crate::secrecy::without_hidden_links(found)?;
    let names = Names::load(found.iter().map(|a| a.actor_id.clone()))?;
    Ok(found.iter().map(|a| ActivityView::of(a, &names)).collect())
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
    let mut open = Vec::new();
    for transition in workflow::next(issue)? {
        let gate = transition.gate.as_ref();
        if gate.is_none_or(|gate| gate.who == "member")
            || gate.map_or(Ok(true), |gate| gate.admits(issue))?
        {
            open.push(transition);
        }
    }
    Ok(open)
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
    let level = access::level(loaded.project.id.get())?.unwrap_or(Level::Viewer);
    let (worklogs, time_spent) = worklogs::list(id)?;
    let (watchers, watching, reporter_name) = people(issue)?;
    let extras = extras::of(id)?;
    Ok(Detail {
        issue: rows::one(id)?,
        description: issue.description.as_ref().map(|d| d.0.clone()),
        resolution: issue.resolution.clone(),
        original_estimate: issue.original_estimate,
        remaining_estimate: issue.remaining_estimate,
        time_spent,
        worklogs,
        component_ids: extras.components,
        version_ids: extras.versions,
        affected_ids: extras.affected,
        values: extras.values.into_iter().collect(),
        links: links::list(id)?,
        web_links: web_links::list(Place::Issue(id))?,
        code: code::list(id)?,
        has_source: code::sources::has_any(issue.project_id)?,
        watchers,
        watching,
        votes: extras.voters.len() as i64,
        voted: extras.voters.contains(&access::person()),
        attachments: attach::views(id)?,
        subtasks: subtasks(id)?,
        comments: comments::list(id, level)?,
        activity: activity(id)?,
        transitions: next_statuses(issue)?,
        may_edit: level >= Level::Member && issue.archived_at.is_none(),
        reporter_name,
        goals: extras.goals,
        sprint_name: extras.sprint,
        rules: extras.rules,
    })
}

pub fn show(id: i64) -> Result<Detail> {
    of(&load(id, Level::Viewer)?)
}

pub fn viewed(issue: i64) -> Result<()> {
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
