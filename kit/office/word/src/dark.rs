use wordcraft_engine::doc::Document;
use wordcraft_engine::doc::props::Rgb;
use wordcraft_engine::layout::Page;
use wordcraft_engine::layout::display::{Draw, Paint, page_layers};
use wordcraft_engine::render::{RenderOptions, invert_lightness, render_area_to, render_items};
use wordcraft_geom::{Point, Rect};

const ENOUGH: f32 = 4.5;
const STEPS: u8 = 32;

pub(crate) fn render(
    doc: &Document,
    page: &Page,
    area: Rect,
    [width, height]: [u32; 2],
    options: &RenderOptions,
) -> Vec<u8> {
    let bare = Page {
        items: Vec::new(),
        header: Vec::new(),
        footer: Vec::new(),
        reading: Vec::new(),
        ..page.clone()
    };
    let mut pixels = render_area_to(doc, &bare, area, width, height, options).pixels;
    let scale = width as f32 / area.w;
    let part = Rect::new(
        area.x,
        area.y,
        (width as f32 - 0.02) / scale,
        (height as f32 - 0.02) / scale,
    );
    let paper = options.paper_of(doc);
    for (alpha, mut layer) in page_layers(doc, page, &options.display) {
        if layer.is_empty() {
            continue;
        }
        Lift::new(options, paper).all(&mut layer);
        let drawn = render_items(doc, &layer, part, scale, options);
        if (drawn.width, drawn.height) == (width, height) {
            lay_over(&mut pixels, &drawn.pixels, alpha);
        }
    }
    pixels
}

fn lay_over(under: &mut [u8], over: &[u8], alpha: f32) {
    let faded = (alpha.clamp(0.0, 1.0) * 255.0) as u32;
    let (under, _) = under.as_chunks_mut::<4>();
    let (over, _) = over.as_chunks::<4>();
    for (below, above) in under.iter_mut().zip(over) {
        let covered = u32::from(above[3]) * faded / 255;
        if covered == 0 {
            continue;
        }
        for (to, from) in below.iter_mut().zip(above) {
            let kept = u32::from(*to) * (255 - covered) / 255;
            *to = (kept + u32::from(*from) * faded / 255).min(255) as u8;
        }
    }
}

fn light(colour: Rgb) -> f32 {
    let part = |value: u8| {
        let value = f32::from(value) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * part(colour.0) + 0.7152 * part(colour.1) + 0.0722 * part(colour.2)
}

pub(crate) fn contrast(one: Rgb, other: Rgb) -> f32 {
    let (one, other) = (light(one), light(other));
    (one.max(other) + 0.05) / (one.min(other) + 0.05)
}

fn towards(colour: Rgb, end: u8, step: u8) -> Rgb {
    let mixed = |from: u8| {
        let (from, end) = (u32::from(from), u32::from(end));
        ((from * u32::from(STEPS - step) + end * u32::from(step)) / u32::from(STEPS)) as u8
    };
    Rgb(mixed(colour.0), mixed(colour.1), mixed(colour.2))
}

struct Lift<'a> {
    options: &'a RenderOptions,
    paper: Rgb,
    fills: Vec<(Rect, Rgb)>,
}

impl<'a> Lift<'a> {
    fn new(options: &'a RenderOptions, paper: Rgb) -> Self {
        Self {
            options,
            paper,
            fills: Vec::new(),
        }
    }

    fn all(&mut self, items: &mut [Draw]) {
        for item in items {
            self.item(item);
        }
    }

    fn under(&self, x: f32, y: f32) -> Rgb {
        let at = Point::new(x, y);
        let found = self.fills.iter().rev().find(|(rect, _)| rect.contains(at));
        found.map_or(self.paper, |(_, colour)| *colour)
    }

    fn readable(&self, colour: Rgb, ground: Rgb) -> Rgb {
        let shown = self.options.ink(colour);
        if contrast(shown, ground) >= ENOUGH {
            return colour;
        }
        let dark = self.options.dark_paper;
        let end = [dark, 255]
            .into_iter()
            .max_by(|one, other| {
                let gain = |end: u8| contrast(Rgb(end, end, end), ground);
                gain(*one).total_cmp(&gain(*other))
            })
            .unwrap_or(255);
        let lifted = (1..=STEPS)
            .map(|step| towards(shown, end, step))
            .find(|next| contrast(*next, ground) >= ENOUGH)
            .unwrap_or(Rgb(end, end, end));
        self.source(lifted)
    }

    fn source(&self, shown: Rgb) -> Rgb {
        let paper = u32::from(self.options.dark_paper);
        let lowered = |value: u8| {
            (u32::from(value).saturating_sub(paper) * 255 / (255 - paper).max(1)).min(255) as u8
        };
        invert_lightness(Rgb(lowered(shown.0), lowered(shown.1), lowered(shown.2)))
    }

    fn turned(&self, x: f32, y: f32, items: &mut [Draw]) {
        Lift::new(self.options, self.under(x, y)).all(items);
    }

    fn item(&mut self, item: &mut Draw) {
        match item {
            Draw::Fill {
                rect,
                color,
                alpha,
                text_bg: false,
            } if *alpha > 0.5 => self.fills.push((*rect, self.options.ink(*color))),
            Draw::Shape {
                rect,
                fill: Some(Paint::Solid(color, alpha)),
                ..
            } if *alpha > 0.5 => self.fills.push((*rect, self.options.ink(*color))),
            Draw::Glyphs {
                glyphs,
                color,
                size,
                text_bg: None,
                ..
            } => {
                if let Some((_, x, y)) = glyphs.first() {
                    *color = self.readable(*color, self.under(*x + 1.0, *y - *size * 0.3));
                }
            }
            Draw::Line {
                x0,
                y0,
                color,
                text_bg: None,
                ..
            } => {
                let ground = self.under(*x0, *y0);
                if self.options.ink(*color) != ground {
                    *color = self.readable(*color, ground);
                }
            }
            Draw::Figure { draws, .. } => self.all(draws),
            Draw::Clip { items, .. } => self.all(items),
            Draw::Turned { x, y, items, .. } => self.turned(*x, *y, items),
            Draw::Rotated { cx, cy, items, .. } => self.turned(*cx, *cy, items),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_colour_can_be_read_on_a_dark_page_and_on_a_filled_cell() {
        let options = RenderOptions {
            dark: true,
            ..RenderOptions::default()
        };
        let paper = options.ink(Rgb::WHITE);
        let lift = Lift::new(&options, paper);
        for ground in [
            paper,
            options.ink(Rgb(0x1F, 0x38, 0x64)),
            options.ink(Rgb(0xFF, 0xF2, 0xCC)),
        ] {
            for step in 0..216u32 {
                let part = |place: u32| (step / 6u32.pow(place) % 6 * 51) as u8;
                let colour = Rgb(part(0), part(1), part(2));
                let shown = options.ink(lift.readable(colour, ground));
                assert!(contrast(shown, ground) >= 4.3, "{colour:?} on {ground:?}");
            }
        }
    }
}
