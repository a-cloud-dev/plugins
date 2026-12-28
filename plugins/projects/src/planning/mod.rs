mod advice;
pub mod backlog;
pub mod board;
pub mod burndown;
pub mod calendar;
mod card;
pub mod gathered;
pub mod insight;
pub mod lean;
pub mod overview;
pub mod pace;
pub mod plan;
pub mod program;
pub mod release_hub;
pub mod releases;
pub mod reopen;
pub mod reports;
pub mod roadmap;
pub mod saved;
pub mod scenarios;
pub mod scope;
pub mod setup;
pub mod sprints;
pub mod standing;
pub mod timesheet;

use acloud::prelude::*;

pub fn ids(statement: acloud::db::Statement) -> Result<Vec<i64>> {
    Ok(statement
        .rows::<(i64,)>()?
        .into_iter()
        .map(|(id,)| id)
        .collect())
}
