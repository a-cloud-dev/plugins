mod adopt;
mod error;
mod fields;
mod line;
mod names;
mod node;
mod photo;
mod read;
mod sync;
mod write;

pub use adopt::adopt;
pub use fields::{Address, Fields, Labeled, Patch, check_label, is_label};
pub use line::{Prop, unescape};
pub use names::{composed, shown_name, split};
pub use node::{Node, parse};
pub use photo::{Picture, picture_place, set_picture, take_picture};
pub use read::{fields, first_text, is_private, props};
pub use write::{apply, complete, label, new_card, set_uid};

#[cfg(test)]
mod tests;
