use std::collections::{BTreeMap, BTreeSet};

use acloud::db;
use acloud::prelude::*;

use super::compare::Base;
use super::plan::{Known, Step, text_of};
use super::tree::Tree;
use super::{Locals, PullInput, bases, forget, linked, locals, reached, remember, still};
use crate::access::{Held, Role, current};
use crate::entries::{self, Holds, room_left};
use crate::history::{self, digest};
use crate::incoming::{self, Opened};
use crate::long;
use crate::tables::{Mirror, Project};
use crate::{anchors, paths, people, room, taking};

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
    pub gone_there: Vec<String>,
}

pub struct News<'a> {
    pub zip: &'a Opened,
    pub tree: Option<Tree>,
    pub head: &'a str,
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
    let zip = incoming::open(packed)?;
    let there: BTreeSet<&str> = zip.paths().map(|(_, path)| path).collect();
    let is_less = bases(held.project.id)?
        .keys()
        .any(|path| !there.contains(path.as_str()));
    db::save()?;
    let news = News {
        zip: &zip,
        tree: is_less.then(|| host.tree(&head)).transpose()?,
        head: &head,
    };
    let done = apply(held, &mirror, &news, choices, input.anyway)?;
    acloud::blobs::release(&used)?;
    Ok(done)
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

    fn free(&mut self, path: &str) {
        let local = self.locals.get(path);
        let text = local.filter(|local| local.item.kind == "text");
        self.room += text.map_or(0, |local| local.item.size);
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
                self.free(&path);
                let holds = self.zip.holds(at, &mut self.room)?;
                self.base(&path, Some(&holds))?;
                self.instead(&path, holds)?;
                self.told.taken += 1;
            }
            Step::Merged(at, text) => {
                self.free(&path);
                self.room -= i64::try_from(text.len())?;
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
                self.free(&path);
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
    mirror: &Mirror,
    news: &News,
    choices: &Choices,
    anyway: bool,
) -> Result<Pulled> {
    room::settled(held, anyway)?;
    let project = current(held.project.id, Role::Edit)?.project;
    still(mirror)?;
    let locals = locals(project.id)?;
    let known = Known {
        project: project.id,
        news,
        locals: &locals,
        bases: &bases(project.id)?,
        choices,
    };
    let plan = known.plan()?;
    let mut told = plan.told;
    news.head.clone_into(&mut told.head);
    if !told.conflicts.is_empty() || !told.gone_there.is_empty() {
        return Ok(told);
    }
    history::keep(&project, history::BEFORE)?;
    let mut work = Work {
        project: &project,
        zip: news.zip,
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
    reached(project.id, news.head)?;
    Ok(told)
}
