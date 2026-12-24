mod guests;
pub mod invited;
mod key;
pub mod plan;
pub mod read;
pub mod standing;

use acloud::events::{About, Names};
use acloud::prelude::*;

pub struct Dates;

impl About for Dates {
    const KIND: &'static str = "calendar";
}

impl Names<Dates> for &str {
    fn subject_id(&self) -> String {
        (*self).to_owned()
    }
}

#[doc = "Dates in a calendar changed."]
#[event]
pub const DATES_CHANGED: Event<Dates>;
