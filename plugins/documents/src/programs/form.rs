use acloud::blobs::{self, Blob};
use acloud::prelude::*;
use acloud::serve::Served;

const EDGE: u64 = 64 * 1024;
const PIECE: u32 = 512 * 1024;
const ANY: &str = "application/octet-stream";

pub struct Sent {
    pub fields: Vec<(String, String)>,
    pub name: String,
    pub file: Option<Blob>,
}

struct Part {
    field: String,
    file: Option<String>,
    from: usize,
    to: Option<usize>,
}

impl Sent {
    pub fn get(&self, name: &str) -> Option<&str> {
        let found = self.fields.iter().find(|(one, _)| one == name);
        found
            .map(|(_, value)| value.trim())
            .filter(|value| !value.is_empty())
    }
}

fn find(bytes: &[u8], wanted: &[u8]) -> Option<usize> {
    bytes.windows(wanted.len()).position(|part| part == wanted)
}

fn named(line: &str, name: &str) -> Option<String> {
    let start = format!("{name}=");
    let mut parts = line.split(';').map(str::trim);
    let value = parts.find_map(|part| part.strip_prefix(start.as_str()))?;
    Some(value.trim_matches('"').to_owned())
}

fn unescaped(text: &str) -> String {
    let text = text
        .strip_prefix("UTF-8''")
        .or_else(|| text.strip_prefix("utf-8''"));
    let text = text.unwrap_or_default().replace('+', "%2B");
    let asked = super::asked::Asked::of(&format!("name={}", text.replace('&', "%26")));
    asked.get("name").unwrap_or_default().to_owned()
}

fn parts(bytes: &[u8], mark: &[u8]) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut at = find(bytes, mark).map(|at| at + mark.len());
    while let Some(start) = at {
        let rest = bytes.get(start..).unwrap_or_default();
        let Some(end) = find(rest, b"\r\n\r\n") else {
            break;
        };
        let head = String::from_utf8_lossy(rest.get(..end).unwrap_or_default());
        let is_way = |line: &&str| {
            line.to_ascii_lowercase()
                .starts_with("content-disposition:")
        };
        let line = head.lines().find(is_way).unwrap_or_default().to_owned();
        let from = start + end + 4;
        let to = find(bytes.get(from..).unwrap_or_default(), mark).map(|to| from + to);
        let coded = named(&line, "filename*").map(|name| unescaped(&name));
        parts.push(Part {
            field: named(&line, "name").unwrap_or_default(),
            file: coded.or_else(|| named(&line, "filename")),
            from,
            to: to.map(|to| to.saturating_sub(2)),
        });
        at = to.map(|to| to + mark.len());
    }
    parts
}

fn boundary(request: &Served) -> Option<Vec<u8>> {
    let kind = request.header("content-type")?;
    let is_form = kind.to_ascii_lowercase().starts_with("multipart/form-data");
    let mark = named(kind, "boundary").filter(|mark| is_form && !mark.is_empty())?;
    Some(format!("--{mark}").into_bytes())
}

fn text(bytes: &[u8], part: &Part) -> (String, String) {
    let to = part.to.unwrap_or(bytes.len());
    let value = bytes.get(part.from..to).unwrap_or_default();
    (
        part.field.clone(),
        String::from_utf8_lossy(value).into_owned(),
    )
}

fn is_text(part: &&Part) -> bool {
    part.file.is_none()
}

fn cut(blob: &Blob, (from, to): (u64, u64)) -> Result<Blob> {
    let mut file = blobs::create("upload", ANY)?;
    let mut at = from;
    while at < to {
        let long = u32::try_from(to - at).unwrap_or(PIECE).min(PIECE);
        file.write(&blob.read(at, long)?)?;
        at += u64::from(long);
    }
    file.finish()
}

fn small(bytes: &[u8], mark: &[u8]) -> Result<Sent> {
    let parts = parts(bytes, mark);
    let held = parts.iter().find(|part| part.file.is_some());
    let content = held.and_then(|part| bytes.get(part.from..part.to?));
    Ok(Sent {
        fields: parts
            .iter()
            .filter(is_text)
            .map(|part| text(bytes, part))
            .collect(),
        name: held.and_then(|part| part.file.clone()).unwrap_or_default(),
        file: content
            .map(|content| blobs::store("upload", ANY, content))
            .transpose()?,
    })
}

fn large(blob: &Blob, mark: &[u8]) -> Result<Sent> {
    let edge = u32::try_from(EDGE).unwrap_or(u32::MAX);
    let head = blob.read(0, edge)?;
    let first = parts(&head, mark);
    let Some(held) = first.iter().find(|part| part.file.is_some()) else {
        return Err(Error::invalid("the file comes after too much else"));
    };
    let from = held.from as u64;
    let (to, tail) = match held.to {
        Some(to) => (to as u64, blob.read(to as u64, PIECE)?),
        None => {
            let start = blob.size.saturating_sub(EDGE).max(from);
            let tail = blob.read(start, edge)?;
            let at = find(&tail, mark).ok_or_else(|| Error::invalid("the form has no end"))?;
            let end = start + (at as u64).saturating_sub(2);
            (end, tail.get(at..).unwrap_or_default().to_vec())
        }
    };
    let last = parts(&tail, mark);
    let before = first
        .iter()
        .filter(is_text)
        .filter(|part| part.from < held.from);
    let before = before.map(|part| text(&head, part));
    let after = last.iter().filter(is_text).map(|part| text(&tail, part));
    Ok(Sent {
        fields: before.chain(after).collect(),
        name: held.file.clone().unwrap_or_default(),
        file: Some(cut(blob, (from, to))?),
    })
}

pub fn form(request: &Served) -> Result<Sent> {
    let mark = boundary(request).ok_or_else(|| Error::invalid("send a form with a file"))?;
    match &request.upload {
        Some(blob) => large(blob, &mark),
        None => small(&request.body, &mark),
    }
}
