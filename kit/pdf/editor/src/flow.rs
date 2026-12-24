use crate::answers;
use crate::desk::Desk;
use crate::spread::Aim;
use pdfcraft_engine::{BlockStyle, Edit, TextAlign, TextBlock, TextLine};
use std::cell::{Cell, RefCell};

const CLOSE: f64 = 0.35;
const NEARLY_FULL: f64 = 0.25;
pub(crate) const EVEN: f64 = 1.0;
const NEAR: f64 = 3.0;
const LOOSE: f64 = 1.15;
const NUDGES: u8 = 24;
const BULLETS: [char; 6] = ['-', '–', '—', '•', '▪', '*'];

fn begins_a_point(row: &str) -> bool {
    let first = row.split_whitespace().next().unwrap_or_default();
    let bullet = first.chars().count() == 1 && first.starts_with(BULLETS);
    let counted = first.len() < 5
        && first.ends_with(['.', ')'])
        && first.chars().next().is_some_and(char::is_alphanumeric)
        && first
            .chars()
            .filter(|letter| letter.is_alphabetic())
            .count()
            < 2;
    bullet || counted
}

pub(crate) struct Row<'text> {
    pub(crate) text: &'text str,
    left: f64,
    pub(crate) right: f64,
    pub(crate) size: f64,
}

fn shown(part: &TextLine) -> f64 {
    let words = part.ink.iter().map(|word| word[2]);
    words.reduce(f64::max).unwrap_or(part.rect[2])
}

pub(crate) fn rows<'text>(block: &'text TextBlock, lines: &[TextLine]) -> Option<Vec<Row<'text>>> {
    let texts: Vec<&str> = block.editor_text.split('\n').collect();
    if texts.len() != block.rows.len() || block.rotation.abs() > 0.5 {
        return None;
    }
    texts
        .into_iter()
        .zip(&block.rows)
        .map(|(text, row)| {
            let parts: Vec<&TextLine> = row.iter().filter_map(|at| lines.get(*at)).collect();
            let first = parts.first()?;
            Some(Row {
                text,
                left: parts
                    .iter()
                    .map(|part| part.rect[0])
                    .fold(f64::MAX, f64::min),
                right: parts
                    .iter()
                    .map(|part| shown(part))
                    .fold(f64::MIN, f64::max),
                size: first.size.max(1.0),
            })
        })
        .collect()
}

fn first_word(row: &Row) -> f64 {
    let letters = row.text.trim_end().chars().count().max(1) as f64;
    let word = row
        .text
        .split_whitespace()
        .next()
        .map_or(0, |word| word.chars().count()) as f64;
    (row.right - row.left) * word / letters
}

fn wrapped(above: &Row, below: &Row, width: f64) -> bool {
    let free = width - (above.right - above.left);
    let goes_on = below.text.starts_with(char::is_lowercase) && free < width * NEARLY_FULL;
    goes_on || first_word(below) + 2.0 * CLOSE * below.size > free
}

fn known(reflowed: &str, rows: &[Row]) -> Vec<Option<usize>> {
    let mut rest = reflowed;
    let mut gaps = Vec::new();
    for row in rows {
        rest = rest.trim_start_matches([' ', '\n']);
        rest = rest
            .strip_prefix(row.text.trim_start())
            .or_else(|| rest.strip_prefix(row.text.trim_start().trim_end_matches('-')))
            .unwrap_or_default();
        let spaces = rest.len() - rest.trim_start_matches(' ').len();
        gaps.push((!rest.is_empty() && !rest.starts_with('\n')).then_some(spaces));
    }
    gaps
}

fn join(out: &mut String, below: &str, gap: usize) {
    if out.ends_with('-') {
        if below.starts_with(char::is_lowercase) {
            out.pop();
        }
    } else if !out.ends_with(char::is_whitespace) {
        out.push_str(&" ".repeat(gap));
    }
}

