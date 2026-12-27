use std::collections::HashMap;
use std::io::{self, BufRead};

use acloud::blobs::Blob;
use acloud::prelude::*;

use super::feed::{LARGEST_ENTRY, Split, split};
use super::lines::{Line, Lines};
use super::skipped::Skipped;
use super::tree;

const HEAD: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\n";
const FOOT: &str = "END:VCALENDAR\r\n";
const CALENDAR: &str = "VCALENDAR";
const ZONE: &str = "VTIMEZONE";
const WHOLE: [&str; 5] = ["VEVENT", "VTODO", "VJOURNAL", "VFREEBUSY", ZONE];
const TELLING: [u8; 6] = [b'B', b'E', b'U', b'X', b'M', 0xef];
const MOST_ENTRIES: usize = 50_000;

#[acloud::data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range(u64, u64);

impl Range {
    pub const fn length(self) -> u64 {
        self.1.saturating_sub(self.0)
    }
}

struct Group {
    uid: String,
    spans: Vec<Range>,
}

impl Group {
    fn bytes(&self) -> u64 {
        self.spans.iter().map(|span| span.length()).sum()
    }
}

struct Open {
    kind: &'static str,
    from: u64,
    depth: usize,
    uid: String,
    is_in_uid: bool,
}

pub struct Index {
    pub name: String,
    pub method: String,
    pub is_calendar: bool,
    pub skipped: Skipped,
    pub zones: Vec<Range>,
    kinds: &'static [&'static str],
    groups: Vec<Group>,
    places: HashMap<String, usize>,
    open: Option<Open>,
}

fn value<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let head = line.get(..name.len())?;
    let rest = line.get(name.len()..)?;
    if !head.eq_ignore_ascii_case(name) || !rest.starts_with([':', ';']) {
        return None;
    }
    rest.split_once(':').map(|(_, value)| value.trim())
}

fn joined(spans: &mut Vec<Range>, next: Range) {
    match spans.last_mut() {
        Some(last) if last.1 == next.0 => last.1 = next.1,
        _ => spans.push(next),
    }
}

fn piece(text: &mut String, bytes: &[u8]) {
    text.push_str(&String::from_utf8_lossy(bytes));
    if !text.ends_with('\n') {
        text.push_str("\r\n");
    }
}

pub fn gathered(blob: &Blob, zones: &[Range], spans: &[Range]) -> Result<String> {
    let mut text = HEAD.to_owned();
    for span in zones.iter().chain(spans) {
        let length = u32::try_from(span.length()).map_err(Error::internal)?;
        piece(&mut text, &blob.read(span.0, length)?);
    }
    text.push_str(FOOT);
    Ok(text)
}

fn one_by_one(text: &str, kinds: &'static [&'static str]) -> io::Result<Split> {
    let index = Index::of(text.as_bytes(), kinds)?;
    let slice = |span: &Range| {
        let [from, to] = [span.0, span.1].map(|at| usize::try_from(at).unwrap_or(usize::MAX));
        text.as_bytes().get(from..to).unwrap_or_default()
    };
    let mut head = HEAD.to_owned();
    index
        .zones
        .iter()
        .for_each(|span| piece(&mut head, slice(span)));
    if tree::parse_feed(&format!("{head}{FOOT}")).is_err() {
        HEAD.clone_into(&mut head);
    }
    let mut all = Split {
        skipped: index.skipped,
        ..Split::default()
    };
    for group in &index.groups {
        let mut one = head.clone();
        group
            .spans
            .iter()
            .for_each(|span| piece(&mut one, slice(span)));
        one.push_str(FOOT);
        match split(&one) {
            Ok(found) => all.add(found),
            Err(_) => all.skipped.broken += 1,
        }
    }
    Ok(all)
}

pub fn readable(text: &str, kinds: &'static [&'static str]) -> Result<Split> {
    split(text).or_else(|_| Ok(one_by_one(text, kinds)?))
}

