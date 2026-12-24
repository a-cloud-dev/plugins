use acloud::blobs::Blob;
use acloud::prelude::*;

const SHOWN_BYTES: u64 = 20_000;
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

pub fn is_text(name: &str, media_type: &str) -> bool {
    let kind = media_type.split(';').next().unwrap_or_default().trim();
    if kind == "application/octet-stream" {
        let ending = name.rsplit_once('.').map(|(_, end)| end.to_lowercase());
        return ending.is_some_and(|end| ENDINGS.contains(&end.as_str()));
    }
    kind.starts_with("text/") || TYPES.contains(&kind)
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

pub fn read(blob: &Blob) -> Result<Peek> {
    if !is_text(&blob.name, &blob.media_type) {
        return Err(Error::not_found());
    }
    Ok(Peek {
        text: decoded(&blob.read(0, SHOWN_BYTES as u32)?),
        cut: blob.size > SHOWN_BYTES,
    })
}