pub(crate) fn flowing(block: &TextBlock, lines: &[TextLine]) -> String {
    let Some(rows) = rows(block, lines) else {
        return block.editor_text.clone();
    };
    let width = block.rect[2] - block.rect[0];
    let mut out = rows
        .first()
        .map_or_else(String::new, |row| row.text.to_string());
    let gaps = known(&block.reflow_text, &rows);
    for ((above, below), gap) in rows.iter().zip(rows.iter().skip(1)).zip(gaps) {
        let guessed = wrapped(above, below, width).then_some(1);
        match gap.or(guessed).filter(|_| !begins_a_point(below.text)) {
            Some(gap) => join(&mut out, below.text, gap),
            None => out.push('\n'),
        }
        out.push_str(below.text);
    }
    out.truncate(out.trim_end().len());
    out
}

struct Frame {
    page: usize,
    left: f64,
    top: f64,
    width: f64,
}

#[derive(Default)]
pub(crate) struct Frames {
    known: RefCell<Vec<Frame>>,
    evened: Cell<bool>,
}

impl Frames {
    fn width(&self, page: usize, rect: [f64; 4]) -> f64 {
        let own = rect[2] - rect[0];
        let mut frames = self.known.borrow_mut();
        let known = frames.iter().find(|frame| {
            frame.page == page
                && (frame.left - rect[0]).abs() < EVEN
                && (frame.top - rect[3]).abs() < NEAR
                && own <= frame.width + EVEN
                && own > frame.width * (1.0 - NEARLY_FULL)
        });
        if let Some(frame) = known {
            return frame.width;
        }
        frames.push(Frame {
            page,
            left: rect[0],
            top: rect[3],
            width: own,
        });
        own
    }
}

fn justified(rows: &[Row], right: f64) -> bool {
    rows.len() > 2
        && rows
            .iter()
            .rev()
            .skip(1)
            .all(|row| (row.right - right).abs() < EVEN)
}

impl Desk {
    pub(crate) fn shaped(
        &self,
        page: usize,
        block: usize,
        mut style: BlockStyle,
    ) -> Result<BlockStyle, String> {
        self.frames.evened.set(false);
        let document = self.document()?;
        let blocks = document.text_blocks(page);
        let Some(block) = blocks.get(block) else {
            return Ok(style);
        };
        let lines = document.text_lines(page);
        let Some(rows) = rows(block, &lines).filter(|rows| rows.len() > 1) else {
            return Ok(style);
        };
        let right = rows.iter().map(|row| row.right).fold(f64::MIN, f64::max);
        let [left, bottom, _, top] = block.rect;
        let flush = rows
            .iter()
            .all(|row| (row.left - block.rect[0]).abs() < EVEN);
        if !flush || matches!(style.align, Some(TextAlign::Center | TextAlign::Right)) {
            return Ok(style);
        }
        if style.width.is_none() {
            style.width = Some(self.frames.width(page, [left, bottom, right, top]));
        }
        if style.align.is_none() && justified(&rows, right) {
            style.align = Some(TextAlign::Justify);
            self.frames.evened.set(true);
        }
        Ok(style)
    }

    pub(crate) fn written(&mut self, edit: Edit) -> Result<(), String> {
        let Edit::EditTextBlock { page, block, .. } = &edit else {
            return self.apply(edit);
        };
        let lowered = self.raise_first(*page, *block)?;
        let done = match lowered {
            true => self.set_whole(edit),
            false => self.set(edit),
        };
        self.first = None;
        done
    }