impl Index {
    pub fn of(source: impl BufRead, kinds: &'static [&'static str]) -> io::Result<Self> {
        let mut index = Self {
            name: String::new(),
            method: String::new(),
            is_calendar: false,
            skipped: Skipped::default(),
            kinds,
            zones: Vec::new(),
            groups: Vec::new(),
            places: HashMap::new(),
            open: None,
        };
        let mut lines = Lines::new(source);
        while let Some(line) = lines.next()? {
            index.take(&line);
        }
        index.tear();
        index.places = HashMap::new();
        let all = index.groups.len();
        index
            .groups
            .retain(|group| group.bytes() <= LARGEST_ENTRY as u64);
        index.skipped.large += all - index.groups.len();
        Ok(index)
    }

    fn is_told(&self, line: &[u8]) -> bool {
        match line.first() {
            Some(b' ' | b'\t') => self.open.as_ref().is_some_and(|open| open.is_in_uid),
            Some(first) => TELLING.contains(&first.to_ascii_uppercase()),
            None => false,
        }
    }

    fn take(&mut self, line: &Line<'_>) {
        if !self.is_told(line.text) {
            if let Some(open) = &mut self.open {
                open.is_in_uid = false;
            }
            return;
        }
        let text = String::from_utf8_lossy(line.text);
        let text = text.trim_start_matches('\u{feff}');
        if let Some(rest) = text.strip_prefix([' ', '\t']) {
            if let Some(open) = self.open.as_mut().filter(|open| open.is_in_uid) {
                open.uid.push_str(rest);
            }
        } else if let Some(kind) = value(text, "BEGIN") {
            self.begin(kind, line.from);
        } else if let Some(kind) = value(text, "END") {
            self.end(kind, line.to);
        } else if let Some(open) = &mut self.open {
            let uid = value(text, "UID").filter(|_| open.depth == 1);
            open.is_in_uid = uid.is_some();
            if let Some(uid) = uid {
                uid.clone_into(&mut open.uid);
            }
        } else if let Some(name) = value(text, "X-WR-CALNAME") {
            self.name = tree::unescape(name);
        } else if let Some(method) = value(text, "METHOD") {
            self.method = method.to_ascii_uppercase();
        }
    }

    fn begin(&mut self, kind: &str, from: u64) {
        let whole = WHOLE.iter().find(|one| one.eq_ignore_ascii_case(kind));
        let is_calendar = kind.eq_ignore_ascii_case(CALENDAR);
        if is_calendar || whole.is_some() {
            self.tear();
        }
        self.is_calendar |= is_calendar;
        if let Some(open) = &mut self.open {
            open.is_in_uid = false;
            open.depth += 1;
        } else if let Some(kind) = whole {
            self.open = Some(Open {
                kind,
                from,
                depth: 1,
                uid: String::new(),
                is_in_uid: false,
            });
        }
    }

    fn end(&mut self, kind: &str, to: u64) {
        if kind.eq_ignore_ascii_case(CALENDAR) {
            return self.tear();
        }
        let Some(open) = &mut self.open else {
            return;
        };
        if !open.kind.eq_ignore_ascii_case(kind) {
            open.is_in_uid = false;
            open.depth = open.depth.saturating_sub(1).max(1);
        } else if let Some(open) = self.open.take() {
            self.add(open, to);
        }
    }

    fn tear(&mut self) {
        let torn = self.open.take();
        if torn.is_some_and(|open| self.kinds.contains(&open.kind)) {
            self.skipped.broken += 1;
        }
    }

    fn add(&mut self, open: Open, to: u64) {
        let span = Range(open.from, to);
        if open.kind == ZONE {
            return joined(&mut self.zones, span);
        }
        if !self.kinds.contains(&open.kind) {
            return;
        }
        let uid = open.uid.trim();
        if uid.is_empty() {
            self.skipped.nameless += 1;
        } else if let Some(place) = self.places.get(uid) {
            joined(&mut self.groups[*place].spans, span);
        } else if self.groups.len() == MOST_ENTRIES {
            self.skipped.full += 1;
        } else {
            self.places.insert(uid.to_owned(), self.groups.len());
            self.groups.push(Group {
                uid: uid.to_owned(),
                spans: vec![span],
            });
        }
    }

    pub fn len(&self) -> usize {
        self.groups.len()
    }

    pub fn into_uids(self) -> Vec<String> {
        self.groups.into_iter().map(|group| group.uid).collect()
    }

    pub fn fitting(&self, from: usize, count: usize, bytes: u64) -> usize {
        let mut sum = 0;
        let groups = self.groups.iter().skip(from).take(count);
        let fitting = groups.take_while(|group| {
            let is_first = sum == 0;
            sum += group.bytes();
            is_first || sum <= bytes
        });
        fitting.count()
    }

    pub fn spans(&self, from: usize, count: usize) -> Vec<Range> {
        let mut spans = Vec::new();
        for group in self.groups.iter().skip(from).take(count) {
            group
                .spans
                .iter()
                .for_each(|span| joined(&mut spans, *span));
        }
        spans
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEED: &str = "\u{feff}BEGIN:VCALENDAR\r\nX-WR-CALNAME:Rowing\\, club\r\nBEGIN:VTIMEZONE\r\nTZID:Europe/Berlin\r\nBEGIN:STANDARD\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\nBEGIN:VEVENT\r\nUID:a-very-\r\n long-name\r\nSUMMARY:One\r\nBEGIN:VALARM\r\nUID:alarm\r\nEND:VALARM\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:b\r\nSUMMARY:Two\r\nEND:VEVENT\r\nBEGIN:VTODO\r\nUID:t\r\nEND:VTODO\r\nBEGIN:VEVENT\r\nRECURRENCE-ID:20260301\r\nUID;X=1:a-very-long-name\r\nSUMMARY:Moved\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nSUMMARY:Bare\r\nEND:VEVENT\r\nEND:VCALENDAR";

    fn index(text: &str) -> Index {
        Index::of(text.as_bytes(), &["VEVENT"]).unwrap()
    }

    #[test]
    fn a_file_is_known_by_its_uids_without_holding_it() {
        let all = index(FEED);
        assert!(all.is_calendar);
        assert_eq!((all.name.as_str(), all.zones.len()), ("Rowing, club", 1));
        assert_eq!(all.skipped.nameless, 1);
        assert_eq!(all.groups[0].spans.len(), 2);
        let [small, large] = [10, 10_000].map(|bytes| all.fitting(0, 9, bytes));
        assert_eq!((small, large, all.fitting(2, 9, 10_000)), (1, 2, 0));
        assert_eq!((all.spans(0, 1).len(), all.spans(0, 2).len()), (2, 3));
        assert_eq!(all.into_uids(), ["a-very-long-name", "b"]);
    }

    #[test]
    fn what_has_no_end_is_left_out_and_the_next_one_stays() {
        let torn = index(&FEED.replacen("END:VEVENT\r\n", "", 1));
        assert_eq!(torn.skipped.broken, 1);
        assert_eq!(torn.into_uids(), ["b", "a-very-long-name"]);
        let cut = index(&FEED[..FEED.find("SUMMARY:Two").unwrap()]);
        assert_eq!((cut.skipped.broken, cut.len()), (1, 1));
        assert!(!index("<html>").is_calendar);
    }

    #[test]
    fn a_line_that_cannot_be_read_costs_only_its_event_and_a_bad_zone_none() {
        let odd = FEED.replace("SUMMARY:Two", "SUMMARY Two");
        let odd = odd.replace("TZID:Europe/Berlin", "TZID Europe/Berlin");
        let found = readable(&odd, &["VEVENT"]).unwrap();
        assert_eq!((found.objects.len(), found.skipped.broken), (1, 1));
        assert_eq!(found.objects[0].uid, "a-very-long-name");
    }
}
