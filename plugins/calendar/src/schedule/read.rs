use crate::ical::tree::{Node, parse};

pub fn events(root: &Node) -> impl Iterator<Item = &Node> {
    root.nodes().filter(|node| node.name == "VEVENT")
}

pub fn events_mut(root: &mut Node) -> impl Iterator<Item = &mut Node> {
    root.nodes_mut().filter(|node| node.name == "VEVENT")
}

pub fn head(root: &Node) -> Option<&Node> {
    events(root)
        .find(|node| node.get("RECURRENCE-ID").is_none())
        .or_else(|| events(root).next())
}

pub fn head_text(root: &Node, name: &str) -> String {
    head(root)
        .and_then(|node| node.text(name))
        .unwrap_or_default()
}

pub fn tree(data: Option<&str>) -> Option<Node> {
    parse(data?).ok()
}