    fn set_whole(&mut self, edit: Edit) -> Result<(), String> {
        let Edit::EditTextBlock {
            page,
            block,
            text,
            style,
        } = &edit
        else {
            return self.apply(edit);
        };
        let evened = self.frames.evened.get();
        let steps = if style.ranges.is_empty() { NUDGES } else { 1 };
        let wanted = letters([text.as_str()].into_iter());
        for step in 0..steps {
            let ranges = match step {
                0 => style.ranges.clone(),
                _ => self.nudged(*page, *block, text, step)?,
            };
            let nudged = Edit::EditTextBlock {
                page: *page,
                block: *block,
                text: text.clone(),
                style: BlockStyle {
                    ranges,
                    ..style.clone()
                },
            };
            self.frames.evened.set(evened);
            self.set(nudged)?;
            let blocks = self.document()?.text_blocks(*page);
            let mut texts = blocks.iter().map(|held| held.editor_text.as_str());
            if texts.any(|text| letters([text].into_iter()) == wanted) {
                return Ok(());
            }
            self.back()?;
        }
        self.frames.evened.set(evened);
        self.set(edit)
    }

    fn set(&mut self, edit: Edit) -> Result<(), String> {
        let guessed = self.frames.evened.take();
        let Edit::EditTextBlock {
            page,
            block,
            text,
            style,
        } = &edit
        else {
            return self.apply(edit);
        };
        let aim = self.aim(*page, *block, text, style)?;
        if style.align != Some(TextAlign::Justify) {
            return match aim {
                Some(aim) => self.laid(&edit, &aim).map(|_| ()),
                None => self.apply(edit),
            };
        }
        if self.evened(*page, *block, &edit, text)? {
            return Ok(());
        }
        let ragged = Edit::EditTextBlock {
            page: *page,
            block: *block,
            text: text.clone(),
            style: BlockStyle {
                align: None,
                ..style.clone()
            },
        };
        match (self.apply(edit), aim) {
            (Err(_), Some(aim)) => self.spread(&ragged, &aim),
            (Err(_), None) if guessed => self.apply(ragged),
            (done, _) => done,
        }
    }

    fn aim(
        &self,
        page: usize,
        block: usize,
        text: &str,
        style: &BlockStyle,
    ) -> Result<Option<Aim>, String> {
        let blocks = self.document()?.text_blocks(page);
        let moved = style.offset.is_some() || text.trim().is_empty();
        let held = blocks
            .get(block)
            .filter(|held| !moved && held.rows.len() > 1);
        Ok(held.map(|held| Aim {
            page,
            block,
            text: text.to_owned(),
            left: held.rect[0],
            width: style.width.unwrap_or(held.rect[2] - held.rect[0]),
        }))
    }

    fn evened(
        &mut self,
        page: usize,
        block: usize,
        edit: &Edit,
        text: &str,
    ) -> Result<bool, String> {
        let document = self.document()?;
        let blocks = document.text_blocks(page);
        let Some(held) = blocks.get(block) else {
            return Ok(false);
        };
        let loose = Edit::EditTextBlock {
            page,
            block,
            text: flowing(held, &document.text_lines(page)),
            style: BlockStyle {
                align: Some(TextAlign::Left),
                width: Some((held.rect[2] - held.rect[0]) * LOOSE),
                ..BlockStyle::default()
            },
        };
        let wanted = letters(blocks.iter().enumerate().map(|(at, held)| {
            if at == block {
                text
            } else {
                held.editor_text.as_str()
            }
        }));
        let both = Edit::Batch {
            label: "text".into(),
            edits: vec![loose, edit.clone()],
        };
        if self.apply(both).is_err() {
            return Ok(false);
        }
        let blocks = self.document()?.text_blocks(page);
        if letters(blocks.iter().map(|held| held.editor_text.as_str())) == wanted {
            return Ok(true);
        }
        self.session
            .undo(self.doc)
            .map_err(|error| answers::trouble(&error))?;
        Ok(false)
    }
}

pub(crate) fn letters<'text>(texts: impl Iterator<Item = &'text str>) -> Vec<char> {
    let mut letters: Vec<char> = texts
        .flat_map(str::chars)
        .filter(|letter| !letter.is_whitespace())
        .collect();
    letters.sort_unstable();
    letters
}
