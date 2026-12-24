use std::sync::Arc;

use gridcraft_engine::calc::Calc;
use gridcraft_engine::core::{CellRef, RangeRef};
use gridcraft_engine::io::open_bytes_with_password;
use gridcraft_engine::model::{CalcMode, Sheet, SheetUid, Workbook};
use gridcraft_engine::{DocState, Selection, Session};
use office_bridge::together::{Held, Shared, asked};
use office_bridge::{fits, read};
use serde_json::{Value as Json, json};

use crate::Editor;
use crate::together::{Axis, Grid, Lines, between, differing};
use crate::window::frame;

pub(crate) const PLACES: &str = "surface.places";
const MANY: usize = 4000;
const MOST: usize = 8;

type Book = Arc<Workbook>;

struct Alone<'a> {
    session: &'a mut Session,
    trimmed: u64,
}

fn touched(old: &Workbook, new: &Workbook) -> Option<Vec<(usize, CellRef)>> {
    let same = |(a, b): (&Arc<Sheet>, &Arc<Sheet>)| {
        a.uid.get() == b.uid.get()
            && a.name == b.name
            && a.tables == b.tables
            && a.pivots == b.pivots
    };
    let alike = old.sheets.len() == new.sheets.len()
        && old.sheets.iter().zip(&new.sheets).all(same)
        && *old.names == *new.names
        && old.calc == new.calc
        && old.date_system == new.date_system;
    if !alike {
        return None;
    }
    let mut out = Vec::new();
    for (at, (old, new)) in old.sheets.iter().zip(&new.sheets).enumerate() {
        out.extend(
            differing(&old.cells, &new.cells)
                .into_iter()
                .map(|cell| (at, cell)),
        );
    }
    (out.len() < MANY).then_some(out)
}

fn calculated(calc: &mut Calc, from: Option<&Book>, book: &mut Workbook) {
    if book.calc.mode == CalcMode::Manual {
        calc.rebuild(book);
        return;
    }
    match from.and_then(|from| touched(from, book)) {
        Some(cells) => calc.cells_changed(book, &cells),
        None => calc.recalc_all(book),
    }
}

fn follow(lines: Option<&Lines>, at: CellRef) -> CellRef {
    match lines {
        Some(lines) if lines.axis == Axis::Rows => CellRef::new(lines.place(at.row, true), at.col),
        Some(lines) => CellRef::new(at.row, lines.place(at.col, true)),
        None => at,
    }
}

fn followed(old: &Sheet, new: &Sheet, selection: &Selection) -> Selection {
    let lines = between(old, new);
    let lines = lines.as_ref();
    let range =
        |range: &RangeRef| RangeRef::new(follow(lines, range.start), follow(lines, range.end));
    Selection {
        active: follow(lines, selection.active),
        anchor: follow(lines, selection.anchor),
        ranges: selection.ranges.iter().map(range).collect(),
    }
}

impl Held<Grid> for Alone<'_> {
    fn document(&self) -> Book {
        self.session
            .active()
            .map(|document| document.wb.clone())
            .unwrap_or_default()
    }

    fn put(&mut self, document: Book, from: &Book) {
        let Some(held) = self.session.active_mut() else {
            return;
        };
        let was = std::mem::replace(&mut held.wb, document);
        let place = |uid: SheetUid| {
            held.wb
                .sheets
                .iter()
                .position(|sheet| sheet.uid.get() == uid.get())
        };
        let looked = held.sheet_selections.clone();
        let mut kept = vec![Selection::default(); held.wb.sheets.len()];
        for (sheet, selection) in was.sheets.iter().zip(looked) {
            if let Some(slot) = place(sheet.uid).and_then(|at| kept.get_mut(at)) {
                *slot = selection;
            }
        }
        held.sheet_selections = kept;
        let known = was
            .active()
            .and_then(|sheet| Some((sheet, place(sheet.uid)?)));
        let last = held.wb.sheets.len().saturating_sub(1);
        let at = known.map_or(was.active_sheet().min(last), |(_, at)| at);
        held.wb.set_active_sheet(at);
        if let (Some((old, _)), Some(new)) = (known, held.wb.active()) {
            held.selection = followed(old, new, &held.selection);
        }
        let from = Arc::ptr_eq(&was, from).then_some(&was);
        calculated(&mut held.calc, from, Arc::make_mut(&mut held.wb));
        held.revision += 1;
    }

    fn steps(&self) -> u64 {
        self.trimmed
            + self
                .session
                .active()
                .map_or(0, |document| document.undo.len() as u64)
    }

    fn undo(&mut self) -> bool {
        self.stepped("edit.undo", |document| document.undo.len())
    }

    fn redo(&mut self) -> bool {
        self.stepped("edit.redo", |document| document.redo.len())
    }
}

