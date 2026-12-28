mod book;
mod cells;
mod fields;
mod lines;
mod names;
mod remarks;
mod sheets;
mod styles;

use std::sync::Arc;

use gridcraft_engine::model::Workbook;
use office_bridge::together::{Merged, Shared};
use serde_json::Value;

pub use book::followed;
pub use cells::differing;
pub use lines::{Axis, Lines};

pub struct Grid;

impl Shared for Grid {
    type Doc = Arc<Workbook>;
    type Apart = names::Names;

    fn change(old: &Self::Doc, new: &Self::Doc) -> Result<Option<Value>, String> {
        book::change(old, new)
    }

    fn changed(old: &Self::Doc, step: &Value) -> Result<Self::Doc, String> {
        book::changed(old, step)
    }

    fn merge(base: &Self::Doc, theirs: &Self::Doc, mine: &Self::Doc) -> Merged<Self::Doc> {
        book::merge(base, theirs, mine)
    }

    fn apart(base: &Self::Doc, theirs: &Self::Doc, mine: &Self::Doc) -> Option<names::Names> {
        names::Names::of(base, theirs, mine)
    }

    fn moved(apart: &names::Names, document: &Self::Doc) -> Result<Self::Doc, String> {
        apart.moved(document)
    }

    fn mark(document: &Self::Doc) -> u64 {
        book::mark(document)
    }
}
