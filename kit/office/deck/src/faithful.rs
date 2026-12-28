use std::borrow::Cow;
use std::sync::Arc;

use deckcraft_engine::model::text::Anchor;
use deckcraft_engine::model::{ColorRef, Presentation, SchemeSlot, Shape, Slide};

use crate::Editor;

const COLOURED: [&str; 4] = ["objectColor", "fillColor", "lineColor", "fontColor"];

fn loose(shape: &Shape) -> bool {
    let mut inner = shape.children().iter().filter_map(|one| one.text.as_ref());
    shape.diagram.is_some() && inner.any(|text| text.body.anchor.is_none())
}

fn centre(slide: &mut Slide) {
    for shape in slide.shapes.iter_mut().filter(|shape| loose(shape)) {
        let inner = shape.children_mut().into_iter().flatten();
        for text in inner.filter_map(|one| one.text.as_mut()) {
            text.body.anchor.get_or_insert(Anchor::Middle);
        }
    }
}

pub fn centred(document: Cow<'_, Presentation>) -> Cow<'_, Presentation> {
    let holds = |slide: &Arc<Slide>| slide.shapes.iter().any(loose);
    if !document.slides.iter().any(holds) {
        return document;
    }
    let mut document = document.into_owned();
    for slide in document.slides.iter_mut().filter(|slide| holds(slide)) {
        centre(Arc::make_mut(slide));
    }
    Cow::Owned(document)
}

impl Editor {
    pub(crate) fn coloured(&mut self) -> Result<(), String> {
        let done = self.session.edit(|document, selection| {
            if let Some(slide) = document.slides.get_mut(selection.slide) {
                let motions = Arc::make_mut(slide).animations.iter_mut();
                for motion in motions.filter(|one| COLOURED.contains(&one.effect.as_str())) {
                    let usual = || ColorRef::scheme(SchemeSlot::Accent2);
                    motion.color.get_or_insert_with(usual);
                }
            }
            Ok(())
        });
        done.map_err(|error| error.to_string())
    }
}
