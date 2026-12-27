pub mod line;
mod room;
pub mod tree;
pub mod weave;

use serde_json::Value;

pub use room::{Held, LIVE, REST, Room, asked};
pub use tree::{Clash, Merged};

pub trait Shared {
    type Doc: Clone;
    type Apart;

    fn change(old: &Self::Doc, new: &Self::Doc) -> Result<Option<Value>, String>;
    fn changed(old: &Self::Doc, step: &Value) -> Result<Self::Doc, String>;
    fn merge(base: &Self::Doc, theirs: &Self::Doc, mine: &Self::Doc) -> Merged<Self::Doc>;
    fn apart(base: &Self::Doc, theirs: &Self::Doc, mine: &Self::Doc) -> Option<Self::Apart>;
    fn moved(apart: &Self::Apart, document: &Self::Doc) -> Result<Self::Doc, String>;
    fn mark(document: &Self::Doc) -> u64;
}
