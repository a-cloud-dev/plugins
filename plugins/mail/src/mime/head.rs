use acloud::prelude::*;
use mail_parser::{AddressList, ContentType, DateTime, HeaderForm, Message, MessageParser};

const LONGEST_ID: usize = 255;
const MOST_REFERENCES: usize = 50;
const MOST_IN_A_LIST: usize = 32 * 1024;
const LONGEST_LINK: usize = 2000;
const LONGEST_SUBJECT: usize = 1000;
const LONGEST_NAME: usize = 320;
const MOST_PARAMETERS: usize = 12;

#[data]
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Who {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    pub address: String,
}

#[data]
#[derive(Clone, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Envelope {
    pub date: String,
    pub at: Option<i64>,
    pub subject: String,
    pub topic: String,
    pub from: Vec<Who>,
    pub sender: Vec<Who>,
    pub reply_to: Vec<Who>,
    pub to: Vec<Who>,
    pub cc: Vec<Who>,
    pub bcc: Vec<Who>,
    pub id: Option<String>,
    pub answers: Option<String>,
    pub references: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub way_out: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mail_out: Option<String>,
    #[serde(skip_serializing_if = "super::is_false")]
    pub leaves_at_once: bool,
    #[serde(skip_serializing_if = "super::is_false")]
    pub is_automatic: bool,
}

#[data]
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Placed {
    pub kind: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub params: Vec<(String, String)>,
}

#[derive(Default)]
pub struct Described {
    pub kind: Placed,
    pub id: Option<String>,
    pub about: Option<String>,
    pub encoding: String,
    pub placed: Option<Placed>,
    pub name: Option<String>,
}

pub fn clean(text: &str, most: usize) -> String {
    let turns = |c: char| matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    let text = text.replace(turns, "");
    let words = text
        .split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|word| !word.is_empty());
    let mut found = String::new();
    for word in words {
        if found.chars().count() >= most {
            break;
        }
        if !found.is_empty() {
            found.push(' ');
        }
        found.push_str(word);
    }
    match found.char_indices().nth(most) {
        Some((end, _)) => found[..end].trim_end().to_owned(),
        None => found,
    }
}

pub fn clean_id(raw: &str) -> Option<String> {
    let id = raw.trim().trim_start_matches('<').trim_end_matches('>');
    let id = id.trim();
    let is_usable = !id.is_empty()
        && id.len() <= LONGEST_ID
        && !id.contains(|c: char| c.is_control() || c.is_whitespace());
    is_usable.then(|| id.to_owned())
}

fn people(list: Option<AddressList<'_>>) -> Vec<Who> {
    let Some(list) = list else {
        return Vec::new();
    };
    let found = list.mailboxes().map(|one| Who {
        name: clean(one.name().unwrap_or_default(), LONGEST_NAME),
        address: clean(one.address().unwrap_or_default(), LONGEST_NAME),
    });
    let mut room = MOST_IN_A_LIST;
    found
        .filter(|one| !one.name.is_empty() || !one.address.is_empty())
        .take_while(|one| {
            let size = one.name.len() + one.address.len() + 24;
            let fits = size <= room;
            room = room.saturating_sub(size);
            fits
        })
        .collect()
}

fn parsed(head: &[u8]) -> Option<Message<'_>> {
    MessageParser::default().parse_headers(head)
}

fn raw(message: &Message<'_>, name: &str) -> Option<String> {
    let found = message.headers().get(name)?;
    let text = String::from_utf8_lossy(found.raw_value()).to_lowercase();
    Some(clean(&text, LONGEST_LINK))
}

pub fn text_field(head: &[u8], name: &str) -> Option<String> {
    let message = parsed(head)?;
    let found = message.headers().get(name)?.parse_as(HeaderForm::Text);
    found.value().as_text().map(str::to_owned)
}

pub fn uppermost(head: &[u8], name: &str) -> Option<String> {
    let message = parsed(head)?;
    let mut headers = message.headers().iter();
    let found = headers.find(|header| header.name().as_str().eq_ignore_ascii_case(name))?;
    let text = String::from_utf8_lossy(found.raw_value()).into_owned();
    Some(text.split_whitespace().collect::<Vec<_>>().join(" "))
}

