use std::ops::Range;

use super::line::{Cut, cuts, cuts_at_edges, kept};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Nobody,
    Them,
    Me,
    Both,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stretch {
    pub by: By,
    pub base: Range<usize>,
    pub theirs: Range<usize>,
    pub mine: Range<usize>,
}

pub enum Woven<'a, T> {
    Added(&'a T),
    Kept([&'a T; 3]),
}

fn walked<'a, T>(
    [base, theirs, mine]: [&'a [T]; 3],
    twin: impl Fn(&T, &T) -> bool,
    [them, me]: [Vec<Cut>; 2],
    mut take: impl FnMut(Woven<'a, T>, Option<usize>),
) {
    let (of_them, of_me) = (kept(base.len(), &them), kept(base.len(), &me));
    for (at, one) in base.iter().map(Some).chain([None]).enumerate() {
        let put = |cuts: &[Cut]| {
            let cut = cuts.iter().find(|cut| cut.old.start == at);
            cut.map_or(0..0, |cut| cut.new.clone())
        };
        let (added, own) = (put(&them), put(&me));
        let pairs = theirs[added.clone()].iter().zip(&mine[own.clone()]);
        let alike = added.len() == own.len() && pairs.into_iter().all(|(a, b)| twin(a, b));
        for (step, new) in theirs[added].iter().enumerate() {
            take(Woven::Added(new), alike.then_some(own.start + step));
        }
        for place in own.filter(|_| !alike) {
            take(Woven::Added(&mine[place]), Some(place));
        }
        let held = |of: &[Option<usize>]| of.get(at).copied().flatten();
        if let (Some(one), Some(a), Some(b)) = (one, held(&of_them), held(&of_me)) {
            take(Woven::Kept([one, &theirs[a], &mine[b]]), Some(b));
        }
    }
}

pub fn woven<'a, T>(
    all: [&'a [T]; 3],
    (same, twin): (impl Fn(&T, &T) -> bool, impl Fn(&T, &T) -> bool),
    apart: impl Fn(&T) -> bool,
    mut take: impl FnMut(Woven<'a, T>),
) {
    let found = [all[1], all[2]].map(|new| cuts_at_edges(all[0], new, &same, &apart));
    walked(all, twin, found, |step, _| take(step));
}

pub fn lined<T>(old: &[T], new: &[T], same: impl Fn(&T, &T) -> bool) -> Vec<Cut> {
    if old.len() == new.len() {
        return Vec::new();
    }
    cuts(old, new, same)
}

pub fn woven_lines<'a, T>(
    all: [&'a [T]; 3],
    same: impl Fn(&T, &T) -> bool,
    mut take: impl FnMut(Woven<'a, T>),
) {
    let found = [all[1], all[2]].map(|new| lined(all[0], new, &same));
    walked(all, same, found, |step, _| take(step));
}

pub fn landed<T>(
    all: [&[T]; 3],
    (same, twin): (impl Fn(&T, &T) -> bool, impl Fn(&T, &T) -> bool),
    apart: impl Fn(&T) -> bool,
    at: usize,
) -> usize {
    let steps = [all[1], all[2]].map(|new| cuts_at_edges(all[0], new, &same, &apart));
    let (mut passed, mut found) = (0, None);
    walked(all, twin, steps, |_, own| {
        if found.is_none() && own.is_some_and(|own| own >= at) {
            found = Some(passed);
        }
        passed += 1;
    });
    found.unwrap_or(passed)
}

fn meet(a: &Range<usize>, b: &Range<usize>) -> bool {
    if a.is_empty() && b.is_empty() {
        return a.start == b.start;
    }
    if a.is_empty() || b.is_empty() {
        let (gap, wide) = if a.is_empty() { (a, b) } else { (b, a) };
        return wide.start < gap.start && gap.start < wide.end;
    }
    a.start < b.end && b.start < a.end
}

struct Side<'a> {
    cuts: &'a [Cut],
    next: usize,
    old: usize,
    new: usize,
}

impl<'a> Side<'a> {
    fn new(cuts: &'a [Cut]) -> Self {
        Self {
            cuts,
            next: 0,
            old: 0,
            new: 0,
        }
    }

    fn coming(&self) -> Option<&'a Cut> {
        self.cuts.get(self.next)
    }

    fn grow(&mut self, span: &mut Range<usize>) -> bool {
        let Some(cut) = self.coming().filter(|cut| meet(&cut.old, span)) else {
            return false;
        };
        span.start = span.start.min(cut.old.start);
        span.end = span.end.max(cut.old.end);
        self.next += 1;
        true
    }

    fn take(&mut self, span: &Range<usize>) -> Range<usize> {
        let start = self.new + (span.start - self.old);
        let passed = self.cuts[..self.next].last();
        let end = match passed.filter(|cut| cut.old.end >= self.old && cut.new.end >= start) {
            Some(cut) => cut.new.end + (span.end - cut.old.end),
            None => start + span.len(),
        };
        self.old = span.end;
        self.new = end;
        start..end
    }
}

pub fn stretches(length: usize, theirs: &[Cut], mine: &[Cut]) -> Vec<Stretch> {
    let mut found = Vec::new();
    let (mut them, mut me) = (Side::new(theirs), Side::new(mine));
    let mut done = 0;
    loop {
        let first = match (them.coming(), me.coming()) {
            (Some(a), Some(b)) if (b.old.start, b.old.end) < (a.old.start, a.old.end) => b,
            (Some(a), _) => a,
            (None, Some(b)) => b,
            (None, None) => break,
        };
        let mut span = first.old.clone();
        let before = (them.next, me.next);
        while them.grow(&mut span) || me.grow(&mut span) {}
        if done < span.start {
            found.push(stretch(
                By::Nobody,
                done..span.start,
                &mut them,
                &mut me,
                before,
            ));
        }
        let by = match (them.next > before.0, me.next > before.1) {
            (true, true) => By::Both,
            (true, false) => By::Them,
            _ => By::Me,
        };
        let now = (them.next, me.next);
        found.push(stretch(by, span.clone(), &mut them, &mut me, now));
        done = span.end;
    }
    if done < length {
        let now = (them.next, me.next);
        found.push(stretch(By::Nobody, done..length, &mut them, &mut me, now));
    }
    found
}

fn stretch(
    by: By,
    base: Range<usize>,
    them: &mut Side,
    me: &mut Side,
    upto: (usize, usize),
) -> Stretch {
    let after = (them.next, me.next);
    (them.next, me.next) = upto;
    let theirs = them.take(&base);
    let mine = me.take(&base);
    (them.next, me.next) = after;
    Stretch {
        by,
        base,
        theirs,
        mine,
    }
}

pub fn merged<T: Clone>(
    [base, theirs, mine]: [&[T]; 3],
    same: impl Fn(&T, &T) -> bool,
    mut both: impl FnMut(&[T], &[T], &[T]) -> Vec<T>,
) -> Vec<T> {
    let them = cuts(base, theirs, &same);
    let me = cuts(base, mine, &same);
    let mut out = Vec::with_capacity(mine.len().max(theirs.len()));
    for part in stretches(base.len(), &them, &me) {
        match part.by {
            By::Nobody | By::Me => out.extend_from_slice(&mine[part.mine]),
            By::Them => out.extend_from_slice(&theirs[part.theirs]),
            By::Both => {
                let (theirs, mine) = (&theirs[part.theirs], &mine[part.mine]);
                let alike =
                    theirs.len() == mine.len() && theirs.iter().zip(mine).all(|(a, b)| same(a, b));
                if alike {
                    out.extend_from_slice(theirs);
                } else {
                    out.extend(both(&base[part.base], theirs, mine));
                }
            }
        }
    }
    out
}

pub fn stretch_of<T>(
    [base, theirs, mine]: [&[T]; 3],
    same: impl Fn(&T, &T) -> bool,
    many: impl Fn([&[T]; 3]) -> usize,
    at: usize,
) -> Option<(Stretch, usize)> {
    let them = cuts(base, theirs, &same);
    let me = cuts(base, mine, &same);
    let mut before = 0;
    for part in stretches(base.len(), &them, &me) {
        if part.mine.contains(&at) {
            return Some((part, before));
        }
        before += match part.by {
            By::Nobody | By::Me => part.mine.len(),
            By::Them => part.theirs.len(),
            By::Both => many([&base[part.base], &theirs[part.theirs], &mine[part.mine]]),
        };
    }
    None
}
