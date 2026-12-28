use std::collections::HashMap;
use std::sync::Arc;

use deckcraft_engine::cmd::file::open_checked;
use deckcraft_engine::model::table::Table;
use deckcraft_engine::model::{Presentation, ShapeId, ShapeKind, Slide, TextBody, walk};
use deckcraft_engine::{DocState, Selection, Session, Target, TextSel};
use office_bridge::together::{Held, Shared, asked};
use office_bridge::{Lock, fits};
use serde_json::{Value, json};

use crate::Editor;
use crate::remark::Kept;
use crate::together::{Deck, aligned, cell_place, follow};
use crate::tones::recognised;
use crate::typing::Typed;

type Doc = Arc<Presentation>;

struct Alone<'a> {
    session: &'a mut Session,
    typed: &'a mut Option<Typed>,
    remark: &'a mut Option<Kept>,
    trimmed: u64,
}

fn renamed(was: &Presentation, from: &Presentation) -> HashMap<ShapeId, ShapeId> {
    let ids = |slide: &Arc<Slide>| {
        let mut out = Vec::new();
        walk(&slide.shapes, &mut |shape, _| out.push(shape.id));
        out
    };
    let slides = was.slides.iter().zip(&from.slides);
    let apart = slides.filter(|(a, b)| !Arc::ptr_eq(a, b));
    let pairs = apart.flat_map(|(a, b)| ids(a).into_iter().zip(ids(b)));
    pairs.filter(|(a, b)| a != b).collect()
}

fn body<'a>(slide: &'a Slide, text: &TextSel) -> Option<&'a TextBody> {
    if text.notes {
        return Some(&slide.notes);
    }
    let shape = slide.shape(text.shape)?;
    match (&shape.kind, text.cell) {
        (ShapeKind::Table(table), Some((row, column))) => {
            let cell = table.rows.get(row)?.cells.get(column)?;
            Some(&cell.text)
        }
        _ => shape.text.as_ref(),
    }
}

fn table_of(slide: &Slide, id: ShapeId) -> Option<&Table> {
    match &slide.shape(id)?.kind {
        ShapeKind::Table(table) => Some(table),
        _ => None,
    }
}

fn even(tables: [Option<&Table>; 4]) -> bool {
    let size = |table: Option<&Table>| table.map(|table| (table.rows.len(), table.cols.len()));
    let first = size(tables[0]);
    tables.into_iter().all(|table| size(table) == first)
}

fn followed(sides: [Option<&Slide>; 3], new: &Slide, text: &TextSel) -> Option<TextSel> {
    let tables = [sides[0], sides[1], sides[2], Some(new)];
    let tables = tables.map(|slide| table_of(slide?, text.shape));
    let mut to = text.clone();
    if let (Some(cell), Some(old), Some(new)) = (text.cell, tables[2], tables[3]) {
        to.cell = cell_place(old, new, cell);
    }
    let [base, theirs, mine] = sides.map(|side| body(side?, text));
    let (mine, after) = (mine?, body(new, &to)?);
    let known = base
        .zip(theirs)
        .filter(|_| text.cell.is_none() || even(tables));
    let (base, theirs) = known.unwrap_or((mine, after));
    let [anchor, caret] = follow([base, theirs, mine], [text.anchor, text.caret]);
    Some(TextSel {
        anchor,
        caret,
        ..to
    })
}

type Cells = (ShapeId, (usize, usize), (usize, usize));

fn reached(old: &Slide, new: &Slide, (id, from, to): Cells) -> Option<Cells> {
    let (old, new) = (table_of(old, id)?, table_of(new, id)?);
    Some((id, cell_place(old, new, from)?, cell_place(old, new, to)?))
}

fn target(was: &Presentation, now: &Presentation, target: Target) -> Target {
    let place = |master: usize| {
        let id = was.masters.get(master)?.id;
        now.masters.iter().position(|one| one.id == id)
    };
    match target {
        Target::Master { master } => {
            place(master).map_or(Target::Slides, |master| Target::Master { master })
        }
        Target::Layout { master, layout } => {
            let id = was
                .masters
                .get(master)
                .and_then(|one| one.layouts.get(layout));
            let found = place(master).zip(id).and_then(|(master, old)| {
                let layouts = &now.masters[master].layouts;
                let layout = layouts.iter().position(|one| one.id == old.id)?;
                Some(Target::Layout { master, layout })
            });
            found.unwrap_or(Target::Slides)
        }
        other => other,
    }
}

fn carried(sides: [&Doc; 3], now: &Presentation, selection: &mut Selection) {
    let from = sides[2];
    selection.target = target(from, now, selection.target);
    let last = now.slides.len().saturating_sub(1);
    let old = from.slides.get(selection.slide);
    let place = old.and_then(|slide| now.slide_index(slide.id));
    selection.slides.retain(|id| now.slide(*id).is_some());
    selection.range_anchor = None;
    let Some((old, at)) = old.zip(place) else {
        selection.slide = selection.slide.min(last);
        selection.shapes.clear();
        selection.text = None;
        selection.cells = None;
        let here = now.slides.get(selection.slide).map(|slide| slide.id);
        selection.slides = here.into_iter().collect();
        return;
    };
    selection.slide = at;
    if selection.target != Target::Slides {
        return;
    }
    let new = &now.slides[at];
    selection.shapes.retain(|id| new.shape(*id).is_some());
    let cells = selection.cells.take();
    selection.cells = cells.and_then(|cells| reached(old, new, cells));
    let sides = sides.map(|side| side.slide(old.id));
    let text = selection.text.take();
    selection.text = text.and_then(|text| followed(sides, new, &text));
}

