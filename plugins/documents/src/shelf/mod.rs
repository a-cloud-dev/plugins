mod about;
mod fields;
mod labels;
mod list;
mod passage;
mod screen;
mod text;
mod views;

use acloud::prelude::*;

pub use fields::{Fields, Names, NewRule, confirm, keep_rule, set_fields, tag};
pub use labels::{change_label, drop_label};
pub use screen::{Shelf, screen};
pub use text::text;
pub use views::{drop_view, keep_view};

#[data]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Show {
    #[default]
    All,
    Open,
    Unread,
    Twice,
}

#[data]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Order {
    #[default]
    Newest,
    Oldest,
    Name,
    Added,
}

#[data]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Wanted {
    pub words: String,
    pub sender: Option<i64>,
    pub kind: Option<i64>,
    pub tag: Option<i64>,
    pub place: Option<i64>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub show: Option<Show>,
    pub order: Option<Order>,
    pub part: Option<i64>,
}
