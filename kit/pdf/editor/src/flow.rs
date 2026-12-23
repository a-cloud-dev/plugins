use crate::answers;
use crate::desk::Desk;
use pdfcraft_engine::{BlockStyle, Edit, TextAlign, TextBlock, TextLine};
use std::cell::RefCell;

const CLOSE: f64 = 0.35;
const NEARLY_FULL: f64 = 0.25;
const EVEN: f64 = 1.0;
const NEAR: f64 = 3.0;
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

struct Row<'text> {
    text: &'text str,
    left: f64,
    right: f64,
    size: f64,
}

fn rows<'text>(block: &'text TextBlock, lines: &[TextLine]) -> Option<Vec<Row<'text>>> {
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
                    .map(|part| part.rect[2])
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
    out
}

struct Frame {
    page: usize,
    left: f64,
    top: f64,
    width: f64,
}

#[derive(Default)]
pub(crate) struct Frames(RefCell<Vec<Frame>>);

impl Frames {
    fn width(&self, page: usize, rect: [f64; 4]) -> f64 {
        let own = rect[2] - rect[0];
        let mut frames = self.0.borrow_mut();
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
        let document = self.document()?;
        let blocks = document.text_blocks(page);
        let Some(block) = blocks.get(block) else {
            return Ok(style);
        };
        let lines = document.text_lines(page);
        let Some(rows) = rows(block, &lines).filter(|rows| rows.len() > 1) else {
            return Ok(style);
        };
        let flush = rows
            .iter()
            .all(|row| (row.left - block.rect[0]).abs() < EVEN);
        if !flush || matches!(style.align, Some(TextAlign::Center | TextAlign::Right)) {
            return Ok(style);
        }
        if style.width.is_none() {
            style.width = Some(self.frames.width(page, block.rect));
        }
        if style.align.is_none() && justified(&rows, block.rect[2]) {
            style.align = Some(TextAlign::Justify);
        }
        Ok(style)
    }

    pub(crate) fn written(&mut self, edit: Edit) -> Result<(), String> {
        let Edit::EditTextBlock {
            page,
            block,
            text,
            style,
        } = &edit
        else {
            return self.apply(edit);
        };
        if style.align != Some(TextAlign::Justify) || style.underline.is_some() {
            return self.apply(edit);
        }
        let (page, block, text) = (*page, *block, text.clone());
        let evened = BlockStyle {
            align: style.align,
            width: style.width,
            ..BlockStyle::default()
        };
        let plain = BlockStyle {
            align: Some(TextAlign::Left),
            ..style.clone()
        };
        let step = |style| Edit::EditTextBlock {
            page,
            block,
            text: text.clone(),
            style,
        };
        let count = self.document()?.text_blocks(page).len();
        self.apply(Edit::Batch {
            label: "text".into(),
            edits: vec![step(plain), step(evened)],
        })?;
        if self.reads(page, block, count, &text)? {
            return Ok(());
        }
        self.session
            .undo(self.doc)
            .map_err(|error| answers::trouble(&error))?;
        self.apply(edit)
    }

    fn reads(&self, page: usize, block: usize, count: usize, text: &str) -> Result<bool, String> {
        let blocks = self.document()?.text_blocks(page);
        let letters = |text: &str| -> String {
            text.chars()
                .filter(|letter| !letter.is_whitespace())
                .collect()
        };
        Ok(blocks.len() == count
            && blocks
                .get(block)
                .is_some_and(|block| letters(&block.editor_text) == letters(text)))
    }
}
