use super::clean::Around;
use super::{DOTS, PAPER, Picture};

const AROUND: usize = DOTS / 6;
const FAINTEST: u8 = 24;
const RULE: usize = DOTS * 3 / 4;
const HOLE: usize = 1;

pub struct Ink {
    pub dark: Vec<bool>,
    pub faint: Vec<bool>,
    pub width: usize,
    pub height: usize,
}

impl Ink {
    pub fn of(picture: &Picture) -> Self {
        let mut depth = vec![0_u8; picture.grey.len()];
        Around::of(picture, AROUND).each(|at, around| {
            let around = u8::try_from(around).unwrap_or(PAPER);
            depth[at] = around.saturating_sub(picture.grey[at]);
        });
        let line = parting(&depth).max(FAINTEST);
        let pale = (line / 5 * 3).max(FAINTEST);
        Self {
            dark: depth.iter().map(|depth| *depth >= line).collect(),
            faint: depth.iter().map(|depth| *depth >= pale).collect(),
            width: picture.width,
            height: picture.height,
        }
    }

    pub fn without_rules(&mut self, mut picture: Picture) -> Picture {
        let (width, height) = (self.width, self.height);
        let mut rules = vec![false; self.dark.len()];
        let lying = Way {
            along: 1,
            across: width,
            long: width,
            wide: height,
        };
        let standing = Way {
            along: width,
            across: 1,
            long: height,
            wide: width,
        };
        for way in [lying, standing] {
            way.mark(&self.dark, &mut rules);
        }
        for at in (0..rules.len()).filter(|at| rules[*at]) {
            self.dark[at] = false;
            self.faint[at] = false;
            picture.grey[at] = PAPER;
        }
        picture
    }
}

struct Way {
    along: usize,
    across: usize,
    long: usize,
    wide: usize,
}

impl Way {
    fn mark(&self, dark: &[bool], rules: &mut [bool]) {
        for line in 1..self.wide.saturating_sub(1) {
            let start = line * self.across;
            let (mut from, mut last) = (0, 0);
            let mut runs = Vec::new();
            for at in 0..self.long {
                let here = start + at * self.along;
                if dark[here] || dark[here - self.across] || dark[here + self.across] {
                    if at > last + HOLE + 1 {
                        runs.push((from, last));
                        from = at;
                    }
                    last = at;
                }
            }
            runs.push((from, last));
            for (from, last) in runs.into_iter().filter(|run| run.1 - run.0 > RULE) {
                self.erase(line, from, last, rules);
            }
        }
    }

    fn erase(&self, line: usize, from: usize, last: usize, rules: &mut [bool]) {
        for at in from..=last {
            let here = line * self.across + at * self.along;
            for near in [here - self.across, here, here + self.across] {
                rules[near] = true;
            }
        }
    }
}

fn parting(depth: &[u8]) -> u8 {
    let mut many = [0_u64; 256];
    for depth in depth {
        many[usize::from(*depth)] += 1;
    }
    let all = depth.len() as f64;
    let sum: f64 = many
        .iter()
        .zip(0_u32..)
        .map(|(many, at)| *many as f64 * f64::from(at))
        .sum();
    let (mut under, mut weight) = (0.0, 0.0);
    let mut best = (0.0, 0_u8);
    for (many, at) in many.iter().zip(0_u8..=u8::MAX) {
        under += *many as f64;
        weight += *many as f64 * f64::from(at);
        if under == 0.0 || under == all {
            continue;
        }
        let apart = weight / under - (sum - weight) / (all - under);
        let clear = under * (all - under) * apart * apart;
        if clear > best.0 {
            best = (clear, at);
        }
    }
    best.1.saturating_add(1)
}
