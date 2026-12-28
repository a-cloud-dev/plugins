use acloud::prelude::*;

use super::history::Changes;
use super::patch::{self, Patch};
use super::{own_values, resolution};
use crate::input::nullable;
use crate::project::statuses;
use crate::tables::Issue;

#[acloud::data]
#[derive(Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Given {
    pub patch: Option<Patch>,
    pub status_id: Option<i64>,
    #[serde(deserialize_with = "nullable")]
    pub sprint_id: Option<Option<i64>>,
    pub add_label: Option<String>,
    pub remove_label: Option<String>,
}

fn locked(id: Id) -> Result<Issue> {
    acloud::db::statement(r#"UPDATE "issue" SET "rank" = "rank" WHERE "id" = $1"#)
        .bind(id.get())
        .execute()?;
    Issue::get(id)
}

fn loses_a_result(issue: &Issue, back: Option<i64>) -> Result<bool> {
    let chosen = issue.resolution.is_some() && issue.resolution != resolution::usual(true);
    match back.filter(|_| chosen) {
        Some(status) => Ok(statuses::one(issue.project_id, status)?.category != "done"),
        None => Ok(false),
    }
}

impl Given {
    pub fn still_holds(&self, id: Id, back: Option<i64>) -> Result<bool> {
        let mut issue = locked(id)?;
        if loses_a_result(&issue, back)? {
            return Ok(false);
        }
        let has = |label: &String| issue.labels.0.contains(label);
        let stands = self
            .status_id
            .is_none_or(|status| status == issue.status_id)
            && self
                .sprint_id
                .is_none_or(|sprint| sprint == issue.sprint_id)
            && self.add_label.as_ref().is_none_or(has)
            && !self.remove_label.as_ref().is_some_and(has);
        let Some(patch) = self.patch.as_ref().filter(|_| stands) else {
            return Ok(stands);
        };
        if (patch.archived).is_some_and(|archived| archived != issue.archived_at.is_some()) {
            return Ok(false);
        }
        if let Some(values) = &patch.values
            && !own_values::hold(id.get(), values)?
        {
            return Ok(false);
        }
        let mut changes = Changes::default();
        patch::rewrite(&mut issue, patch, &mut changes)?;
        Ok(changes.is_empty())
    }
}
