use mail_parser::{AddressList, MessageParser, PartKind};

const MAX_TEXT_BYTES: usize = 2 * 1024 * 1024;
const MAX_PEOPLE: usize = 200;
const MAX_PARTS: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub name: String,
    pub address: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub index: usize,
    pub name: String,
    pub content_type: String,
    pub size: usize,
    pub content_id: Option<String>,
    pub is_inline: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parsed {
    pub subject: String,
    pub from: Option<Person>,
    pub to: Vec<Person>,
    pub cc: Vec<Person>,
    pub bcc: Vec<Person>,
    pub text: String,
    pub html: Option<String>,
    pub parts: Vec<Part>,
}

fn people(list: Option<AddressList<'_>>) -> Vec<Person> {
    list.map(|list| {
        list.mailboxes()
            .filter_map(|mailbox| {
                Some(Person {
                    name: mailbox.name().unwrap_or_default().to_owned(),
                    address: mailbox.address()?.to_owned(),
                })
            })
            .take(MAX_PEOPLE)
            .collect()
    })
    .unwrap_or_default()
}

fn cut(mut text: String) -> String {
    if text.len() > MAX_TEXT_BYTES {
        let mut end = MAX_TEXT_BYTES;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
    }
    text
}

fn content_type_of(part: &mail_parser::MessagePart<'_>) -> String {
    part.content_type()
        .map(|found| match found.subtype() {
            Some(subtype) => format!("{}/{}", found.ctype(), subtype).to_ascii_lowercase(),
            None => found.ctype().to_ascii_lowercase(),
        })
        .unwrap_or_else(|| "application/octet-stream".to_owned())
}

fn part_of(index: usize, part: &mail_parser::MessagePart<'_>) -> Part {
    let content_type = content_type_of(part);
    let extension = content_type.rsplit('/').next().unwrap_or("bin");
    Part {
        index,
        name: part.attachment_name().map_or_else(
            || format!("attachment-{}.{extension}", index + 1),
            str::to_owned,
        ),
        size: part.decoded_len(),
        content_id: part.content_id().map(str::to_owned),
        is_inline: part
            .content_disposition()
            .is_some_and(|disposition| disposition.is_inline()),
        content_type,
    }
}

fn media_of<'m>(message: &'m mail_parser::Message<'m>) -> Vec<mail_parser::MessagePart<'m>> {
    let inline = message
        .html_body()
        .filter(|part| matches!(part.kind(), PartKind::InlineBinary | PartKind::Binary));
    let mut seen = Vec::new();
    message
        .attachments()
        .chain(inline)
        .filter(|part| {
            let fresh = !seen.contains(&part.id());
            seen.push(part.id());
            fresh
        })
        .take(MAX_PARTS)
        .collect()
}

pub fn parse(raw: &[u8]) -> Option<Parsed> {
    let message = MessageParser::default().parse(raw)?;
    let has_html = message
        .html_body()
        .any(|part| matches!(part.kind(), PartKind::Html));
    Some(Parsed {
        subject: message.subject().unwrap_or_default().to_owned(),
        from: people(message.from()).into_iter().next(),
        to: people(message.to()),
        cc: people(message.cc()),
        bcc: people(message.bcc()),
        text: cut(message.body_text(0).map(String::from).unwrap_or_default()),
        html: if has_html {
            message.body_html(0).map(|html| cut(html.into_owned()))
        } else {
            None
        },
        parts: media_of(&message)
            .iter()
            .enumerate()
            .map(|(index, part)| part_of(index, part))
            .collect(),
    })
}

pub fn attachment(raw: &[u8], index: usize) -> Option<(Part, Vec<u8>)> {
    let message = MessageParser::default().parse(raw)?;
    let parts = media_of(&message);
    let part = parts.get(index)?;
    Some((part_of(index, part), part.decoded().into_owned()))
}

pub fn inline_images(html: &str, parts: &[Part], url: impl Fn(usize) -> String) -> String {
    let mut out = html.to_owned();
    for part in parts {
        if let Some(id) = &part.content_id {
            out = out.replace(&format!("cid:{id}"), &url(part.index));
        }
    }
    out
}
