use std::collections::HashMap;

use acloud::Result;

use super::PRODUCT;
use super::finish::finish;
use super::skipped::Skipped;
use super::tree::{self, Item, Node, Prop};

pub(super) const ENTRIES: [&str; 2] = ["VEVENT", "VTODO"];
pub(super) const FOOT: &str = "END:VCALENDAR\r\n";
pub const LARGEST_ENTRY: usize = 900 * 1024;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Split {
    pub objects: Vec<Entry>,
    pub skipped: Skipped,
}

impl Split {
    pub fn add(&mut self, other: Self) {
        self.objects.extend(other.objects);
        self.skipped = self.skipped.plus(&other.skipped);
    }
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

pub fn split(text: &str) -> Result<Split> {
    let root =
        tree::parse_feed(text).map_err(|error| super::invalid("file", &error.to_string()))?;
    let zones: Vec<&Node> = root
        .nodes()
        .filter(|node| node.name == "VTIMEZONE")
        .collect();
    let mut groups: Vec<(String, Vec<&Node>)> = Vec::new();
    let mut places: HashMap<String, usize> = HashMap::new();
    let mut skipped = Skipped::default();
    for event in root
        .nodes()
        .filter(|node| ENTRIES.contains(&node.name.as_str()))
    {
        let Some(uid) = uid_of(event) else {
            skipped.nameless += 1;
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
            .extend(members.into_iter().map(|event| Item::Node(event.clone())));
        let data = finish(node);
        if data.len() > LARGEST_ENTRY {
            skipped.large += 1;
        } else {
            objects.push(Entry { uid, data });
        }
    }
    Ok(Split { objects, skipped })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEED: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTIMEZONE\r\nTZID:Europe/Berlin\r\nEND:VTIMEZONE\r\nBEGIN:VTIMEZONE\r\nTZID:Asia/Tokyo\r\nEND:VTIMEZONE\r\nBEGIN:VEVENT\r\nUID:a\r\nDTSTART;TZID=Europe/Berlin:20260301T090000\r\nRRULE:FREQ=DAILY\r\nSUMMARY:One\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:a\r\nRECURRENCE-ID;TZID=Europe/Berlin:20260302T090000\r\nDTSTART;TZID=Europe/Berlin:20260302T100000\r\nSUMMARY:Moved\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nDTSTART:20260301T090000Z\r\nSUMMARY:No uid\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:b\r\nDTSTART:20260305T090000Z\r\nSUMMARY:Two\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

    #[test]
    fn a_feed_is_split_by_uid_with_the_zones_it_uses() {
        let split = split(FEED).unwrap();
        assert_eq!(split.skipped.nameless, 1);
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
}
