use std::collections::BTreeMap;

use acloud::db;
use acloud::prelude::*;

use super::compare::{Base, Bases, Doing, doing, together};
use super::{Local, Locals, PullInput, bases, forget, linked, locals, reached, remember};
use crate::access::{Held, Role, current};
use crate::entries::{self, Holds, MOST_TEXT, room_left};
use crate::history::{self, digest};
use crate::incoming::{self, Opened};
use crate::long;
use crate::tables::Project;
use crate::{anchors, marks, paths, people, room, taking};

pub type Choices = BTreeMap<String, Choice>;

#[data]
#[derive(Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Choice {
    Ours,
    Theirs,
    Both,
}

#[data]
#[derive(Default)]
pub struct Pulled {
    pub head: String,
    pub taken: usize,
    pub merged: usize,
    pub gone: usize,
    pub left_out: usize,
    pub conflicts: Vec<String>,
}

enum Step {
    New(usize),
    Instead(usize),
    Merged(usize, String),
    Same,
    Ours(usize),
    Beside(usize),
    Delete,
    Forget,
}

struct Plan {
    steps: Vec<(String, Step)>,
    marks: BTreeMap<String, String>,
    told: Pulled,
}

fn is_head(head: &str) -> bool {
    head.len() >= 40 && head.len() <= 64 && head.bytes().all(|one| one.is_ascii_hexdigit())
}

pub fn pull(held: &Held, input: &PullInput) -> Result<Pulled> {
    let choices = &input.choices;
    if choices.len() > entries::MOST_ENTRIES {
        return Err(Error::invalid("too many choices"));
    }
    let (mirror, host) = linked(held.project.id)?;
    db::save()?;
    let head = match input.head.as_deref().filter(|head| is_head(head)) {
        Some(head) => head.to_owned(),
        None => host.head(&mirror.branch)?,
    };
    if head == mirror.head {
        return Ok(Pulled {
            head,
            ..Pulled::default()
        });
    }
    let packed = host.files(&head)?;
    let used = packed.id.clone();
    let done = apply(held, &incoming::open(packed)?, &head, choices, input.anyway)?;
    acloud::blobs::release(&used)?;
    Ok(done)
}

fn is_blocked(path: &str, locals: &Locals) -> bool {
    let is_other = |local: &Local| !["text", "file"].contains(&local.item.kind.as_str());
    locals.get(path).is_some_and(is_other)
        || paths::folders(path).iter().any(|folder| {
            locals
                .get(folder)
                .is_some_and(|local| local.item.kind != "folder")
        })
}

fn text_of(zip: &Opened, at: usize) -> Result<Option<String>> {
    let mut room = i64::try_from(MOST_TEXT)?;
    if !zip.may_be_text(at) {
        return Ok(None);
    }
    match zip.holds(at, &mut room)? {
        Holds::Text(text) => Ok(Some(text)),
        Holds::File(blob) => acloud::blobs::release(&blob.id).map(|()| None),
        _ => Ok(None),
    }
}

fn both(
    project: Id,
    zip: &Opened,
    (at, mark): (usize, &str),
    local: &Local,
    base: Option<&Base>,
) -> Result<Option<Step>> {
    if local.item.kind == "file" {
        let blob = entries::blob_of(&local.item)?.ok_or_else(Error::not_found)?;
        return Ok((marks::of_blob(&blob)? == mark).then_some(Step::Same));
    }
    let Some(theirs) = text_of(zip, at)? else {
        return Ok(None);
    };
    let ours = local.item.body()?;
    if ours == theirs {
        return Ok(Some(Step::Same));
    }
    let Some(before) = base.and_then(|base| base.content) else {
        return Ok(None);
    };
    let before = history::body(project, before)?;
    let merged = together(&before, &ours, &theirs).filter(|text| text.len() <= MOST_TEXT);
    Ok(merged.map(|text| Step::Merged(at, text)))
}

fn planned(
    project: Id,
    zip: &Opened,
    locals: &Locals,
    bases: &Bases,
    choices: &Choices,
) -> Result<Plan> {
    let mut plan = Plan {
        steps: Vec::new(),
        marks: BTreeMap::new(),
        told: Pulled {
            left_out: zip.left_out,
            ..Pulled::default()
        },
    };
    for (at, path) in zip.paths() {
        plan.marks.insert(path.to_owned(), zip.mark(at)?);
    }
    for (at, path) in zip.paths() {
        let mark = plan.marks.get(path).map(String::as_str).unwrap_or_default();
        let (local, base) = (locals.get(path), bases.get(path));
        if is_blocked(path, locals) {
            plan.told.left_out += 1;
            continue;
        }
        let step = match (
            doing(local.map(|one| one.mark.as_str()), base, Some(mark)),
            local,
        ) {
            (Doing::Take, None) => Step::New(at),
            (Doing::Take, Some(_)) => Step::Instead(at),
            (Doing::Both, Some(local)) => match both(project, zip, (at, mark), local, base)? {
                Some(step) => step,
                None => match choices.get(path) {
                    Some(Choice::Ours) => Step::Ours(at),
                    Some(Choice::Theirs) => Step::Instead(at),
                    Some(Choice::Both) => Step::Beside(at),
                    None => {
                        plan.told.conflicts.push(path.to_owned());
                        continue;
                    }
                },
            },
            _ => continue,
        };
        plan.steps.push((path.to_owned(), step));
    }
    for (path, base) in bases {
        if plan.marks.contains_key(path) {
            continue;
        }
        let local = locals.get(path).map(|one| one.mark.as_str());
        let step = match doing(local, Some(base), None) {
            Doing::Delete => Step::Delete,
            _ => Step::Forget,
        };
        plan.steps.push((path.clone(), step));
    }
    Ok(plan)
}

