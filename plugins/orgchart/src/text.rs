use crate::language::refuse;
use acloud::prelude::*;

pub const NAME: usize = 100;
pub const LINE: usize = 120;
pub const PHONE: usize = 50;
pub const ROLE: usize = 60;
pub const MOST_ROLES: usize = 10;

const EACH: u64 = 0x0101_0101_0101_0101;
const HIGH: u64 = EACH * 0x80;

fn is_plain(eight: [u8; 8]) -> bool {
    let bytes = u64::from_le_bytes(eight);
    let is_ascii = bytes & HIGH == 0;
    let is_printed = ((bytes | HIGH) - EACH * 0x20) & HIGH == HIGH && (bytes + EACH) & HIGH == 0;
    if !is_ascii || !is_printed {
        return false;
    }
    let spaces = !((bytes ^ (EACH * 0x20)) + EACH * 0x7F) & HIGH;
    spaces & (spaces >> 8) == 0
}

fn is_fine_after(mut before: u8, bytes: &[u8]) -> bool {
    bytes.iter().all(|byte| {
        let may_be_space = matches!(byte, 0..=31 | 127 | 0xC2 | 0xE1..=0xE3);
        let is_fine = !may_be_space && !(*byte == b' ' && before == b' ');
        before = *byte;
        is_fine
    })
}

fn is_clean(text: &str) -> bool {
    let mut before = b' ';
    let (eights, rest) = text.as_bytes().as_chunks::<8>();
    for eight in eights {
        let is_fine = if is_plain(*eight) {
            !(before == b' ' && eight[0] == b' ')
        } else {
            is_fine_after(before, eight)
        };
        if !is_fine {
            return false;
        }
        before = eight[7];
    }
    before = if is_fine_after(before, rest) {
        rest.last().copied().unwrap_or(before)
    } else {
        return false;
    };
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
    if is_clean(text) {
        return within(text, most).to_owned();
    }
    within(&clean(text), most).to_owned()
}

pub fn within(text: &str, most: usize) -> &str {
    if text.len() <= most {
        return text;
    }
    let end = text.char_indices().nth(most);
    end.map_or(text, |(at, _)| &text[..at])
}

pub fn line(text: &str, most: usize) -> Result<String> {
    let text = clean(text);
    if within(&text, most).len() < text.len() {
        return Err(refuse(
            "One of the entries is too long",
            "Eine der Angaben ist zu lang",
        ));
    }
    Ok(text)
}

pub fn roles(wanted: impl Iterator<Item = impl AsRef<str>>) -> Result<Vec<String>> {
    let mut found: Vec<String> = Vec::new();
    let mut keys: Vec<String> = Vec::new();
    for one in wanted {
        let role = line(one.as_ref(), ROLE)?;
        let plain = role.to_lowercase();
        if !role.is_empty() && !keys.contains(&plain) {
            found.push(role);
            keys.push(plain);
        }
    }
    if found.len() > MOST_ROLES {
        return Err(refuse(
            "One position holds at most 10 roles",
            "Eine Stelle hat höchstens 10 Rollen",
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
            ("Ida Lund  in Kiel", "Ida Lund in Kiel"),
            ("Ida Lun  d in Kiel", "Ida Lun d in Kiel"),
            ("Ida Lu\u{7f}nd", "Ida Lu nd"),
            ("abcdefg habc", "abcdefg habc"),
            ("abcdefg  habc", "abcdefg habc"),
            ("abcdefgh ", "abcdefgh"),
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
