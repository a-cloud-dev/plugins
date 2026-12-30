use acloud::ErrorKind;
use acloud::db::statement;
use acloud::files::{self, Node};
use acloud::pages::{Answer, Presentation};
use acloud::prelude::*;

use crate::entries::{self, Holds, Item, Shown};
use crate::language::refuse;
use crate::tables::Project;
use crate::{drive, history, paths, taking};

pub const KIND: &str = "linked";
const MOST: usize = 100;
const PICTURES: [&str; 5] = ["png", "jpg", "jpeg", "pdf", "eps"];

fn found(file: &str) -> Result<Option<files::Entry>> {
    match files::get(file) {
        Ok(entry) if !entry.is_folder() => Ok(Some(entry)),
        Ok(_) => Ok(None),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn visible(asked: Result<Option<files::Entry>>) -> Option<files::Entry> {
    asked.unwrap_or_default()
}

pub fn is_for(name: &str) -> bool {
    let ending = paths::ending(name).to_lowercase();
    ending == "bib" || PICTURES.contains(&ending.as_str())
}

pub fn link(project: &Project, folder: &str, file: &str) -> Result<bool> {
    let Some(entry) = found(file)?.filter(|entry| is_for(&entry.name)) else {
        return Ok(false);
    };
    entries::fits(entry.size)?;
    let path = paths::clean(&paths::inside(folder, &entry.name))?;
    let held = entries::of(project.id)?;
    let count = held.iter().filter(|item| item.kind == KIND).count();
    let holds = Holds::Link {
        file: file.to_owned(),
        media_type: entry.media_type,
    };
    match held.into_iter().find(|item| item.path == path) {
        Some(before) if before.kind == "text" => return Ok(false),
        Some(before) if before.linked.as_deref() == Some(file) => return Ok(true),
        Some(before) => {
            history::keep(project, history::BEFORE)?;
            taking::instead(project, before, holds)?;
        }
        None if count >= MOST => {
            return Err(refuse(
                "A project can link 100 files. Take this one as a copy",
                "Ein Projekt kann 100 Dateien verknüpfen. Nimm diese als Kopie",
            ));
        }
        None => {
            entries::add(project, &path, holds)?;
        }
    }
    Ok(true)
}

pub fn own(project: &Project, id: Id) -> Result<()> {
    let item = entries::get(project.id, id)?;
    let file = item.linked.clone().ok_or_else(Error::not_found)?;
    let mut room = entries::room_left(project.id)?;
    let holds = entries::holding(&item.path, drive::copied(&file)?, &mut room)?;
    history::keep(project, history::BEFORE)?;
    taking::instead(project, item, holds)
}

pub fn show(shown: &mut [Shown], mut answer: impl FnMut(&str, &str)) -> Result<()> {
    for one in shown.iter_mut().filter(|one| one.kind == KIND) {
        let Some(file) = one.linked.take() else {
            continue;
        };
        if let Some(entry) = visible(found(&file)) {
            let key = format!("{file}-{}", entry.version);
            answer(&key, &file);
            one.size = i64::try_from(entry.size)?;
            one.called = Some(entry.name);
            one.blob = Some(key);
            one.linked = Some(file);
        }
    }
    Ok(())
}

pub fn with(answer: Answer, links: &[(String, String)]) -> Answer {
    links.iter().fold(answer, |answer, (key, file)| {
        answer.drive_file(key, file, Presentation::Inline)
    })
}

pub fn changed(node: &Node) -> Result<()> {
    let projects: Vec<(Id,)> = match node {
        Node::File(id) => statement("SELECT DISTINCT project FROM entry WHERE linked = $1")
            .bind(id.clone())
            .rows()?,
        Node::Folder(_) => {
            statement("SELECT DISTINCT project FROM entry WHERE linked IS NOT NULL").rows()?
        }
    };
    for (project,) in projects {
        acloud::live::changed(Subject::new("project", project))?;
    }
    Ok(())
}

pub fn copy_of(item: &Item) -> Option<Holds> {
    item.linked.clone().map(|file| Holds::Link {
        file,
        media_type: item.media_type.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_one_cannot_ask_for_is_hidden_and_never_locks_the_project() {
        for error in [Error::denied(), Error::not_found()] {
            assert!(visible(Err(error)).is_none());
        }
    }
}
