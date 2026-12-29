use std::ops::Range;

use hayro_interpret::font::GlyphRun;
use hayro_interpret::kurbo::{Affine, BezPath, Point, Rect};
use hayro_interpret::{
    BlendMode, ClipPath, Device, DrawMode, DrawProps, Image, ImageDrawProps, SoftMask,
};

use super::Trouble;
use super::images::{Grey, Shown, decoded};
use crate::reading::{DOTS, PAPER, Picture};

const POINTS: f64 = 72.0;
const LARGEST: f64 = 3_900_000.0;
const DENSEST: f64 = 400.0 / POINTS;
const LEANING: f64 = 0.001;

pub fn scale(points: f64, density: f64) -> f64 {
    let usual = DOTS as f64 / POINTS;
    usual
        .max(density.min(DENSEST))
        .min((LARGEST / points.max(1.0)).sqrt())
}

pub struct Canvas {
    grey: Vec<u8>,
    width: usize,
    height: usize,
    trouble: Option<Trouble>,
    is_drawn: bool,
}

impl Canvas {
    pub fn new(width: f64, height: f64) -> Option<Self> {
        let is_sized = (1.0..20_000.0).contains(&width) && (1.0..20_000.0).contains(&height);
        let (width, height) = (width as usize, height as usize);
        is_sized.then(|| Self {
            grey: vec![PAPER; width * height],
            width,
            height,
            trouble: None,
            is_drawn: false,
        })
    }

    pub fn finished(self) -> Result<Picture, Trouble> {
        if let Some(trouble) = self.trouble {
            return Err(trouble);
        }
        if !self.is_drawn {
            return Err(Trouble::Damaged);
        }
        Picture::new(self.grey, self.width, self.height).ok_or(Trouble::Damaged)
    }

    fn paint(&mut self, shown: &Shown, transform: Affine) {
        let (wide, high) = (shown.grey.width as f64, shown.grey.height as f64);
        let place = transform.transform_rect_bbox(Rect::new(0.0, 0.0, wide, high));
        if transform.determinant().abs() < f64::EPSILON || !place.is_finite() {
            return;
        }
        let edge = |value: f64, most: usize| value.clamp(0.0, most as f64) as usize;
        let field = Field {
            across: edge(place.x0.round(), self.width)..edge(place.x1.round(), self.width),
            down: edge(place.y0.round(), self.height)..edge(place.y1.round(), self.height),
            back: transform.inverse(),
        };
        if shown.mask.is_none() && field.is_upright() {
            self.copy(&shown.grey, &field);
        } else {
            self.lay(shown, &field);
        }
        self.is_drawn = true;
    }

    fn copy(&mut self, grey: &Grey, field: &Field) {
        let columns: Vec<[usize; 2]> = field
            .across
            .clone()
            .map(|x| field.column(x, grey))
            .collect();
        for y in field.down.clone() {
            let [one, two] = field.row(y, grey).map(|from| &grey.bytes[from..]);
            let row = y * self.width;
            let out = &mut self.grey[row + field.across.start..row + field.across.end];
            for (out, [left, right]) in out.iter_mut().zip(&columns) {
                let upper = u16::from(one[*left]) + u16::from(one[*right]);
                let lower = u16::from(two[*left]) + u16::from(two[*right]);
                *out = ((upper + lower) / 4) as u8;
            }
        }
    }

    fn lay(&mut self, shown: &Shown, field: &Field) {
        let [a, b, _, _, _, _] = field.back.as_coeffs();
        for y in field.down.clone() {
            let start = field.back * Point::new(field.across.start as f64 + 0.5, y as f64 + 0.5);
            let (mut x, mut low) = (start.x, start.y);
            let row = y * self.width;
            for out in &mut self.grey[row + field.across.start..row + field.across.end] {
                *out = shown.over(x, low, *out);
                x += a;
                low += b;
            }
        }
    }
}

struct Field {
    across: Range<usize>,
    down: Range<usize>,
    back: Affine,
}

impl Field {
    fn is_upright(&self) -> bool {
        let [a, b, c, d, _, _] = self.back.as_coeffs().map(f64::abs);
        b.max(c) < LEANING * a.max(d) || a.max(d) < LEANING * b.max(c)
    }

    fn places(&self, x: f64, y: f64, grey: &Grey) -> (usize, usize) {
        let found = self.back * Point::new(x, y);
        let edge = |value: f64, most: usize| value.clamp(0.0, (most - 1) as f64) as usize;
        (edge(found.x, grey.width), edge(found.y, grey.height))
    }

    fn is_lying(&self) -> bool {
        let [a, b, _, _, _, _] = self.back.as_coeffs();
        b.abs() > a.abs()
    }

    fn column(&self, x: usize, grey: &Grey) -> [usize; 2] {
        [0.25, 0.75].map(|part| {
            let (left, top) = self.places(x as f64 + part, self.down.start as f64, grey);
            if self.is_lying() {
                top * grey.width
            } else {
                left
            }
        })
    }

    fn row(&self, y: usize, grey: &Grey) -> [usize; 2] {
        [0.25, 0.75].map(|part| {
            let (left, top) = self.places(self.across.start as f64, y as f64 + part, grey);
            if self.is_lying() {
                left
            } else {
                top * grey.width
            }
        })
    }
}

impl Shown {
    fn over(&self, x: f64, y: f64, below: u8) -> u8 {
        let Some(grey) = self.grey.at(x, y) else {
            return below;
        };
        let cover = |mask: &Grey| {
            let x = x * mask.width as f64 / self.grey.width as f64;
            let y = y * mask.height as f64 / self.grey.height as f64;
            mask.at(x, y).unwrap_or_default()
        };
        let cover = u32::from(self.mask.as_ref().map_or(PAPER, cover));
        let paper = u32::from(PAPER);
        ((u32::from(grey) * cover + u32::from(below) * (paper - cover)) / paper) as u8
    }
}

impl<'a> Device<'a> for Canvas {
    fn draw_image(&mut self, image: Image<'a, '_>, props: ImageDrawProps<'a>) {
        if self.trouble.is_some() {
            return;
        }
        match decoded(&image) {
            Ok(shown) => self.paint(&shown, props.transform),
            Err(trouble) => self.trouble = Some(trouble),
        }
    }

    fn draw_path(&mut self, _: &BezPath, _: DrawProps<'a>, _: &DrawMode) {}
    fn draw_glyph_run(&mut self, _: &GlyphRun<'_, 'a>, _: DrawProps<'a>, _: &DrawMode) {}
    fn push_clip_path(&mut self, _: &ClipPath) {}
    fn push_transparency_group(
        &mut self,
        _: f32,
        _: Option<SoftMask<'a>>,
        _: BlendMode,
        _: bool,
        _: bool,
    ) {
    }
    fn pop_clip(&mut self) {}
    fn pop_transparency_group(&mut self) {}
}
