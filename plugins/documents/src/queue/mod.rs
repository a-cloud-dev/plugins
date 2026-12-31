mod pages;
mod take;

use acloud::prelude::*;

pub use pages::{Drawn, Said, Sure, photo, picture, piece, read, skip, whole, words};
pub use take::{close, is_due_soon, is_out, open, read_again, release, resume, take, try_again};

pub const MOST_PAGES: i64 = 500;
pub const MOST_BYTES: u64 = 30 * 1024 * 1024;

pub mod reason {
    pub const LOCKED: &str = "locked";
    pub const DAMAGED: &str = "damaged";
    pub const LARGE: &str = "large";
    pub const STOPPED: &str = "stopped";
}

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Work {
    Open,
    Words { from: i64, many: i64 },
    Scan { page: i64 },
    Mark { page: i64 },
    Close,
}

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    pub paper: i64,
    pub version: String,
    pub work: Work,
}
