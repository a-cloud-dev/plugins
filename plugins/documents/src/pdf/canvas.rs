use hayro_interpret::font::GlyphRun;
use hayro_interpret::kurbo::{Affine, BezPath, Point, Rect};
use hayro_interpret::{
    BlendMode, ClipPath, Device, DrawMode, DrawProps, Image, ImageDrawProps, SoftMask,
};

use super::Trouble;
use super::images::{Grey, Shown, decoded};
use super::weave::{Field, Weave};
use crate::reading::{DOTS, PAPER, Picture};

const POINTS: f64 = 72.0;
const LARGEST: f64 = 3_900_000.0;
const DENSEST: f64 = 400.0 / POINTS;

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

    pub fn size(&self) -> (usize, usize) {
        (self.width, self.height)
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

    pub fn paint(&mut self, shown: &Shown, transform: Affine) {
        let (wide, high) = (shown.grey.width as f64, shown.grey.height as f64);
        let place = transform.transform_rect_bbox(Rect::new(0.0, 0.0, wide, high));
        if transform.determinant().abs() < f64::EPSILON || !place.is_finite() {
            return;
        }
        let field = Field::new(transform, place, (self.width, self.height));
        if shown.mask.is_none() && field.is_upright() {
            self.copy(&shown.grey, &field);
        } else {
            self.lay(shown, &field);
        }
        self.is_drawn = true;
    }

    fn copy(&mut self, grey: &Grey, field: &Field) {
        let mut weave = Weave::new(field, (grey.width, grey.height), self.width);
        for (number, row) in grey.bytes.chunks_exact(grey.width).enumerate() {
            weave.row(number, row, &mut self.grey);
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
