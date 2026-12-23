pub mod backlog;
pub mod board;
pub mod gathered;
pub mod insight;
pub mod lean;
pub mod plan;
pub mod releases;
pub mod reports;
pub mod roadmap;
pub mod scope;
pub mod setup;
pub mod sprints;
pub mod timesheet;

use acloud::prelude::*;

pub fn ids(statement: acloud::db::Statement) -> Result<Vec<i64>> {
    Ok(statement
        .rows::<(i64,)>()?
        .into_iter()
        .map(|(id,)| id)
        .collect())
}
