mod align;
mod apart;
mod diagrams;
mod ids;
mod mark;
mod merge;
mod names;
mod paper;
mod remarks;
mod shapes;
mod tables;
mod texts;

use std::sync::Arc;

use deckcraft_engine::model::Presentation;
use office_bridge::together::{Merged, Shared};
use serde_json::Value;

pub use align::aligned;
pub use tables::cell_place;
pub use texts::follow;

pub struct Deck;

impl Shared for Deck {
    type Doc = Arc<Presentation>;
    type Apart = apart::Apart;

    fn change(old: &Self::Doc, new: &Self::Doc) -> Result<Option<Value>, String> {
        paper::change(old, new)
    }

    fn changed(old: &Self::Doc, step: &Value) -> Result<Self::Doc, String> {
        paper::changed(old, step)
    }

    fn merge(base: &Self::Doc, theirs: &Self::Doc, mine: &Self::Doc) -> Merged<Self::Doc> {
        merge::merge(base, theirs, mine)
    }

    fn apart(base: &Self::Doc, theirs: &Self::Doc, mine: &Self::Doc) -> Option<apart::Apart> {
        apart::Apart::of(base, theirs, mine)
    }

    fn moved(apart: &apart::Apart, document: &Self::Doc) -> Result<Self::Doc, String> {
        Ok(apart.moved(document))
    }

    fn mark(document: &Self::Doc) -> u64 {
        mark::mark(document)
    }
}
