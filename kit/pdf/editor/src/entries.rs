use crate::carrier::Changes;
use crate::desk::Desk;
use crate::flow::begins_a_point;
use crate::letters::seen;
use crate::rules::rules;
use crate::shows::shows;
use crate::spread::together;
use pdfcraft_content::Op;
use pdfcraft_engine::{Edit, TextBlock};

const CLOSE: f64 = 1.6;
const EVEN: f64 = 1.0;
const MARGIN: f64 = 20.0;

struct Entry {
    text: String,
    rect: [f64; 4],
}

struct Below {
    text: Vec<char>,
    rect: [f64; 4],
    entries: Vec<Entry>,
    end: f64,
}

fn covers(a: [f64; 4], b: [f64; 4]) -> bool {
    a[0] < b[2] && b[0] < a[2]
}

fn next<'all>(blocks: &'all [TextBlock], above: &TextBlock) -> Option<&'all TextBlock> {
    let under = blocks
        .iter()
        .filter(|held| held.rect[3] < above.rect[1] + above.size * 0.5);
    let own = under.filter(|held| covers(held.rect, above.rect));
    own.max_by(|a, b| a.rect[3].total_cmp(&b.rect[3]))
}

fn lowered(ops: &[Op], below: &Below, by: f64) -> Changes {
    let mut out = Changes::new();
    let mut own = false;
    for shown in shows(ops) {
        if let Some([x, y]) = shown.place {
            own = below.entries.iter().any(|entry| {
                let [left, low, right, high] = entry.rect;
                (left - EVEN..right).contains(&x) && (low..high).contains(&y)
            });
        }
        if own && shown.up.abs() > f64::EPSILON {
            let (down, back) = (shown.rise - by / shown.up, shown.rise);
            out.push((
                shown.bytes.start..shown.bytes.start,
                format!("\n{down} Ts\n"),
            ));
            out.push((shown.bytes.end..shown.bytes.end, format!("\n{back} Ts\n")));
        }
    }
    out
}

impl Desk {
    fn below(&self, page: usize, block: usize, text: &str) -> Result<Option<Below>, String> {
        let document = self.document()?;
        let blocks = document.text_blocks(page);
        let is_entry = |held: &&TextBlock| {
            begins_a_point(&held.editor_text) && held.rotation.abs() < 0.5 && !held.clips
        };
        let Some(first) = blocks.get(block).filter(is_entry) else {
            return Ok(None);
        };
        let (mut above, mut entries, mut end) = (first, Vec::new(), MARGIN);
        while let Some(held) = next(&blocks, above) {
            let near = above.rect[1] - held.rect[3] < held.size * CLOSE;
            let flush = (held.rect[0] - first.rect[0]).abs() < EVEN;
            if !(near && flush && is_entry(&held)) {
                end = held.rect[3];
                break;
            }
            entries.push(Entry {
                text: held.editor_text.clone(),
                rect: held.rect,
            });
            above = held;
        }
        let below = Below {
            text: seen(text),
            rect: first.rect,
            entries,
            end,
        };
        Ok((!below.entries.is_empty()).then_some(below))
    }

    fn grown(&self, page: usize, below: &Below) -> Result<f64, String> {
        let blocks = self.document()?.text_blocks(page);
        let left = |held: &&TextBlock| (held.rect[0] - below.rect[0]).abs() < EVEN;
        let mut own = blocks.iter().filter(left);
        let own = own.find(|held| {
            let text = seen(&held.editor_text);
            text.starts_with(&below.text) && !below.text.is_empty()
        });
        let Some(own) = own else { return Ok(0.0) };
        let mut low = own.rect[1];
        if own.rect[3] - below.rect[3] < -EVEN {
            return Ok(0.0);
        }
        let lines = self.document()?.text_lines(page);
        let mut read = 0;
        for row in &own.rows {
            if read >= below.text.len() {
                break;
            }
            for line in row.iter().filter_map(|at| lines.get(*at)) {
                read += seen(&line.text).len();
                low = line.rect[1];
            }
        }
        Ok(below.rect[1] - low)
    }

