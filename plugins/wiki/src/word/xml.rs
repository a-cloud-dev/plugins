use std::io::BufRead;

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

use crate::webpage::decode;

pub enum Step<'a> {
    Opens(&'a BytesStart<'a>),
    Closes(&'a str),
    Says(&'a str),
}

pub fn local(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, name)| name)
}

pub fn value(tag: &BytesStart, name: &str) -> Option<String> {
    let mut found = tag.attributes().flatten();
    found
        .find(|one| local(one.key.as_ref()) == name)
        .map(|one| decode(&one.value))
}

pub fn is_on(tag: &BytesStart) -> bool {
    !matches!(
        value(tag, "val").as_deref(),
        Some("0" | "false" | "off" | "none")
    )
}

fn step(event: &Event, take: &mut impl FnMut(Step)) -> bool {
    match event {
        Event::Start(tag) => take(Step::Opens(tag)),
        Event::Empty(tag) => {
            take(Step::Opens(tag));
            take(Step::Closes(local(tag.name().as_ref())));
        }
        Event::End(tag) => take(Step::Closes(local(tag.name().as_ref()))),
        Event::Text(text) => take(Step::Says(text.as_ref())),
        Event::GeneralRef(name) => {
            let name: &str = name.as_ref();
            take(Step::Says(&decode(&format!("&{name};"))));
        }
        Event::Eof => return false,
        _ => {}
    }
    true
}

pub fn each(text: &str, mut take: impl FnMut(Step)) {
    let mut reader = Reader::from_str(text);
    while let Ok(event) = reader.read_event() {
        if !step(&event, &mut take) {
            break;
        }
    }
}

pub fn stream(source: impl BufRead, mut take: impl FnMut(Step), goes_on: impl Fn() -> bool) {
    let mut reader = Reader::from_reader(source);
    let mut held = Vec::new();
    while let Ok(event) = reader.read_event_into(&mut held) {
        if !step(&event, &mut take) || !goes_on() {
            break;
        }
        held.clear();
    }
}
