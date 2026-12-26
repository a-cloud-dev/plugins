use super::source::{AT_ONCE, BEGIN, END, is_word};
use super::table::{self, Layout};
use crate::tables::Cut;

const BYTES_AT_ONCE: usize = 600 * 1024;
const MARK_AT_MOST: usize = 40;

pub trait Survey {
    fn feed(&mut self, bytes: &[u8]);
    fn finish(self) -> (Vec<Cut>, usize);
}

fn mark(cuts: &mut Vec<Cut>, place: usize, offset: usize) {
    let is_full = |cut: &Cut| place - cut.place >= AT_ONCE || offset - cut.offset > BYTES_AT_ONCE;
    if cuts.last().is_none_or(is_full) {
        cuts.push(Cut { place, offset });
    }
}

#[derive(Default)]
pub struct CardSurvey {
    cuts: Vec<Cut>,
    count: usize,
    offset: usize,
    is_open: bool,
    line: Vec<u8>,
    length: usize,
}

impl Survey for CardSurvey {
    fn feed(&mut self, bytes: &[u8]) {
        for part in bytes.split_inclusive(|byte| *byte == b'\n') {
            let room = MARK_AT_MOST.saturating_sub(self.line.len());
            self.line.extend_from_slice(&part[..part.len().min(room)]);
            self.length += part.len();
            if part.ends_with(b"\n") {
                self.close_line();
            }
        }
    }

    fn finish(mut self) -> (Vec<Cut>, usize) {
        self.close_line();
        self.count += usize::from(self.is_open);
        (self.cuts, self.count)
    }
}

impl CardSurvey {
    fn close_line(&mut self) {
        let is_short = self.length < MARK_AT_MOST;
        let is = |word: &[u8]| is_short && is_word(&self.line, word);
        if is(BEGIN) {
            self.count += usize::from(self.is_open);
            self.is_open = true;
            mark(&mut self.cuts, self.count, self.offset);
        } else if self.is_open && is(END) {
            self.count += 1;
            self.is_open = false;
        }
        self.offset += self.length;
        self.length = 0;
        self.line.clear();
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cell {
    Start,
    Plain,
    Quoted,
    Closed,
}

pub struct TableSurvey {
    layout: Layout,
    cell: Cell,
    cuts: Vec<Cut>,
    lines: usize,
    offset: usize,
    line_from: Option<usize>,
}

impl TableSurvey {
    pub fn new(start: &[u8]) -> Self {
        Self {
            layout: table::layout(start),
            cell: Cell::Start,
            cuts: Vec::new(),
            lines: 0,
            offset: 0,
            line_from: None,
        }
    }

    fn close_line(&mut self) {
        if let Some(from) = self.line_from.take() {
            if self.lines > 0 {
                mark(&mut self.cuts, self.lines - 1, from);
            }
            self.lines += 1;
        }
        self.cell = Cell::Start;
    }
}

impl Survey for TableSurvey {
    fn feed(&mut self, bytes: &[u8]) {
        let skipped = self.layout.skip.saturating_sub(self.offset);
        for (at, byte) in bytes.iter().enumerate().skip(skipped) {
            let is_end = matches!(byte, b'\n' | b'\r');
            match (self.cell, byte) {
                (Cell::Quoted, b'"') => self.cell = Cell::Closed,
                (Cell::Quoted, _) => {}
                _ if is_end => self.close_line(),
                (cell, _) => {
                    if self.line_from.is_none() {
                        self.line_from = Some(self.offset + at);
                    }
                    self.cell = match byte {
                        b'"' if cell != Cell::Plain => Cell::Quoted,
                        _ if *byte == self.layout.separator => Cell::Start,
                        _ => Cell::Plain,
                    };
                }
            }
        }
        self.offset += bytes.len();
    }

    fn finish(mut self) -> (Vec<Cut>, usize) {
        self.close_line();
        (self.cuts, self.lines.saturating_sub(1))
    }
}
