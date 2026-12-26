use crate::rules::Rule;
use pdfcraft_engine::{RangeStyle, TextBlock, TextLine};
use std::ops::Range;

const DEEP: f64 = 0.35;
const THIN: f64 = 0.15;
const TOUCHING: f64 = 0.12;
const MOST: usize = 1_000_000;

pub(crate) struct Word {
    pub piece: usize,
    pub text: String,
    pub rect: [f64; 4],
}

#[derive(Clone, Copy)]
pub(crate) struct Letter {
    pub left: f64,
    pub right: f64,
    pub level: f64,
    pub tall: f64,
}

impl Letter {
    pub(crate) fn middle(&self) -> f64 {
        f64::midpoint(self.left, self.right)
    }
}

pub(crate) fn seen(text: &str) -> Vec<char> {
    text.chars().filter(|sign| !sign.is_whitespace()).collect()
}

pub(crate) fn around(boxes: &[[f64; 4]]) -> Option<[f64; 4]> {
    boxes.iter().copied().reduce(|a, b| {
        [
            a[0].min(b[0]),
            a[1].min(b[1]),
            a[2].max(b[2]),
            a[3].max(b[3]),
        ]
    })
}

fn joined(inks: &[[f64; 4]], size: f64) -> Vec<[f64; 4]> {
    let mut out: Vec<[f64; 4]> = Vec::new();
    for ink in inks {
        let close = |last: &&mut [f64; 4]| ink[0] - last[2] < size * TOUCHING;
        match out.last_mut().filter(close) {
            Some(last) => {
                last[1] = last[1].min(ink[1]);
                last[2] = last[2].max(ink[2]);
                last[3] = last[3].max(ink[3]);
            }
            None => out.push(*ink),
        }
    }
    out
}

fn split(piece: usize, text: &str, inks: &[[f64; 4]], size: f64) -> Option<Vec<Word>> {
    let texts: Vec<&str> = text.split_whitespace().collect();
    let boxes = match texts.len() == inks.len() {
        true => inks.to_vec(),
        false => joined(inks, size),
    };
    let word = |(text, rect): (&str, [f64; 4])| Word {
        piece,
        text: text.to_owned(),
        rect,
    };
    (texts.len() == boxes.len()).then(|| texts.into_iter().zip(boxes).map(word).collect())
}

pub(crate) fn words(line: &TextLine) -> Vec<Word> {
    let mut by_run = Vec::new();
    for (piece, (text, inks, _)) in line.runs().enumerate() {
        by_run.push(split(piece, text, inks, line.size));
    }
    let by_run: Option<Vec<Vec<Word>>> = by_run.into_iter().collect();
    let whole = seen(&line.text);
    let same = |words: &Vec<Word>| {
        let signs = words.iter().flat_map(|word| word.text.chars());
        signs.eq(whole.iter().copied())
    };
    let by_run = by_run.map(|runs| runs.into_iter().flatten().collect());
    by_run
        .filter(same)
        .or_else(|| split(0, &line.text, &line.ink, line.size))
        .unwrap_or_else(|| {
            vec![Word {
                piece: 0,
                text: line.text.trim().to_owned(),
                rect: line.rect,
            }]
        })
}

pub(crate) fn letters(held: &TextBlock, lines: &[TextLine]) -> Option<Vec<Letter>> {
    let (mut out, mut signs) = (Vec::new(), Vec::new());
    for line in held.rows.iter().flatten().filter_map(|at| lines.get(*at)) {
        for word in words(line) {
            let [left, low, right, high] = word.rect;
            let word = seen(&word.text);
            let step = (right - left) / f64::from(u32::try_from(word.len().max(1)).ok()?);
            let mut from = left;
            for sign in word {
                out.push(Letter {
                    left: from,
                    right: from + step,
                    level: line.baseline()[1],
                    tall: high - low,
                });
                signs.push(sign);
                from += step;
            }
        }
    }
    (signs == seen(&held.editor_text)).then_some(out)
}

pub(crate) fn over(rule: &Rule, letters: &[Letter]) -> Option<Vec<bool>> {
    let under = |letter: &Letter| {
        let deep = letter.level - rule.level;
        (rule.from..rule.to).contains(&letter.middle())
            && (0.0..letter.tall * DEEP).contains(&deep)
            && rule.thick < letter.tall * THIN
    };
    let marked: Vec<bool> = letters.iter().map(under).collect();
    fits(rule.from, rule.to, letters, &marked).then_some(marked)
}

pub(crate) fn fits(from: f64, to: f64, letters: &[Letter], marked: &[bool]) -> bool {
    let chosen = || letters.iter().zip(marked).filter(|(_, is)| **is);
    let left = chosen()
        .map(|(letter, _)| letter.left)
        .fold(f64::MAX, f64::min);
    let right = chosen()
        .map(|(letter, _)| letter.right)
        .fold(f64::MIN, f64::max);
    chosen().next().is_some_and(|(letter, _)| {
        (left - from).abs() < letter.tall * 0.5 && (right - to).abs() < letter.tall * 0.5
    })
}

