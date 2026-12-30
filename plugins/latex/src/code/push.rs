use acloud::db;
use acloud::prelude::*;

use super::compare::{Base, Bases};
use super::repository::{Change, Sent};
use super::{
    Changed, Local, Locals, PushInput, bases, changed, forget, linked, locals, reached, remember,
};
use crate::access::Held;
use crate::entries;
use crate::history;
use crate::language::refuse;
use crate::{marks, room};

const MOST_FILES: usize = 20;
const MOST_AT_ONCE: u64 = 12 * 1024 * 1024;
const MOST_FILE: u64 = 20 * 1024 * 1024;
const MOST_MESSAGE: usize = 2000;

#[data]
#[derive(Default)]
pub struct Pushed {
    pub sent: usize,
    pub more: bool,
    pub is_behind: bool,
    pub too_large: Vec<String>,
}

struct Packed {
    change: Change,
    base: Option<Base>,
}

fn body(project: Id, local: &Local) -> Result<(Sent, Base)> {
    let ours = local.mark.clone();
    if local.item.kind == "file" {
        let blob = entries::blob_of(&local.item)?.ok_or_else(Error::not_found)?;
        let bytes = blob.bytes()?;
        let base = Base {
            theirs: marks::of(&bytes),
            ours,
            content: None,
        };
        return Ok((Sent::Bytes(bytes), base));
    }
    let text = local.item.body()?;
    let base = Base {
        theirs: marks::of(text.as_bytes()),
        ours,
        content: Some(history::content(project, &text)?),
    };
    Ok((Sent::Text(text), base))
}

fn packed(project: Id, locals: &Locals, bases: &Bases, told: &mut Pushed) -> Result<Vec<Packed>> {
    let mut found = Vec::new();
    let (mut size, mut files) = (0, 0);
    for Changed { path, .. } in changed(locals, bases) {
        let mut sent = Sent::Gone;
        let mut base = None;
        if let Some(local) = locals.get(&path) {
            let weight = u64::try_from(local.item.size)?;
            if weight > MOST_FILE {
                told.too_large.push(path);
                continue;
            }
            let is_file = local.item.kind == "file";
            let is_full = size > 0 && size + weight > MOST_AT_ONCE;
            if is_full || (is_file && files == MOST_FILES) {
                told.more = true;
                continue;
            }
            size += weight;
            files += usize::from(is_file);
            let (body, kept) = body(project, local)?;
            sent = body;
            base = Some(kept);
        }
        let before = bases.get(&path).map(|base| base.theirs.clone());
        let change = Change { path, before, sent };
        found.push(Packed { change, base });
    }
    Ok(found)
}

pub fn push(held: &Held, input: &PushInput) -> Result<Pushed> {
    let message: String = input.message.trim().chars().take(MOST_MESSAGE).collect();
    if message.is_empty() {
        return Err(refuse(
            "Say in a few words what has changed",
            "Sag in wenigen Worten, was sich geändert hat",
        ));
    }
    let project = held.project.id;
    let (mirror, host) = linked(project)?;
    room::settled(held, input.anyway)?;
    let mut told = Pushed::default();
    let packed = packed(project, &locals(project)?, &bases(project)?, &mut told)?;
    db::save()?;
    if packed.is_empty() {
        return Ok(told);
    }
    if host.head(&mirror.branch)? != mirror.head {
        told.is_behind = true;
        return Ok(told);
    }
    told.sent = packed.len();
    let (changes, bases): (Vec<Change>, Vec<Option<Base>>) =
        packed.into_iter().map(|one| (one.change, one.base)).unzip();
    let head = host.commit(&mirror.branch, &mirror.head, &message, &changes)?;
    for (change, base) in changes.iter().zip(bases) {
        match base {
            Some(base) => remember(project, &change.path, base)?,
            None => forget(project, &change.path)?,
        }
    }
    reached(project, &head)?;
    Ok(told)
}
