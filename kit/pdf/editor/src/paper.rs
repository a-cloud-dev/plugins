use crate::flow::{Row, flowing, rows};
use pdfcraft_engine::{FontFamily, RangeStyle, TextBlock, TextLine};
use std::ops::Range;

const WIDEST: f64 = 1.5;
const STAND_IN: &str = "PC";

pub(crate) struct How {
    pub even: bool,
    pub missing: Vec<(String, char)>,
}

struct Place<'text> {
    words: Range<usize>,
    closed: Range<usize>,
    row: Row<'text>,
}

pub(crate) struct Paper<'text> {
    pub text: String,
    rows: Vec<Place<'text>>,
    runs: Vec<(usize, &'text TextLine)>,
}

impl<'text> Paper<'text> {
    pub(crate) fn of(held: &'text TextBlock, lines: &'text [TextLine]) -> Option<Self> {
        let mut text = flowing(held, lines);
        if text == held.text {
            text.push(' ');
        }
        let (mut from, mut above) = (0, 0);
        let mut places = Vec::new();
        let mut runs: Vec<(usize, &TextLine)> = Vec::new();
        for row in rows(held, lines)? {
            let words = row.text.trim();
            let start = from + text.get(from..)?.find(words)?;
            let shown = above + row.text.find(words)?;
            above += row.text.len() + 1;
            from = start + words.len();
            for (span, line) in &held.spans {
                if span.end > shown && span.start < shown + words.len() {
                    let at = start + span.start.saturating_sub(shown);
                    runs.push((at, lines.get(*line)?));
                }
            }
            places.push(Place {
                words: start..from,
                closed: 0..0,
                row,
            });
        }
        runs.dedup_by(|(_, next), (_, run)| next.font == run.font);
        let mut paper = Self {
            text,
            rows: places,
            runs,
        };
        let main = paper.main();
        let closed = paper.rows.iter().map(|row| paper.closed(&row.words, &main));
        let closed: Vec<Range<usize>> = closed.collect();
        for (row, closed) in paper.rows.iter_mut().zip(closed) {
            row.closed = closed;
        }
        Some(paper)
    }

    fn pieces(&self) -> impl Iterator<Item = (Range<usize>, &'text TextLine)> {
        let ends = self.runs.iter().skip(1).map(|(at, _)| *at);
        let ends = ends.chain([self.text.len()]);
        self.runs
            .iter()
            .zip(ends)
            .map(|((from, run), to)| (*from..to, *run))
    }

    fn main(&self) -> String {
        let mut sums: Vec<(String, usize)> = Vec::new();
        for (piece, run) in self.pieces() {
            let name = stem(run);
            match sums.iter_mut().find(|(held, _)| *held == name) {
                Some((_, sum)) => *sum += piece.len(),
                None => sums.push((name, piece.len())),
            }
        }
        let most = sums.into_iter().max_by_key(|(_, sum)| *sum);
        most.map_or_else(String::new, |(name, _)| name)
    }

    fn closed(&self, row: &Range<usize>, main: &str) -> Range<usize> {
        let within = |piece: Range<usize>| piece.start.max(row.start)..piece.end.min(row.end);
        let pieces: Vec<(Range<usize>, bool)> = self
            .pieces()
            .map(|(piece, run)| (within(piece), stem(run) == main))
            .filter(|(piece, _)| !piece.is_empty())
            .collect();
        let longest = |own: bool| {
            let of = pieces.iter().filter(|(_, held)| *held == own);
            of.flat_map(|(piece, _)| self.words(piece))
                .map(|word| word.len())
                .max()
                .unwrap_or_default()
        };
        let needed = longest(false) * 3;
        if longest(true) >= needed {
            return 0..0;
        }
        for (piece, _) in pieces.iter().filter(|(_, own)| *own) {
            let words: Vec<Range<usize>> = self.words(piece).collect();
            for (at, first) in words.iter().enumerate() {
                let far = words.iter().skip(at).map(|word| word.end);
                let mut far = far.filter(|end| end - first.start >= needed);
                if let Some(end) = far.next() {
                    return first.start..end;
                }
            }
        }
        0..0
    }

    fn words(&self, piece: &Range<usize>) -> impl Iterator<Item = Range<usize>> {
        let mut at = piece.start;
        let held = self.text.get(piece.clone()).unwrap_or_default();
        let each = held.split(' ').map(move |word| {
            let from = at;
            at += word.len() + 1;
            from..from + word.len()
        });
        each.filter(|word| !word.is_empty())
    }

    pub(crate) fn free(&self, right: f64) -> Vec<f64> {
        let last = self.rows.len().saturating_sub(1);
        self.rows
            .iter()
            .enumerate()
            .map(|(at, Place { words, closed, row })| {
                let rest = self.text.get(words.end..).unwrap_or_default();
                let free = right - row.right;
                let gaps = self.gaps(words, closed).count().max(1) as f64;
                let whole = at < last && !rest.starts_with('\n');
                if whole && free.abs() / gaps < row.size * WIDEST {
                    free / gaps
                } else {
                    0.0
                }
            })
            .collect()
    }

