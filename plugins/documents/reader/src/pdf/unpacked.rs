use miniz_oxide::inflate::stream::{InflateState, inflate};
use miniz_oxide::{DataFormat, MZFlush};

use super::packing::{Packing, Told};

pub struct Unpacked<'b> {
    packing: Packing,
    packed: &'b [u8],
    state: Box<InflateState>,
    above: Vec<u8>,
    line: Vec<u8>,
    left: usize,
}

impl<'b> Unpacked<'b> {
    pub fn new(packed: &'b [u8], packing: Packing, most: usize) -> Option<Self> {
        let row = packing.is_sound(most).then(|| packing.row())?;
        Some(Self {
            packed,
            state: InflateState::new_boxed(DataFormat::ZLibIgnoreChecksum),
            above: vec![0; row],
            line: vec![0; row],
            left: packing.height,
            packing,
        })
    }

    pub fn rows(&mut self, out: &mut [u8]) -> Option<usize> {
        let many = self.left.min(out.len() / self.packing.width);
        for out in out.chunks_exact_mut(self.packing.width).take(many) {
            self.row()?;
            self.packing.grey(&self.line, out);
        }
        self.left -= many;
        Some(many)
    }

    fn row(&mut self) -> Option<()> {
        std::mem::swap(&mut self.above, &mut self.line);
        let step = self.packing.step();
        let filter = match self.packing.told {
            Told::Plainly => 0,
            Told::ByLeft => 1,
            Told::ByRow => {
                let mut filter = [0];
                self.fill(Part::Filter(&mut filter))?;
                filter[0]
            }
        };
        self.fill(Part::Line)?;
        restore(filter, step, &self.above, &mut self.line)
    }

    fn fill(&mut self, part: Part<'_>) -> Option<()> {
        let mut out = match part {
            Part::Filter(filter) => filter,
            Part::Line => &mut self.line[..],
        };
        while !out.is_empty() {
            let went = inflate(&mut self.state, self.packed, out, MZFlush::None);
            self.packed = &self.packed[went.bytes_consumed..];
            out = &mut out[went.bytes_written..];
            let is_stuck = went.bytes_consumed == 0 && went.bytes_written == 0;
            if !out.is_empty() && (is_stuck || went.status.is_err()) {
                return None;
            }
        }
        Some(())
    }
}

enum Part<'a> {
    Filter(&'a mut [u8]),
    Line,
}

fn restore(filter: u8, step: usize, above: &[u8], line: &mut [u8]) -> Option<()> {
    let step = step.min(line.len());
    match filter {
        0 => {}
        1 => {
            for at in step..line.len() {
                line[at] = line[at].wrapping_add(line[at - step]);
            }
        }
        2 => {
            for (dot, above) in line.iter_mut().zip(above) {
                *dot = dot.wrapping_add(*above);
            }
        }
        3 => {
            for at in 0..line.len() {
                let left = at.checked_sub(step).map_or(0, |at| line[at]);
                line[at] = line[at].wrapping_add(left.midpoint(above[at]));
            }
        }
        4 => {
            for at in 0..step {
                line[at] = line[at].wrapping_add(above[at]);
            }
            for at in step..line.len() {
                let near = nearest(line[at - step], above[at], above[at - step]);
                line[at] = line[at].wrapping_add(near);
            }
        }
        _ => return None,
    }
    Some(())
}

fn nearest(left: u8, above: u8, corner: u8) -> u8 {
    let [a, b, c] = [left, above, corner].map(i16::from);
    let (to_left, to_above) = ((b - c).abs(), (a - c).abs());
    let to_corner = (a + b - c - c).abs();
    if to_left <= to_above && to_left <= to_corner {
        left
    } else if to_above <= to_corner {
        above
    } else {
        corner
    }
}
