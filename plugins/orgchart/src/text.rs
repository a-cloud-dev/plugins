use crate::language::refuse;
use acloud::prelude::*;

pub const NAME: usize = 100;
pub const LINE: usize = 120;
pub const PHONE: usize = 50;
pub const ROLE: usize = 60;
pub const MOST_ROLES: usize = 10;

fn is_clean(text: &str) -> bool {
    let mut before = b' ';
    for byte in text.bytes() {
        let may_be_space = matches!(byte, 0..=31 | 127 | 0xC2 | 0xE1..=0xE3);
        if may_be_space || (byte == b' ' && before == b' ') {
            return false;
        }
        before = byte;
    }
    before != b' ' || text.is_empty()
}

pub fn clean(text: &str) -> String {
    if is_clean(text) {
        return text.to_owned();
    }
    let words: Vec<&str> = text
        .split(|sign: char| sign.is_whitespace() || sign.is_control())
        .filter(|word| !word.is_empty())
        .collect();
    words.join(" ")
}

pub fn cut(text: &str, most: usize) -> String {
    let text = clean(text);
    if text.len() <= most {
        return text;
    }
    text.chars().take(most).collect()
}

pub fn line(text: &str, most: usize) -> Result<String> {
    let text = clean(text);
    if text.chars().count() > most {
        return Err(refuse(
            "One of the entries is too long",
            "Eine der Angaben ist zu lang",
        ));
    }
    Ok(text)
}

pub fn roles(wanted: impl Iterator<Item = impl AsRef<str>>) -> Result<Vec<String>> {
    let mut found: Vec<String> = Vec::new();
    for one in wanted {
        let role = line(one.as_ref(), ROLE)?;
        if !role.is_empty() && !found.iter().any(|held| key(held) == key(&role)) {
            found.push(role);
        }
    }
    if found.len() > MOST_ROLES {
        return Err(refuse(
            "One position holds at most 10 roles",
            "Eine Position hat höchstens 10 Rollen",
        ));
    }
    Ok(found)
}

pub fn key(text: &str) -> String {
    clean(text).to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::{clean, cut, key};

    #[test]
    fn spaces_of_every_kind_become_one() {
        for (text, wanted) in [
            ("Jürgen Groß", "Jürgen Groß"),
            ("  Ida   Lund ", "Ida Lund"),
            ("Ida\u{a0}Lund", "Ida Lund"),
            ("Ida\u{2009}Lund\u{3000}", "Ida Lund"),
            ("Ida\r\nLund\u{85}", "Ida Lund"),
            ("Tab\tTab", "Tab Tab"),
            ("山田 太郎", "山田 太郎"),
            (" ", ""),
            ("", ""),
        ] {
            assert_eq!(clean(text), wanted, "{text:?}");
        }
        assert_eq!(key("ÄRGER  "), "ärger");
        assert_eq!(cut("äöü", 2), "äö");
    }
}
