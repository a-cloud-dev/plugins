use acloud::collections::{self, Batch, Kind, scheduling};
use acloud::prelude::*;

const MOST_PEOPLE: usize = 50;

pub struct Dated {
    pub uid: String,
    pub title: String,
    pub place: String,
    pub people: Vec<String>,
    pub start: Timestamp,
    pub end: Timestamp,
    pub all_day: bool,
}

pub struct Planned<'a> {
    pub uid: &'a str,
    pub title: &'a str,
    pub about: &'a str,
    pub address: &'a str,
    pub zone: &'a str,
    pub start: &'a str,
    pub end: &'a str,
    pub repeat: &'a str,
    pub organizer: &'a str,
    pub people: &'a [(String, String)],
}

fn unfolded(data: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for line in data.split('\n').map(|line| line.trim_end_matches('\r')) {
        match (line.strip_prefix([' ', '\t']), lines.last_mut()) {
            (Some(rest), Some(last)) => last.push_str(rest),
            _ => lines.push(line.to_owned()),
        }
    }
    lines
}

fn plain(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut letters = value.chars();
    while let Some(letter) = letters.next() {
        match (letter, letter == '\\') {
            (_, true) => match letters.next() {
                Some('n' | 'N') => out.push('\n'),
                Some(other) => out.push(other),
                None => {}
            },
            (other, false) => out.push(other),
        }
    }
    out
}

pub fn value_of(data: &str, name: &str) -> Option<(String, String)> {
    let lines = unfolded(data);
    let event = lines.iter().skip_while(|line| *line != "BEGIN:VEVENT");
    event
        .take_while(|line| *line != "END:VEVENT")
        .find_map(|line| {
            let (head, value) = line.split_once(':')?;
            let (found, more) = head.split_once(';').unwrap_or((head, ""));
            (found == name).then(|| (more.to_owned(), plain(value)))
        })
}

fn name_in(line: &str) -> Option<String> {
    let after = line.split_once("CN=")?.1;
    let name = match after.strip_prefix('"') {
        Some(quoted) => quoted.split('"').next(),
        None => after.split([';', ':']).next(),
    };
    name.filter(|name| !name.is_empty()).map(str::to_owned)
}

pub fn people_of(data: &str) -> Vec<String> {
    let mut people: Vec<String> = Vec::new();
    let lines = unfolded(data);
    let event = lines.iter().skip_while(|line| *line != "BEGIN:VEVENT");
    for line in event.take_while(|line| *line != "END:VEVENT") {
        let is_person = ["ORGANIZER;", "ATTENDEE;"]
            .iter()
            .any(|start| line.starts_with(start));
        let name = is_person.then(|| name_in(line)).flatten();
        people.extend(name.filter(|name| !people.contains(name)));
    }
    people.truncate(MOST_PEOPLE);
    people
}

fn escaped(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace("\r\n", "\\n")
        .replace(['\n', '\r'], "\\n")
}

fn folded(line: &str) -> String {
    let mut out = String::with_capacity(line.len() + 8);
    let mut width = 0;
    for letter in line.chars() {
        if width + letter.len_utf8() > 73 {
            out.push_str("\r\n ");
            width = 1;
        }
        out.push(letter);
        width += letter.len_utf8();
    }
    out.push_str("\r\n");
    out
}

fn is_local(time: &str) -> bool {
    time.len() == 15
        && time.char_indices().all(|(at, letter)| match at {
            8 => letter == 'T',
            _ => letter.is_ascii_digit(),
        })
}

fn quoted(name: &str) -> String {
    let kept: String = name
        .chars()
        .filter(|letter| *letter != '"' && !letter.is_control())
        .collect();
    format!("\"{kept}\"")
}

pub fn checked(zone: &str, start: &str, end: &str, repeat: &str) -> Result<()> {
    let is_zone = |letter: char| letter.is_ascii_alphanumeric() || "/_+-".contains(letter);
    let is_fine = !zone.is_empty() && zone.len() < 64 && zone.chars().all(is_zone);
    if !is_fine || !is_local(start) || !is_local(end) {
        return Err(Error::invalid("problem.time"));
    }
    if !["", "daily", "workdays", "weekly", "monthly"].contains(&repeat) {
        return Err(Error::invalid("problem.state"));
    }
    own_calendar().map(drop)
}

