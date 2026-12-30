use acloud::blobs::{self, Blob, Upload};
use acloud::prelude::*;
use mail_parser::DateTime;

use super::words::{IN_A_LINE, base64_lines, line, parameter, person, plain, text};
use super::{Enclosed, Letter, Source};
use crate::mailbox::Contact;
use crate::mime::Decoder;

const AT_ONCE: u32 = 256 * 1024;
const LONGEST: usize = 76;

fn quoted(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() * 5 / 4);
    for row in text.replace("\r\n", "\n").split('\n') {
        let mut used = 0;
        let bytes = row.as_bytes();
        for (index, byte) in bytes.iter().copied().enumerate() {
            let is_last = index + 1 == bytes.len();
            let is_plain = byte.is_ascii_graphic() && byte != b'=' && !(byte == b'.' && index == 0);
            let is_kept = is_plain || byte == b' ' && !is_last;
            let width = if is_kept { 1 } else { 3 };
            if used + width >= LONGEST {
                out.extend_from_slice(b"=\r\n");
                used = 0;
            }
            match is_kept {
                true => out.push(byte),
                false => out.extend_from_slice(format!("={byte:02X}").as_bytes()),
            }
            used += width;
        }
        out.extend_from_slice(b"\r\n");
    }
    out
}

struct Writer {
    upload: Upload,
    mark: String,
}

impl Writer {
    fn say(&mut self, text: &str) -> Result<()> {
        self.upload.write(text.as_bytes())
    }

    fn open(&mut self, kind: &str) -> Result<String> {
        let mark = format!("{}-{kind}", self.mark);
        self.say(&format!(
            "Content-Type: multipart/{kind};\r\n boundary=\"{mark}\"\r\n\r\n"
        ))?;
        Ok(mark)
    }

    fn next(&mut self, mark: &str) -> Result<()> {
        self.say(&format!("\r\n--{mark}\r\n"))
    }

    fn close(&mut self, mark: &str) -> Result<()> {
        self.say(&format!("\r\n--{mark}--\r\n"))
    }

    fn body(&mut self, kind: &str, text: &str) -> Result<()> {
        self.say(&format!(
            "Content-Type: text/{kind}; charset=\"utf-8\"\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n"
        ))?;
        self.upload.write(&quoted(text))
    }

    fn written(&mut self, letter: &Letter) -> Result<()> {
        let Some(html) = &letter.html else {
            return self.body("plain", &letter.text);
        };
        let mark = self.open("alternative")?;
        self.next(&mark)?;
        self.body("plain", &letter.text)?;
        self.next(&mark)?;
        let drawn: Vec<&Enclosed> = letter.files.iter().filter(|one| one.id.is_some()).collect();
        if drawn.is_empty() {
            self.body("html", html)?;
            return self.close(&mark);
        }
        let inner = self.open("related")?;
        self.next(&inner)?;
        self.body("html", html)?;
        for file in drawn {
            self.next(&inner)?;
            self.file(file)?;
        }
        self.close(&inner)?;
        self.close(&mark)
    }

    fn file(&mut self, file: &Enclosed) -> Result<()> {
        let mut kind = vec![format!("{};", file.kind)];
        kind.extend(parameter("name", &file.name));
        let how = if file.id.is_some() {
            "inline;"
        } else {
            "attachment;"
        };
        let mut place = vec![how.to_owned()];
        place.extend(parameter("filename", &file.name));
        self.say(&line("Content-Type", &kind))?;
        self.say(&line("Content-Disposition", &place))?;
        if let Some(id) = &file.id {
            self.say(&format!("Content-ID: <{}>\r\n", plain(id)))?;
        }
        self.say("Content-Transfer-Encoding: base64\r\n\r\n")?;
        if let Some((blob, body, end)) = file.source.wrapped()? {
            let mut width = 0;
            pieces(&blob, (body, end), |bytes| {
                self.upload.write(&rewrapped(&bytes, &mut width))
            })?;
            return self.upload.write(b"\r\n");
        }
        let mut lines = Lines::default();
        file.source
            .each(|bytes| self.upload.write(&lines.feed(&bytes)))?;
        self.upload.write(&lines.finish())
    }
}

fn rewrapped(bytes: &[u8], width: &mut usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len() + bytes.len() / LONGEST * 2);
    let is_kept = |byte: &&u8| byte.is_ascii_alphanumeric() || b"+/=".contains(*byte);
    for byte in bytes.iter().filter(is_kept) {
        if *width == LONGEST {
            out.extend_from_slice(b"\r\n");
            *width = 0;
        }
        out.push(*byte);
        *width += 1;
    }
    out
}

#[derive(Default)]
struct Lines(Vec<u8>);