fn kept(old: &[&str], new: &[&str]) -> Vec<(usize, usize)> {
    let wide = new.len() + 1;
    if old.len().saturating_mul(new.len()) > MOST {
        return Vec::new();
    }
    let mut table = vec![0_u32; (old.len() + 1) * wide];
    let read = |table: &[u32], i: usize, j: usize| table.get(i * wide + j).copied().unwrap_or(0);
    for (i, a) in old.iter().enumerate().rev() {
        for (j, b) in new.iter().enumerate().rev() {
            let best = match a == b {
                true => read(&table, i + 1, j + 1) + 1,
                false => read(&table, i + 1, j).max(read(&table, i, j + 1)),
            };
            if let Some(slot) = table.get_mut(i * wide + j) {
                *slot = best;
            }
        }
    }
    let (mut i, mut j, mut out) = (0, 0, Vec::new());
    while let (Some(a), Some(b)) = (old.get(i), new.get(j)) {
        if a == b {
            out.push((i, j));
            (i, j) = (i + 1, j + 1);
        } else if read(&table, i + 1, j) >= read(&table, i, j + 1) {
            i += 1;
        } else {
            j += 1;
        }
    }
    out
}

fn filled(old: &[char], new: &[char], marks: &[bool], around: bool) -> Vec<bool> {
    let most = old.len().min(new.len());
    let same = |(a, b): &(&char, &char)| a == b;
    let head = old.iter().zip(new).take_while(same).count();
    let tail = old.iter().rev().zip(new.iter().rev()).take_while(same);
    let tail = tail.count().min(most - head);
    let gone = marks.get(head..marks.len() - tail).unwrap_or_default();
    let inside = match gone.is_empty() {
        true => around,
        false => gone.iter().any(|is| *is),
    };
    let mut out = marks.get(..head).unwrap_or_default().to_vec();
    out.resize(new.len() - tail, inside);
    out.extend(marks.get(marks.len() - tail..).unwrap_or_default());
    out
}

pub(crate) fn carried(old: &str, new: &str, marks: &[bool]) -> Vec<bool> {
    let (before, after) = (seen(old), seen(new));
    let olds: Vec<&str> = old.split_whitespace().collect();
    let news: Vec<&str> = new.split_whitespace().collect();
    let starts = |words: &[&str]| -> Vec<usize> {
        let ends = words.iter().scan(0, |at, word| {
            *at += word.chars().count();
            Some(*at)
        });
        std::iter::once(0).chain(ends).collect()
    };
    let (from, to) = (starts(&olds), starts(&news));
    let place = |all: &[usize], at: usize| all.get(at).copied().unwrap_or(0);
    let mut out: Vec<bool> = Vec::new();
    let (mut i, mut j) = (0, 0);
    let ends = std::iter::once((olds.len(), news.len()));
    for (a, b) in kept(&olds, &news).into_iter().chain(ends) {
        let (gap, room) = (
            place(&from, i)..place(&from, a),
            place(&to, j)..place(&to, b),
        );
        let next = marks.get(gap.end).copied().unwrap_or(false);
        let around = next
            && gap
                .start
                .checked_sub(1)
                .is_some_and(|at| marks.get(at) == Some(&true));
        out.extend(filled(
            before.get(gap.clone()).unwrap_or_default(),
            after.get(room).unwrap_or_default(),
            marks.get(gap.clone()).unwrap_or_default(),
            around,
        ));
        let own = gap.end..place(&from, a + 1).max(gap.end);
        out.extend(marks.get(own).unwrap_or_default());
        (i, j) = (a + 1, b + 1);
    }
    out
}

pub(crate) fn stretches(text: &str, marks: &[bool]) -> Vec<Range<usize>> {
    let mut out: Vec<Range<usize>> = Vec::new();
    let mut open = false;
    let signs = text
        .char_indices()
        .filter(|(_, sign)| !sign.is_whitespace());
    for ((at, sign), marked) in signs.zip(marks) {
        let end = at + sign.len_utf8();
        match out.last_mut().filter(|_| open && *marked) {
            Some(last) => last.end = end,
            None if *marked => out.push(at..end),
            None => {}
        }
        open = *marked;
    }
    out
}

pub(crate) fn underlined(
    ranges: &[RangeStyle],
    marks: &[Range<usize>],
    size: usize,
) -> Vec<RangeStyle> {
    let bounds = ranges.iter().map(|style| &style.range).chain(marks);
    let mut edges: Vec<usize> = bounds.flat_map(|range| [range.start, range.end]).collect();
    edges.retain(|edge| *edge <= size);
    edges.sort_unstable();
    edges.dedup();
    let mut out = Vec::new();
    for pair in edges.windows(2) {
        let [start, end] = *pair else { continue };
        let own = ranges.iter().find(|style| style.range.contains(&start));
        let marked = marks.iter().any(|range| range.contains(&start));
        let plain = marked.then(|| crate::raised::plain(start..end));
        let Some(style) = own.cloned().or(plain) else {
            continue;
        };
        out.push(RangeStyle {
            range: start..end,
            underline: if marked { Some(true) } else { style.underline },
            ..style
        });
    }
    out
}
