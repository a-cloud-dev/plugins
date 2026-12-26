use super::reply::{nstring, number, string};
use crate::letter::encoded_words;
use crate::mime::{Envelope, Part, Who};

const GENERIC: &[u8] = b"(\"application\" \"octet-stream\" NIL NIL NIL \"7bit\" 0)";
const MOST_PEOPLE: usize = 200;

fn words(out: &mut Vec<u8>, text: Option<&str>) {
    let text = text
        .filter(|text| !text.is_empty())
        .map(|text| encoded_words(text).join(" "));
    nstring(out, text.as_deref().map(str::as_bytes));
}

fn id(out: &mut Vec<u8>, id: Option<&str>) {
    let id = id.map(|id| format!("<{id}>"));
    words(out, id.as_deref());
}

fn people(out: &mut Vec<u8>, list: &[Who]) {
    if list.is_empty() {
        out.extend_from_slice(b"NIL");
        return;
    }
    out.push(b'(');
    for one in list.iter().take(MOST_PEOPLE) {
        let (local, domain) = one.address.rsplit_once('@').unwrap_or((&one.address, ""));
        out.push(b'(');
        words(out, Some(&one.name));
        out.extend_from_slice(b" NIL ");
        string(out, local.as_bytes());
        out.push(b' ');
        words(out, Some(domain));
        out.push(b')');
    }
    out.push(b')');
}

pub fn envelope(out: &mut Vec<u8>, found: &Envelope) {
    let or_from = |list: &'_ Vec<Who>| match list.is_empty() {
        true => found.from.clone(),
        false => list.clone(),
    };
    out.push(b'(');
    words(out, Some(&found.date));
    out.push(b' ');
    words(out, Some(&found.subject));
    let lists = [
        &found.from,
        &or_from(&found.sender),
        &or_from(&found.reply_to),
        &found.to,
        &found.cc,
        &found.bcc,
    ];
    for list in lists {
        out.push(b' ');
        people(out, list);
    }
    out.push(b' ');
    id(out, found.answers.as_deref());
    out.push(b' ');
    id(out, found.id.as_deref());
    out.push(b')');
}

fn percent(value: &str) -> String {
    let mut out = "utf-8''".to_owned();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn params(out: &mut Vec<u8>, all: &[(String, String)]) {
    if all.is_empty() {
        out.extend_from_slice(b"NIL");
        return;
    }
    let mut opening = b'(';
    for (name, value) in all {
        out.push(opening);
        opening = b' ';
        let (name, value) = match value.is_ascii() {
            true => (name.clone(), value.clone()),
            false => (format!("{name}*"), percent(value)),
        };
        string(out, name.as_bytes());
        out.push(b' ');
        string(out, value.as_bytes());
    }
    out.push(b')');
}

fn extension(out: &mut Vec<u8>, part: &Part) {
    out.push(b' ');
    match &part.placed {
        Some(placed) => {
            out.push(b'(');
            string(out, placed.kind.as_bytes());
            out.push(b' ');
            params(out, &placed.params);
            out.push(b')');
        }
        None => out.extend_from_slice(b"NIL"),
    }
    out.extend_from_slice(b" NIL NIL");
}

fn many(out: &mut Vec<u8>, part: &Part, subtype: &str, extended: bool) {
    out.push(b'(');
    for child in &part.parts {
        structure(out, child, extended);
    }
    if part.parts.is_empty() {
        out.extend_from_slice(GENERIC);
    }
    out.push(b' ');
    string(out, subtype.as_bytes());
    if extended {
        out.push(b' ');
        params(out, &part.params);
        extension(out, part);
    }
    out.push(b')');
}

pub fn structure(out: &mut Vec<u8>, part: &Part, extended: bool) {
    let (kind, subtype) = part.kind.split_once('/').unwrap_or(("text", "plain"));
    if kind == "multipart" {
        many(out, part, subtype, extended);
        return;
    }
    let nested = part.parts.first().filter(|_| part.kind == "message/rfc822");
    let (kind, subtype) = match (part.kind.as_str(), nested) {
        ("message/rfc822", None) => ("application", "octet-stream"),
        _ => (kind, subtype),
    };
    out.push(b'(');
    string(out, kind.as_bytes());
    out.push(b' ');
    string(out, subtype.as_bytes());
    out.push(b' ');
    params(out, &part.params);
    out.push(b' ');
    id(out, part.id.as_deref());
    out.push(b' ');
    words(out, part.about.as_deref());
    out.push(b' ');
    let encoding = match part.encoding.as_str() {
        "" => "7bit",
        encoding => encoding,
    };
    string(out, encoding.as_bytes());
    out.push(b' ');
    number(out, part.size());
    if let Some(nested) = nested {
        out.push(b' ');
        envelope(
            out,
            nested.envelope.as_deref().unwrap_or(&Envelope::default()),
        );
        out.push(b' ');
        structure(out, nested, extended);
    }
    if kind == "text" || nested.is_some() {
        out.push(b' ');
        number(out, part.lines + nested.map_or(0, |nested| nested.lines));
    }
    if extended {
        out.extend_from_slice(b" NIL");
        extension(out, part);
    }
    out.push(b')');
}