    fn gaps(&self, words: &Range<usize>, closed: &Range<usize>) -> impl Iterator<Item = usize> {
        let held = self.text.get(words.clone()).unwrap_or_default();
        let from = words.start;
        let closed = closed.clone();
        held.match_indices(' ')
            .map(move |(gap, _)| from + gap)
            .filter(move |gap| !closed.contains(gap))
    }

    pub(crate) fn stretched(&self, wide: &[f64], lent: bool) -> Vec<RangeStyle> {
        let rows = self.rows.iter().zip(wide);
        let gaps: Vec<(usize, f64)> = rows
            .flat_map(|(row, wide)| {
                self.gaps(&row.words, &row.closed)
                    .map(move |gap| (gap, *wide))
            })
            .collect();
        let mut out = Vec::new();
        for (piece, run) in self.pieces() {
            let mut at = piece.start;
            for (gap, wide) in gaps.iter().filter(|(gap, _)| piece.contains(gap)) {
                let own = set_in(*gap..gap + 1, run, Some(*wide));
                out.push(set_in(at..*gap, run, None));
                out.push(if lent { borrowed(own, run) } else { own });
                at = gap + 1;
            }
            out.push(set_in(at..piece.end, run, None));
        }
        out.retain(|style| !style.range.is_empty());
        out
    }
}

pub(crate) fn fixed(
    text: &str,
    held: &TextBlock,
    lines: &[TextLine],
    how: &How,
) -> Vec<RangeStyle> {
    let mut out: Vec<RangeStyle> = Vec::new();
    for (span, line) in held.edited_spans(text) {
        let Some(run) = home(line, held, lines) else {
            continue;
        };
        for (at, letter) in text.get(span.clone()).unwrap_or_default().char_indices() {
            let range = span.start + at..span.start + at + letter.len_utf8();
            let closed = (how.even && letter == ' ').then_some(0.0);
            let own = set_in(range, run, closed);
            let missing = how
                .missing
                .iter()
                .any(|(font, lacks)| *font == run.font && *lacks == letter);
            let next = if missing { borrowed(own, run) } else { own };
            match out.last_mut().filter(|last| goes_on(last, &next)) {
                Some(last) => last.range.end = next.range.end,
                None => out.push(next),
            }
        }
    }
    out
}

pub(crate) fn lacking(refused: &str) -> Option<(String, char)> {
    let (font, letter) = refused
        .split_once("font resource ")?
        .1
        .split_once(" cannot show U+")?;
    let letter = u32::from_str_radix(letter.trim(), 16).ok()?;
    Some((font.to_owned(), char::from_u32(letter)?))
}

fn stem(run: &TextLine) -> String {
    let name = run
        .base_font
        .split_once('+')
        .map_or(&*run.base_font, |(_, name)| name);
    let name = name.split(['-', ',']).next().unwrap_or(name);
    name.to_lowercase()
}

fn home<'text>(line: usize, held: &TextBlock, lines: &'text [TextLine]) -> Option<&'text TextLine> {
    let run = lines.get(line)?;
    if !run.font.starts_with(STAND_IN) {
        return Some(run);
    }
    let near = held
        .lines
        .iter()
        .filter_map(|at| Some((*at, lines.get(*at)?)));
    let own = near.filter(|(_, other)| {
        !other.font.starts_with(STAND_IN)
            && (other.bold, other.italic) == (run.bold, run.italic)
            && family(other) == family(run)
    });
    let own = own.min_by_key(|(at, _)| at.abs_diff(line));
    own.map(|(_, other)| other).or(Some(run))
}

fn goes_on(last: &RangeStyle, next: &RangeStyle) -> bool {
    let same = RangeStyle {
        range: next.range.clone(),
        ..last.clone()
    };
    last.range.end == next.range.start && same == *next
}

fn family(run: &TextLine) -> FontFamily {
    let name = run.base_font.to_lowercase();
    let of = |names: &[&str]| names.iter().any(|part| name.contains(part));
    if of(&["courier", "mono"]) {
        FontFamily::Courier
    } else if of(&["times", "serif", "roman"]) && !name.contains("sans") {
        FontFamily::Times
    } else {
        FontFamily::Helvetica
    }
}

fn borrowed(space: RangeStyle, run: &TextLine) -> RangeStyle {
    RangeStyle {
        family: Some((family(run), run.bold, run.italic)),
        resource: None,
        ..space
    }
}

fn set_in(range: Range<usize>, run: &TextLine, spacing: Option<f64>) -> RangeStyle {
    RangeStyle {
        range,
        family: None,
        resource: Some(run.font.clone()),
        size: None,
        color: None,
        underline: None,
        char_spacing: spacing,
        scale: None,
    }
}
