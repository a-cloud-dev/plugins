mod clean;
mod lean;
mod lines;
mod marks;
mod parts;
#[cfg(test)]
mod tests;

use documents_engine::Area;

pub use lines::Piece;

pub const DOTS: usize = 200;
pub const PAPER: u8 = 255;
const MARGIN: usize = 4;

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
        let Self { picture, ink } = self;
        (picture, lines::pieces(&parts::of(ink)))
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
}
