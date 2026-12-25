use std::sync::Arc;

use deckcraft_engine::Target;
use deckcraft_engine::model::{Master, PhType, Presentation, Slide};
use serde_json::{Value, json};

use crate::Editor;

struct Seen {
    slide: Arc<Slide>,
    number: Option<u32>,
    stamp: u64,
}

#[derive(Default)]
pub struct Stamps {
    seen: Vec<Seen>,
    masters: Vec<Arc<Master>>,
    size: [f64; 2],
    footer: String,
    next: u64,
}

fn numbered(document: &Presentation, slide: &Slide, index: usize) -> Option<u32> {
    slide
        .shapes
        .iter()
        .any(|shape| shape.ph_type() == Some(PhType::SlideNum))
        .then(|| document.slide_number(index))
}

impl Stamps {
    fn base(&mut self, document: &Presentation) -> bool {
        let size = [document.slide_size.width, document.slide_size.height];
        let footer = &document.header_footer.footer_text;
        let same = self.size == size
            && self.footer == *footer
            && self.masters.len() == document.masters.len()
            && self
                .masters
                .iter()
                .zip(&document.masters)
                .all(|(old, new)| Arc::ptr_eq(old, new));
        if !same {
            self.masters.clone_from(&document.masters);
            self.size = size;
            self.footer.clone_from(footer);
        }
        same
    }

    pub fn forget(&mut self) {
        self.seen.clear();
    }

    pub fn of(&mut self, document: &Presentation) -> Vec<u64> {
        if !self.base(document) {
            self.seen.clear();
        }
        let old = std::mem::take(&mut self.seen);
        let known = |slide: &Arc<Slide>, index: usize| {
            old.get(index)
                .filter(|seen| Arc::ptr_eq(&seen.slide, slide))
                .or_else(|| old.iter().find(|seen| Arc::ptr_eq(&seen.slide, slide)))
        };
        for (index, slide) in document.slides.iter().enumerate() {
            let number = numbered(document, slide, index);
            let stamp = known(slide, index)
                .filter(|seen| seen.number == number)
                .map(|seen| seen.stamp);
            let stamp = stamp.unwrap_or_else(|| {
                self.next += 1;
                self.next
            });
            self.seen.push(Seen {
                slide: slide.clone(),
                number,
                stamp,
            });
        }
        self.seen.iter().map(|seen| seen.stamp).collect()
    }
}

fn section_of(document: &Presentation, slide: &Slide) -> Option<usize> {
    document
        .sections
        .iter()
        .position(|section| section.slides.first() == Some(&slide.id))
}

pub fn slides(document: &Presentation, stamps: &[u64]) -> Value {
    document
        .slides
        .iter()
        .zip(stamps)
        .map(|(slide, stamp)| {
            json!({
                "id": slide.id,
                "stamp": stamp,
                "hidden": slide.hidden,
                "section": section_of(document, slide),
                "moves": slide.transition.as_ref().is_some_and(|transition| transition.kind != "none"),
                "after": slide.transition.as_ref().and_then(|transition| transition.advance_after_ms),
                "animated": !slide.animations.is_empty(),
                "comments": slide.comments.len(),
            })
        })
        .collect()
}

impl Editor {
    pub fn outline(&self) -> Value {
        let Some(state) = self.state() else {
            return Value::Null;
        };
        let document = &state.doc;
        let titles: Vec<String> = document.slides.iter().map(|slide| slide.title()).collect();
        let sections: Vec<Value> = document
            .sections
            .iter()
            .map(|section| json!({ "name": section.name, "slides": section.slides.len() }))
            .collect();
        let masters: Vec<Value> = document
            .masters
            .iter()
            .map(|master| {
                json!({
                    "name": master.name,
                    "layouts": master.layouts.iter().map(|layout| layout.name.clone()).collect::<Vec<_>>(),
                })
            })
            .collect();
        json!({
            "titles": titles,
            "sections": sections,
            "masters": masters,
            "shows": document.custom_shows.iter().map(|show| show.name.clone()).collect::<Vec<_>>(),
            "master": matches!(state.selection.target, Target::Master { .. } | Target::Layout { .. }),
        })
    }
}