    pub(crate) fn written(&mut self, edit: Edit) -> Result<(), String> {
        let below = match &edit {
            Edit::EditTextBlock {
                page,
                block,
                text,
                style,
            } if style.offset.is_none() => {
                self.below(*page, *block, text)?.map(|held| (*page, held))
            }
            _ => None,
        };
        self.last = None;
        self.once(edit.clone())?;
        let Some((page, below)) = below else {
            return Ok(());
        };
        let by = self.grown(page, &below)?;
        let last = below.entries.last().map_or(0.0, |entry| entry.rect[1]);
        let alone = self.last.clone();
        let Some(alone) = alone.filter(|_| by.abs() > EVEN && last - by > below.end) else {
            return Ok(());
        };
        if by < 0.0 {
            if let Ok(moves) = self.pushed(page, &below, by) {
                self.back()?;
                self.back()?;
                let both = together(vec![alone.clone(), moves]);
                return self.apply(both).or_else(|_| self.apply(alone));
            }
            return Ok(());
        }
        self.back()?;
        let Ok(moves) = self.pushed(page, &below, by) else {
            return self.apply(alone);
        };
        let done = self.once(edit);
        let own = self.last.clone().filter(|_| done.is_ok());
        if own.is_some() {
            self.back()?;
        }
        self.back()?;
        match own {
            Some(own) => self
                .apply(together(vec![moves, own]))
                .or_else(|_| self.apply(alone)),
            None => self.apply(alone),
        }
    }

    fn pushed(&mut self, page: usize, below: &Below, by: f64) -> Result<Edit, String> {
        let gone = || "the list was not moved".to_string();
        if self.is_drawn_on(page, below)? {
            return Err(gone());
        }
        let document = self.document()?;
        let blocks = document.text_blocks(page);
        let at = |entry: &Entry, down: f64, blocks: &[TextBlock]| {
            blocks.iter().position(|held| {
                let (left, top) = (held.rect[0] - entry.rect[0], held.rect[3] - entry.rect[3]);
                left.abs() < EVEN && (top + down).abs() < EVEN && held.editor_text == entry.text
            })
        };
        let held = below
            .entries
            .iter()
            .all(|entry| at(entry, 0.0, &blocks).is_some());
        let lower = self.redrawing(page, |ops| lowered(ops, below, by))?;
        let lower = lower.filter(|_| held).ok_or_else(gone)?;
        let inside = |rect: [f64; 4]| {
            let middle = f64::midpoint(rect[1], rect[3]);
            below.entries.iter().any(|entry| {
                covers(rect, entry.rect) && (entry.rect[1]..entry.rect[3]).contains(&middle)
            })
        };
        let links = document.links().iter();
        let links = links.filter(|link| link.page == page && inside(link.rect));
        let mut edits = vec![lower];
        edits.extend(links.map(|link| {
            let [left, low, right, high] = link.rect;
            Edit::SetLink {
                page,
                index: link.index,
                rect: Some([left, low - by, right, high - by]),
                action: None,
                style: None,
            }
        }));
        let moves = together(edits);
        self.apply(moves.clone())?;
        let blocks = self.document()?.text_blocks(page);
        if below
            .entries
            .iter()
            .all(|entry| at(entry, by, &blocks).is_some())
        {
            return Ok(moves);
        }
        self.back()?;
        Err(gone())
    }

    fn is_drawn_on(&self, page: usize, below: &Below) -> Result<bool, String> {
        let mut found = false;
        self.redrawing(page, |ops| {
            found = rules(ops).iter().any(|rule| {
                below.entries.iter().any(|entry| {
                    let [left, low, right, high] = entry.rect;
                    rule.from < right && rule.to > left && rule.low < high && rule.high > low
                })
            });
            Vec::new()
        })?;
        Ok(found)
    }
}
