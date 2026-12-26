use acloud::Result;

use super::feed::{Entry, split};
use super::tree::{Item, Node, Prop, parse};

const SOME_STAMP: &str = "20000101T000000Z";
const LEFT_OUT: [&str; 4] = ["ATTENDEE", "ORGANIZER", "ATTACH", "DTSTAMP"];

fn calmed(event: &mut Node) {
    let is_alarm = |item: &Item| matches!(item, Item::Node(node) if node.name == "VALARM");
    event.items.retain(|item| !is_alarm(item));
    let changed = event.text("LAST-MODIFIED");
    event.retain_props(|prop| !LEFT_OUT.contains(&prop.name.as_str()));
    let stamp = changed.filter(|text| text.len() == SOME_STAMP.len());
    let stamp = stamp.unwrap_or_else(|| SOME_STAMP.to_owned());
    event.push(Prop::new("DTSTAMP", &[], &stamp));
}

fn entry(found: Entry) -> Option<Entry> {
    let mut root = parse(&found.data).ok()?;
    let events = root.nodes_mut().filter(|node| node.name == "VEVENT");
    events.for_each(calmed);
    Some(Entry {
        data: root.render(),
        ..found
    })
}

pub fn subscribed(text: &str) -> Result<Vec<Entry>> {
    let found = split(text)?.objects.into_iter();
    Ok(found.filter_map(entry).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEED: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:a\r\nDTSTAMP:20260301T080000Z\r\nDTSTART:20260301T090000Z\r\nORGANIZER:mailto:cox@example.org\r\nATTENDEE:mailto:ben@example.org\r\nSUMMARY:Training\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT5M\r\nEND:VALARM\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

    #[test]
    fn a_subscribed_event_neither_rings_nor_invites() {
        let found = subscribed(FEED).unwrap();
        let data = &found[0].data;
        assert!(data.contains("SUMMARY:Training"));
        for gone in ["VALARM", "ATTENDEE", "ORGANIZER"] {
            assert!(!data.contains(gone), "{gone}");
        }
    }

    #[test]
    fn the_time_of_asking_is_no_change() {
        let later = FEED.replace("DTSTAMP:20260301", "DTSTAMP:20260302");
        let [one, other] = [FEED, &later].map(|text| subscribed(text).unwrap());
        assert_eq!(one, other);
    }
}
