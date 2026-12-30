use acloud::prelude::*;
use acloud::search::{self, Batch, Entry};
use acloud::{Subject, Timestamp};
use sha2::{Digest, Sha256};

use crate::around;
use crate::ical::tree::{Node, parse};
use crate::store::{self, Calendar, CalendarDetails, CalendarOwn, Page, Stored};
use crate::work::jobs;

const TITLE_BYTES: usize = 300;
const TEXT_BYTES: usize = 8_000;
const NAMED: usize = 32;
const TOLD: [&str; 2] = ["LOCATION", "DESCRIPTION"];
const PEOPLE: [&str; 2] = ["ORGANIZER", "ATTENDEE"];

pub fn entry_id(calendar: Id, name: &str) -> String {
    let hash = Sha256::digest(name.as_bytes());
    let short: String = hash
        .iter()
        .take(NAMED / 2)
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("{calendar}:{short}")
}

fn within(text: &str, bytes: usize) -> String {
    text[..text.floor_char_boundary(bytes)].to_owned()
}

fn told(root: &Node) -> (String, String) {
    let mains = || {
        root.nodes()
            .filter(|node| matches!(node.name.as_str(), "VEVENT" | "VTODO"))
    };
    let title = mains()
        .find_map(|node| node.text("SUMMARY"))
        .unwrap_or_default();
    let mut lines: Vec<String> = Vec::new();
    for node in mains() {
        let written = TOLD
            .iter()
            .chain(["SUMMARY"].iter())
            .filter_map(|name| node.text(name));
        let people = PEOPLE
            .iter()
            .flat_map(|name| node.all(name))
            .filter_map(|person| person.param("CN").map(str::to_owned));
        for line in written.chain(people) {
            if line != title && !lines.contains(&line) {
                lines.push(line);
            }
        }
    }
    (title, lines.join("\n"))
}

fn entry(calendar: Id, stored: &Stored, is_orphan: bool) -> Option<Entry> {
    if is_orphan && !stored.is_open {
        return None;
    }
    let (title, text) = told(&parse(&stored.data).ok()?);
    let narrowed = match stored.is_open {
        true => CalendarDetails::item(calendar),
        false => CalendarOwn::item(calendar),
    };
    let path = match stored.is_task {
        true => around::task_path(&stored.uid),
        false => around::path(&stored.uid, Timestamp::from_unix_seconds(stored.starts)),
    };
    Some(Entry {
        id: entry_id(calendar, &stored.name),
        about: vec![
            Subject::from(&Calendar::item(calendar)),
            Subject::from(&narrowed),
        ],
        title: within(&title, TITLE_BYTES),
        text: within(&text, TEXT_BYTES),
        path,
        changed_at: Timestamp::from_unix_seconds(stored.changed),
    })
}

fn entries(page: &Page) -> Result<Vec<Entry>> {
    let is_orphan = store::is_orphan(page.calendar)?;
    let found = page.found.iter();
    Ok(found
        .filter_map(|stored| entry(page.calendar, stored, is_orphan))
        .collect())
}

pub fn index(calendar: Id) -> Result<()> {
    let Some(after) = store::cursor(calendar)? else {
        return Ok(());
    };
    let Some(page) = store::page(calendar, after)? else {
        return Ok(());
    };
    let gone: Vec<String> = page
        .gone
        .iter()
        .map(|name| entry_id(calendar, name))
        .collect();
    if !gone.is_empty() {
        search::remove(&gone)?;
    }
    let found = entries(&page)?;
    if !found.is_empty() {
        search::put(&found)?;
    }
    store::keep_cursor(calendar, page.next)?;
    if page.is_done {
        return Ok(());
    }
    queue(calendar)
}

pub fn queue(calendar: Id) -> Result<()> {
    let id = calendar.to_string();
    jobs::FIND.key(&id).enqueue(&id)
}

#[acloud::search_source]
fn everything(after: Option<String>, _limit: u32) -> Result<Batch> {
    let mut parts = after.as_deref().unwrap_or("0 0 0").split(' ');
    let mut part = || {
        parts
            .next()
            .and_then(|one| one.parse::<i64>().ok())
            .unwrap_or(0)
    };
    let (done, mut seq, mut event) = (part(), part(), part());
    let Some(calendar) = store::searched_after(done)? else {
        return Ok(Batch::default());
    };
    let Some(page) = store::page(calendar, (seq, event, i64::MAX, String::new()))? else {
        return Ok(Batch::default());
    };
    let found = entries(&page)?;
    (seq, event) = (page.next.0, page.next.1);
    let next = match page.is_done {
        true => format!("{calendar} 0 0"),
        false => format!("{done} {seq} {event}"),
    };
    Ok(Batch {
        entries: found,
        next: Some(next),
    })
}
