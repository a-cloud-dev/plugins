use documents_engine::Area;

use super::marks::Ink;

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

pub fn of(ink: Ink) -> Found {
    let Ink {
        dark: mut left,
        width,
        height,
    } = ink;
    let mut open: Vec<usize> = Vec::new();
    let mut parts = Vec::new();
    for from in 0..left.len() {
        if !left[from] {
            continue;
        }
        left[from] = false;
        open.push(from);
        let mut part = Part {
            left: from % width,
            top: from / width,
            right: from % width + 1,
            bottom: from / width + 1,
        };
        while let Some(here) = open.pop() {
            let (x, y) = (here % width, here / width);
            part = part.with(Part {
                left: x,
                top: y,
                right: x + 1,
                bottom: y + 1,
            });
            let near = [
                (x > 0).then(|| here - 1),
                (x + 1 < width).then_some(here + 1),
                here.checked_sub(width),
                Some(here + width),
            ];
            for at in near.into_iter().flatten() {
                if left.get(at).copied().unwrap_or_default() {
                    left[at] = false;
                    open.push(at);
                }
            }
        }
        parts.push(part);
    }
    parts.sort_by_key(|part| part.left);
    Found {
        parts,
        width,
        height,
    }
}
