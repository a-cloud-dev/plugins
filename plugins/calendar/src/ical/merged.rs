use std::collections::HashSet;

use super::feed::{ENTRIES, FOOT, calendar_node};
use super::lines::Lines;
use super::tree::{self, Node, Prop};

const CALENDAR: &str = "BEGIN:VCALENDAR\r\n";
const ZONE: &str = "VTIMEZONE";

struct Part {
    from: usize,
    depth: usize,
    is_zone: bool,
    is_kept: bool,
}

impl Part {
    fn new(kind: &str, from: usize) -> Self {
        Self {
            from,
            depth: 1,
            is_zone: kind == ZONE,
            is_kept: ENTRIES.contains(&kind),
        }
    }
}

#[derive(Default)]
pub struct Merged {
    zones: HashSet<String>,
}

impl Merged {
    pub fn head(name: &str) -> String {
        let mut root = calendar_node();
        root.push(Prop::new("CALSCALE", &[], "GREGORIAN"));
        if !name.is_empty() {
            root.push(Prop::new("X-WR-CALNAME", &[], &tree::escape(name)));
        }
        let text = root.render();
        text.strip_suffix(FOOT).unwrap_or(&text).to_owned()
    }

    pub const fn with(zones: HashSet<String>) -> Self {
        Self { zones }
    }

    pub fn into_zones(self) -> HashSet<String> {
        self.zones
    }

    pub const fn foot() -> &'static str {
        FOOT
    }

    pub fn add(&mut self, data: &str) -> String {
        self.cut(data).unwrap_or_else(|| self.rendered(data))
    }

    fn cut(&mut self, data: &str) -> Option<String> {
        let body = data.strip_prefix(CALENDAR)?.strip_suffix(FOOT)?;
        let mut kept = String::with_capacity(body.len());
        let mut open: Option<Part> = None;
        let mut lines = Lines::new(body.as_bytes());
        while let Some(line) = lines.next().ok()? {
            let from = usize::try_from(line.from).ok()?;
            let to = usize::try_from(line.to).ok()?;
            if !body.get(from..to)?.ends_with("\r\n") {
                return None;
            }
            if !matches!(line.text.first(), Some(b'B' | b'E' | b'T')) {
                continue;
            }
            let text = str::from_utf8(line.text).unwrap_or_default();
            if let Some(kind) = text.strip_prefix("BEGIN:") {
                match &mut open {
                    Some(part) => part.depth += 1,
                    None => open = Some(Part::new(kind, from)),
                }
            } else if text.starts_with("END:") {
                let part = open.as_mut()?;
                part.depth -= 1;
                if part.depth == 0 {
                    if part.is_kept {
                        kept.push_str(body.get(part.from..to)?);
                    }
                    open = None;
                }
            } else if let (Some(name), Some(part)) = (text.strip_prefix("TZID:"), &mut open) {
                part.is_kept |= part.is_zone && self.zones.insert(name.to_owned());
            }
        }
        open.is_none().then_some(kept)
    }

    fn rendered(&mut self, data: &str) -> String {
        let Ok(root) = tree::parse(data) else {
            return String::new();
        };
        let mut is_new = |zone: &Node| {
            let name = zone.text("TZID").unwrap_or_default();
            zone.name == ZONE && self.zones.insert(name)
        };
        let nodes = root.nodes();
        let kept = nodes.filter(|node| ENTRIES.contains(&node.name.as_str()) || is_new(node));
        kept.map(Node::render).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ZONED: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTIMEZONE\r\nTZID:Europe/Berlin\r\nBEGIN:STANDARD\r\nTZNAME:CET\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\nBEGIN:VEVENT\r\nUID:a\r\nDTSTART;TZID=Europe/Berlin:20260301T090000\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nEND:VALARM\r\nEND:VEVENT\r\nBEGIN:VJOURNAL\r\nUID:j\r\nEND:VJOURNAL\r\nEND:VCALENDAR\r\n";

    #[test]
    fn merging_keeps_each_zone_once_and_every_event_whole() {
        let mut all = Merged::default();
        let parts = all.add(ZONED) + &all.add(ZONED);
        let merged = Merged::head("Team") + &parts + Merged::foot();
        assert!(tree::parse_feed(&merged).is_ok());
        assert_eq!(merged.matches("BEGIN:VTIMEZONE").count(), 1);
        assert_eq!(merged.matches("BEGIN:VEVENT").count(), 2);
        assert_eq!(merged.matches("END:VALARM").count(), 2);
        assert!(merged.contains("X-WR-CALNAME:Team") && !merged.contains("VJOURNAL"));
    }

    #[test]
    fn cut_and_rendered_are_the_same_also_for_what_a_phone_writes_its_own_way() {
        let straight = Merged::default().add(ZONED);
        assert_eq!(straight, Merged::default().rendered(ZONED));
        assert_eq!(
            straight,
            Merged::default().add(&ZONED.replace("\r\n", "\n"))
        );
        let small = ZONED.replace("BEGIN:VCALENDAR", "begin:vcalendar");
        assert_eq!(straight, Merged::default().add(&small));
    }
}
