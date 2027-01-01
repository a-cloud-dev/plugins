use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;

use crate::contents::digests;
use crate::entries;
use crate::history;
use crate::tables::{Kept, Version};

#[data]
#[derive(PartialEq, Eq)]
pub struct Change {
    pub path: String,
    pub kind: String,
    pub what: String,
}

#[data]
pub struct Changes {
    pub before: Option<Id>,
    pub changes: Vec<Change>,
}

type Marks = BTreeMap<String, (String, String)>;

fn now(project: Id) -> Result<Marks> {
    let mut digests = digests(project)?;
    let entries = entries::of(project)?.into_iter();
    let held = entries.filter(|entry| entry.kind != "folder").map(|entry| {
        let mark = match entry.blob.as_ref().or(entry.linked.as_ref()) {
            Some(blob) => blob.clone(),
            None => digests.remove(&entry.id).unwrap_or_default(),
        };
        Ok((entry.path, (entry.kind, mark)))
    });
    held.collect()
}

fn then(project: Id, kept: Vec<Kept>) -> Result<Marks> {
    let known: Vec<(Id, String)> = statement("SELECT id, digest FROM content WHERE project = $1")
        .bind(project)
        .rows()?;
    let known: BTreeMap<Id, String> = known.into_iter().collect();
    let held = kept.into_iter().filter(|kept| kept.kind != "folder");
    let held = held.map(|kept| {
        let content = kept.content.and_then(|id| known.get(&id).cloned());
        let mark = content.or(kept.blob).or(kept.linked).unwrap_or_default();
        (kept.path, (kept.kind, mark))
    });
    Ok(held.collect())
}

fn between(before: &Marks, after: &Marks) -> Vec<Change> {
    let change = |path: &str, kind: &str, what: &str| Change {
        path: path.to_owned(),
        kind: kind.to_owned(),
        what: what.to_owned(),
    };
    let mut changes: Vec<Change> = after
        .iter()
        .filter_map(|(path, (kind, mark))| match before.get(path) {
            None => Some(change(path, kind, "added")),
            Some((_, old)) if old != mark => Some(change(path, kind, "changed")),
            Some(_) => None,
        })
        .collect();
    let gone = before.iter().filter(|(path, _)| !after.contains_key(*path));
    changes.extend(gone.map(|(path, (kind, _))| change(path, kind, "removed")));
    changes.sort_by(|one, other| one.path.cmp(&other.path));
    changes
}

pub fn of(project: Id, version: Id, is_own: bool) -> Result<Changes> {
    let version = history::get(project, version)?;
    if !is_own {
        let before = then(project, version.kept.0)?;
        return Ok(Changes {
            before: Some(version.id),
            changes: between(&before, &now(project)?),
        });
    }
    let last = Version::query()
        .filter(Version::PROJECT.eq(project))
        .filter(Version::NUMBER.lt(version.number))
        .order_by_desc(Version::NUMBER)
        .first()?;
    let id = last.as_ref().map(|last| last.id);
    let before = then(project, last.map(|last| last.kept.0).unwrap_or_default())?;
    Ok(Changes {
        before: id,
        changes: between(&before, &then(project, version.kept.0)?),
    })
}

pub fn blobs_in(project: Id, version: Id) -> Result<Vec<String>> {
    let kept = history::get(project, version)?.kept.0;
    let mut blobs: Vec<String> = kept.into_iter().filter_map(|one| one.blob).collect();
    blobs.sort();
    blobs.dedup();
    Ok(blobs)
}
