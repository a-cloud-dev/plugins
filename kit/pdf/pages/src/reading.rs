use crate::draw::Drawer;
use pdfcraft_render::PageText;
use serde_json::{Value, json};
use std::ops::Range;

const HITS_PER_PAGE: usize = 500;
const AROUND: usize = 36;

#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub page: usize,
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Letter,
    Word,
    Line,
    All,
}

impl Unit {
    pub fn named(name: &str) -> Self {
        match name {
            "word" => Self::Word,
            "line" => Self::Line,
            "all" => Self::All,
            _ => Self::Letter,
        }
    }
}

fn boxes(text: &PageText, range: Range<usize>) -> Vec<[f32; 4]> {
    text.line_rects(range)
        .into_iter()
        .map(|r| [r[0], r[1], r[2] - r[0], r[3] - r[1]])
        .collect()
}

fn widened(text: &PageText, at: usize, unit: Unit) -> (usize, usize) {
    match unit {
        Unit::Letter => (at, at),
        Unit::Word => text.word_at(at).unwrap_or((at, at)),
        Unit::Line => text.line_at(at).unwrap_or((at, at)),
        Unit::All => (0, text.glyphs.len().saturating_sub(1)),
    }
}

fn chosen(text: &PageText, page: usize, from: Spot, to: Spot, unit: Unit) -> Option<Range<usize>> {
    if text.is_empty() {
        return None;
    }
    let last = text.glyphs.len() - 1;
    let first = if page == from.page {
        text.nearest(from.x, from.y)?
    } else {
        0
    };
    let end = if page == to.page {
        text.nearest(to.x, to.y)?
    } else {
        last
    };
    let (low, high) = (first.min(end), first.max(end));
    Some(widened(text, low, unit).0..widened(text, high, unit).1 + 1)
}

impl Drawer {
    pub fn select(&mut self, a: Spot, b: Spot, unit: Unit) -> Result<Value, String> {
        let (from, to) = if a.page <= b.page { (a, b) } else { (b, a) };
        let mut parts = Vec::new();
        let mut words = Vec::new();
        for page in from.page..=to.page.min(self.pages().saturating_sub(1)) {
            let text = self.text(page)?;
            if let Some(range) = chosen(&text, page, from, to, unit) {
                words.push(text.text_of(range.clone()));
                parts.push(json!({ "page": page, "boxes": boxes(&text, range) }));
            }
        }
        Ok(json!({ "parts": parts, "text": words.join("\n") }))
    }

    pub fn read(&mut self, page: usize) -> Result<String, String> {
        Ok(self.text(page)?.plain_text())
    }

    pub fn over_text(&mut self, at: Spot) -> Result<bool, String> {
        Ok(self.text(at.page)?.glyph_at(at.x, at.y).is_some())
    }

    pub fn find(
        &mut self,
        page: usize,
        words: &str,
        exact: bool,
        whole: bool,
    ) -> Result<Value, String> {
        let text = self.text(page)?;
        Ok(json!(hits(
            &text,
            text.find_opts_limited(words, exact, whole, HITS_PER_PAGE)
        )))
    }

    pub fn find_with(
        &mut self,
        page: usize,
        matcher: impl Fn(&[char]) -> Vec<Range<usize>>,
    ) -> Result<Vec<Value>, String> {
        let text = self.text(page)?;
        Ok(hits(&text, text.find_with(matcher)))
    }
}

fn around(text: &PageText, range: &Range<usize>) -> [String; 3] {
    let words = text.text_of(range.clone());
    let start = range.start.saturating_sub(AROUND);
    let end = (range.end + AROUND).min(text.glyphs.len());
    let [before, after] = [
        text.text_of(start..range.end)
            .strip_suffix(&words)
            .map(String::from),
        text.text_of(range.start..end)
            .strip_prefix(&words)
            .map(String::from),
    ];
    [before.unwrap_or_default(), words, after.unwrap_or_default()]
}

fn hits(text: &PageText, ranges: Vec<Range<usize>>) -> Vec<Value> {
    ranges
        .into_iter()
        .map(|range| {
            let [before, words, after] = around(text, &range);
            json!({ "before": before, "words": words, "after": after, "boxes": boxes(text, range) })
        })
        .collect()
}
