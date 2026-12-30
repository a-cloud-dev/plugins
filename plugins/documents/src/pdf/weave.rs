use std::ops::Range;

use hayro_interpret::kurbo::{Affine, Point, Rect};

const LEANING: f64 = 0.001;

pub struct Field {
    pub across: Range<usize>,
    pub down: Range<usize>,
    pub back: Affine,
}

impl Field {
    pub fn new(transform: Affine, place: Rect, (width, height): (usize, usize)) -> Self {
        let edge = |value: f64, most: usize| value.round().clamp(0.0, most as f64) as usize;
        Self {
            across: edge(place.x0, width)..edge(place.x1, width),
            down: edge(place.y0, height)..edge(place.y1, height),
            back: transform.inverse(),
        }
    }

    pub fn is_upright(&self) -> bool {
        let [a, b, c, d, _, _] = self.back.as_coeffs().map(f64::abs);
        b.max(c) < LEANING * a.max(d) || a.max(d) < LEANING * b.max(c)
    }

    fn is_lying(&self) -> bool {
        let [a, b, _, _, _, _] = self.back.as_coeffs();
        b.abs() > a.abs()
    }
}

struct Call {
    row: usize,
    line: usize,
    rest: u16,
}

pub struct Weave {
    start: usize,
    along: usize,
    dots: Vec<[usize; 2]>,
    calls: Vec<Call>,
    next: usize,
}

impl Weave {
    pub fn new(field: &Field, (wide, high): (usize, usize), width: usize) -> Self {
        let edge = |value: f64, most: usize| value.clamp(0.0, (most.max(1) - 1) as f64) as usize;
        let corner = (field.across.start as f64, field.down.start as f64);
        let is_lying = field.is_lying();
        let (dots, lines, along, step) = if is_lying {
            (&field.down, &field.across, width, 1)
        } else {
            (&field.across, &field.down, 1, width)
        };
        let found = |at: usize, part: f64, is_across: bool| {
            let at = at as f64 + part;
            let point = if is_across {
                Point::new(at, corner.1)
            } else {
                Point::new(corner.0, at)
            };
            field.back * point
        };
        let quarters = [0.25, 0.75];
        let of_dot = |at: usize| quarters.map(|part| edge(found(at, part, !is_lying).x, wide));
        let of_line = |at: usize| quarters.map(|part| edge(found(at, part, is_lying).y, high));
        let mut calls = Vec::with_capacity(lines.len() * 2);
        for at in lines.clone() {
            let [one, two] = of_line(at);
            let line = (at - lines.start) * step;
            let call = |row, rest| Call { row, line, rest };
            calls.extend([call(one.min(two), 3), call(one.max(two), 0)]);
        }
        calls.sort_by_key(|call| call.row);
        Self {
            start: field.down.start * width + field.across.start,
            along,
            dots: dots.clone().map(of_dot).collect(),
            calls,
            next: 0,
        }
    }

    pub fn row(&mut self, number: usize, row: &[u8], out: &mut [u8]) {
        while let Some(call) = self.calls.get(self.next).filter(|call| call.row <= number) {
            let out = &mut out[self.start + call.line..];
            if self.along == 1 {
                self.lay(call, row, out.iter_mut());
            } else {
                self.lay(call, row, out.iter_mut().step_by(self.along));
            }
            self.next += 1;
        }
    }

    #[inline(always)]
    fn lay<'a>(&self, call: &Call, row: &[u8], line: impl Iterator<Item = &'a mut u8>) {
        if call.rest > 0 {
            for (out, [one, two]) in line.zip(&self.dots) {
                *out = ((u16::from(row[*one]) + u16::from(row[*two]) + call.rest) / 4) as u8;
            }
        } else {
            for (out, [one, two]) in line.zip(&self.dots) {
                *out += ((u16::from(row[*one]) + u16::from(row[*two])) / 4) as u8;
            }
        }
    }
}
