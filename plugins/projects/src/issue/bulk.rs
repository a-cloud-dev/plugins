use acloud::prelude::*;

use super::given::Given;
use super::movement::{self, MoveTo};
use super::patch::{self, Patch};
use super::relocate::{self, RelocateInput};
use super::{Loaded, archive, held, held_by, load, resolution, watch};
use crate::access::Level;
use crate::input::nullable;
use crate::project::rights::Right;
use crate::tables::Issue;
use crate::{fail, once, signals};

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
    pub remove_label: Option<String>,
    pub delete: bool,
    pub watch: Option<bool>,
    pub project: Option<String>,
    pub place: Option<Place>,
    pub before_id: Option<i64>,
    pub after_id: Option<i64>,
    pub given: Option<Given>,
}

#[acloud::data]
#[derive(Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Place {
    Top,
    Bottom,
}

impl Bulk {
    fn moves(&self) -> bool {
        self.status_id.is_some()
            || self.sprint_id.is_some()
            || self.before_id.is_some()
            || self.after_id.is_some()
    }
}

#[acloud::data]
pub struct BulkResult {
    pub changed: i64,
    pub failed: i64,
    pub stayed: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

pub fn delete(id: i64) -> Result<()> {
    erase(&held_by(id, Right::Remove)?.0)
}

pub fn erase(loaded: &Loaded) -> Result<()> {
    let id = loaded.issue.id.get();
    signals::issue_removed(&loaded.issue)?;
    acloud::db::statement(r#"UPDATE "issue" SET "parent_id" = NULL WHERE "parent_id" = $1"#)
        .bind(id)
        .execute()?;
    super::attach::release_of_issue(id)?;
    Issue::delete(loaded.issue.id)
}

const FIRST: &str = r#"SELECT "id" FROM "issue"
  WHERE "project_id" = $1 AND coalesce("sprint_id", 0) = $2 ORDER BY "rank", "id" LIMIT 1"#;
const LAST: &str = r#"SELECT "id" FROM "issue"
  WHERE "project_id" = $1 AND coalesce("sprint_id", 0) = $2 ORDER BY "rank" DESC, "id" DESC LIMIT 1"#;

fn put(loaded: &mut Loaded, place: Place) -> Result<()> {
    let text = match place {
        Place::Top => FIRST,
        Place::Bottom => LAST,
    };
    let found: Option<(i64,)> = acloud::db::statement(text)
        .bind(loaded.issue.project_id)
        .bind(loaded.issue.sprint_id.unwrap_or(0))
        .one()?;
    let Some((edge,)) = found.filter(|(edge,)| *edge != loaded.issue.id.get()) else {
        return Ok(());
    };
    let to = MoveTo {
        before_id: (place == Place::Top).then_some(edge),
        after_id: (place == Place::Bottom).then_some(edge),
        ..MoveTo::default()
    };
    movement::apply(loaded, &to)
}

fn relabel(loaded: &mut Loaded, bulk: &Bulk) -> Result<()> {
    if bulk.add_label.is_none() && bulk.remove_label.is_none() {
        return Ok(());
    }
    let mut labels = loaded.issue.labels.0.clone();
    labels.retain(|label| Some(label) != bulk.remove_label.as_ref());
    labels.extend(bulk.add_label.clone());
    let wanted = Patch {
        labels: Some(labels),
        ..Patch::default()
    };
    patch::apply(loaded, &wanted)
}

fn ended(loaded: &mut Loaded, bulk: &Bulk) -> Result<()> {
    let resolution = bulk
        .patch
        .as_ref()
        .and_then(|patch| patch.resolution.clone());
    if resolution.is_none() {
        return Ok(());
    }
    let wanted = Patch {
        resolution,
        ..Patch::default()
    };
    patch::apply(loaded, &wanted)
}

fn one(id: i64, bulk: &Bulk) -> Result<bool> {
    let Some(given) = &bulk.given else {
        return change(id, bulk).map(|()| true);
    };
    let issue = held(id, Level::Member)?.issue;
    if !given.still_holds(issue.id, bulk.status_id)? {
        return Ok(false);
    }
    let former = resolution::former(&issue)?;
    change(id, bulk)?;
    if bulk.status_id.is_some() {
        resolution::regain(id, former)?;
    }
    Ok(true)
}

fn change(id: i64, bulk: &Bulk) -> Result<()> {
    if bulk.delete {
        return delete(id);
    }
    if let Some(watching) = bulk.watch {
        return watch::set(id, None, watching);
    }
    if let Some(project) = bulk.project.clone() {
        return relocate::run(id, &RelocateInput { project }).map(drop);
    }
    if let Some(archived) = bulk.patch.as_ref().and_then(|patch| patch.archived) {
        return archive::set(id, archived).map(drop);
    }
    let mut loaded = load(id, Level::Member)?;
    if let Some(wanted) = &bulk.patch {
        let first = Patch {
            resolution: None,
            ..wanted.clone()
        };
        patch::apply(&mut loaded, &first)?;
    }
    relabel(&mut loaded, bulk)?;
    if bulk.moves() {
        let to = MoveTo {
            status_id: bulk.status_id,
            sprint_id: bulk.sprint_id,
            before_id: bulk.before_id,
            after_id: bulk.after_id,
            ..MoveTo::default()
        };
        movement::apply(&mut loaded, &to)?;
    }
    ended(&mut loaded, bulk)?;
    if let Some(place) = bulk.place {
        put(&mut loaded, place)?;
    }
    Ok(())
}

pub fn run(bulk: &Bulk) -> Result<BulkResult> {
    once::during(|| every(bulk))
}

fn every(bulk: &Bulk) -> Result<BulkResult> {
    if bulk.ids.len() > BULK_LIMIT {
        return Err(fail::invalid(
            "Change at most 100 issues at once.",
            "Bitte höchstens 100 Vorgänge auf einmal ändern.",
        ));
    }
    let mut result = BulkResult {
        changed: 0,
        failed: 0,
        stayed: 0,
        reason: None,
    };
    let mut ids = bulk.ids.clone();
    if bulk.place == Some(Place::Top) || bulk.after_id.is_some() {
        ids.reverse();
    }
    for id in ids {
        match acloud::db::attempt(|| one(id, bulk)) {
            Ok(true) => result.changed += 1,
            Ok(false) => result.stayed += 1,
            Err(error) if error.kind().status() < 500 => {
                once::forget();
                result.failed += 1;
                result
                    .reason
                    .get_or_insert_with(|| error.message().to_owned());
            }
            Err(error) => return Err(error),
        }
    }
    Ok(result)
}
