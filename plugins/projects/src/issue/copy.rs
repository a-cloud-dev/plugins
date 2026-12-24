use acloud::prelude::*;

use super::create::{self, Draft};
use super::{Loaded, affected, attach, catalogue, comments, detail, load, patch};
use crate::access::Level;
use crate::project::config;
use crate::tables::{Issue, IssueLink, NewIssueLink, Project};
use crate::{access, fail};

const MOST_SUBTASKS: usize = 50;

#[acloud::data]
#[derive(Default, Clone)]
#[serde(rename_all = "camelCase", default)]
pub struct CopyInput {
    pub summary: String,
    pub subtasks: bool,
    pub links: bool,
    pub sprint: bool,
    pub files: bool,
    pub comments: bool,
}

struct Wanted<'a> {
    summary: String,
    parent: Option<i64>,
    sprint: Option<i64>,
    from: &'a Issue,
}

fn assignee(issue: &Issue) -> Result<Option<String>> {
    let Some(person) = &issue.assignee_id else {
        return Ok(None);
    };
    let may = access::may(issue.project_id, person, Level::Member)?;
    Ok(may.then(|| person.clone()))
}

fn one(project: &Project, wanted: Wanted<'_>) -> Result<Issue> {
    let from = wanted.from;
    let id = from.id.get();
    let draft = Draft {
        type_id: from.type_id,
        summary: wanted.summary,
        description: from.description.as_ref().map(|d| d.0.clone()),
        priority: Some(from.priority),
        assignee_id: Some(assignee(from)?),
        parent_id: wanted.parent,
        sprint_id: wanted.sprint,
        status_id: None,
        labels: from.labels.0.clone(),
        due_date: from.due_date.clone(),
        points: from.points,
        security_id: Some(from.security_id),
        team_id: from.team_id,
        component_ids: catalogue::components_of(id)?,
        version_ids: catalogue::versions_of(id)?,
        affected_ids: affected::of(id)?,
        ..Draft::default()
    };
    let issue = create::insert(project, &draft)?;
    let mut copied = Loaded {
        issue,
        project: Project::get(project.id)?,
    };
    let values = detail::values(id)?;
    let rest = patch::Patch {
        start_date: from.start_date.clone().map(Some),
        original_estimate: from.original_estimate.map(Some),
        values: (!values.is_empty())
            .then(|| values.into_iter().map(|(k, v)| (k, Some(v))).collect()),
        ..patch::Patch::default()
    };
    patch::apply(&mut copied, &rest)?;
    Ok(copied.issue)
}

fn links(from: i64, to: i64) -> Result<()> {
    let held = IssueLink::query()
        .filter(IssueLink::FROM_ID.eq(from))
        .all()?;
    for link in held.into_iter().filter(|link| link.kind != "clones") {
        IssueLink::insert(NewIssueLink {
            from_id: to,
            to_id: link.to_id,
            kind: link.kind,
        })?;
    }
    Ok(())
}

fn still_open(project: i64, sprint: Option<i64>) -> Result<Option<i64>> {
    let open = config::open_sprints(project)?;
    Ok(sprint.filter(|id| open.iter().any(|sprint| sprint.id == *id)))
}

pub fn run(id: i64, input: &CopyInput) -> Result<Loaded> {
    let copy = made(&load(id, Level::Member)?, input)?;
    load(copy, Level::Viewer)
}

pub fn made(from: &Loaded, input: &CopyInput) -> Result<i64> {
    let id = from.issue.id.get();
    let project = &from.project;
    let sprint = match input.sprint {
        true => still_open(project.id.get(), from.issue.sprint_id)?,
        false => None,
    };
    let made = one(
        project,
        Wanted {
            summary: input.summary.clone(),
            parent: from.issue.parent_id,
            sprint,
            from: &from.issue,
        },
    )?;
    let copy = made.id.get();
    if input.files {
        attach::copy(id, copy)?;
    }
    if input.comments {
        comments::copy(id, copy)?;
    }
    if input.links {
        links(id, copy)?;
        crate::web_links::copy(id, copy)?;
    }
    IssueLink::insert(NewIssueLink {
        from_id: copy,
        to_id: id,
        kind: "clones".to_owned(),
    })?;
    if input.subtasks {
        let children = Issue::query()
            .filter(Issue::PARENT_ID.eq(id))
            .order_by("rank")
            .all()?;
        if children.len() > MOST_SUBTASKS {
            return Err(fail::invalid(
                "Copy at most 50 subtasks at once.",
                "Es lassen sich höchstens 50 Unteraufgaben auf einmal kopieren.",
            ));
        }
        for child in &children {
            let wanted = Wanted {
                summary: child.summary.clone(),
                parent: Some(copy),
                sprint: None,
                from: child,
            };
            one(project, wanted)?;
        }
    }
    Ok(copy)
}
