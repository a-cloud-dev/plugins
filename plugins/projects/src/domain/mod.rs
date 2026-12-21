mod access;
mod activity;
mod automation;
mod board;
mod catalogue;
mod comments;
mod configure;
mod dashboards;
mod defaults;
mod filters;
mod issue_read;
#[cfg(test)]
mod issue_summary_test;
mod issue_write;
mod issues;
mod links;
pub mod model;
mod notices;
mod patch;
pub mod query;
pub mod rank;
mod releases;
mod reminders;
mod reports;
mod rich;
mod roster;
mod search;
mod sprints;
mod transfer;
mod worklogs;

use sqlx::PgPool;

use crate::files::Files;

pub use access::parse_key;
pub use automation::{NewRule, Rule};
pub use board::{Backlog, Board};
pub use configure::{ColumnInput, ConfigChange};
pub use dashboards::{Bucket, Gadget, GadgetData};
pub use filters::{Filter, FilterShare};
pub use issue_read::IssueSummary;
pub use issue_write::MoveTo;
pub use model::{IssuePatch, IssueRow, NewIssue, Role};
pub use notices::{Notice, Work};
pub use releases::Release;
pub use reports::{BurndownPoint, CreatedResolved, FlowPoint, Report, VelocityBar};
pub use roster::{NewProject, ProjectPatch};
pub use search::{IssueHit, Page, Search};
pub use sprints::SprintStart;
pub use transfer::{Imported, MAX_IMPORT_BYTES, RowFailure};
pub use worklogs::Worklog;

pub const MAX_PAGE: usize = 200;
pub const MAX_RICH_BYTES: usize = 200_000;
pub const MAX_RICH_DEPTH: usize = 16;

#[derive(Clone)]
pub struct Projects {
    pub(crate) db: PgPool,
    pub(crate) files: Files,
    pub(crate) iam: crate::iam::Iam,
}

impl Projects {
    pub(crate) const fn new(db: PgPool, files: Files, iam: crate::iam::Iam) -> Self {
        Self { db, files, iam }
    }
}
