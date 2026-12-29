use documents_engine::Area;

use super::marks::Ink;
use super::{DOTS, PAPER, Picture};

const HIGH: usize = DOTS * 3 / 20;
const WIDE: usize = DOTS * 3 / 10;
const THIN: usize = 6;
const KEPT: usize = 1 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    pub left: usize,
    pub top: usize,
    pub right: usize,
    pub bottom: usize,
}

impl Part {
    pub fn wide(&self) -> usize {
        self.right - self.left
    }

    pub fn high(&self) -> usize {
        self.bottom - self.top
    }

    pub fn with(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }

    pub fn shared(&self, other: &Self) -> usize {
        self.bottom
            .min(other.bottom)
            .saturating_sub(self.top.max(other.top))
    }

    pub fn area(&self, room: usize, width: usize, height: usize) -> Area {
        let (left, top) = (
            self.left.saturating_sub(room),
            self.top.saturating_sub(room),
        );
        Area {
            left,
            top,
            width: (self.right + room).min(width) - left,
            height: (self.bottom + room).min(height) - top,
        }
    }
}

pub struct Found {
    pub parts: Vec<Part>,
    pub width: usize,
    pub height: usize,
}

struct Flood {
    left: Vec<bool>,
    dark: Vec<bool>,
    width: usize,
    open: Vec<u32>,
    dots: Vec<u32>,
}

impl Flood {
    fn part(&mut self, from: usize) -> Option<Part> {
        let width = self.width;
        self.dots.clear();
        self.visit(from);
        let mut part: Option<Part> = None;
        let mut is_ink = false;
        while let Some(here) = self.open.pop() {
            let here = here as usize;
            let (x, y) = (here % width, here / width);
            is_ink |= self.dark[here];
            let dot = Part {
                left: x,
                top: y,
                right: x + 1,
                bottom: y + 1,
            };
            part = Some(part.map_or(dot, |part| part.with(dot)));
            if x > 0 {
                self.visit(here - 1);
            }
            if x + 1 < width {
                self.visit(here + 1);
            }
            if y > 0 {
                self.visit(here - width);
            }
            self.visit(here + width);
        }
        part.filter(|_| is_ink)
    }

    fn visit(&mut self, at: usize) {
        if !self.left.get(at).copied().unwrap_or_default() {
            return;
        }
        self.left[at] = false;
        let at = u32::try_from(at).unwrap_or(u32::MAX);
        self.open.push(at);
        if self.dots.len() < KEPT {
            self.dots.push(at);
        }
    }

    fn is_frame(&self, part: &Part) -> bool {
        let (wide, high, dots) = (part.wide(), part.high(), self.dots.len());
        let stands = high > HIGH && wide * 5 <= high && dots <= high * THIN;
        let lies = wide > WIDE && high * 5 <= wide && dots <= wide * THIN;
        let is_hollow = wide > HIGH && high > HIGH && dots * 8 < wide * high;
        dots < KEPT && (stands || lies || is_hollow)
    }

    fn erase(&self, picture: &mut Picture) {
        for dot in &self.dots {
            let at = *dot as usize;
            let x = at % self.width;
            let (from, to) = (x.saturating_sub(1), (x + 2).min(self.width));
            let y = at / self.width;
            for row in y.saturating_sub(1)..(y + 2).min(picture.height) {
                picture.grey[row * self.width + from..row * self.width + to].fill(PAPER);
            }
        }
    }
}

pub fn of(ink: Ink, picture: &mut Picture) -> Found {
    let Ink {
        dark,
        faint,
        width,
        height,
    } = ink;
    let mut flood = Flood {
        left: faint,
        dark,
        width,
        open: Vec::new(),
        dots: Vec::new(),
    };
    let mut parts = Vec::new();
    for from in 0..flood.left.len() {
        if !flood.left[from] {
            continue;
        }
        let Some(part) = flood.part(from) else {
            continue;
        };
        if flood.is_frame(&part) {
            flood.erase(picture);
        } else {
            parts.push(part);
        }
    }
    parts.sort_by_key(|part| part.left);
    Found {
        parts,
        width,
        height,
    }
}
