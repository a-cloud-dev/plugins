mod bars;
mod clean;
mod codes;
mod eyes;
mod lean;
mod lines;
mod marks;
mod parts;
#[cfg(test)]
mod tests;

use documents_engine::Area;

pub use codes::labels;
pub use lines::Piece;

pub const DOTS: usize = 200;
pub const PAPER: u8 = 255;
const MARGIN: usize = 4;
const ROOM: usize = 6;
const PARTS: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub grey: Vec<u8>,
    pub width: usize,
    pub height: usize,
}

impl Picture {
    #[must_use]
    pub fn new(grey: Vec<u8>, width: usize, height: usize) -> Option<Self> {
        let is_whole = width.checked_mul(height) == Some(grey.len());
        (is_whole && width >= DOTS / 4 && height >= DOTS / 4).then_some(Self {
            grey,
            width,
            height,
        })
    }
}

pub struct Sheet {
    picture: Picture,
    ink: marks::Ink,
}

#[must_use]
pub fn soft(picture: &mut Picture) -> Option<Vec<u8>> {
    clean::soft(picture)
}

#[must_use]
pub fn lit(picture: Picture, soft: Vec<u8>) -> Picture {
    clean::lit(picture, soft)
}

#[must_use]
pub fn straight(picture: Picture) -> Picture {
    lean::straight(picture)
}

impl Sheet {
    #[must_use]
    pub fn of(picture: Picture) -> Self {
        let ink = marks::Ink::of(&picture);
        Self { picture, ink }
    }

    #[must_use]
    pub fn without_rules(mut self) -> Self {
        self.picture = self.ink.without_rules(self.picture);
        self
    }

    #[must_use]
    pub fn pieces(self) -> (Picture, Vec<Piece>) {
        let Self { mut picture, ink } = self;
        let found = parts::of(ink, &mut picture);
        (picture, lines::pieces(&found))
    }
}

impl Picture {
    #[must_use]
    pub fn strip(&self, area: Area) -> Self {
        let row = |y: usize| {
            let from = y * self.width + area.left;
            &self.grey[from..from + area.width]
        };
        let mut edge: Vec<u8> = [row(area.top), row(area.top + area.height - 1)].concat();
        let middle = edge.len() / 2;
        let paper = *edge.select_nth_unstable(middle).1;
        let (width, height) = (area.width + MARGIN * 2, area.height + MARGIN * 2);
        let mut grey = vec![paper; width * height];
        for y in 0..area.height {
            let from = (y + MARGIN) * width + MARGIN;
            grey[from..from + area.width].copy_from_slice(row(area.top + y));
        }
        Self {
            grey,
            width,
            height,
        }
    }

    #[must_use]
    pub fn larger(&self) -> Self {
        let (width, height) = (
            self.width * 3 / 2 + ROOM * 2,
            self.height * 3 / 2 + ROOM * 2,
        );
        let mut grey = vec![self.grey.first().copied().unwrap_or(PAPER); width * height];
        let place = |at: usize, most: usize| {
            let at = (at * 2 * PARTS + PARTS / 2) / 3;
            let low = at / PARTS;
            (low.min(most - 1), (low + 1).min(most - 1), at % PARTS)
        };
        for y in 0..self.height * 3 / 2 {
            let (upper, lower, down) = place(y, self.height);
            for x in 0..self.width * 3 / 2 {
                let (left, right, over) = place(x, self.width);
                let row = |y: usize| {
                    let row = &self.grey[y * self.width..];
                    usize::from(row[left]) * (PARTS - over) + usize::from(row[right]) * over
                };
                let mixed = row(upper) * (PARTS - down) + row(lower) * down;
                grey[(y + ROOM) * width + x + ROOM] =
                    u8::try_from(mixed / (PARTS * PARTS)).unwrap_or(PAPER);
            }
        }
        Self {
            grey,
            width,
            height,
        }
    }
}
