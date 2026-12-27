use acloud::http::Response;
use chrono::{DateTime, NaiveDateTime};

use crate::ical::tree::{Node, parse};
use crate::schedule::{self, Busy, People, key_of};
use acloud_dav::xml::{escape_into, raw_element, text_element};
use acloud_dav::{Answer, Call, Refusal};

const LARGEST: usize = 256 * 1024;
const MOST_PEOPLE: usize = 50;
const STAMP: &str = "%Y%m%dT%H%M%SZ";
const OPENING: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?><cal:schedule-response xmlns:d=\"DAV:\" xmlns:cal=\"urn:ietf:params:xml:ns:caldav\">";

struct Question {
    from: i64,
    to: i64,
    addresses: Vec<String>,
}

fn stamp(node: &Node, name: &str) -> Option<i64> {
    let written = &node.get(name)?.value;
    let at = NaiveDateTime::parse_from_str(written, STAMP).ok()?;
    Some(at.and_utc().timestamp())
}

fn utc(seconds: i64) -> String {
    let at = DateTime::from_timestamp(seconds, 0).unwrap_or_default();
    at.format(STAMP).to_string()
}

fn question(data: &str) -> Answer<Question> {
    let root = parse(data).map_err(|error| Refusal::bad_request(error.to_string()))?;
    let is_request = root
        .get("METHOD")
        .is_some_and(|method| method.value.eq_ignore_ascii_case("REQUEST"));
    let asked = root.nodes().find(|node| node.name == "VFREEBUSY");
    let asked = asked.filter(|_| is_request).ok_or_else(|| {
        Refusal::forbidden("Only free-busy requests are posted to the outbox, events are scheduled by saving them (valid-scheduling-message)")
    })?;
    let (Some(from), Some(to)) = (stamp(asked, "DTSTART"), stamp(asked, "DTEND")) else {
        let reason =
            "The free-busy request needs DTSTART and DTEND in UTC (valid-scheduling-message)";
        return Err(Refusal::bad_request(reason));
    };
    let addresses = asked.all("ATTENDEE").take(MOST_PEOPLE);
    Ok(Question {
        from,
        to,
        addresses: addresses.map(|prop| prop.value.trim().to_owned()).collect(),
    })
}

fn free_busy(question: &Question, address: &str, busy: &Busy) -> String {
    let (from, to) = (utc(question.from), utc(question.to));
    let mut data = format!(
        "BEGIN:VCALENDAR\nVERSION:2.0\nPRODID:-//a.cloud//Calendar//EN\nMETHOD:REPLY\nBEGIN:VFREEBUSY\nDTSTART:{from}\nDTEND:{to}\nATTENDEE:{address}\n"
    );
    for span in &busy.taken {
        let kind = if span.is_tentative {
            "BUSY-TENTATIVE"
        } else {
            "BUSY"
        };
        let (start, end) = (utc(span.start), utc(span.end.max(span.start + 1)));
        data.push_str(&format!("FREEBUSY;FBTYPE={kind}:{start}/{end}\n"));
    }
    data.push_str("END:VFREEBUSY\nEND:VCALENDAR\n");
    data
}

fn respond(question: &Question, address: &str, person: Option<&str>) -> Answer<String> {
    let mut out = String::from("<cal:response>");
    let mut recipient = String::new();
    text_element(&mut recipient, "d:href", address);
    raw_element(&mut out, "cal:recipient", &recipient);
    let busy = match person {
        Some(person) => schedule::busy(&[person], (question.from, question.to), None)?,
        None => Vec::new(),
    };
    let status = match busy.first() {
        None => "3.7;Invalid calendar user",
        Some(busy) if !busy.is_visible => "3.8;No authority",
        Some(_) => "2.0;Success",
    };
    text_element(&mut out, "cal:request-status", status);
    if let Some(busy) = busy.first().filter(|busy| busy.is_visible) {
        out.push_str("<cal:calendar-data>");
        escape_into(&mut out, &free_busy(question, address, busy));
        out.push_str("</cal:calendar-data>");
    }
    out.push_str("</cal:response>");
    Ok(out)
}

pub fn post(path: &[&str], call: &Call) -> Answer<Response> {
    if !matches!(path, ["outbox"]) {
        let reason = "Scheduling messages are posted to the outbox";
        return Err(Refusal::not_allowed(reason));
    }
    let text = call.text()?;
    if text.len() > LARGEST {
        return Err(Refusal::too_large(LARGEST));
    }
    let question = question(text)?;
    let keys = question.addresses.iter().filter_map(|one| key_of(one));
    let people = People::of(keys.collect())?;
    let mut out = String::from(OPENING);
    for address in &question.addresses {
        let person = key_of(address).and_then(|key| people.find(&key));
        let person = person.map(|party| party.id.as_str());
        out.push_str(&respond(&question, address, person)?);
    }
    out.push_str("</cal:schedule-response>");
    Ok(Response::new(200, "application/xml; charset=utf-8", out))
}
