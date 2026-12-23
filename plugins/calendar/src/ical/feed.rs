use std::collections::{HashMap, HashSet};

use acloud::Result;

use super::PRODUCT;
use super::finish::finish;
use super::tree::{self, Item, Node, Prop};

pub const MAX_FEED_EVENTS: usize = 5_000;
const AGENT: &str = "SCHEDULE-AGENT";
const PEOPLE: [&str; 2] = ["ORGANIZER", "ATTENDEE"];
const MAX_OBJECT_BYTES: usize = 900 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Split {
    pub objects: Vec<Entry>,
    pub skipped: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub uid: String,
    pub data: String,
}

pub(super) fn calendar_node() -> Node {
    let mut root = Node::new("VCALENDAR");
    root.push(Prop::new("VERSION", &[], "2.0"));
    root.push(Prop::new("PRODID", &[], PRODUCT));
    root
}

fn uid_of(event: &Node) -> Option<String> {
    event
        .text("UID")
        .map(|uid| uid.trim().to_owned())
        .filter(|uid| !uid.is_empty())
}

fn unsent(event: &Node) -> Node {
    let quiet = |item: &Item| match item {
        Item::Prop(prop) if PEOPLE.contains(&prop.name.as_str()) => {
            let kept = prop.params.iter().filter(|(name, _)| name != AGENT);
            let mut params: Vec<(&str, &str)> = kept
                .map(|(name, value)| (name.as_str(), value.as_str()))
                .collect();
            params.push((AGENT, "CLIENT"));
            Item::Prop(Prop::new(&prop.name, &params, &prop.value))
        }
        other => other.clone(),
    };
    Node {
        name: event.name.clone(),
        items: event.items.iter().map(quiet).collect(),
    }
}

pub fn split(text: &str) -> Result<Split> {
    let root =
        tree::parse_feed(text).map_err(|error| super::invalid("file", &error.to_string()))?;
    let zones: Vec<&Node> = root
        .nodes()
        .filter(|node| node.name == "VTIMEZONE")
        .collect();
    let mut groups: Vec<(String, Vec<&Node>)> = Vec::new();
    let mut places: HashMap<String, usize> = HashMap::new();
    let mut skipped = 0;
    for event in root.nodes().filter(|node| node.name == "VEVENT") {
        let Some(uid) = uid_of(event) else {
            skipped += 1;
            continue;
        };
        match places.get(&uid) {
            Some(place) => groups[*place].1.push(event),
            None => {
                places.insert(uid.clone(), groups.len());
                groups.push((uid, vec![event]));
            }
        }
    }
    skipped += groups.len().saturating_sub(MAX_FEED_EVENTS);
    groups.truncate(MAX_FEED_EVENTS);
    let mut objects = Vec::new();
    for (uid, members) in groups {
        let mut node = calendar_node();
        let body: String = members.iter().map(|event| event.render()).collect();
        for zone in &zones {
            if zone.text("TZID").is_some_and(|id| body.contains(&id)) {
                node.items.push(Item::Node((*zone).clone()));
            }
        }
        node.items
            .extend(members.into_iter().map(|event| Item::Node(unsent(event))));
        let data = finish(node);
        if data.len() > MAX_OBJECT_BYTES {
            skipped += 1;
        } else {
            objects.push(Entry { uid, data });
        }
    }
    Ok(Split { objects, skipped })
}

pub fn merge(name: &str, objects: &[String]) -> String {
    let parts: Vec<Node> = objects
        .iter()
        .filter_map(|data| tree::parse(data).ok())
        .collect();
    let mut root = calendar_node();
    root.push(Prop::new("CALSCALE", &[], "GREGORIAN"));
    if !name.is_empty() {
        root.push(Prop::new("X-WR-CALNAME", &[], &tree::escape(name)));
    }
    let mut seen = HashSet::new();
    for part in &parts {
        for zone in part.nodes().filter(|node| node.name == "VTIMEZONE") {
            if seen.insert(zone.text("TZID").unwrap_or_default()) {
                root.items.push(Item::Node(zone.clone()));
            }
        }
    }
    for part in &parts {
        for event in part.nodes().filter(|node| node.name == "VEVENT") {
            root.items.push(Item::Node(event.clone()));
        }
    }
    root.render()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEED: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTIMEZONE\r\nTZID:Europe/Berlin\r\nEND:VTIMEZONE\r\nBEGIN:VTIMEZONE\r\nTZID:Asia/Tokyo\r\nEND:VTIMEZONE\r\nBEGIN:VEVENT\r\nUID:a\r\nDTSTART;TZID=Europe/Berlin:20260301T090000\r\nRRULE:FREQ=DAILY\r\nSUMMARY:One\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:a\r\nRECURRENCE-ID;TZID=Europe/Berlin:20260302T090000\r\nDTSTART;TZID=Europe/Berlin:20260302T100000\r\nSUMMARY:Moved\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nDTSTART:20260301T090000Z\r\nSUMMARY:No uid\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:b\r\nDTSTART:20260305T090000Z\r\nSUMMARY:Two\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

    #[test]
    fn a_feed_is_split_by_uid_with_the_zones_it_uses() {
        let split = split(FEED).unwrap();
        assert_eq!(split.skipped, 1);
        assert_eq!(split.objects.len(), 2);
        let first = &split.objects[0];
        assert_eq!(first.uid, "a");
        assert_eq!(first.data.matches("BEGIN:VEVENT").count(), 2);
        assert!(first.data.contains("Europe/Berlin"));
        assert!(!first.data.contains("Asia/Tokyo"));
        assert!(!split.objects[1].data.contains("VTIMEZONE"));
    }

    #[test]
    fn a_zone_the_file_does_not_describe_is_added() {
        let bare = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:a\r\nDTSTART;TZID=Europe/Berlin:20260301T090000\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        let data = split(bare).unwrap().objects.remove(0).data;
        assert_eq!(data.matches("BEGIN:VTIMEZONE").count(), 1);
        assert!(data.contains("TZOFFSETTO:+0200"));
    }

    #[test]
    fn merging_the_parts_keeps_each_zone_once() {
        let split = split(FEED).unwrap();
        let parts: Vec<String> = split
            .objects
            .iter()
            .map(|entry| entry.data.clone())
            .collect();
        let merged = merge(
            "Team",
            &[parts[0].clone(), parts[0].clone(), parts[1].clone()],
        );
        assert_eq!(merged.matches("BEGIN:VTIMEZONE").count(), 1);
        assert_eq!(merged.matches("BEGIN:VEVENT").count(), 5);
        assert!(merged.contains("X-WR-CALNAME:Team"));
    }
}
