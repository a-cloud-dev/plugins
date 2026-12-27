mod office;
mod packed;
mod pdf;
mod xml;

#[cfg(test)]
mod tests;

use acloud::blobs::Blob;
use acloud::prelude::*;

use packed::Room;

const SHOWN_BYTES: u64 = 20_000;
pub const LARGEST_PACKED: u64 = 8 * 1024 * 1024;
const MOST_UNPACKED: usize = 4 * 1024 * 1024;
const AT_ONCE: u32 = 256 * 1024;
const OFFICE: [&str; 6] = ["docx", "xlsx", "pptx", "odt", "ods", "odp"];
const TYPES: [&str; 5] = [
    "application/json",
    "application/xml",
    "application/yaml",
    "application/x-yaml",
    "application/toml",
];
const ENDINGS: [&str; 12] = [
    "txt", "md", "csv", "tsv", "log", "json", "xml", "yaml", "yml", "toml", "ini", "ics",
];

#[data]
pub struct Peek {
    pub text: String,
    pub cut: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Text,
    Office,
    Pdf,
}

fn kind_of(name: &str, media_type: &str) -> Option<Kind> {
    let kind = media_type.split(';').next().unwrap_or_default().trim();
    let ending = name.rsplit_once('.').map(|(_, end)| end.to_lowercase());
    let ending = ending.unwrap_or_default();
    if kind == "application/pdf" || ending == "pdf" {
        return Some(Kind::Pdf);
    }
    if OFFICE.contains(&ending.as_str()) {
        return Some(Kind::Office);
    }
    let is_text = match kind {
        "application/octet-stream" => ENDINGS.contains(&ending.as_str()),
        _ => kind.starts_with("text/") || TYPES.contains(&kind),
    };
    is_text.then_some(Kind::Text)
}

pub fn is_text(name: &str, media_type: &str) -> bool {
    kind_of(name, media_type) == Some(Kind::Text)
}

pub fn is_document(name: &str, media_type: &str, size: u64) -> bool {
    let kind = kind_of(name, media_type);
    size <= LARGEST_PACKED && matches!(kind, Some(Kind::Office | Kind::Pdf))
}

pub fn decoded(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(wrong) if wrong.error_len().is_none() => {
            String::from_utf8_lossy(&bytes[..wrong.valid_up_to()]).into_owned()
        }
        Err(_) => bytes.iter().map(|byte| char::from(*byte)).collect(),
    }
}

fn whole(blob: &Blob) -> Result<Vec<u8>> {
    let mut all = Vec::new();
    while (all.len() as u64) < blob.size {
        let some = blob.read(all.len() as u64, AT_ONCE)?;
        if some.is_empty() {
            break;
        }
        all.extend(some);
    }
    Ok(all)
}

fn tidy(text: &str) -> String {
    let lines = text.lines().map(str::trim_end);
    let mut out = String::with_capacity(text.len());
    for line in lines {
        let is_second = line.is_empty() && (out.is_empty() || out.ends_with("\n\n"));
        if !is_second {
            out.push_str(line);
            out.push('\n');
        }
    }
    out.truncate(out.trim_end().len());
    out
}

fn unpacked(kind: Kind, bytes: &[u8]) -> Peek {
    let most = SHOWN_BYTES as usize;
    let mut room = Room::new(MOST_UNPACKED);
    let text = match kind {
        Kind::Pdf => pdf::text(bytes, room, most),
        _ => office::text(bytes, &mut room, most),
    };
    let whole = text.unwrap_or_default();
    let mut text = tidy(&whole);
    let cut = whole.len() > most || text.len() > most;
    text.truncate(text.floor_char_boundary(most));
    Peek { text, cut }
}

pub fn read(blob: &Blob) -> Result<Peek> {
    match kind_of(&blob.name, &blob.media_type) {
        None => Err(Error::not_found()),
        Some(Kind::Text) => Ok(Peek {
            text: decoded(&blob.read(0, SHOWN_BYTES as u32)?),
            cut: blob.size > SHOWN_BYTES,
        }),
        Some(_) if blob.size > LARGEST_PACKED => Err(Error::not_found()),
        Some(kind) => Ok(unpacked(kind, &whole(blob)?)),
    }
}
