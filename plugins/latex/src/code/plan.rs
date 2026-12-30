use std::collections::{BTreeMap, BTreeSet};

use acloud::prelude::*;

use super::compare::{Base, Bases, Doing, Merging, doing};
use super::pull::{Choice, Choices, News, Pulled};
use super::{Local, Locals};
use crate::entries::{self, Holds, MOST_TEXT};
use crate::incoming::Opened;
use crate::{history, marks, paths};

pub enum Step {
    New(usize),
    Instead(usize),
    Merged(usize, String),
    Same,
    Ours(usize),
    Beside(usize),
    Delete,
    Forget,
}

enum Found {
    Step(Step),
    Conflict,
    Nothing,
}

pub struct Plan {
    pub steps: Vec<(String, Step)>,
    pub marks: BTreeMap<String, String>,
    pub told: Pulled,
}

fn is_blocked(path: &str, locals: &Locals, gone: &BTreeSet<String>) -> bool {
    let is_other = |local: &Local| !["text", "file"].contains(&local.item.kind.as_str());
    locals.get(path).is_some_and(is_other)
        || paths::folders(path).iter().any(|folder| {
            locals
                .get(folder)
                .is_some_and(|local| local.item.kind != "folder" && !gone.contains(folder))
        })
}

pub fn text_of(zip: &Opened, at: usize) -> Result<Option<String>> {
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
    merging: &mut Merging,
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
    let merged = merging
        .together(&before, &ours, &theirs)
        .filter(|text| text.len() <= MOST_TEXT);
    Ok(merged.map(|text| Step::Merged(at, text)))
}

pub struct Known<'a> {
    pub project: Id,
    pub news: &'a News<'a>,
    pub locals: &'a Locals,
    pub bases: &'a Bases,
    pub choices: &'a Choices,
}

impl Known<'_> {
    fn asked(&self, at: usize, path: &str) -> Option<Step> {
        self.choices.get(path).map(|choice| match choice {
            Choice::Ours => Step::Ours(at),
            Choice::Theirs => Step::Instead(at),
            Choice::Both => Step::Beside(at),
        })
    }

    fn step(&self, at: usize, path: &str, mark: &str, merging: &mut Merging) -> Result<Found> {
        let (local, base) = (self.locals.get(path), self.bases.get(path));
        let what = doing(local.map(|one| one.mark.as_str()), base, Some(mark));
        Ok(match (what, local) {
            (Doing::Take, None) => Found::Step(Step::New(at)),
            (Doing::Take, Some(_)) => Found::Step(Step::Instead(at)),
            (Doing::Both, Some(local)) => {
                let made = both(
                    self.project,
                    self.news.zip,
                    (at, mark),
                    local,
                    base,
                    merging,
                )?;
                made.or_else(|| self.asked(at, path))
                    .map_or(Found::Conflict, Found::Step)
            }
            _ => Found::Nothing,
        })
    }

    fn missing(&self, path: &str, base: &Base) -> Found {
        if self.news.tree.as_ref().is_none_or(|tree| tree.has(path)) {
            return Found::Nothing;
        }
        let local = self.locals.get(path).map(|one| one.mark.as_str());
        match (doing(local, Some(base), None), self.choices.get(path)) {
            (Doing::Delete, _) | (Doing::Gone, Some(Choice::Theirs)) => Found::Step(Step::Delete),
            (Doing::Gone, None) => Found::Conflict,
            _ => Found::Step(Step::Forget),
        }
    }

    pub fn plan(&self) -> Result<Plan> {
        let zip = self.news.zip;
        let mut plan = Plan {
            steps: Vec::new(),
            marks: BTreeMap::new(),
            told: Pulled {
                left_out: zip.left_out,
                ..Pulled::default()
            },
        };
        let mut pointers = BTreeSet::new();
        for (at, path) in zip.paths() {
            let marked = zip.mark(at)?;
            plan.marks.insert(path.to_owned(), marked.mark);
            if marked.is_pointer {
                pointers.insert(path);
            }
        }
        for (path, base) in self.bases {
            if plan.marks.contains_key(path) {
                continue;
            }
            match self.missing(path, base) {
                Found::Step(step) => plan.steps.push((path.clone(), step)),
                Found::Conflict => plan.told.gone_there.push(path.clone()),
                Found::Nothing => {}
            }
        }
        let deleted = plan.steps.iter();
        let deleted = deleted.filter(|(_, step)| matches!(step, Step::Delete));
        let gone: BTreeSet<String> = deleted.map(|(path, _)| path.clone()).collect();
        let mut merging = Merging::start();
        for (at, path) in zip.paths() {
            if pointers.contains(path) || is_blocked(path, self.locals, &gone) {
                plan.told.left_out += 1;
                continue;
            }
            let mark = plan.marks.get(path).map(String::as_str).unwrap_or_default();
            match self.step(at, path, mark, &mut merging)? {
                Found::Step(step) => plan.steps.push((path.to_owned(), step)),
                Found::Conflict => plan.told.conflicts.push(path.to_owned()),
                Found::Nothing => {}
            }
        }
        Ok(plan)
    }
}