impl Alone<'_> {
    fn stepped(&mut self, id: &str, left: fn(&DocState) -> usize) -> bool {
        self.session.active().map_or(0, left) > 0 && self.session.run(id, Json::Null).is_ok()
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Written {
    steps: usize,
    last: usize,
}

impl Editor {
    pub(crate) fn written(&self) -> Option<Written> {
        let document = self.session.active()?;
        let last = document.undo.last();
        Some(Written {
            steps: document.undo.len(),
            last: last.map_or(0, |entry| Arc::as_ptr(&entry.wb) as usize),
        })
    }

    pub(crate) fn wrote(&mut self, before: Option<Written>) {
        let (Some(before), Some(after)) = (before, self.written()) else {
            return;
        };
        if before == after {
            return;
        }
        self.trimmed += (before.steps + 1).saturating_sub(after.steps) as u64;
        if let Some(room) = &mut self.room {
            room.wrote();
        }
    }

    pub(crate) fn shared(&mut self, id: &str, params: &Json) -> Option<Result<Json, String>> {
        let trimmed = self.trimmed;
        let mut alone = Alone {
            session: &mut self.session,
            trimmed,
        };
        let done = asked(&mut self.room, &mut alone, id, params)?;
        self.row = None;
        Some(done.map(|value| json!({ "value": value, "requests": [] })))
    }

    pub fn agreed(&mut self, name: &str, sent: bool) -> Result<Vec<u8>, String> {
        let now = self.document()?.wb.clone();
        let room = self.room.as_mut().ok_or("no room is open")?;
        let mut book = room.hold(sent);
        if Grid::change(&book, &now)?.is_none() {
            return self.save_of(&now, name);
        }
        calculated(&mut Calc::new(), None, Arc::make_mut(&mut book));
        self.save_of(&book, name)
    }

    pub fn renew(&mut self, name: &str, bytes: &[u8], alone: bool) -> Result<(), String> {
        fits(bytes)?;
        let (book, _) = open_bytes_with_password(name, bytes, self.password.as_deref())
            .map_err(|error| error.to_string())?;
        let room = self.room.as_mut().ok_or("no room is open")?;
        let trimmed = self.trimmed;
        let mut held = Alone {
            session: &mut self.session,
            trimmed,
        };
        room.renew(&mut held, Arc::new(book), alone)
    }

    pub(crate) fn places(&self, params: &Json) -> Result<Json, String> {
        let document = self.document()?;
        let selection = &document.selection;
        let sheet = document.wb.active().map(|sheet| sheet.name.clone());
        let corners = |range: &RangeRef| {
            [
                range.start.row,
                range.start.col,
                range.end.row,
                range.end.col,
            ]
        };
        let ranges: Vec<_> = selection.ranges.iter().take(MOST).map(corners).collect();
        let active = [selection.active.row, selection.active.col];
        let others = params["others"].as_array().map(Vec::as_slice);
        let others: Vec<Json> = others
            .unwrap_or_default()
            .iter()
            .map(|other| self.placed(&document.wb, other).unwrap_or_default())
            .collect();
        Ok(json!({ "value": { "own": [sheet, active, ranges], "others": others } }))
    }

    fn placed(&self, book: &Workbook, other: &Json) -> Option<Json> {
        let at = book.sheet_index(other[0].as_str()?)?;
        let [row, col] = read::<[u32; 2]>(&other[1]).ok()?;
        let ranges: Vec<[u32; 4]> = read(&other[2]).ok()?;
        let paper = self.paper.as_ref().filter(|_| book.active_sheet() == at);
        let frame = frame(book.sheet(at)?, paper, CellRef::new(row, col));
        Some(json!({ "sheet": at, "ranges": ranges, "frame": frame }))
    }
}