impl Held<Deck> for Alone<'_> {
    fn document(&self) -> Doc {
        self.session
            .active()
            .map(|state| state.doc.clone())
            .unwrap_or_default()
    }

    fn put(&mut self, document: Doc, sides: [&Doc; 3]) {
        let from = sides[2];
        let Some(state) = self.session.active_mut() else {
            return;
        };
        let typing = self
            .typed
            .as_ref()
            .is_some_and(|typed| typed.goes_on(state));
        let names = renamed(&state.doc, from);
        let name = |id: &mut ShapeId| *id = names.get(id).copied().unwrap_or(*id);
        let rename = |selection: &mut Selection| {
            selection.shapes.iter_mut().for_each(name);
            selection
                .text
                .iter_mut()
                .for_each(|text| name(&mut text.shape));
            selection
                .cells
                .iter_mut()
                .for_each(|cells| name(&mut cells.0));
        };
        *self.remark = self.remark.map(|kept| kept.renamed(&state.doc, from, name));
        rename(&mut state.selection);
        carried(sides, &document, &mut state.selection);
        let along = |before: &Doc| Deck::merge(from, &document, before).ok();
        if let Some(moving) = &mut state.interaction {
            rename(&mut moving.selection);
            carried(sides, &document, &mut moving.selection);
            moving.doc = along(&moving.doc).unwrap_or_else(|| document.clone());
        }
        if let Some(draft) = &mut state.composition {
            let text = state.selection.text.as_ref();
            draft.start = text.map_or(draft.start, |text| {
                (text.caret.0, text.caret.1.saturating_sub(draft.len))
            });
            rename(&mut draft.before_selection);
            carried(sides, &document, &mut draft.before_selection);
            draft.before = along(&draft.before).unwrap_or_else(|| document.clone());
        }
        state.doc = document;
        state.last_duplicate = None;
        state.autocorrected = None;
        state.auto_list = None;
        state.notes_run = None;
        state.revision += 1;
        if typing {
            *self.typed = Some(Typed::now(state));
        }
    }

    fn steps(&self) -> u64 {
        let steps = |state: &DocState| state.history.undo.len() as u64;
        self.trimmed + self.session.active().map_or(0, steps)
    }

    fn undo(&mut self) -> bool {
        self.stepped("edit.undo", |state| state.history.undo.len())
    }

    fn redo(&mut self) -> bool {
        self.stepped("edit.redo", |state| state.history.redo.len())
    }

    fn typing_since(&self) -> Option<Doc> {
        let state = self.session.active()?;
        self.typed.as_ref().filter(|typed| typed.goes_on(state))?;
        state.history.undo.last().map(|entry| entry.doc.clone())
    }

    fn rest(&mut self) {
        *self.typed = None;
    }
}

impl Alone<'_> {
    fn stepped(&mut self, id: &str, left: fn(&DocState) -> usize) -> bool {
        self.session.active().map_or(0, left) > 0 && self.session.execute(id, &json!({})).is_ok()
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Written {
    steps: usize,
    last: usize,
}

impl Editor {
    pub(crate) fn written(&self) -> Written {
        let undo = self.state().map(|state| &state.history.undo);
        let last = undo.and_then(|undo| undo.last());
        Written {
            steps: undo.map_or(0, Vec::len),
            last: last.map_or(0, |entry| Arc::as_ptr(&entry.doc) as usize),
        }
    }

    pub(crate) fn wrote(&mut self, before: Written) {
        let after = self.written();
        if before == after {
            return;
        }
        self.trimmed += (before.steps + 1).saturating_sub(after.steps) as u64;
        if let Some(room) = &mut self.room {
            room.wrote();
        }
    }

    pub(crate) fn shared(&mut self, id: &str, params: &Value) -> Option<Result<Value, String>> {
        let trimmed = self.trimmed;
        let mut alone = Alone {
            session: &mut self.session,
            typed: &mut self.typed,
            remark: &mut self.remark,
            trimmed,
        };
        let done = asked(&mut self.room, &mut alone, id, params)?;
        Some(done.map(|value| json!({ "value": value, "requests": [] })))
    }

    pub fn agreed(&mut self, name: &str, sent: bool) -> Result<Vec<u8>, String> {
        let room = self.room.as_mut().ok_or("no room is open")?;
        let document = room.hold(sent);
        self.save_of(&document, name)
    }

    pub fn renew(&mut self, name: &str, bytes: &[u8], alone: bool) -> Result<(), String> {
        fits(bytes)?;
        let (bytes, lock) = Lock::of(bytes, self.lock.as_ref().map(Lock::password))?;
        self.lock = lock;
        let bytes = &*bytes;
        let (read, _) = open_checked(name, bytes).map_err(|error| error.to_string())?;
        let room = self.room.as_mut().ok_or("no room is open")?;
        let mut held = Alone {
            session: &mut self.session,
            typed: &mut self.typed,
            remark: &mut self.remark,
            trimmed: self.trimmed,
        };
        let read = aligned(&recognised(read), room.base(alone), &held.document());
        room.renew(&mut held, Arc::new(read), alone)
    }
}