pub fn written(event: &Planned<'_>) -> Result<String> {
    checked(event.zone, event.start, event.end, event.repeat)?;
    let mut lines = vec![
        "BEGIN:VCALENDAR".to_owned(),
        "VERSION:2.0".to_owned(),
        "PRODID:-//a.cloud//chat//EN".to_owned(),
        "BEGIN:VEVENT".to_owned(),
        format!("UID:{}", event.uid),
        "DTSTAMP:20260101T000000Z".to_owned(),
        format!("DTSTART;TZID={}:{}", event.zone, event.start),
        format!("DTEND;TZID={}:{}", event.zone, event.end),
        format!("SUMMARY:{}", escaped(event.title)),
        format!("LOCATION:{}", escaped(event.address)),
    ];
    if !event.about.is_empty() {
        lines.push(format!("DESCRIPTION:{}", escaped(event.about)));
    }
    match event.repeat {
        "" => {}
        "daily" => lines.push("RRULE:FREQ=DAILY".to_owned()),
        "workdays" => lines.push("RRULE:FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR".to_owned()),
        "weekly" => lines.push("RRULE:FREQ=WEEKLY".to_owned()),
        "monthly" => lines.push("RRULE:FREQ=MONTHLY".to_owned()),
        _ => return Err(Error::invalid("problem.state")),
    }
    if !event.people.is_empty() {
        let own = scheduling::my_addresses()?;
        let own = own.first().ok_or_else(Error::not_found)?;
        lines.push(format!("ORGANIZER;CN={}:{own}", quoted(event.organizer)));
        let ids: Vec<&str> = event.people.iter().map(|(id, _)| id.as_str()).collect();
        for (address, (_, name)) in scheduling::addresses(&ids)?.iter().zip(event.people) {
            lines.push(format!(
                "ATTENDEE;CN={};PARTSTAT=NEEDS-ACTION;RSVP=TRUE:{address}",
                quoted(name)
            ));
        }
    }
    lines.extend(["END:VEVENT".to_owned(), "END:VCALENDAR".to_owned()]);
    Ok(lines.iter().map(|line| folded(line)).collect())
}

fn own_calendar() -> Result<String> {
    let all = collections::all(Kind::Calendar)?;
    let chosen = all
        .iter()
        .find(|found| found.is_default)
        .or_else(|| all.iter().find(|found| found.role.can_write()));
    chosen
        .map(|found| found.id.clone())
        .ok_or_else(|| Error::invalid("problem.noCalendar"))
}

pub fn put(event: &Planned<'_>) -> Result<()> {
    let data = written(event)?;
    Batch::new()
        .add(&own_calendar()?, event.uid, data)
        .apply()
        .map(drop)
}

pub fn cancel(uid: &str) -> Result<bool> {
    let key = collections::Key::new(own_calendar()?, uid);
    let found = collections::get(&[key])?;
    let Some(object) = found.items.first() else {
        return Ok(false);
    };
    Batch::new().remove(object).apply()?;
    Ok(true)
}

pub fn between(start: Timestamp, end: Timestamp) -> Result<Vec<Dated>> {
    let all = collections::all(Kind::Calendar)?;
    let ids: Vec<&str> = all.iter().map(|found| found.id.as_str()).collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let span = collections::between(&ids, start, end, None)?;
    let mut found: Vec<Dated> = span
        .occurrences
        .iter()
        .filter_map(|one| {
            let object = span.objects.iter().find(|object| object.key == one.key)?;
            let read = |name: &str| value_of(&object.data, name);
            let text = |name: &str| read(name).map(|(_, value)| value).unwrap_or_default();
            (object.component == "VEVENT").then(|| Dated {
                uid: one.key.uid.clone(),
                title: text("SUMMARY"),
                place: text("LOCATION"),
                people: people_of(&object.data),
                all_day: read("DTSTART").is_some_and(|(more, _)| more.contains("VALUE=DATE")),
                start: one.start,
                end: one.end,
            })
        })
        .collect();
    found.sort_by_key(|one| (one.start, one.uid.clone()));
    found.dedup_by(|one, other| one.uid == other.uid && one.start == other.start);
    Ok(found)
}
