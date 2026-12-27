use acloud::prelude::*;

use crate::people::is_address;

const MAILTO: &str = "mailto:";
const LONGEST_SUBJECT: usize = 500;

#[data]
#[derive(Debug, PartialEq, Eq)]
pub struct Note {
    pub to: String,
    pub subject: String,
    pub text: String,
}

fn plain(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut found = Vec::with_capacity(bytes.len());
    let mut place = 0;
    while place < bytes.len() {
        if bytes[place] == b'%' {
            let pair = std::str::from_utf8(bytes.get(place + 1..place + 3)?).ok()?;
            found.push(u8::from_str_radix(pair, 16).ok()?);
            place += 3;
        } else {
            found.push(bytes[place]);
            place += 1;
        }
    }
    String::from_utf8(found).ok()
}

pub fn read(link: &str) -> Option<Note> {
    let scheme = link.get(..MAILTO.len())?;
    if !scheme.eq_ignore_ascii_case(MAILTO) {
        return None;
    }
    let (to, fields) = link[MAILTO.len()..]
        .split_once('?')
        .unwrap_or((&link[MAILTO.len()..], ""));
    let mut note = Note {
        to: plain(to)?.to_lowercase(),
        subject: "unsubscribe".to_owned(),
        text: String::new(),
    };
    for field in fields.split('&') {
        let (name, value) = field.split_once('=').unwrap_or((field, ""));
        match name.to_ascii_lowercase().as_str() {
            "subject" => note.subject = plain(value)?,
            "body" => note.text = plain(value)?,
            _ => {}
        }
    }
    let is_sound = is_address(&note.to)
        && note.to.is_ascii()
        && note.subject.len() <= LONGEST_SUBJECT
        && !note.subject.contains(char::is_control);
    is_sound.then_some(note)
}

#[cfg(test)]
mod tests {
    use super::read;

    #[test]
    fn a_link_to_write_to_is_read() {
        let note = read("mailto:Out%2B7@example.net?subject=leave%20news&body=a%0D%0Ab");
        let note = note.map(|note| (note.to, note.subject, note.text));
        let wanted = ("out+7@example.net", "leave news", "a\r\nb");
        let wanted = (
            wanted.0.to_owned(),
            wanted.1.to_owned(),
            wanted.2.to_owned(),
        );
        assert_eq!(note, Some(wanted));
        let short = read("MAILTO:out@example.net").map(|note| note.subject);
        assert_eq!(short.as_deref(), Some("unsubscribe"));
    }

    #[test]
    fn a_link_that_smuggles_is_not_read() {
        for link in [
            "https://example.net/out",
            "mailto:",
            "mailto:a@example.net,b@example.net",
            "mailto:a@example.net?subject=x%0D%0ABcc:%20b@example.net",
            "mailto:a@example.net?subject=%zz",
            "mailto:a@example.net?subject=%4",
        ] {
            assert_eq!(read(link), None, "{link}");
        }
    }
}
