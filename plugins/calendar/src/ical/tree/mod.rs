pub use acloud_dav::lines::{Item, Node, Prop, escape, unescape};
use acloud_dav::lines::{Parsed, parse as read};

const MAX_LINES: usize = 400_000;
const MAX_FEED_LINES: usize = 400_000;

pub fn parse(text: &str) -> Parsed<Node> {
    parse_root(text, "VCALENDAR")
}

pub fn parse_feed(text: &str) -> Parsed<Node> {
    read(text, "VCALENDAR", MAX_FEED_LINES)
}

pub fn parse_root(text: &str, root_name: &str) -> Parsed<Node> {
    read(text, root_name, MAX_LINES)
}
