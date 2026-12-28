use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use gridcraft_engine::core::{CellRef, RangeRef};
use gridcraft_engine::model::{Cell, CellStore, Sheet, Workbook};
use gridcraft_engine::{DocState, Session, Trust};
use office_bridge::together::line::cuts;
use serde_json::{Value, json};

use super::cells::differing;

const MOST: usize = 12;
const WIDE: usize = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Rows,
    Cols,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lines {
    pub axis: Axis,
    pub put: Vec<(u32, u32)>,
    pub gone: Vec<(u32, u32)>,
}

fn told(cell: &Cell, other: u32) -> u64 {
    let mut mark = DefaultHasher::new();
    (other, cell.style).hash(&mut mark);
    match &cell.formula {
        Some(formula) => formula
            .text
            .chars()
            .filter(|letter| !letter.is_ascii_alphanumeric())
            .for_each(|letter| letter.hash(&mut mark)),
        None => format!("{:?}", cell.value).hash(&mut mark),
    }
    mark.finish()
}

fn marks(cells: &CellStore, axis: Axis, from: u32, to: u32) -> Vec<u64> {
    let mut out = vec![0_u64; (to - from) as usize + 1];
    let mut note = |line: u32, other: u32, cell: &Cell| {
        if let (false, Some(mark)) = (cell.is_blank(), out.get_mut((line - from) as usize)) {
            *mark = mark.wrapping_mul(31).wrapping_add(told(cell, other));
        }
    };
    match axis {
        Axis::Rows => {
            for row in from..=to {
                cells
                    .row(row, 0, u32::MAX)
                    .for_each(|(col, cell)| note(row, col, cell));
            }
        }
        Axis::Cols => cells
            .iter()
            .filter(|(at, _)| (from..=to).contains(&at.col))
            .for_each(|(at, cell)| note(at.col, at.row, cell)),
    }
    out
}

fn line(at: CellRef, axis: Axis) -> u32 {
    match axis {
        Axis::Rows => at.row,
        Axis::Cols => at.col,
    }
}

fn found(old: &Sheet, new: &Sheet, changed: &[CellRef], axis: Axis) -> Option<Lines> {
    let from = changed.iter().map(|at| line(*at, axis)).min()?;
    let to = changed.iter().map(|at| line(*at, axis)).max()?;
    if from == to || (axis == Axis::Cols && changed.len() * WIDE < old.cells.len()) {
        return None;
    }
    let used = |sheet: &Sheet| sheet.cells.used_range().map(|range| line(range.end, axis));
    let end = used(old).max(used(new))?;
    let (before, after) = (
        marks(&old.cells, axis, from, to),
        marks(&new.cells, axis, from, to),
    );
    let mut lines = Lines {
        axis,
        put: Vec::new(),
        gone: Vec::new(),
    };
    for cut in cuts(&before, &after, u64::eq) {
        let start = from + u32::try_from(cut.old.start).ok()?;
        let (was, now) = (cut.old.len(), cut.new.len());
        let same = u32::try_from(was.min(now)).ok()?;
        let much = u32::try_from(was.abs_diff(now)).ok()?;
        let last = cut.old.end == before.len() && to >= end;
        if last || much == 0 {
            continue;
        }
        if now > was {
            lines.put.push((start + same, much));
        } else {
            lines.gone.push((start + same, much));
        }
    }
    let count = lines.put.len() + lines.gone.len();
    (1..=MOST).contains(&count).then_some(lines)
}

pub fn between(old: &Sheet, new: &Sheet) -> Option<Lines> {
    let changed = differing(&old.cells, &new.cells);
    if changed.len() < 2 {
        return None;
    }
    found(old, new, &changed, Axis::Rows).or_else(|| found(old, new, &changed, Axis::Cols))
}

impl Lines {
    pub fn said(&self) -> Value {
        json!([self.axis == Axis::Rows, self.put, self.gone])
    }

    pub fn heard(said: &Value) -> Result<Self, String> {
        Ok(Self {
            axis: if said[0] == true {
                Axis::Rows
            } else {
                Axis::Cols
            },
            put: office_bridge::read(&said[1])?,
            gone: office_bridge::read(&said[2])?,
        })
    }

    pub fn place(&self, at: u32, after: bool) -> u32 {
        let put = self
            .put
            .iter()
            .filter(|(before, _)| *before < at || (*before == at && after));
        let more: u32 = put.map(|(_, count)| count).sum();
        let lost = |(from, count): &(u32, u32)| at.saturating_sub(*from).min(*count);
        let less: u32 = self.gone.iter().map(lost).sum();
        (at + more).saturating_sub(less)
    }

    pub fn follow(&self, at: CellRef) -> CellRef {
        match self.axis {
            Axis::Rows => CellRef::new(self.place(at.row, true), at.col),
            Axis::Cols => CellRef::new(at.row, self.place(at.col, true)),
        }
    }

    pub fn past(&self, other: &Self, after: bool) -> Self {
        if self.axis != other.axis {
            return self.clone();
        }
        let put = |(at, count): &(u32, u32)| (other.place(*at, after), *count);
        let mut gone: Vec<(u32, u32)> = Vec::new();
        for (from, count) in &self.gone {
            for at in *from..from + count {
                let held = other
                    .gone
                    .iter()
                    .any(|(lost, many)| (*lost..lost + many).contains(&at));
                if held {
                    continue;
                }
                let at = other.place(at, true);
                match gone.last_mut() {
                    Some((from, count)) if *from + *count == at => *count += 1,
                    _ => gone.push((at, 1)),
                }
            }
        }
        Self {
            axis: self.axis,
            put: self.put.iter().map(put).collect(),
            gone,
        }
    }

    fn orders(&self) -> Vec<(u32, u32, bool)> {
        let gone = self.gone.iter().map(|(at, count)| (*at, *count, false));
        let mut all: Vec<_> = gone
            .chain(self.put.iter().map(|(at, count)| (*at, *count, true)))
            .collect();
        all.sort_by_key(|(at, _, put)| (std::cmp::Reverse(*at), *put));
        all
    }

    pub fn moved(&self, book: &Arc<Workbook>, sheet: usize) -> Result<Arc<Workbook>, String> {
        let mut free = Workbook::clone(book);
        let mut guards = Vec::new();
        for (at, held) in book.sheets.iter().enumerate() {
            if held.protection.is_some() {
                guards.push((at, held.protection.clone()));
                if let Some(held) = free.sheet_mut(at) {
                    held.protection = None;
                }
            }
        }
        let mut session = Session::new();
        session.add_document(DocState::from_saved(
            free,
            None,
            String::new(),
            Trust::Local,
        ));
        for (at, count, put) in self.orders() {
            let end = at + count - 1;
            let (id, range) = match (self.axis, put) {
                (Axis::Rows, true) => ("home.insertRows", RangeRef::rows(at, end)),
                (Axis::Rows, false) => ("home.deleteRows", RangeRef::rows(at, end)),
                (Axis::Cols, true) => ("home.insertColumns", RangeRef::cols(at, end)),
                (Axis::Cols, false) => ("home.deleteColumns", RangeRef::cols(at, end)),
            };
            let key = if self.axis == Axis::Rows {
                "rows"
            } else {
                "cols"
            };
            session.run(id, json!({ key: range.a1(), "sheet": sheet }))?;
        }
        let document = session.doc().map_err(|error| error.to_string())?;
        let mut out = document.wb.clone();
        for (at, guard) in guards {
            if let Some(held) = Arc::make_mut(&mut out).sheet_mut(at) {
                held.protection = guard;
            }
        }
        Ok(out)
    }
}
