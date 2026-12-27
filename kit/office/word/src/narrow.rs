use std::collections::HashMap;
use std::sync::Arc;

use serde_json::{Value, json};
use wordcraft_engine::Session;
use wordcraft_engine::cmd::objects::selected;
use wordcraft_engine::doc::{Block, Blocks, InlineObject, Paragraph, Pos, StyleSheet};
use wordcraft_engine::layout::{DocLayout, NumeralMode, ViewMode};

use crate::Editor;

pub const BOUNDS: &str = "arrange.bounds";

const MARGINS: f32 = 36.0;
const LEAST: f32 = 48.0;
const SLACK: f32 = 0.5;
const OBJECT: char = '\u{fffc}';

#[derive(Default)]
pub struct Narrow {
    made: HashMap<(u64, u32), Arc<Block>>,
    width: u32,
}

struct Shrunk {
    body: Blocks,
    first: Pos,
    wide: f32,
}

fn less(object: &InlineObject, room: f32) -> Option<f32> {
    let resizes = match object {
        InlineObject::Image { .. } | InlineObject::Graphic { .. } => true,
        InlineObject::Shape { story, .. } => story.is_none(),
        InlineObject::Group { canvas, .. } => canvas.is_none(),
        _ => false,
    };
    let (w, h, float) = object.frame().filter(|_| resizes)?;
    let (beside, _) = float.spin_pad(w, h);
    let across = w + 2.0 * beside;
    (across > room + SLACK).then_some(room / across)
}

fn shrink(object: &mut InlineObject, part: f32) {
    let Some((w, h, _)) = object.frame() else {
        return;
    };
    object.set_size(w * part, h * part);
    let floats = object.is_floating();
    if let Some(float) = object.float_mut().filter(|_| floats) {
        float.x = 0.0;
        float.h_align = None;
    }
}

fn room(paragraph: &Paragraph, styles: &StyleSheet, width: f32) -> f32 {
    let shown = styles.resolve_para(&paragraph.props);
    let indents = shown.indent_left + shown.indent_right + shown.indent_first.max(0.0);
    (width - MARGINS - indents.max(0.0)).max(LEAST)
}

fn shrunk(paragraph: &Paragraph, room: f32) -> Option<Paragraph> {
    paragraph
        .objects
        .iter()
        .any(|object| less(object, room).is_some())
        .then(|| {
            let mut copy = paragraph.clone();
            for object in &mut copy.objects {
                if let Some(part) = less(object, room) {
                    shrink(object, part);
                }
            }
            copy.touch();
            copy
        })
}

fn first_of(paragraph: &Paragraph, room: f32) -> Option<(usize, f32)> {
    let places = paragraph.text.match_indices(OBJECT).map(|(at, _)| at);
    places.zip(&paragraph.objects).find_map(|(at, object)| {
        let part = less(object, room)?;
        Some((at, object.frame()?.0 * part))
    })
}

impl Narrow {
    fn body(&mut self, session: &Session) -> Option<Shrunk> {
        let width = session.view.web_width;
        if self.width != width.to_bits() {
            self.width = width.to_bits();
            self.made.clear();
        }
        let mut held = std::mem::take(&mut self.made);
        let mut found: Option<Shrunk> = None;
        for (index, block) in session.doc.body.iter().enumerate() {
            let Some(paragraph) = block.as_para().filter(|one| !one.objects.is_empty()) else {
                continue;
            };
            let room = room(paragraph, &session.doc.styles, width);
            let Some((at, wide)) = first_of(paragraph, room) else {
                continue;
            };
            let key = (paragraph.rev, room.to_bits());
            let Some(small) = held
                .remove(&key)
                .or_else(|| shrunk(paragraph, room).map(|copy| Arc::new(Block::Para(copy))))
            else {
                continue;
            };
            let kept = found.get_or_insert_with(|| Shrunk {
                body: session.doc.body.clone(),
                first: Pos::body(index, at),
                wide,
            });
            if let Some(place) = kept.body.get_mut(index) {
                *place = small.clone();
            }
            self.made.insert(key, small);
        }
        found
    }
}

fn other(numeral: NumeralMode) -> NumeralMode {
    match numeral {
        NumeralMode::Arabic => NumeralMode::System,
        NumeralMode::System => NumeralMode::Arabic,
        kept => kept,
    }
}

fn is_small(layout: &DocLayout, shrunk: &Shrunk) -> bool {
    layout
        .object(&shrunk.first, 0)
        .is_none_or(|hit| hit.rect.w <= shrunk.wide + SLACK)
}

impl Editor {
    pub(crate) fn narrowly<T>(&mut self, act: impl FnOnce(&mut Session, &DocLayout) -> T) -> T {
        let flows = self.session.view.mode == ViewMode::Web;
        let shrunk = flows.then(|| self.narrow.body(&self.session)).flatten();
        let Some(mut shrunk) = shrunk else {
            let layout = self.session.layout();
            return act(&mut self.session, &layout);
        };
        std::mem::swap(&mut self.session.doc.body, &mut shrunk.body);
        let mut layout = self.session.layout();
        if !is_small(&layout, &shrunk) {
            self.session.view.numeral = other(self.session.view.numeral);
            layout = self.session.layout();
        }
        let done = act(&mut self.session, &layout);
        std::mem::swap(&mut self.session.doc.body, &mut shrunk.body);
        done
    }

    pub(crate) fn laid(&mut self) -> Arc<DocLayout> {
        self.narrowly(|session, _| session.layout())
    }

    pub(crate) fn unshrunk(&mut self, params: &Value) -> Option<Value> {
        let (_, object) = selected(&self.session)?;
        let (own, _, _) = object.frame()?;
        let anchor = self.session.sel.anchor.clone();
        let hint = self.session.page_hint;
        let shown = self.laid().object(&anchor, hint)?.rect.w;
        if !self.flows() || shown <= 0.0 || (own - shown).abs() <= SLACK {
            return None;
        }
        let grown = f64::from(own / shown);
        let mut whole = params.clone();
        for side in ["width", "height"] {
            if let Some(size) = params[side].as_f64() {
                whole[side] = json!(size * grown);
            }
        }
        Some(whole)
    }
}
