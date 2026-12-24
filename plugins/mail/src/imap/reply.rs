use std::fmt::Display;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Ok,
    No,
    Bad,
}

impl Status {
    pub const fn word(self) -> &'static str {
        match self {
            Self::Ok => "OK",
            Self::No => "NO",
            Self::Bad => "BAD",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Reply {
    pub status: Status,
    pub code: Option<String>,
    pub text: String,
}

impl Reply {
    pub fn ok(text: &str) -> Self {
        Self::build(Status::Ok, None, text)
    }

    pub fn ok_code(code: impl Into<String>, text: &str) -> Self {
        Self::build(Status::Ok, Some(code.into()), text)
    }

    pub fn no(text: &str) -> Self {
        Self::build(Status::No, None, text)
    }

    pub fn no_code(code: &str, text: &str) -> Self {
        Self::build(Status::No, Some(code.to_owned()), text)
    }

    pub fn bad(text: &str) -> Self {
        Self::build(Status::Bad, None, text)
    }

    fn build(status: Status, code: Option<String>, text: &str) -> Self {
        Self {
            status,
            code,
            text: clean_text(text),
        }
    }

    pub fn is_bad(&self) -> bool {
        self.status == Status::Bad
    }

    pub fn write(&self, out: &mut Vec<u8>, tag: &str) {
        out.extend_from_slice(tag.as_bytes());
        out.push(b' ');
        self.write_body(out);
    }

    pub fn write_untagged(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(b"* ");
        self.write_body(out);
    }

    fn write_body(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(self.status.word().as_bytes());
        if let Some(code) = &self.code {
            out.extend_from_slice(b" [");
            out.extend_from_slice(code.as_bytes());
            out.push(b']');
        }
        out.push(b' ');
        out.extend_from_slice(self.text.as_bytes());
        out.extend_from_slice(b"\r\n");
    }
}

pub fn clean_text(text: &str) -> String {
    let cleaned: String = text
        .chars()
        .map(|c| {
            if c.is_control() || !c.is_ascii() {
                ' '
            } else {
                c
            }
        })
        .take(200)
        .collect();
    if cleaned.trim().is_empty() {
        "done".to_owned()
    } else {
        cleaned
    }
}

pub fn untagged_ok_code(out: &mut Vec<u8>, code: &str, text: &str) {
    Reply::ok_code(code, text).write_untagged(out);
}

fn needs_literal(bytes: &[u8]) -> bool {
    let is_plain = |byte: &u8| byte.is_ascii() && !matches!(byte, b'\r' | b'\n' | 0);
    bytes.len() > 1000 || !bytes.iter().all(is_plain)
}

pub fn string(out: &mut Vec<u8>, bytes: &[u8]) {
    if needs_literal(bytes) {
        number(out, format_args!("{{{}}}\r\n", bytes.len()));
        out.extend_from_slice(bytes);
        return;
    }
    out.push(b'"');
    for &byte in bytes {
        if byte == b'"' || byte == b'\\' {
            out.push(b'\\');
        }
        out.push(byte);
    }
    out.push(b'"');
}

pub fn nstring(out: &mut Vec<u8>, bytes: Option<&[u8]>) {
    match bytes {
        Some(bytes) => string(out, bytes),
        None => out.extend_from_slice(b"NIL"),
    }
}

pub fn number(out: &mut Vec<u8>, value: impl Display) {
    out.extend_from_slice(value.to_string().as_bytes());
}
