use super::fault::{Fault, Outcome};
use crate::ical::tree::{Item, Node, Prop, parse};

const KEPT: [&str; 12] = [
    "UID",
    "DTSTAMP",
    "DTSTART",
    "DTEND",
    "DURATION",
    "RRULE",
    "EXDATE",
    "RDATE",
    "RECURRENCE-ID",
    "SEQUENCE",
    "TRANSP",
    "STATUS",
];

fn event(node: &Node) -> Node {
    let mut copy = Node::new("VEVENT");
    let kept = node
        .props()
        .filter(|prop| KEPT.contains(&prop.name.as_str()));
    kept.for_each(|prop| copy.push(prop.clone()));
    copy.push(Prop::new("SUMMARY", &[], "Busy"));
    copy.push(Prop::new("CLASS", &[], "CONFIDENTIAL"));
    copy
}

pub fn masked(data: &str) -> Outcome<String> {
    let root = parse(data).map_err(|error| Fault::Invalid(error.to_string()))?;
    let mut copy = Node::new("VCALENDAR");
    root.props().for_each(|prop| copy.push(prop.clone()));
    for node in root.nodes() {
        match node.name.as_str() {
            "VTIMEZONE" => copy.items.push(Item::Node(node.clone())),
            "VEVENT" => copy.items.push(Item::Node(event(node))),
            _ => {}
        }
    }
    Ok(copy.render())
}
