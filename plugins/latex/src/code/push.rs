use std::collections::{BTreeMap, BTreeSet};

use acloud::db;
use acloud::prelude::*;

use super::compare::{Base, Bases};
use super::hosts::Kind;
use super::repository::{Change, Sent};
use super::tree::{Fit, Tree};
use super::{
    Changed, Local, Locals, PushInput, bases, changed, forget, linked, locals, reached, remember,
    still,
};
use crate::access::Held;
use crate::entries;
use crate::language::refuse;
use crate::{contents, history, room};

const MOST_FILES: usize = 20;
const MOST_AT_ONCE: u64 = 5 * 1024 * 1024;
const MOST_FILE: u64 = 10 * 1024 * 1024;
const MOST_MARKED_FILE: u64 = 6 * 1024 * 1024;
const MOST_MESSAGE: usize = 2000;

#[data]
#[derive(Default)]
pub struct Pushed {
    pub sent: usize,
    pub more: bool,
    pub is_behind: bool,
    pub is_other: bool,
    pub is_busy: bool,
    pub too_large: Vec<String>,
    pub kept: Vec<String>,
}

struct Packed {
    change: Change,
    base: Option<Base>,
}

fn body(project: Id, local: &Local, contents: &Contents) -> Result<(Sent, Base)> {
    let mut base = Base {
        theirs: String::new(),
        ours: local.mark.clone(),
        content: None,
    };
    if local.item.kind == "file" {
        let blob = entries::blob_of(&local.item)?.ok_or_else(Error::not_found)?;
        return Ok((Sent::File(blob), base));
    }
    let known = contents.get(&local.item.id);
    let content = known.filter(|(_, digest)| *digest == local.mark);
    let content = content.map(|(content, _)| *content).ok_or_else(busy)?;
    base.content = Some(content);
    Ok((Sent::Text(history::body(project, content)?), base))
}

type Contents = BTreeMap<Id, (Id, String)>;

struct Sending<'a> {
    project: Id,
    contents: Contents,
    most: u64,
    locals: &'a Locals,
    bases: &'a Bases,
    tree: &'a Tree,
    told: Pushed,
    packed: Vec<Packed>,
    same: Vec<Packed>,
    size: u64,
    files: usize,
}

impl Sending<'_> {
    fn add(&mut self, path: String) -> Result<()> {
        let mut sent = Sent::Gone;
        let mut base = None;
        let mut taken = (0, 0);
        if let Some(local) = self.locals.get(&path) {
            let weight = u64::try_from(local.item.size)?;
            if weight > self.most {
                self.told.too_large.push(path);
                return Ok(());
            }
            let is_file = local.item.kind == "file";
            let is_full = self.size > 0 && self.size + weight > MOST_AT_ONCE;
            if is_full || (is_file && self.files == MOST_FILES) {
                self.told.more = true;
                return Ok(());
            }
            taken = (weight, usize::from(is_file));
            let (body, kept) = body(self.project, local, &self.contents)?;
            sent = body;
            base = Some(kept);
        }
        let before = self.bases.get(&path).map(|base| base.theirs.clone());
        let change = Change {
            path,
            before,
            sent,
            made: None,
        };
        match self.tree.fit(&change)? {
            Fit::Kept => self.told.kept.push(change.path),
            Fit::Same => self.same.push(Packed { change, base }),
            Fit::Send => {
                self.size += taken.0;
                self.files += taken.1;
                let change = self.tree.known(change);
                self.packed.push(Packed { change, base });
            }
        }
        Ok(())
    }
}

fn settle(project: Id, done: Vec<Packed>) -> Result<()> {
    for Packed { change, base } in done {
        match base {
            Some(base) => {
                let theirs = change.marked()?;
                remember(project, &change.path, Base { theirs, ..base })?;
            }
            None => forget(project, &change.path)?,
        }
    }
    Ok(())
}

fn other() -> Pushed {
    Pushed {
        is_other: true,
        ..Pushed::default()
    }
}

fn busy() -> Error {
    refuse(
        "Somebody is writing at this moment. Try again",
        "Gerade schreibt jemand. Versuch es noch einmal",
    )
}

fn message_of(typed: &str) -> Result<String> {
    let message: String = typed.trim().chars().take(MOST_MESSAGE).collect();
    if message.is_empty() {
        return Err(refuse(
            "Say in a few words what has changed",
            "Sag in wenigen Worten, was sich geändert hat",
        ));
    }
    Ok(message)
}

fn is_as_shown(shown: &[Changed], now: &[Changed], locals: &Locals) -> bool {
    shown.iter().all(
        |one| match now.iter().find(|known| known.path == one.path) {
            Some(known) => known == one,
            None => match locals.get(&one.path) {
                Some(local) => local.mark == one.mark,
                None => one.what == "gone",
            },
        },
    )
}

fn prepared(
    project: Id,
    kind: Kind,
    tree: &Tree,
    files: Vec<Changed>,
) -> Result<(Pushed, Vec<Packed>, Vec<Packed>)> {
    let (locals, bases) = (locals(project)?, bases(project)?);
    let now = changed(&locals, &bases);
    if !is_as_shown(&files, &now, &locals) {
        return Ok((other(), Vec::new(), Vec::new()));
    }
    let shown: BTreeSet<Changed> = files.into_iter().collect();
    let mut sending = Sending {
        project,
        contents: contents::of(project)?,
        most: match kind {
            Kind::Github => MOST_FILE,
            _ => MOST_MARKED_FILE,
        },
        locals: &locals,
        bases: &bases,
        tree,
        told: Pushed::default(),
        packed: Vec::new(),
        same: Vec::new(),
        size: 0,
        files: 0,
    };
    for one in now {
        if shown.contains(&one) {
            sending.add(one.path)?;
        }
    }
    Ok((sending.told, sending.packed, sending.same))
}

pub fn push(held: &Held, input: PushInput) -> Result<Pushed> {
    let message = message_of(&input.message)?;
    let project = held.project.id;
    let (mirror, host) = linked(project)?;
    if input.page != mirror.page || input.branch != mirror.branch {
        return Ok(other());
    }
    if room::is_busy(held, input.anyway)? {
        return Ok(Pushed {
            is_busy: true,
            ..Pushed::default()
        });
    }
    db::save()?;
    if host.head(&mirror.branch)? != mirror.head {
        return Ok(Pushed {
            is_behind: true,
            ..Pushed::default()
        });
    }
    let tree = host.tree(&mirror.head)?;
    let (mut told, packed, same) = prepared(project, host.kind, &tree, input.files)?;
    db::save()?;
    if told.is_other {
        return Ok(told);
    }
    if packed.is_empty() {
        still(&mirror)?;
        settle(project, same)?;
        return Ok(told);
    }
    told.sent = packed.len();
    let (mut changes, bases): (Vec<Change>, Vec<Option<Base>>) =
        packed.into_iter().map(|one| (one.change, one.base)).unzip();
    let head = host.commit(
        &mirror.branch,
        (&mirror.head, &tree),
        &message,
        &mut changes,
    )?;
    still(&mirror)?;
    let sent = changes.into_iter().zip(bases);
    let sent = sent.map(|(change, base)| Packed { change, base });
    settle(project, sent.chain(same).collect())?;
    reached(project, &head)?;
    Ok(told)
}
