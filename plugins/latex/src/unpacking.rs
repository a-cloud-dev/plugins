use std::collections::BTreeSet;

use acloud::prelude::*;

use crate::entries::{self, Item};
use crate::tables::Project;
use crate::{history, incoming, index, paths, projects};

#[data]
pub struct Waiting {
    pub order: usize,
    pub path: String,
}

fn waiting(project: Id, entry: &Item) -> Result<Vec<Waiting>> {
    let blob = entries::blob_of(entry)?.filter(|_| paths::ending(&entry.path) == "zip");
    let zip = incoming::open(blob.ok_or_else(Error::not_found)?)?;
    let folder = entry.path.rsplit_once('/').map_or("", |(folder, _)| folder);
    let known = entries::of(project)?.into_iter();
    let known: BTreeSet<String> = known.map(|one| one.path.to_lowercase()).collect();
    let all = zip.paths().map(|(at, path)| Waiting {
        order: zip.order(at),
        path: paths::inside(folder, path),
    });
    Ok(all
        .filter(|one| !known.contains(&one.path.to_lowercase()))
        .collect())
}

pub fn list(project: Id, entry: Id) -> Result<Vec<Waiting>> {
    waiting(project, &entries::get(project, entry)?)
}

pub fn finish(project: &Project, entry: Id, is_away: bool) -> Result<()> {
    let entry = entries::get(project.id, entry)?;
    if is_away && waiting(project.id, &entry)?.is_empty() {
        history::keep(project, history::BEFORE)?;
        entries::take_out(&entry)?;
    }
    projects::with_main(project)?;
    index::soon(project.id)?;
    acloud::live::changed(Subject::new("project", project.id))
}
