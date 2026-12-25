pub enum Piece<'a> {
    Open(&'a [u8], &'a [u8], bool),
    Close(&'a [u8]),
    Text(&'a [u8]),
}

pub struct Pieces<'a>(&'a [u8]);

pub fn pieces(bytes: &[u8]) -> Pieces<'_> {
    Pieces(bytes)
}

impl<'a> Iterator for Pieces<'a> {
    type Item = Piece<'a>;

    fn next(&mut self) -> Option<Piece<'a>> {
        let first = *self.0.first()?;
        let mark = if first == b'<' { b'>' } else { b'<' };
        let end = self.0.iter().position(|byte| *byte == mark);
        let end = end.unwrap_or(self.0.len());
        if first != b'<' {
            let (text, rest) = self.0.split_at(end);
            self.0 = rest;
            return Some(Piece::Text(text));
        }
        let tag = self.0.get(1..end).unwrap_or_default();
        self.0 = self.0.get(end + 1..).unwrap_or_default();
        if let Some(name) = tag.strip_prefix(b"/") {
            return Some(Piece::Close(name));
        }
        let (tag, is_empty) = match tag.strip_suffix(b"/") {
            Some(tag) => (tag, true),
            None => (tag, false),
        };
        let cut = tag.iter().position(u8::is_ascii_whitespace);
        let (name, rest) = tag.split_at(cut.unwrap_or(tag.len()));
        Some(Piece::Open(name, rest, is_empty))
    }
}

pub fn has(attributes: &[u8], wanted: &[u8]) -> bool {
    attributes
        .split(u8::is_ascii_whitespace)
        .any(|one| one == wanted)
}

fn entity(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => {
            let digits = name.strip_prefix('#')?;
            let code = match digits.strip_prefix('x') {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => digits.parse().ok()?,
            };
            char::from_u32(code)
        }
    }
}

pub fn plain(text: &[u8], out: &mut String) {
    let text = String::from_utf8_lossy(text);
    let mut rest = text.as_ref();
    while let Some((before, after)) = rest.split_once('&') {
        out.push_str(before);
        let found = after.split_once(';');
        match found.and_then(|(name, rest)| Some((entity(name)?, rest))) {
            Some((letter, after)) => {
                out.push(letter);
                rest = after;
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
}