pub fn moment(date: &str) -> Option<i64> {
    let found = DateTime::parse_rfc822(date)?;
    found.is_valid().then(|| found.to_timestamp())
}

fn way_out(message: &Message<'_>, scheme: &str) -> Option<String> {
    let found = message.headers().get("List-Unsubscribe")?;
    let text = String::from_utf8_lossy(found.raw_value()).into_owned();
    let is_a = |link: &str, scheme: &str| {
        let start = link.get(..scheme.len());
        start.is_some_and(|start| start.eq_ignore_ascii_case(scheme))
    };
    let mut links = text.split(['<', '>', ',']).map(str::trim);
    let link = links.find(|link| is_a(link, scheme) && link.len() < LONGEST_LINK)?;
    (!link.contains(|c: char| c.is_whitespace() || c.is_control())).then(|| link.to_owned())
}

fn is_automatic(message: &Message<'_>) -> bool {
    let bulk = ["bulk", "junk", "list", "auto_reply"];
    raw(message, "Auto-Submitted").is_some_and(|how| !how.starts_with("no"))
        || raw(message, "Precedence").is_some_and(|how| bulk.contains(&how.as_str()))
        || ["List-Id", "List-Unsubscribe", "X-Auto-Response-Suppress"]
            .iter()
            .any(|name| message.headers().get(*name).is_some())
}

pub fn envelope(head: &[u8]) -> Envelope {
    let Some(message) = parsed(head) else {
        return Envelope::default();
    };
    let date = message.headers().get("Date");
    let date = date.map(|one| String::from_utf8_lossy(one.raw_value()).into_owned());
    let references = message.references().map(|list| {
        let all: Vec<String> = list.iter().filter_map(clean_id).collect();
        let skipped = all.len().saturating_sub(MOST_REFERENCES);
        all.into_iter().skip(skipped).collect()
    });
    Envelope {
        date: clean(&date.unwrap_or_default(), LONGEST_NAME),
        at: message.date().map(|date| date.to_timestamp()),
        subject: clean(message.subject().unwrap_or_default(), LONGEST_SUBJECT),
        topic: clean(message.thread_name().unwrap_or_default(), LONGEST_SUBJECT).to_lowercase(),
        from: people(message.from()),
        sender: people(message.sender()),
        reply_to: people(message.reply_to()),
        to: people(message.to()),
        cc: people(message.cc()),
        bcc: people(message.bcc()),
        id: message.message_id().and_then(clean_id),
        answers: message
            .in_reply_to()
            .and_then(|list| list.iter().find_map(clean_id)),
        references: references.unwrap_or_default(),
        way_out: way_out(&message, "https://"),
        mail_out: way_out(&message, "mailto:"),
        leaves_at_once: raw(&message, "List-Unsubscribe-Post")
            .is_some_and(|how| how.trim() == "list-unsubscribe=one-click"),
        is_automatic: is_automatic(&message),
    }
}

fn placed(found: ContentType<'_>) -> Placed {
    let kind = match found.subtype() {
        Some(subtype) => format!("{}/{subtype}", found.ctype()),
        None => found.ctype().to_owned(),
    };
    let params = found.attributes().map(|(name, value)| {
        let (name, value) = (clean(name, LONGEST_NAME), clean(value, LONGEST_ID));
        (name.to_lowercase(), value)
    });
    Placed {
        kind: clean(&kind, LONGEST_ID).to_lowercase(),
        params: params.take(MOST_PARAMETERS).collect(),
    }
}

pub fn describe(head: &[u8]) -> Described {
    let Some(message) = parsed(head) else {
        return Described::default();
    };
    let root = message.root_part();
    let text = |found: Option<&str>| found.map(|one| clean(one, LONGEST_ID));
    Described {
        kind: root.content_type().map(placed).unwrap_or_default(),
        id: root.content_id().and_then(clean_id),
        about: text(root.content_description()),
        encoding: text(root.content_transfer_encoding())
            .unwrap_or_default()
            .to_lowercase(),
        placed: root.content_disposition().map(placed),
        name: text(root.attachment_name()).filter(|name| !name.is_empty()),
    }
}
