use deckcraft_engine::Target;
use deckcraft_engine::render::{Image, RenderOpts, render_layout, render_slide};
use office_bridge::MAX_SIDE;

use crate::Editor;

fn bytes(image: &Image) -> Option<Vec<u8>> {
    (image.width > 0).then(|| image.to_straight())
}

impl Editor {
    pub fn stage(&self, scale: f64, from: [f64; 2], size: [u32; 2]) -> Option<Vec<u8>> {
        let state = self.state()?;
        let language = self.language;
        let prompt = move |english: &str| language.prompt(english);
        let [width, height] = size.map(|side| side.clamp(1, MAX_SIDE));
        let options = RenderOpts {
            scale: scale.clamp(0.01, 40.0),
            edit: true,
            prompt: Some(&prompt),
            editing_text: state.selection.text.as_ref().map(|text| text.shape),
            offset: (-from[0], -from[1]),
            size: Some((width, height)),
            ..RenderOpts::default()
        };
        let image = match state.selection.target {
            Target::Slides => render_slide(&state.doc, state.selection.slide, &options),
            Target::Master { master } => render_layout(&state.doc, master, None, &options),
            Target::Layout { master, layout } => {
                render_layout(&state.doc, master, Some(layout), &options)
            }
            Target::Handout | Target::NotesMaster => return None,
        };
        bytes(&image)
    }

    pub fn small(&self, slide: usize, width: u32) -> Option<Vec<u8>> {
        let state = self.state()?;
        let options = self.fitted(width)?;
        bytes(&render_slide(&state.doc, slide, &options))
    }

    pub fn pattern(&self, master: usize, layout: Option<usize>, width: u32) -> Option<Vec<u8>> {
        let state = self.state()?;
        let options = RenderOpts {
            edit: true,
            ..self.fitted(width)?
        };
        bytes(&render_layout(&state.doc, master, layout, &options))
    }

    fn fitted(&self, width: u32) -> Option<RenderOpts<'static>> {
        let size = self.state()?.doc.slide_size;
        let width = width.clamp(1, MAX_SIDE);
        let scale = f64::from(width) / size.width;
        let height = whole(size.height * scale);
        Some(RenderOpts {
            scale,
            size: Some((width, height)),
            ..RenderOpts::default()
        })
    }
}

pub fn whole(side: f64) -> u32 {
    let side = side.round().clamp(1.0, f64::from(MAX_SIDE));
    side as u32
}
