use super::{Way, error_at, name};

const PARTS: &[(&str, &str)] = &[
    ("#Totals", "#Ergebnisse"),
    ("#Headers", "#Kopfzeilen"),
    ("#Data", "#Daten"),
    ("#All", "#Alle"),
    ("#This Row", "#Diese Zeile"),
];

struct Scan<'a> {
    rest: &'a str,
    out: String,
    way: Way,
    braces: usize,
    word: bool,
}

pub(super) fn translate(text: &str, way: Way) -> String {
    let mut scan = Scan {
        rest: text,
        out: String::with_capacity(text.len() + 8),
        way,
        braces: 0,
        word: false,
    };
    while let Some(next) = scan.rest.chars().next() {
        scan.step(next);
    }
    scan.out
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '.' | '\\' | '?')
}

fn quoted(text: &str, mark: char) -> usize {
    let mut inside = false;
    for (at, c) in text.char_indices() {
        if c == mark {
            if inside && !text[at + 1..].starts_with(mark) || at > 0 && !inside {
                return at + 1;
            }
            inside = at == 0 || !inside;
        }
    }
    text.len()
}

fn bracketed(text: &str) -> usize {
    let mut depth = 0usize;
    for (at, c) in text.char_indices() {
        match c {
            '[' => depth += 1,
            ']' if depth <= 1 => return at + 1,
            ']' => depth -= 1,
            _ => {}
        }
    }
    text.len()
}

impl Scan<'_> {
    fn decimal(&self) -> char {
        if self.way == Way::In { ',' } else { '.' }
    }

    fn step(&mut self, next: char) {
        let follows = self.word;
        self.word = false;
        match next {
            '"' | '\'' => self.copy(quoted(self.rest, next)),
            '[' => self.part(),
            '#' if self.error() => {}
            _ if !follows && self.starts_number(next) => self.number(),
            _ if next.is_alphabetic() || matches!(next, '_' | '\\') => self.name(),
            '{' | '}' => {
                self.braces = usize::from(next == '{');
                self.copy(1);
            }
            ',' | ';' | '.' => {
                self.out.push(self.separator(next));
                self.rest = &self.rest[1..];
            }
            _ => {
                self.word = next == '$';
                self.copy(next.len_utf8());
            }
        }
    }

    fn copy(&mut self, length: usize) {
        let (done, rest) = self.rest.split_at(length);
        self.out.push_str(done);
        self.rest = rest;
    }

    fn separator(&self, found: char) -> char {
        match (self.way, self.braces > 0, found) {
            (Way::Out, false, ',') => ';',
            (Way::Out, true, ',') => '.',
            (Way::In, false, ';') | (Way::In, true, '.') => ',',
            _ => found,
        }
    }

    fn part(&mut self) {
        let length = bracketed(self.rest);
        let mut inner = self.rest[..length].to_string();
        for (english, german) in PARTS {
            inner = match self.way {
                Way::Out => inner.replace(english, german),
                Way::In => inner.replace(german, english),
            };
        }
        self.out.push_str(&inner);
        self.rest = &self.rest[length..];
    }

    fn error(&mut self) -> bool {
        let Some((length, shown)) = error_at(self.rest, self.way) else {
            return false;
        };
        self.out.push_str(shown);
        self.rest = &self.rest[length..];
        true
    }

    fn starts_number(&self, next: char) -> bool {
        next.is_ascii_digit()
            || next == self.decimal()
                && self.rest[1..].starts_with(|c: char| c.is_ascii_digit())
                && !self.out.ends_with(|c: char| c.is_ascii_digit())
    }

    fn number(&mut self) {
        let point = self.decimal();
        let shown = if point == '.' { ',' } else { '.' };
        let mut seen = false;
        while let Some(c) = self.rest.chars().next() {
            let more = self.rest[1..].starts_with(|c: char| c.is_ascii_digit());
            if c == point && !seen && more {
                seen = true;
                self.out.push(shown);
                self.rest = &self.rest[1..];
            } else if c.is_ascii_digit() {
                self.copy(1);
            } else {
                break;
            }
        }
        self.word = self.rest.starts_with(['e', 'E']);
    }

    fn name(&mut self) {
        let end = self.rest.find(|c| !is_word(c)).unwrap_or(self.rest.len());
        let word = &self.rest[..end];
        let after = &self.rest[end..];
        let constant = matches!(
            word.to_uppercase().as_str(),
            "TRUE" | "FALSE" | "WAHR" | "FALSCH"
        );
        let known = after.starts_with('(') || constant && !after.starts_with('!');
        let shown = if known { name(word, self.way) } else { None };
        self.out.push_str(shown.unwrap_or(word));
        self.rest = after;
        self.word = true;
    }
}
