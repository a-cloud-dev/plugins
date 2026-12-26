use chrono::Datelike;

use super::read::{events, start_of};
use super::timezone::add_missing;
use super::tree::Node;

const SOME_YEAR: i32 = 2026;

pub(super) fn finish(mut root: Node) -> String {
    let years = events(&root).filter_map(|event| start_of(event).ok());
    let year = years.map(|start| start.local().year()).min();
    add_missing(&mut root, year.unwrap_or(SOME_YEAR));
    root.render()
}
