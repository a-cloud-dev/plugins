mod about;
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
pub use fields::{Fields, confirm, is_day, put_tag, set_fields, tag};
pub use labels::{Group, change_label, drop_label, label};
pub use list::{count, find, state};
pub(crate) use list::{mine, said, worded};
pub use nested::{Shape, make_tag, shape_tag, with_inner};
pub use passage::passages;
pub use past::{Was, bring_past, changed, keep_past};
pub use pointed::{Pointed, pointed};
pub use screen::{Shelf, screen};
#[cfg(feature = "assistants")]
pub(crate) use text::paper_of;
pub use text::text;
#[cfg(feature = "assistants")]
pub use told::{Asked, Told, asked, names, told};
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
}

#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Order {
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
    pub class: Option<Class>,
    pub tag: Option<i64>,
    pub place: Option<i64>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub show: Option<Show>,
    pub order: Option<Order>,
    pub part: Option<i64>,
    pub one: Option<i64>,
    pub field: Option<i64>,
    pub holds: Option<String>,
    pub least: Option<String>,
    pub most: Option<String>,
}
