use super::{PAPER, Picture};

const BLOCK: usize = 8;
const WIDE: usize = 12;
const HIGH: usize = 2;
const GAP: usize = 3;
const HOLE: usize = 5;

struct Blocks {
    dark: Vec<bool>,
    across: usize,
    paper: u32,
}

impl Blocks {
    fn of(picture: &Picture) -> Self {
        let (across, down) = (picture.width / BLOCK, picture.height / BLOCK);
        let means: Vec<u32> = (0..across * down)
            .map(|at| mean(picture, at % across, at / across))
            .collect();
        let mut sorted = means.clone();
        sorted.sort_unstable();
        let paper = sorted
            .get(sorted.len() * 3 / 4)
            .copied()
            .unwrap_or_default();
        let mut dark: Vec<bool> = means.iter().map(|mean| mean * 5 < paper * 3).collect();
        for (dark, means) in dark
            .chunks_exact_mut(across)
            .zip(means.chunks_exact(across))
        {
            close(dark, |at| means[at] * 10 < paper * 9);
        }
        Self {
            dark,
            across,
            paper,
        }
    }

    fn bar(&mut self, from: usize) -> Vec<usize> {
        let mut bar = vec![from];
        self.dark[from] = false;
        let mut next = 0;
        while let Some(at) = bar.get(next).copied() {
            next += 1;
            for near in self.near(at) {
                if self.dark[near] {
                    self.dark[near] = false;
                    bar.push(near);
                }
            }
        }
        bar
    }

    fn filled(&self, mut bar: Vec<usize>, is_bar: &mut [bool]) -> Vec<usize> {
        for at in &bar {
            is_bar[*at] = true;
        }
        for at in 0..bar.len() {
            for step in [1, self.across] {
                let next = (1..=HOLE + 1).find(|far| {
                    is_bar
                        .get(bar[at] + far * step)
                        .copied()
                        .unwrap_or_default()
                });
                for far in 1..next.unwrap_or(1) {
                    let hole = bar[at] + far * step;
                    is_bar[hole] = true;
                    bar.push(hole);
                }
            }
        }
        bar
    }

    fn near(&self, at: usize) -> impl Iterator<Item = usize> + use<> {
        let (across, all) = (self.across, self.dark.len());
        let (x, y) = (at % across, at / across);
        (y.saturating_sub(1)..=y + 1).flat_map(move |down| {
            (x.saturating_sub(1)..(x + 2).min(across))
                .map(move |side| down * across + side)
                .filter(move |near| *near < all && *near != at)
        })
    }
}

fn mean(picture: &Picture, x: usize, y: usize) -> u32 {
    let sum: u32 = (0..BLOCK)
        .flat_map(|low| {
            let from = (y * BLOCK + low) * picture.width + x * BLOCK;
            &picture.grey[from..from + BLOCK]
        })
        .map(|grey| u32::from(*grey))
        .sum();
    sum / (BLOCK * BLOCK) as u32
}

fn close(dark: &mut [bool], is_shade: impl Fn(usize) -> bool) {
    let mut last: Option<usize> = None;
    for at in 0..dark.len() {
        if !dark[at] {
            continue;
        }
        if let Some(last) = last {
            let gap = last + 1..at;
            if gap.len() <= GAP && gap.clone().all(&is_shade) {
                dark[gap].fill(true);
            }
        }
        last = Some(at);
    }
}

pub fn turn_bars(picture: &mut Picture) {
    let mut blocks = Blocks::of(picture);
    let mut is_bar = vec![false; blocks.dark.len()];
    for from in 0..blocks.dark.len() {
        if !blocks.dark[from] {
            continue;
        }
        let bar = blocks.bar(from);
        let columns = bar.iter().map(|at| at % blocks.across);
        let left = columns.clone().min().unwrap_or_default();
        let wide = columns.max().unwrap_or_default() + 1 - left;
        if wide < WIDE || bar.len() < wide * HIGH {
            continue;
        }
        let Some(middle) = middle(picture, &bar, (blocks.across, blocks.paper)) else {
            continue;
        };
        let bar = blocks.filled(bar, &mut is_bar);
        for at in &bar {
            each(picture, *at, blocks.across, |grey| {
                *grey = PAPER - grey.abs_diff(middle);
            });
        }
        let paper = u8::try_from(blocks.paper).unwrap_or(PAPER);
        let line = middle / 2 + paper / 2;
        for at in bar.iter().flat_map(|at| blocks.near(*at)) {
            if !is_bar[at] {
                each(picture, at, blocks.across, |grey| {
                    if *grey < line {
                        *grey = paper;
                    }
                });
            }
        }
    }
}

fn each(picture: &mut Picture, at: usize, across: usize, mut change: impl FnMut(&mut u8)) {
    for low in 0..BLOCK {
        let from = (at / across * BLOCK + low) * picture.width + at % across * BLOCK;
        picture.grey[from..from + BLOCK]
            .iter_mut()
            .for_each(&mut change);
    }
}

fn middle(picture: &mut Picture, bar: &[usize], (across, paper): (usize, u32)) -> Option<u8> {
    let mut many = [0_usize; 256];
    for at in bar {
        each(picture, *at, across, |grey| many[usize::from(*grey)] += 1);
    }
    let all = bar.len() * BLOCK * BLOCK;
    let dark: usize = many.iter().take(paper as usize * 3 / 5).sum();
    let mut under = 0;
    let at = many.iter().position(|many| {
        under += many;
        under > all / 2
    })?;
    (dark * 5 >= all * 3).then_some(u8::try_from(at).ok()?)
}
