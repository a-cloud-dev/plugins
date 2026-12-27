use std::io::{self, Write};

use acloud::Result;
use acloud::serde::Serialize;
use acloud::serde_json;

use crate::issue::more::More;
use crate::issue::rows::IssueRow;

#[derive(Serialize)]
#[serde(crate = "acloud::serde", rename_all = "camelCase")]
pub struct Card<'a> {
    id: i64,
    key: &'a str,
    project_id: i64,
    summary: &'a str,
    type_id: i64,
    status_id: i64,
    priority: i32,
    created_at: i64,
    updated_at: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    assignee_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    assignee_name: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    start_date: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    due_date: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    points: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parent_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sprint_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    security_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    team_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    team_name: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    more: Option<&'a More>,
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    labels: &'a [String],
    #[serde(skip_serializing_if = "is_off")]
    resolved: bool,
    #[serde(skip_serializing_if = "is_off")]
    flagged: bool,
    #[serde(skip_serializing_if = "is_off")]
    archived: bool,
}

fn is_off(flag: &bool) -> bool {
    !*flag
}

impl<'a> Card<'a> {
    pub fn of(issue: &'a IssueRow) -> Self {
        Self {
            id: issue.id,
            key: &issue.key,
            project_id: issue.project_id,
            summary: &issue.summary,
            type_id: issue.type_id,
            status_id: issue.status_id,
            priority: issue.priority,
            created_at: issue.created_at,
            updated_at: issue.updated_at,
            assignee_id: issue.assignee_id.as_deref(),
            assignee_name: issue.assignee_name.as_deref(),
            start_date: issue.start_date.as_deref(),
            due_date: issue.due_date.as_deref(),
            points: issue.points,
            parent_id: issue.parent_id,
            sprint_id: issue.sprint_id,
            security_id: issue.security_id,
            team_id: issue.team_id,
            team_name: issue.team_name.as_deref(),
            more: issue.more.as_ref(),
            labels: &issue.labels,
            resolved: issue.resolved,
            flagged: issue.flagged,
            archived: issue.archived,
        }
    }
}

struct Counted(usize);

impl Write for Counted {
    fn write(&mut self, some: &[u8]) -> io::Result<usize> {
        self.0 += some.len();
        Ok(some.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub fn size_of(value: &impl Serialize) -> Result<usize> {
    let mut counted = Counted(0);
    serde_json::to_writer(&mut counted, value)?;
    Ok(counted.0)
}
