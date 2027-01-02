mod about;
mod away;
mod fields;
mod labels;
mod list;
mod nested;
mod passage;
mod past;
mod pointed;
mod screen;
mod text;
#[cfg(feature = "assistants")]
mod told;
mod views;

use acloud::prelude::*;

use crate::facts::Class;

pub use about::{About, Field, about};
pub use away::{Away, count_away, set_away};
pub use fields::{Change, Fields, Tagging, confirm, is_day, put_tag, set_fields, tag};
pub use labels::{Group, Groups, Named, change_label, drop_label, folded_names, groups, label};
pub use list::{Hit, count, find, find_from, state};
pub(crate) use list::{bare, mine, worded};
pub use nested::{Shape, make_tag, shape_tag, with_inner};
pub use passage::{Passage, passages};
pub use past::{Was, bring_past, changed, keep_past};
pub use pointed::{Pointed, pointed};
pub use screen::{Shelf, screen};
pub use text::{open_ones, paper_of, text};
#[cfg(feature = "assistants")]
pub use told::{Asked, Told, asked, due_until, names, told};
pub use views::{drop_view, keep_view, views};

#[data]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Show {
    #[default]
    All,
    Open,
    Unread,
    Twice,
    Aside,
    Due,
    Away,
}

#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Order {
    Newest,
    Oldest,
    Name,
    Added,
    Due,
}

#[data]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Wanted {
    pub words: String,
    pub sender: Option<i64>,
    pub kind: Option<i64>,
    pub class: Option<Class>,
    pub tag: Option<i64>,
    pub place: Option<i64>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub show: Option<Show>,
    pub order: Option<Order>,
    pub part: Option<i64>,
    pub one: Option<i64>,
    pub own: Option<String>,
}