struct Work<'a> {
    project: &'a Project,
    zip: &'a Opened,
    locals: Locals,
    marks: BTreeMap<String, String>,
    room: i64,
    fresh: Vec<(String, Holds)>,
    told: Pulled,
}

impl Work<'_> {
    fn base(&self, path: &str, holds: Option<&Holds>) -> Result<()> {
        let theirs = self.marks.get(path).cloned().unwrap_or_default();
        let (ours, content) = match holds {
            Some(Holds::Text(text)) => {
                (digest(text), Some(history::content(self.project.id, text)?))
            }
            Some(Holds::File(blob)) => (blob.id.clone(), None),
            _ => (String::new(), None),
        };
        let base = Base {
            theirs,
            ours,
            content,
        };
        remember(self.project.id, path, base)
    }

    fn write(&self, id: Id, text: &str) -> Result<()> {
        anchors::follow(id, &long::read(long::Place::Entry, id)?, text)?;
        long::write(id, text)
    }

    fn instead(&mut self, path: &str, holds: Holds) -> Result<()> {
        let local = self.locals.remove(path).ok_or_else(Error::not_found)?;
        match holds {
            Holds::Text(text) if local.item.kind == "text" => self.write(local.item.id, &text),
            holds => taking::instead(self.project, local.item, holds),
        }
    }

    fn kept(&self, path: &str, at: usize) -> Result<()> {
        let theirs = text_of(self.zip, at)?.map(Holds::Text);
        self.base(path, theirs.as_ref())
    }

    fn step(&mut self, path: String, step: Step) -> Result<()> {
        match step {
            Step::New(at) => {
                let holds = self.zip.holds(at, &mut self.room)?;
                self.base(&path, Some(&holds))?;
                self.fresh.push((path, holds));
                self.told.taken += 1;
            }
            Step::Instead(at) => {
                let holds = self.zip.holds(at, &mut self.room)?;
                self.base(&path, Some(&holds))?;
                self.instead(&path, holds)?;
                self.told.taken += 1;
            }
            Step::Merged(at, text) => {
                self.kept(&path, at)?;
                self.instead(&path, Holds::Text(text))?;
                self.told.merged += 1;
            }
            Step::Same => self.same(&path)?,
            Step::Ours(at) => self.kept(&path, at)?,
            Step::Beside(at) => {
                self.kept(&path, at)?;
                let holds = self.zip.holds(at, &mut self.room)?;
                let is_taken = |path: &str| {
                    self.locals.contains_key(path)
                        || self.marks.contains_key(path)
                        || self.fresh.iter().any(|(known, _)| known == path)
                };
                let beside = paths::free(&path, is_taken);
                self.fresh.push((beside, holds));
                self.told.taken += 1;
            }
            Step::Delete => {
                let local = self.locals.remove(&path).ok_or_else(Error::not_found)?;
                entries::take_out(&local.item)?;
                forget(self.project.id, &path)?;
                self.told.gone += 1;
            }
            Step::Forget => forget(self.project.id, &path)?,
        }
        Ok(())
    }

    fn same(&self, path: &str) -> Result<()> {
        let local = self.locals.get(path).ok_or_else(Error::not_found)?;
        let content = match local.item.kind.as_str() {
            "text" => Some(history::content(self.project.id, &local.item.body()?)?),
            _ => None,
        };
        let base = Base {
            theirs: self.marks.get(path).cloned().unwrap_or_default(),
            ours: local.mark.clone(),
            content,
        };
        remember(self.project.id, path, base)
    }
}

fn with_main(project: &Project) -> Result<()> {
    if entries::at(project.id, &project.main)?.is_some_and(|entry| entry.kind == "text") {
        return Ok(());
    }
    let mut texts = Vec::new();
    for item in entries::of(project.id)? {
        if item.kind == "text" {
            texts.push((item.path.clone(), Holds::Text(item.body()?)));
        }
    }
    let (main, program) = incoming::started(&texts);
    db::statement("UPDATE project SET main = $2, program = $3 WHERE id = $1")
        .bind(project.id)
        .bind(main)
        .bind(program)
        .execute()
        .map(drop)
}

pub fn apply(
    held: &Held,
    zip: &Opened,
    head: &str,
    choices: &Choices,
    anyway: bool,
) -> Result<Pulled> {
    room::settled(held, anyway)?;
    let project = current(held.project.id, Role::Edit)?.project;
    history::hold(project.id)?;
    let locals = locals(project.id)?;
    let plan = planned(project.id, zip, &locals, &bases(project.id)?, choices)?;
    let mut told = plan.told;
    head.clone_into(&mut told.head);
    if !told.conflicts.is_empty() {
        return Ok(told);
    }
    history::keep(&project, history::BEFORE)?;
    let mut work = Work {
        project: &project,
        zip,
        locals,
        marks: plan.marks,
        room: room_left(project.id)?,
        fresh: Vec::new(),
        told,
    };
    for (path, step) in plan.steps {
        work.step(path, step)?;
    }
    let Work { fresh, told, .. } = work;
    if told.taken + told.merged + told.gone > 0 {
        history::all_anew(&project, fresh)?;
        with_main(&project)?;
        people::wrote(project.id)?;
        room::start_again(project.id)?;
    }
    reached(project.id, head)?;
    Ok(told)
}
