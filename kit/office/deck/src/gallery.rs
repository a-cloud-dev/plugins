use deckcraft_anim::{transition_frame, uses_slide_parts};
use deckcraft_engine::Target;
use deckcraft_engine::geom::preset::{CATALOG, build};
use deckcraft_engine::icons::{icons, path_data};
use deckcraft_engine::render::{
    Image, RenderOpts, SlideParts, composite_transition, render_layout, render_slide,
};
use serde_json::{Value, json};

use crate::Editor;
use crate::paint::whole;

const SAMPLE: [u32; 2] = [56, 34];
const OLD: [u8; 4] = [196, 201, 212, 255];
const NEW: [u8; 4] = [201, 88, 38, 255];

fn plain(colour: [u8; 4]) -> Image {
    let [width, height] = SAMPLE;
    Image {
        width,
        height,
        pixels: colour.repeat((width * height) as usize),
    }
}

pub fn shapes() -> Value {
    CATALOG
        .iter()
        .map(|item| {
            let size = if item.category.label() == "Lines" { [20.0, 14.0] } else { [20.0, 16.0] };
            let paths: Vec<String> = build(item.name, size[0], size[1], &[])
                .map(|made| made.paths.iter().map(|part| part.path.to_svg()).collect())
                .unwrap_or_default();
            json!({ "name": item.name, "label": item.label, "category": item.category.label(), "paths": paths })
        })
        .collect()
}

pub fn signs() -> Value {
    icons()
        .iter()
        .map(|icon| {
            json!({ "name": icon.name, "label": icon.label, "category": icon.category, "path": path_data(icon.name) })
        })
        .collect()
}

pub fn sample(kind: &str) -> Vec<u8> {
    let (old, new) = (plain(OLD), plain(NEW));
    let layers = transition_frame(kind, "", 0.45, 1.6);
    let parts = uses_slide_parts(kind, "").then(|| SlideParts {
        old_back: Some(plain(OLD)),
        old_content: Some(plain(OLD)),
        new_back: plain(NEW),
        new_content: plain(NEW),
    });
    composite_transition(Some(&old), &new, parts.as_ref(), &layers).to_straight()
}

impl Editor {
    pub fn tried(
        &mut self,
        id: &str,
        params: &Value,
        area: [f64; 4],
        width: u32,
    ) -> Option<Vec<u8>> {
        let (document, target, slide) = self.supposed(id, params)?;
        let page = document.slide_size;
        let [x, y, w, h] = if area[2] > 0.0 {
            area
        } else {
            [0.0, 0.0, page.width, page.height]
        };
        let scale = f64::from(width.clamp(1, 1200)) / w;
        let options = RenderOpts {
            scale,
            offset: (-x * scale, -y * scale),
            size: Some((whole(w * scale), whole(h * scale))),
            ..RenderOpts::default()
        };
        let image = match target {
            Target::Master { master } => render_layout(&document, master, None, &options),
            Target::Layout { master, layout } => {
                render_layout(&document, master, Some(layout), &options)
            }
            _ => render_slide(&document, slide, &options),
        };
        Some(image.to_straight())
    }
}
