use std::borrow::Cow;

use mail_parser::Charset;

const LOOKED_AT: usize = 2048;
const NAME: &[u8] = b"charset=";

fn known(label: &str) -> Option<Charset> {
    let label = label.trim().trim_matches(['"', '\'']);
    Charset::from_label(match label.to_ascii_lowercase().as_str() {
        "cp437" | "ibm437" | "cp-850" => b"cp850",
        "utf8" | "utf-8" | "us-ascii" | "ascii" => return None,
        _ => label.as_bytes(),
    })
}

fn hides_in_ascii(label: &str, bytes: &[u8]) -> bool {
    let label = label.trim().to_ascii_lowercase();
    let is_one = |all: &[&str]| all.iter().any(|start| label.starts_with(start));
    is_one(&["iso-2022", "utf-7", "utf7", "hz-"])
        || is_one(&["utf-16", "utf-32", "ucs-2"]) && bytes.contains(&0)
}

fn is_mostly_utf8(bytes: &[u8]) -> bool {
    let (mut good, mut bad) = (0, 0);
    for chunk in bytes.utf8_chunks() {
        good += chunk.valid().chars().filter(|c| !c.is_ascii()).count();
        bad += usize::from(!chunk.invalid().is_empty());
    }
    good >= bad
}

pub fn loose(bytes: &[u8]) -> Cow<'_, str> {
    match std::str::from_utf8(bytes) {
        Ok(text) => Cow::Borrowed(text),
        Err(_) if is_mostly_utf8(bytes) => String::from_utf8_lossy(bytes),
        Err(_) => Cow::Owned(Charset::Windows1252.decode(bytes).into_owned()),
    }
}

pub fn named_inside(html: &[u8]) -> Option<String> {
    let start = html[..html.len().min(LOOKED_AT)].to_ascii_lowercase();
    let place = start.windows(NAME.len()).position(|some| some == NAME)?;
    let rest = start[place + NAME.len()..].iter().copied();
    let label: String = rest
        .skip_while(|byte| matches!(byte, b'"' | b'\'' | b' '))
        .take_while(|byte| byte.is_ascii_alphanumeric() || b"-_:".contains(byte))
        .map(char::from)
        .collect();
    (!label.is_empty()).then_some(label)
}

pub fn text(label: Option<&str>, bytes: &[u8]) -> String {
    let label = label.unwrap_or_default();
    let charset = known(label);
    if let Some(charset) = charset.filter(|_| hides_in_ascii(label, bytes)) {
        return charset.decode(bytes).into_owned();
    }
    match (std::str::from_utf8(bytes), charset) {
        (Err(_), Some(charset)) => charset.decode(bytes).into_owned(),
        _ => loose(bytes).into_owned(),
    }
}
