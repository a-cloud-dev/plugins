use std::collections::HashMap;

use acloud::prelude::*;

use crate::issue::rows::IssueRow;
use crate::tables::{IssueType, Status};

pub struct Lookup {
    statuses: HashMap<i64, String>,
    kinds: HashMap<i64, String>,
}

impl Lookup {
    pub fn of(rows: &[IssueRow]) -> Result<Self> {
        let mut projects: Vec<i64> = rows.iter().map(|r| r.project_id).collect();
        projects.sort_unstable();
        projects.dedup();
        let statuses = Status::query()
            .filter(Status::PROJECT_ID.is_in(projects.clone()))
            .all()?;
        let kinds = IssueType::query()
            .filter(IssueType::PROJECT_ID.is_in(projects))
            .all()?;
        Ok(Self {
            statuses: statuses.into_iter().map(|s| (s.id.get(), s.name)).collect(),
            kinds: kinds.into_iter().map(|t| (t.id.get(), t.name)).collect(),
        })
    }

    pub fn status(&self, id: i64) -> String {
        self.statuses.get(&id).cloned().unwrap_or_default()
    }

    pub fn kind(&self, id: i64) -> String {
        self.kinds.get(&id).cloned().unwrap_or_default()
    }
}
