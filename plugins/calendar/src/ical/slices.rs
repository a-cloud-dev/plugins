use std::collections::HashMap;

use super::feed::MAX_FEED_EVENTS;

const HEAD: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\n";
const FOOT: &str = "END:VCALENDAR\r\n";

pub struct Slices<'a> {
    pub name: String,
    zones: Vec<&'a str>,
    groups: Vec<(String, Vec<&'a str>)>,
}

struct Open<'a> {
    kind: &'a str,
    start: usize,
    depth: usize,
    uid: String,
}

fn value<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let head = line.get(..name.len())?;
    let rest = line.get(name.len()..)?;
    if !head.eq_ignore_ascii_case(name) || !rest.starts_with([':', ';']) {
        return None;
    }
    rest.split_once(':').map(|(_, value)| value)
}

fn unescaped(text: &str) -> String {
    text.replace("\\,", ",")
        .replace("\\;", ";")
        .replace("\\\\", "\\")
}

impl<'a> Slices<'a> {
    fn add(&mut self, places: &mut HashMap<String, usize>, found: Open<'a>, text: &'a str) {
        if found.kind.eq_ignore_ascii_case("VTIMEZONE") {
            return self.zones.push(text);
        }
        let uid = found.uid.trim().to_owned();
        if !found.kind.eq_ignore_ascii_case("VEVENT") || uid.is_empty() {
            return;
        }
        match places.get(&uid) {
            Some(place) => self.groups[*place].1.push(text),
            None if self.groups.len() < MAX_FEED_EVENTS => {
                places.insert(uid.clone(), self.groups.len());
                self.groups.push((uid, vec![text]));
            }
            None => {}
        }
    }

    pub fn of(text: &'a str) -> Option<Self> {
        let start = text.find("BEGIN:VCALENDAR")?;
        let mut all = Self {
            name: String::new(),
            zones: Vec::new(),
            groups: Vec::new(),
        };
        let mut places = HashMap::new();
        let mut open: Option<Open<'a>> = None;
        let mut is_uid = false;
        let mut at = start;
        for whole in text[start..].split_inclusive('\n') {
            let begin = at;
            at += whole.len();
            let line = whole.trim_end_matches(['\r', '\n']);
            let Some(found) = open.as_mut() else {
                if let Some(kind) = value(line, "BEGIN").filter(|kind| *kind != "VCALENDAR") {
                    open = Some(Open {
                        kind,
                        start: begin,
                        depth: 1,
                        uid: String::new(),
                    });
                } else if let Some(name) = value(line, "X-WR-CALNAME") {
                    all.name = unescaped(name);
                }
                continue;
            };
            if let Some(rest) = line.strip_prefix([' ', '\t']) {
                if is_uid {
                    found.uid.push_str(rest);
                }
                continue;
            }
            is_uid = false;
            if value(line, "BEGIN").is_some() {
                found.depth += 1;
            } else if value(line, "END").is_some() {
                found.depth -= 1;
            } else if let Some(uid) = value(line, "UID").filter(|_| found.depth == 1) {
                uid.clone_into(&mut found.uid);
                is_uid = true;
            }
            if found.depth == 0
                && let Some(done) = open.take()
            {
                let text = &text[done.start..at];
                all.add(&mut places, done, text);
            }
        }
        Some(all)
    }

    pub fn len(&self) -> usize {
        self.groups.len()
    }

    pub fn uids(&self) -> Vec<String> {
        self.groups.iter().map(|(uid, _)| uid.clone()).collect()
    }

    pub fn fitting(&self, from: usize, count: usize, bytes: usize) -> usize {
        let mut sum = 0;
        let sizes = self.groups.iter().skip(from).take(count);
        let fitting = sizes.take_while(|(_, texts)| {
            let is_first = sum == 0;
            sum += texts.iter().map(|text| text.len()).sum::<usize>().max(1);
            is_first || sum <= bytes
        });
        fitting.count()
    }

    pub fn part(&self, from: usize, count: usize) -> String {
        let events = self.groups.iter().skip(from).take(count);
        let events = events.flat_map(|(_, texts)| texts);
        let mut out = HEAD.to_owned();
        self.zones.iter().chain(events).for_each(|text| {
            out.push_str(text);
            if !text.ends_with('\n') {
                out.push_str("\r\n");
            }
        });
        out.push_str(FOOT);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEED: &str = "BEGIN:VCALENDAR\r\nX-WR-CALNAME:Rowing\\, club\r\nBEGIN:VTIMEZONE\r\nTZID:Europe/Berlin\r\nBEGIN:STANDARD\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\nBEGIN:VEVENT\r\nUID:a-very-\r\n long-name\r\nSUMMARY:One\r\nBEGIN:VALARM\r\nUID:alarm\r\nEND:VALARM\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:b\r\nSUMMARY:Two\r\nEND:VEVENT\r\nBEGIN:VTODO\r\nUID:t\r\nEND:VTODO\r\nBEGIN:VEVENT\r\nRECURRENCE-ID:20260301\r\nUID;X=1:a-very-long-name\r\nSUMMARY:Moved\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nSUMMARY:Bare\r\nEND:VEVENT\r\nEND:VCALENDAR";

    #[test]
    fn a_file_is_cut_by_uid_without_reading_the_events() {
        let all = Slices::of(FEED).unwrap();
        assert_eq!(all.name, "Rowing, club");
        assert_eq!(all.uids(), ["a-very-long-name", "b"]);
        let first = all.part(0, 1);
        assert!(first.contains("SUMMARY:One") && first.contains("SUMMARY:Moved"));
        assert!(first.contains("Europe/Berlin") && !first.contains("SUMMARY:Two"));
        assert!(all.part(1, 9).contains("SUMMARY:Two"));
        assert_eq!(all.len(), 2);
        assert_eq!(all.fitting(0, 9, 10), 1);
        assert_eq!(all.fitting(0, 9, 10_000), 2);
        assert_eq!(all.fitting(2, 9, 10_000), 0);
    }

    #[test]
    fn what_is_no_calendar_is_refused_and_a_torn_one_ends_early() {
        assert!(Slices::of("<html>").is_none());
        let torn = Slices::of(&FEED[..FEED.find("SUMMARY:Two").unwrap()]).unwrap();
        assert_eq!(torn.uids(), ["a-very-long-name"]);
    }
}
