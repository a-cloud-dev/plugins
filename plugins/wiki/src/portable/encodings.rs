use encoding_rs::{Encoding, MACINTOSH, WINDOWS_1252};

const STANDARD: [(u8, &str); 10] = [
    (0x27, "’"),
    (0x60, "‘"),
    (0xa1, "¡¢£⁄¥ƒ§¤'“«‹›ﬁﬂ"),
    (0xb1, "–†‡·"),
    (0xb6, "¶•‚„”»…‰"),
    (0xbf, "¿"),
    (0xd0, "—"),
    (0xe8, "ŁØŒº"),
    (0xf1, "æ"),
    (0xf8, "łøœß"),
];
const REST: [(u8, &str); 3] = [(0xe1, "Æ"), (0xe3, "ª"), (0xf5, "ı")];
const GREEK: [(u8, &str); 3] = [
    (0x41, "ΑΒΧΔΕΦΓΗΙϑΚΛΜΝΟΠΘΡΣΤΥςΩΞΨΖ"),
    (0x61, "αβχδεφγηιϕκλμνοπθρστυϖωξψζ"),
    (0xb0, "°±″≥×∝∂•÷≠≡≈…"),
];

pub type Table = Vec<String>;

fn single(encoding: &'static Encoding) -> Table {
    (0..=255_u8)
        .map(|code| {
            let code = [code];
            let (text, _) = encoding.decode_without_bom_handling(&code);
            if code[0] < 32 {
                String::new()
            } else {
                text.into_owned()
            }
        })
        .collect()
}

fn ascii() -> Table {
    (0..=255_u8)
        .map(|code| match code {
            32..=126 => char::from(code).to_string(),
            _ => String::new(),
        })
        .collect()
}

fn with(mut table: Table, runs: &[(u8, &str)]) -> Table {
    for (from, signs) in runs {
        for (place, sign) in (usize::from(*from)..).zip(signs.chars()) {
            if let Some(held) = table.get_mut(place) {
                *held = sign.to_string();
            }
        }
    }
    table
}

pub fn standard() -> Table {
    with(with(ascii(), &STANDARD), &REST)
}

pub fn windows() -> Table {
    single(WINDOWS_1252)
}

pub fn symbols() -> Table {
    with(ascii(), &GREEK)
}

pub fn named(name: &str) -> Option<Table> {
    match name {
        "WinAnsiEncoding" | "PDFDocEncoding" => Some(windows()),
        "MacRomanEncoding" => Some(single(MACINTOSH)),
        "StandardEncoding" => Some(standard()),
        _ => None,
    }
}
