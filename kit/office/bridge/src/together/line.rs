use std::ops::Range;

const MOST_STEPS: usize = 400;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cut {
    pub old: Range<usize>,
    pub new: Range<usize>,
}

pub fn whole_cut<T>(old: &[T], new: &[T], same: impl Fn(&T, &T) -> bool) -> Cut {
    let start = old
        .iter()
        .zip(new)
        .take_while(|(old, new)| same(old, new))
        .count();
    let limit = old.len().min(new.len()) - start;
    let end = old
        .iter()
        .rev()
        .zip(new.iter().rev())
        .take(limit)
        .take_while(|(old, new)| same(old, new))
        .count();
    Cut {
        old: start..old.len() - end,
        new: start..new.len() - end,
    }
}

pub fn cuts<T>(old: &[T], new: &[T], same: impl Fn(&T, &T) -> bool) -> Vec<Cut> {
    let whole = whole_cut(old, new, &same);
    let (start, old_end, new_end) = (whole.old.start, whole.old.end, whole.new.end);
    if start == old_end && start == new_end {
        return Vec::new();
    }
    if start == old_end || start == new_end {
        return vec![whole];
    }
    let inner = Table {
        old: &old[start..old_end],
        new: &new[start..new_end],
        same,
    };
    match inner.matches() {
        Some(pairs) => between(&pairs, start, &whole),
        None => vec![whole],
    }
}

fn between(pairs: &[(usize, usize)], shift: usize, whole: &Cut) -> Vec<Cut> {
    let mut found = Vec::new();
    let (mut old, mut new) = (whole.old.start, whole.new.start);
    let last = (whole.old.end - shift, whole.new.end - shift);
    for (old_at, new_at) in pairs.iter().copied().chain([last]) {
        let (old_at, new_at) = (old_at + shift, new_at + shift);
        if old < old_at || new < new_at {
            found.push(Cut {
                old: old..old_at,
                new: new..new_at,
            });
        }
        old = old_at + 1;
        new = new_at + 1;
    }
    found
}

pub fn cuts_at_edges<T>(
    old: &[T],
    new: &[T],
    same: impl Fn(&T, &T) -> bool,
    apart: impl Fn(&T) -> bool,
) -> Vec<Cut> {
    let mut found = cuts(old, new, &same);
    for at in 0..found.len() {
        let before = at.checked_sub(1).map_or(0, |at| found[at].old.end);
        let after = found.get(at + 1).map_or(old.len(), |cut| cut.old.start);
        let cut = &mut found[at];
        let (text, span) = match (cut.old.is_empty(), cut.new.is_empty()) {
            (false, true) => (old, cut.old.clone()),
            (true, false) => (new, cut.new.clone()),
            _ => continue,
        };
        let room = (cut.old.start - before, after - cut.old.end);
        let (left, right) = slid(text, &span, room, (&same, &apart));
        let slide = |span: &Range<usize>| span.start + right - left..span.end + right - left;
        *cut = Cut {
            old: slide(&cut.old),
            new: slide(&cut.new),
        };
    }
    found
}

fn slid<T>(
    text: &[T],
    span: &Range<usize>,
    room: (usize, usize),
    (same, apart): (impl Fn(&T, &T) -> bool, impl Fn(&T) -> bool),
) -> (usize, usize) {
    let most_left = (0..room.0)
        .take_while(|by| same(&text[span.start - by - 1], &text[span.end - by - 1]))
        .count();
    let most_right = (0..room.1)
        .take_while(|by| same(&text[span.start + by], &text[span.end + by]))
        .count();
    let edge = |at: usize| {
        let near = [at.checked_sub(1), Some(at)];
        let mut near = near.map(|at| at.and_then(|at| text.get(at)));
        usize::from(near.iter_mut().any(|one| one.is_none_or(&apart)))
    };
    let first = span.start - most_left;
    let score = |by: usize| edge(first + by) + edge(first + by + span.len());
    let best = (0..=most_left + most_right)
        .rev()
        .max_by_key(|by| score(*by));
    (most_left, best.unwrap_or(most_left))
}

struct Table<'a, T, F> {
    old: &'a [T],
    new: &'a [T],
    same: F,
}

impl<T, F: Fn(&T, &T) -> bool> Table<'_, T, F> {
    fn matches(&self) -> Option<Vec<(usize, usize)>> {
        let most = (self.old.len() + self.new.len()).min(MOST_STEPS);
        let mut reach = vec![0_usize; 2 * most + 3];
        let mut trace = Vec::new();
        for steps in 0..=most {
            trace.push(reach.clone());
            for lane in (0..=2 * steps).step_by(2) {
                let slot = most + 1 + lane - steps;
                let down = lane == 0 || (lane != 2 * steps && reach[slot - 1] < reach[slot + 1]);
                let from = if down {
                    reach[slot + 1]
                } else {
                    reach[slot - 1] + 1
                };
                let Some((old, new)) = self.slide(from, slot, most) else {
                    continue;
                };
                reach[slot] = old;
                if old >= self.old.len() && new >= self.new.len() {
                    return Some(self.walk_back(&trace, most));
                }
            }
        }
        None
    }

    fn slide(&self, from: usize, slot: usize, most: usize) -> Option<(usize, usize)> {
        let mut old = from;
        let mut new = (old + most + 1).checked_sub(slot)?;
        while let (Some(a), Some(b)) = (self.old.get(old), self.new.get(new)) {
            if !(self.same)(a, b) {
                break;
            }
            old += 1;
            new += 1;
        }
        Some((old, new))
    }

    fn walk_back(&self, trace: &[Vec<usize>], most: usize) -> Vec<(usize, usize)> {
        let (mut old, mut new) = (self.old.len(), self.new.len());
        let mut pairs = Vec::new();
        for (steps, reach) in trace.iter().enumerate().rev() {
            let slot = most + 1 + old - new;
            let lane = slot + steps - most - 1;
            let down = lane == 0 || (lane != 2 * steps && reach[slot - 1] < reach[slot + 1]);
            let before = if down {
                reach[slot + 1]
            } else {
                reach[slot - 1]
            };
            let start = if steps == 0 {
                0
            } else {
                before + usize::from(!down)
            };
            while old > start && new > 0 {
                old -= 1;
                new -= 1;
                pairs.push((old, new));
            }
            if steps > 0 {
                old = before;
                new = if down { new.saturating_sub(1) } else { new };
            }
        }
        pairs.reverse();
        pairs
    }
}

pub fn same_letter(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase())
}

pub fn newest(base: char, theirs: char, mine: char) -> char {
    if mine == base { theirs } else { mine }
}

pub fn moved(cuts: &[Cut], at: usize) -> usize {
    let mut shift = (0, 0);
    for cut in cuts {
        if at < cut.old.start || (at == cut.old.start && !cut.old.is_empty()) {
            break;
        }
        if at < cut.old.end {
            return cut.new.start + (at - cut.old.start).min(cut.new.len());
        }
        shift = (cut.old.end, cut.new.end);
    }
    shift.1 + (at - shift.0)
}

pub fn kept(length: usize, cuts: &[Cut]) -> Vec<Option<usize>> {
    let mut found = Vec::with_capacity(length);
    let (mut old, mut new) = (0, 0);
    for cut in cuts {
        found.extend((0..cut.old.start - old).map(|step| Some(new + step)));
        found.extend(cut.old.clone().map(|_| None));
        (old, new) = (cut.old.end, cut.new.end);
    }
    found.extend((0..length - old).map(|step| Some(new + step)));
    found
}

#[cfg(test)]
#[path = "line_tests.rs"]
mod tests;
