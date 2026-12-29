use documents_engine::Area;

use super::DOTS;
use super::parts::{Found, Part};

const TALLEST: usize = DOTS * 2 / 3;
const WIDEST: usize = DOTS * 2;
const SMALLEST: usize = DOTS / 25;
const SPECK: usize = DOTS / 100;
const LOOK: usize = DOTS / 3;
const ROOM: usize = DOTS / 40;
const LONG: usize = 24;
const LONGEST: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub area: Area,
    pub starts_line: bool,
    pub is_apart: bool,
}

struct Groups(Vec<usize>);

impl Groups {
    fn root(&mut self, mut at: usize) -> usize {
        while self.0[at] != at {
            self.0[at] = self.0[self.0[at]];
            at = self.0[at];
        }
        at
    }

    fn join(&mut self, one: usize, other: usize) {
        let (one, other) = (self.root(one), self.root(other));
        self.0[one] = other;
    }
}

fn is_near(one: &Part, next: &Part) -> bool {
    let low = one.high().min(next.high());
    let high = one.high().max(next.high());
    next.left <= one.right + high * 5 / 4 && one.shared(next) * 2 >= low && high * 2 <= low * 7
}

fn home(small: &Part, letters: &[Part]) -> Option<usize> {
    let away = |letter: &Part| {
        letter
            .left
            .saturating_sub(small.right)
            .max(small.left.saturating_sub(letter.right))
            + letter.top.saturating_sub(small.bottom) * 2
            + small.top.saturating_sub(letter.bottom) * 2
    };
    let from = letters.partition_point(|letter| letter.left + WIDEST / 4 < small.left);
    letters
        .iter()
        .enumerate()
        .skip(from)
        .take_while(|(_, letter)| letter.left < small.right + LOOK / 2)
        .filter(|(_, letter)| {
            let half = letter.high() / 2;
            small.left < letter.right + half
                && letter.left < small.right + half
                && small.bottom + half > letter.top
                && small.top < letter.bottom + letter.high() / 5
        })
        .min_by_key(|(_, letter)| away(letter))
        .map(|(at, _)| at)
}

fn grouped(parts: &[Part]) -> Vec<Vec<Part>> {
    let (letters, small): (Vec<Part>, Vec<Part>) = parts
        .iter()
        .filter(|part| part.high() < TALLEST && part.wide() < WIDEST)
        .partition(|part| part.high() >= SMALLEST);
    let mut groups = Groups((0..letters.len()).collect());
    for (at, one) in letters.iter().enumerate() {
        let next = letters.iter().enumerate().skip(at + 1);
        for (other, _) in next
            .take_while(|(_, next)| next.left <= one.right + LOOK)
            .filter(|(_, next)| is_near(one, next))
        {
            groups.join(at, other);
        }
    }
    let mut all = vec![Vec::new(); letters.len()];
    for (at, letter) in letters.iter().enumerate() {
        all[groups.root(at)].push(*letter);
    }
    for part in small
        .iter()
        .filter(|part| part.high().max(part.wide()) > SPECK)
    {
        if let Some(at) = home(part, &letters) {
            all[groups.root(at)].push(*part);
        }
    }
    all.retain(|group| !group.is_empty());
    for group in &mut all {
        group.sort_by_key(|part| part.left);
    }
    all
}

fn cut(group: &[Part], out: &mut Vec<Part>) {
    let Some(all) = group.iter().copied().reduce(Part::with) else {
        return;
    };
    let is_stroke = group.len() == 1 && all.wide() > all.high() * 8;
    if is_stroke {
        return;
    }
    if all.wide() <= all.high() * LONG {
        out.push(all);
        return;
    }
    let mut reach = 0;
    let mut best = (0, 0);
    for (at, part) in group.iter().enumerate() {
        let place = (part.left - all.left) * 5;
        let gap = part.left.saturating_sub(reach);
        if place > all.wide() && place < all.wide() * 4 && gap > best.0 {
            best = (gap, at);
        }
        reach = reach.max(part.right);
    }
    let is_word_end = best.0 * 4 >= all.high();
    if best.1 == 0 || (!is_word_end && all.wide() < all.high() * LONGEST) {
        out.push(all);
        return;
    }
    let (first, rest) = group.split_at(best.1);
    cut(first, out);
    cut(rest, out);
}

fn rows(mut parts: Vec<Part>) -> Vec<Vec<Part>> {
    parts.sort_by_key(|part| part.top + part.bottom);
    let mut rows: Vec<Vec<Part>> = Vec::new();
    for part in parts {
        let row = rows.last_mut().filter(|row| {
            row.last()
                .is_some_and(|last| last.shared(&part) * 2 > part.high().min(last.high()))
        });
        match row {
            Some(row) => row.push(part),
            None => rows.push(vec![part]),
        }
    }
    for row in &mut rows {
        row.sort_by_key(|part| part.left);
    }
    rows
}

pub fn pieces(found: &Found) -> Vec<Piece> {
    let mut parts = Vec::new();
    for group in grouped(&found.parts) {
        cut(&group, &mut parts);
    }
    let mut out = Vec::with_capacity(parts.len());
    for row in rows(parts) {
        let mut reach = None;
        for part in row {
            out.push(Piece {
                area: part.area(ROOM, found.width, found.height),
                starts_line: reach.is_none(),
                is_apart: reach.is_some_and(|reach| part.left > reach + part.high()),
            });
            reach = Some(part.right);
        }
    }
    out
}
