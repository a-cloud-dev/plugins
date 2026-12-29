use acloud::Error;
use acloud::prelude::*;

use crate::fail;

const WINDOWS: [char; 32] = [
    '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}',
    '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ',
];
const FIRST_OF_WINDOWS: u8 = 0x80;

fn unreadable() -> Error {
    fail::invalid(
        "This file cannot be read. Choose a CSV file. Excel writes one with “Save as”.",
        "Diese Datei lässt sich nicht lesen. Wähle eine CSV-Datei. Excel schreibt sie mit „Speichern unter“.",
    )
}

fn wide(bytes: &[u8], unit: fn([u8; 2]) -> u16) -> Option<String> {
    let units = bytes.as_chunks::<2>().0.iter().map(|pair| unit(*pair));
    char::decode_utf16(units).collect::<Result<_, _>>().ok()
}

fn windows(bytes: &[u8]) -> String {
    let letter = |byte: &u8| {
        let at = byte.checked_sub(FIRST_OF_WINDOWS).map(usize::from);
        let special = at.and_then(|at| WINDOWS.get(at)).copied();
        special.unwrap_or(char::from(*byte))
    };
    bytes.iter().map(letter).collect()
}

fn is_text(text: &str) -> bool {
    let is_odd = |c: char| c < ' ' && !['\t', '\n', '\r', '\u{b}', '\u{c}'].contains(&c);
    !text.trim().is_empty() && !text.starts_with("%PDF") && !text.contains(is_odd)
}

pub fn text(bytes: &[u8]) -> Result<String> {
    let found = match bytes {
        [0xff, 0xfe, rest @ ..] => wide(rest, u16::from_le_bytes),
        [0xfe, 0xff, rest @ ..] => wide(rest, u16::from_be_bytes),
        _ => {
            let plain = std::str::from_utf8(bytes).map(str::to_owned);
            Some(plain.unwrap_or_else(|_| windows(bytes)))
        }
    };
    found.filter(|text| is_text(text)).ok_or_else(unreadable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn umlauts_are_read_however_the_table_was_saved() {
        let wanted = "Größe;Öl – 5 €";
        let wide = |unit: fn(u16) -> [u8; 2]| -> Vec<u8> {
            let marked = format!("\u{feff}{wanted}");
            marked.encode_utf16().flat_map(unit).collect()
        };
        let windows = b"Gr\xf6\xdfe;\xd6l \x96 5 \x80".to_vec();
        for bytes in [
            wanted.as_bytes().to_vec(),
            windows,
            wide(u16::to_le_bytes),
            wide(u16::to_be_bytes),
        ] {
            assert_eq!(text(&bytes).ok().as_deref(), Some(wanted));
        }
    }

    #[test]
    fn what_is_no_text_is_refused() {
        for bytes in [
            &b"\x89PNG\r\n\x1a\n\x00"[..],
            b"PK\x03\x04\x14\x00",
            b"%PDF-1.7\n",
            b" \n",
        ] {
            assert!(text(bytes).is_err());
        }
    }
}