impl Lines {
    fn some(&mut self, count: usize) -> Vec<u8> {
        let out = base64_lines(&self.0[..count]);
        self.0.drain(..count);
        out
    }

    fn feed(&mut self, bytes: &[u8]) -> Vec<u8> {
        self.0.extend_from_slice(bytes);
        self.some(self.0.len() / IN_A_LINE * IN_A_LINE)
    }

    fn finish(&mut self) -> Vec<u8> {
        self.some(self.0.len())
    }
}

fn pieces(
    blob: &Blob,
    (mut place, end): (u64, u64),
    mut work: impl FnMut(Vec<u8>) -> Result<()>,
) -> Result<()> {
    while place < end {
        let count = u32::try_from(end - place).unwrap_or(AT_ONCE).min(AT_ONCE);
        let bytes = blob.read(place, count)?;
        if bytes.is_empty() {
            break;
        }
        place += bytes.len() as u64;
        work(bytes)?;
    }
    Ok(())
}

impl Source {
    fn wrapped(&self) -> Result<Option<(Blob, u64, u64)>> {
        match self {
            Self::Part { blob, part } if part.is_wrapped() => {
                Ok(Some((blobs::get(blob)?, part.body, part.end)))
            }
            _ => Ok(None),
        }
    }

    fn blob(&self) -> Result<Blob> {
        match self {
            Self::Blob(blob) => Ok(blob.clone()),
            Self::Part { blob, .. } => blobs::get(blob),
        }
    }

    pub fn size(&self) -> u64 {
        match self {
            Self::Blob(blob) => blob.size,
            Self::Part { part, .. } => part.unpacked_size(),
        }
    }

    pub fn each(&self, mut work: impl FnMut(Vec<u8>) -> Result<()>) -> Result<()> {
        let blob = self.blob()?;
        let (place, mut decoder) = match self {
            Self::Blob(_) => ((0, blob.size), None),
            Self::Part { part, .. } => ((part.body, part.end), Some(Decoder::new(part))),
        };
        pieces(&blob, place, |bytes| {
            work(match &mut decoder {
                Some(decoder) => decoder.feed(&bytes),
                None => bytes,
            })
        })?;
        match decoder {
            Some(mut decoder) => work(decoder.finish()),
            None => Ok(()),
        }
    }
}

fn people(name: &str, all: &[Contact]) -> String {
    let last = all.len().saturating_sub(1);
    let words: Vec<String> = all
        .iter()
        .enumerate()
        .flat_map(|(index, one)| {
            let mut words = person(&one.name, &one.address);
            if let Some(word) = words.last_mut()
                && index < last
            {
                word.push(',');
            }
            words
        })
        .collect();
    match words.is_empty() {
        true => String::new(),
        false => line(name, &words),
    }
}

fn ids(name: &str, all: &[String]) -> String {
    let words: Vec<String> = all.iter().map(|id| format!("<{}>", plain(id))).collect();
    match words.is_empty() {
        true => String::new(),
        false => line(name, &words),
    }
}

fn head(letter: &Letter) -> String {
    let date = DateTime::from_timestamp(letter.date.unix_seconds()).to_rfc822();
    let from = std::slice::from_ref(&letter.from);
    [
        format!("Date: {date}\r\n"),
        people("From", from),
        people("To", &letter.to),
        people("Cc", &letter.cc),
        people("Bcc", &letter.bcc),
        line("Subject", &text(&letter.subject)),
        ids("Message-ID", std::slice::from_ref(&letter.message_id)),
        ids("In-Reply-To", letter.parent.as_slice()),
        ids("References", &letter.references),
        match letter.is_automatic {
            true => "Auto-Submitted: auto-replied\r\n".to_owned(),
            false => String::new(),
        },
        "MIME-Version: 1.0\r\n".to_owned(),
    ]
    .concat()
}

pub fn write(letter: &Letter) -> Result<Blob> {
    let mark: String = letter
        .message_id
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(24)
        .collect();
    let mut writer = Writer {
        upload: blobs::create("message.eml", "message/rfc822")?,
        mark: format!("=_{mark}"),
    };
    writer.say(&head(letter))?;
    let is_drawn = |one: &&Enclosed| one.id.is_some() && letter.html.is_some();
    let files: Vec<&Enclosed> = letter.files.iter().filter(|one| !is_drawn(one)).collect();
    if files.is_empty() {
        writer.written(letter)?;
        return writer.upload.finish();
    }
    let mark = writer.open("mixed")?;
    writer.next(&mark)?;
    writer.written(letter)?;
    for file in files {
        writer.next(&mark)?;
        writer.file(file)?;
    }
    writer.close(&mark)?;
    writer.upload.finish()
}
