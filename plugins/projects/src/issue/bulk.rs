use acloud::prelude::*;

use super::movement::{self, MoveTo};
use super::patch::{self, Patch};
use super::{archive, held, load, rows};
use crate::access::Level;
use crate::input::nullable;
use crate::tables::Issue;
use crate::{fail, signals};

const BULK_LIMIT: usize = 100;

#[acloud::data]
#[derive(Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Bulk {
    pub ids: Vec<i64>,
    pub patch: Option<Patch>,
    pub status_id: Option<i64>,
    #[serde(deserialize_with = "nullable")]
    pub sprint_id: Option<Option<i64>>,
    pub add_label: Option<String>,
    pub delete: bool,
}

#[acloud::data]
pub struct BulkResult {
    pub changed: i64,
    pub failed: i64,
}

pub fn delete(id: i64) -> Result<()> {
    let loaded = held(id, Level::Admin)?;
    signals::issue_removed(&loaded.issue)?;
    acloud::db::statement(r#"UPDATE "issue" SET "parent_id" = NULL WHERE "parent_id" = $1"#)
        .bind(id)
        .execute()?;
    super::attach::release_of_issue(id)?;
    Issue::delete(loaded.issue.id)
}

fn one(id: i64, bulk: &Bulk) -> Result<()> {
    if bulk.delete {
        return delete(id);
    }
    if let Some(archived) = bulk.patch.as_ref().and_then(|patch| patch.archived) {
        return archive::set(id, archived).map(drop);
    }
    let mut loaded = load(id, Level::Member)?;
    if let Some(wanted) = &bulk.patch {
        patch::apply(&mut loaded, wanted)?;
    }
    if let Some(label) = &bulk.add_label {
        let mut labels = loaded.issue.labels.0.clone();
        labels.push(label.clone());
        let wanted = Patch {
            labels: Some(labels),
            ..Patch::default()
        };
        patch::apply(&mut loaded, &wanted)?;
    }
    if bulk.status_id.is_some() || bulk.sprint_id.is_some() {
        let to = MoveTo {
            status_id: bulk.status_id,
            sprint_id: bulk.sprint_id,
            ..MoveTo::default()
        };
        movement::apply(&mut loaded, &to)?;
    }
    rows::one(id).map(drop)
}

pub fn run(bulk: &Bulk) -> Result<BulkResult> {
    if bulk.ids.len() > BULK_LIMIT {
        return Err(fail::invalid(
            "Change at most 100 issues at once.",
            "Bitte höchstens 100 Vorgänge auf einmal ändern.",
        ));
    }
    let mut result = BulkResult {
        changed: 0,
        failed: 0,
    };
    for &id in &bulk.ids {
        match one(id, bulk) {
            Ok(()) => result.changed += 1,
            Err(error) if error.kind().status() < 500 => result.failed += 1,
            Err(error) => return Err(error),
        }
    }
    Ok(result)
}
