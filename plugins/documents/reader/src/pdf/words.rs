use hayro_interpret::font::{Glyph, GlyphRun};
use hayro_interpret::hayro_cmap::BfString;
use hayro_interpret::kurbo::{BezPath, Point, Rect, Vec2};
use hayro_interpret::{
    BlendMode, ClipPath, Device, DrawMode, DrawProps, Image, ImageDrawProps, SoftMask,
};

const EM: f64 = 1000.0;
const NEW_LINE: f64 = 0.6;
const BACK: f64 = -0.6;
const SPACE: f64 = 0.15;
const APART: f64 = 1.8;
const TWICE: f64 = 0.1;
const LONGEST: usize = 400_000;
const JOINED: [(char, &str); 5] = [
    ('\u{fb00}', "ff"),
    ('\u{fb01}', "fi"),
    ('\u{fb02}', "fl"),
    ('\u{fb03}', "ffi"),
    ('\u{fb04}', "ffl"),
];

struct Pen {
    start: Point,
    end: Point,
    along: Vec2,
    size: f64,
    letter: String,
}

#[derive(Default)]
pub struct Words {
    text: String,
    last: Option<Pen>,
    covered: f64,
    density: f64,
}

impl Words {
    pub fn text(self) -> String {
        let lines = self
            .text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty());
        lines.collect::<Vec<_>>().join("\n")
    }

    pub fn covered(&self, (wide, high): (f64, f64)) -> u8 {
        (self.covered / (wide * high).max(1.0) * 100.0).clamp(0.0, 100.0) as u8
    }

    pub fn density(&self) -> f64 {
        self.density
    }

    fn gap(&self, pen: &Pen) -> Option<&'static str> {
        let Some(last) = &self.last else {
            return Some("");
        };
        let size = last.size.max(pen.size);
        if last.letter == pen.letter && (pen.start - last.start).hypot() < TWICE * size {
            return None;
        }
        let step = pen.start - last.end;
        let forward = step.dot(last.along) / size;
        let raised = last.along.cross(step) / size;
        let is_spaced = self.text.ends_with(char::is_whitespace);
        Some(match () {
            () if raised.abs() > NEW_LINE || forward < BACK => "\n",
            () if forward > APART => "\t",
            () if forward > SPACE && !is_spaced => " ",
            () => "",
        })
    }

    fn put(&mut self, pen: Pen) {
        if let Some(gap) = self.gap(&pen).filter(|_| self.text.len() < LONGEST) {
            self.text.push_str(gap);
            self.text.push_str(&pen.letter);
            self.last = Some(pen);
        }
    }
}

fn letter(found: BfString) -> String {
    let text = match found {
        BfString::Char(one) => one.to_string(),
        BfString::String(several) => several,
    };
    let mut out = String::with_capacity(text.len());
    for one in text.chars() {
        match JOINED.iter().find(|(joined, _)| *joined == one) {
            Some((_, letters)) => out.push_str(letters),
            None if one == '\u{ad}' => out.push('-'),
            None if one.is_control() => out.push(' '),
            None => out.push(one),
        }
    }
    out
}

fn width(glyph: &Glyph<'_>) -> f64 {
    let width = match glyph {
        Glyph::Outline(outline) => outline.advance_width(),
        Glyph::Type3(drawn) => drawn.advance_width(),
    };
    f64::from(width.unwrap_or_default()) / EM
}

impl<'a> Device<'a> for Words {
    fn draw_glyph_run(&mut self, run: &GlyphRun<'_, 'a>, props: DrawProps<'a>, _: &DrawMode) {
        for glyph in run.glyphs() {
            let Some(letter) = glyph.as_unicode().map(letter) else {
                continue;
            };
            let place = props.transform * glyph.transform();
            let start = place * Point::ZERO;
            let across = place * Point::new(EM, 0.0) - start;
            let size = (place * Point::new(0.0, EM) - start).hypot();
            if !(size.is_finite() && size > 0.0 && across.hypot() > 0.0) {
                continue;
            }
            self.put(Pen {
                start,
                end: start + across * width(glyph),
                along: across.normalize(),
                size,
                letter,
            });
        }
    }

    fn draw_image(&mut self, image: Image<'a, '_>, props: ImageDrawProps<'a>) {
        let (wide, high) = (f64::from(image.width()), f64::from(image.height()));
        let place = props
            .transform
            .transform_rect_bbox(Rect::new(0.0, 0.0, wide, high));
        let area = place.area();
        if area.is_finite() && area > 1.0 {
            self.covered += area;
            self.density = self.density.max((wide * high / area).sqrt());
        }
    }

    fn draw_path(&mut self, _: &BezPath, _: DrawProps<'a>, _: &DrawMode) {}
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
