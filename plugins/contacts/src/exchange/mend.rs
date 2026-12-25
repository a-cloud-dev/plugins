use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::decode;
use crate::vcard;

const BARE_ENCODINGS: [&str; 2] = ["QUOTED-PRINTABLE", "BASE64"];

struct Line {
    head: String,
    value: Vec<u8>,
}

fn is_name(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_')
}

fn headed(line: &[u8]) -> Option<Line> {
    let mut quoted = false;
    let colon = line.iter().position(|byte| {
        quoted ^= *byte == b'"';
        *byte == b':' && !quoted
    })?;
    let name = line[..colon].split(|byte| *byte == b';').next()?;
    (!name.is_empty() && name.iter().copied().all(is_name)).then(|| Line {
        head: String::from_utf8_lossy(&line[..colon]).into_owned(),
        value: line[colon + 1..].to_vec(),
    })
}

impl Line {
    fn has(&self, word: &str) -> bool {
        let mut parts = self.head.split([';', '=', ',']).skip(1);
        parts.any(|part| part.trim_matches('"').eq_ignore_ascii_case(word))
    }

    fn is_quoted(&self) -> bool {
        self.has("QUOTED-PRINTABLE")
    }

    fn is_picture(&self) -> bool {
        self.has("BASE64") || self.has("B")
    }

    fn go_on(&mut self, line: &[u8]) {
        if self.is_quoted() && self.value.ends_with(b"=") {
            self.value.pop();
            self.value.extend_from_slice(line);
        } else if line.starts_with(b" ") || line.starts_with(b"\t") {
            self.value.extend_from_slice(&line[1..]);
        } else if self.is_picture() {
            self.value.extend_from_slice(line);
        } else {
            self.value.extend_from_slice(b"\\n");
            self.value.extend_from_slice(line);
        }
    }

    fn goes_on(&self, line: &[u8]) -> bool {
        let is_soft = self.is_quoted() && self.value.ends_with(b"=");
        let is_encoded = self.is_picture() && STANDARD.decode(line).is_ok();
        is_soft || is_encoded || matches!(line.first(), Some(b' ' | b'\t'))
    }

    fn clean_head(&self) -> String {
        let mut parts = self.head.split(';');
        let mut head = parts.next().unwrap_or_default().to_ascii_uppercase();
        for part in parts.filter(|part| !part.is_empty()) {
            let upper = part.to_ascii_uppercase();
            if upper.starts_with("CHARSET=") || upper.ends_with(BARE_ENCODINGS[0]) {
                continue;
            }
            head.push(';');
            if upper == BARE_ENCODINGS[1] {
                head.push_str("ENCODING=");
            } else if !part.contains('=') {
                head.push_str("TYPE=");
            }
            head.push_str(part);
        }
        head
    }

    fn write(&self, is_old: bool, out: &mut String) {
        let bytes = if self.is_quoted() {
            unquoted(&self.value)
        } else {
            self.value.clone()
        };
        let mut value = decode::text(bytes).replace("\r\n", "\n");
        if is_old {
            value = escaped(&value);
        }
        let head = self.clean_head();
        if head == "VERSION" && value.trim() == "2.1" {
            "3.0".clone_into(&mut value);
        }
        out.push_str(&head);
        out.push(':');
        out.push_str(&value.replace('\r', "").replace('\n', "\\n"));
        out.push_str("\r\n");
    }
}

fn unquoted(value: &[u8]) -> Vec<u8> {
    let digit = |byte: Option<&u8>| byte.and_then(|byte| char::from(*byte).to_digit(16));
    let mut out = Vec::with_capacity(value.len());
    let mut at = 0;
    while let Some(byte) = value.get(at) {
        let code = match (byte, digit(value.get(at + 1)), digit(value.get(at + 2))) {
            (b'=', Some(high), Some(low)) => u8::try_from(high * 16 + low).ok(),
            _ => None,
        };
        out.push(code.unwrap_or(*byte));
        at += if code.is_some() { 3 } else { 1 };
    }
    out
}

fn escaped(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut characters = value.chars().peekable();
    while let Some(character) = characters.next() {
        out.push(character);
        if character != '\\' {
            continue;
        }
        match characters.next_if(|next| matches!(next, ';' | ',' | '\\' | 'n' | 'N')) {
            Some(next) => out.push(next),
            None => out.push('\\'),
        }
    }
    out
}

fn mended(card: &[u8]) -> String {
    let mut lines: Vec<Line> = Vec::new();
    for line in card.split(|byte| *byte == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.is_empty() {
            continue;
        }
        match (lines.last_mut(), headed(line)) {
            (Some(last), _) if last.goes_on(line) => last.go_on(line),
            (_, Some(new)) => lines.push(new),
            (Some(last), None) => last.go_on(line),
            (None, None) => {}
        }
    }
    let version = lines
        .iter()
        .find(|line| line.head.eq_ignore_ascii_case("VERSION"));
    let is_old = version.is_some_and(|line| line.value.trim_ascii() == b"2.1");
    let mut out = String::new();
    lines.iter().for_each(|line| line.write(is_old, &mut out));
    out
}

fn is_right(text: &str) -> bool {
    let upper = text.to_ascii_uppercase();
    !upper.contains("QUOTED-PRINTABLE")
        && !upper.contains("VERSION:2.1")
        && vcard::parse(text).is_ok()
}

pub fn card(bytes: Vec<u8>) -> String {
    match String::from_utf8(bytes) {
        Ok(text) if is_right(&text) => text,
        Ok(text) => mended(text.as_bytes()),
        Err(error) => mended(error.as_bytes()),
    }
}
