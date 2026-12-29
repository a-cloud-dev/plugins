use acloud::prelude::*;

use super::{FLAGGED, SEEN};

#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    Seen,
    Flagged,
}

impl Sign {
    pub fn word(self) -> String {
        match self {
            Self::Seen => SEEN,
            Self::Flagged => FLAGGED,
        }
        .to_owned()
    }
}

#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Mark(Sign, bool),
    Move,
    Erase,
    Check,
    Make,
}

#[data]
#[derive(Clone, Debug)]
pub struct Order {
    pub wish: i64,
    pub version: i64,
    pub act: Act,
    pub row: i64,
    pub uid: u32,
    pub far: String,
    pub validity: u32,
    pub target: String,
    pub shelf: i64,
    pub via: i64,
}

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Done {
    Well,
    Moved(Option<(u32, u32)>),
    Missing,
    Refused,
    Renewed,
}

#[data]
pub enum Next {
    Order(Order),
    More,
    Nothing,
}
