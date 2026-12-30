use crate::smtp::Reply;

const MARKS_OF_A_WORD: usize = 4;
const LARGEST: usize = 250 * 1024;
const MOST_FIELDS: usize = 1000;
const MOST_STOPS: usize = 50;
const LONGEST_NAME: usize = 200;

pub struct Head<'a> {
    fields: Vec<&'a [u8]>,
    pub size: usize,
}

fn name(field: &[u8]) -> String {
    let end = field.iter().position(|byte| *byte == b':');
    let name = &field[..end.unwrap_or(field.len())];
    String::from_utf8_lossy(name)
        .trim_end()
        .to_ascii_lowercase()
}

fn is_ours(name: &str) -> bool {
    let ours = [
        "return-path",
        "delivered-to",
        "x-original-to",
        "authentication-results",
        "received-spf",
    ];
    ours.contains(&name) || name.starts_with("x-spam") || name.starts_with("x-acloud")
}

pub fn read(raw: &[u8]) -> Result<Head<'_>, Reply> {
    let mut fields = Vec::new();
    let (mut start, mut place) = (0, 0);
    while place < raw.len() {
        let end = raw[place..].iter().position(|byte| *byte == b'\n');
        let end = end.map_or(raw.len(), |end| place + end + 1);
        if end - place <= 2 && raw[place..end].iter().all(u8::is_ascii_whitespace) {
            break;
        }
        place = end;
        if place > LARGEST || fields.len() >= MOST_FIELDS {
            return Err(Reply::new(554, "5.6.0 The message header is too large"));
        }
        if !matches!(raw.get(place), Some(b' ' | b'\t')) {
            fields.push(&raw[start..place]);
            start = place;
        }
    }
    let stops = fields
        .iter()
        .filter(|field| name(field) == "received")
        .count();
    if stops > MOST_STOPS {
        return Err(Reply::new(
            554,
            "5.4.6 Too many Received headers, probably a mail loop",
        ));
    }
    Ok(Head {
        fields,
        size: place,
    })
}

struct Writer {
    address: String,
    loose_name: Option<String>,
}

fn is_address(text: &str) -> bool {
    let is_plain = !text.contains(|c: char| c.is_whitespace() || "<>()[]:;,\\\"".contains(c));
    is_plain && crate::store::parse_address(text).is_some()
}

fn is_loose(words: &str, never: &str) -> bool {
    let is_short = words.chars().count() <= LONGEST_NAME;
    is_short && !words.contains("=?") && !words.contains(|c: char| never.contains(c))
}

fn writer(field: &[u8]) -> Option<Writer> {
    let (_, value) = std::str::from_utf8(field).ok()?.split_once(':')?;
    let value = value.trim().replace("\r\n", "").replace('\t', " ");
    if value.contains(char::is_control) {
        return None;
    }
    let (address, words, never) = if let Some(open) = value.strip_suffix('>') {
        let (words, address) = open.rsplit_once('<')?;
        (address, words, "<>@\\\":;,")
    } else if let Some(open) = value.strip_suffix(')') {
        let (address, words) = open.split_once('(')?;
        (address.trim_end(), words, "<>@\\\"()")
    } else {
        (value.as_str(), "", "")
    };
    let is_strict = !value.ends_with(')') && is_phrase(words);
    if !is_address(address) || !(is_strict || is_loose(words, never)) {
        return None;
    }
    Some(Writer {
        address: address.to_owned(),
        loose_name: (!is_strict).then(|| words.trim().to_owned()),
    })
}

fn tidied(field: &[u8]) -> Vec<u8> {
    let found = matches!(name(field).as_str(), "from" | "sender").then(|| writer(field));
    let Some(Writer {
        address,
        loose_name: Some(words),
    }) = found.flatten()
    else {
        return field.to_vec();
    };
    let label = field.split(|byte| *byte == b':').next().unwrap_or(b"From");
    let label = String::from_utf8_lossy(label);
    format!("{label}: \"{words}\"\r\n <{address}>\r\n").into_bytes()
}

fn is_encoding(before: &str) -> bool {
    let word = before.rfind("=?").map(|start| &before[start..]);
    word.is_some_and(|word| word.matches('?').count() < MARKS_OF_A_WORD)
}

fn is_phrase(words: &str) -> bool {
    let (mut is_quoted, mut is_escaped) = (false, false);
    for (place, c) in words.char_indices() {
        match c {
            '"' if is_encoding(&words[..place]) => return false,
            _ if is_escaped => is_escaped = false,
            '\\' if is_quoted => is_escaped = true,
            '"' => is_quoted = !is_quoted,
            _ if !is_quoted && "<>()[]@:;,\\".contains(c) => return false,
            _ => {}
        }
    }
    !is_quoted
}

impl Head<'_> {
    pub fn without(&self, gone: &str) -> Option<Vec<u8>> {
        let kept: Vec<&&[u8]> = self
            .fields
            .iter()
            .filter(|field| name(field) != gone)
            .collect();
        let is_less = kept.len() < self.fields.len();
        is_less.then(|| {
            kept.into_iter()
                .flat_map(|field| field.iter().copied())
                .collect()
        })
    }

    pub fn says(&self, wanted: &str, text: &str) -> bool {
        let mut same = self.fields.iter().filter(|field| name(field) == wanted);
        same.any(|field| {
            let field = String::from_utf8_lossy(field).to_ascii_lowercase();
            let mut words = field.split_ascii_whitespace();
            words.any(|word| word == text)
        })
    }

    pub fn count(&self, wanted: &str) -> usize {
        let same = self.fields.iter().filter(|field| name(field) == wanted);
        same.count()
    }

    pub fn only_address(&self, wanted: &str) -> Option<String> {
        let mut same = self.fields.iter().filter(|field| name(field) == wanted);
        match (same.next(), same.next()) {
            (Some(field), None) => writer(field).map(|one| one.address),
            _ => None,
        }
    }

    pub fn sent(&self) -> Vec<u8> {
        let is_kept = |name: &str| !is_ours(name) && name != "received" && name != "bcc";
        let kept = self.fields.iter().filter(|field| is_kept(&name(field)));
        kept.flat_map(|field| tidied(field)).collect()
    }

    pub fn cleaned(&self) -> Vec<u8> {
        let kept = self.fields.iter().filter(|field| !is_ours(&name(field)));
        kept.flat_map(|field| field.iter().copied()).collect()
    }
}
