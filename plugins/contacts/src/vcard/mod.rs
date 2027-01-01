mod adopt;
mod carry;
mod fields;
mod names;
mod photo;
mod read;
mod sync;
mod version;
mod write;

pub use acloud_dav::lines::{Node, Prop, escape, unescape};
pub use adopt::adopt;
pub use carry::carry;
pub use fields::{Address, Fields, Labeled, Patch, check_label, is_label};
pub use names::{composed, shown_name, split};
pub use photo::{Picture, picture_place, set_picture, take_picture};
pub use read::{fields, first_text, is_private, props};
pub use version::as_version;
pub use write::{apply, complete, label, new_card, set_uid};

const MAX_LINES: usize = 20_000;

pub fn parse(text: &str) -> acloud_dav::lines::Parsed<Node> {
    acloud_dav::lines::parse(text, "VCARD", MAX_LINES)
}

#[cfg(test)]
mod tests;
