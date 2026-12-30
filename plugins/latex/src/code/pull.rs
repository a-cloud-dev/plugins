use std::collections::BTreeMap;

use acloud::db;
use acloud::prelude::*;

use super::compare::Base;
use super::news::{Asked, News};
use super::plan::{Known, Step};
use super::{Locals, PullInput, bases, forget, linked, locals, reached, remember, still};
use crate::access::{Held, Role, current};
use crate::contents::{self, digest};
use crate::effort::Effort;
use crate::entries::{self, Holds, room_left};
use crate::history;
use crate::long;
use crate::tables::{Mirror, Project};
use crate::{anchors, paths, people, projects, room, taking};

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
    pub too_large: Vec<String>,
    pub more: bool,
    pub is_busy: bool,
    pub alone: bool,
}

fn is_head(head: &str) -> bool {
    head.len() >= 40 && head.len() <= 64 && head.bytes().all(|one| one.is_ascii_hexdigit())
}

pub fn pull(held: &Held, input: &PullInput) -> Result<Pulled> {
    let choices = &input.choices;
    if choices.len().max(input.skip.len()) > entries::MOST_ENTRIES {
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
    let bases = bases(held.project.id)?;
    db::save()?;
    let asked = Asked {
        head: &head,
        bases: &bases,
        is_alone: input.alone,
        skip: &input.skip,
    };
    let news = News::fetch(&host, &asked, Effort::part())?;
    let done = apply(held, &mirror, &news, choices, input.anyway)?;
    news.done()?;
    Ok(done)
}

struct Work<'a> {
    project: &'a Project,
    news: &'a News,
    locals: Locals,
    based: Vec<String>,
    room: i64,
    fresh: Vec<(String, Holds)>,
    told: Pulled,
}

impl Work<'_> {
    fn base(&self, path: &str, holds: Option<&Holds>) -> Result<()> {
        let theirs = self.theirs(path);
        let (ours, content) = match holds {
            Some(Holds::Text(text)) => (digest(text), Some(contents::add(self.project.id, text)?)),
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

    fn came(&mut self, path: &str, holds: &Holds) -> Result<()> {
        if matches!(holds, Holds::Text(_)) {
            self.based.push(path.to_owned());
            return Ok(());
        }
        self.base(path, Some(holds))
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
        let theirs = self.news.text(at)?.map(Holds::Text);
        self.base(path, theirs.as_ref())
    }

    fn step(&mut self, path: String, step: Step) -> Result<()> {
        match step {
            Step::New(at) => {
                let holds = self.news.holds(at, &mut self.room)?;
                self.came(&path, &holds)?;
                self.fresh.push((path, holds));
                self.told.taken += 1;
            }
            Step::Instead(at) => {
                self.free(&path);
                let holds = self.news.holds(at, &mut self.room)?;
                self.came(&path, &holds)?;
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
            Step::Same => self.same(path)?,
            Step::Ours(at) => self.kept(&path, at)?,
            Step::Beside(at) => {
                self.kept(&path, at)?;
                let holds = self.news.holds(at, &mut self.room)?;
                let is_taken = |path: &str| {
                    self.locals.contains_key(path)
                        || self.news.tree.has(path)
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

    fn same(&mut self, path: String) -> Result<()> {
        let local = self.locals.get(&path).ok_or_else(Error::not_found)?;
        if local.item.kind == "text" {
            self.based.push(path);
            return Ok(());
        }
        let base = Base {
            theirs: self.theirs(&path),
            ours: local.mark.clone(),
            content: None,
        };
        remember(self.project.id, &path, base)
    }

    fn theirs(&self, path: &str) -> String {
        self.news.tree.mark(path).unwrap_or_default().to_owned()
    }

    fn finish(self) -> Result<Pulled> {
        let project = self.project;
        if self.told.taken + self.told.merged + self.told.gone > 0 {
            history::all_anew(project, self.fresh)?;
            projects::with_main(project)?;
            people::wrote(project.id)?;
            room::start_again(project.id)?;
        }
        if self.based.is_empty() {
            return Ok(self.told);
        }
        let contents = contents::of(project.id)?;
        let texts = entries::of(project.id)?.into_iter();
        let mut texts: BTreeMap<String, Id> = texts.map(|one| (one.path, one.id)).collect();
        for path in self.based {
            let known = texts.remove(&path).and_then(|id| contents.get(&id));
            let (content, ours) = known.ok_or_else(Error::not_found)?;
            let base = Base {
                theirs: self.news.tree.mark(&path).unwrap_or_default().to_owned(),
                ours: ours.clone(),
                content: Some(*content),
            };
            remember(project.id, &path, base)?;
        }
        Ok(self.told)
    }
}

pub fn apply(
    held: &Held,
    mirror: &Mirror,
    news: &News,
    choices: &Choices,
    anyway: bool,
) -> Result<Pulled> {
    if room::is_busy(held, anyway)? {
        return Ok(Pulled {
            is_busy: true,
            ..Pulled::default()
        });
    }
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
    news.too_large.clone_into(&mut told.too_large);
    told.alone = news.is_alone();
    told.more = news.waiting() > 0 && !plan.steps.is_empty();
    if !told.more {
        told.left_out += news.waiting();
    }
    if !told.conflicts.is_empty() || !told.gone_there.is_empty() {
        return Ok(told);
    }
    history::keep(&project, history::BEFORE)?;
    let mut work = Work {
        project: &project,
        news,
        locals,
        based: Vec::new(),
        room: room_left(project.id)?,
        fresh: Vec::new(),
        told,
    };
    for (path, step) in plan.steps {
        work.step(path, step)?;
    }
    let told = work.finish()?;
    if !told.more {
        reached(project.id, &news.head)?;
    }
    Ok(told)
}
