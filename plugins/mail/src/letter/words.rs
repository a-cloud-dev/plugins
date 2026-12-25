const LINE: usize = 76;
const WORD: usize = 42;
const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

static PAIRS: [u16; 4096] = pairs();

const fn pairs() -> [u16; 4096] {
    let mut all = [0; 4096];
    let mut at = 0;
    while at < all.len() {
        all[at] = u16::from_le_bytes([LETTERS[at >> 6], LETTERS[at & 63]]);
        at += 1;
    }
    all
}

fn four(some: &[u8; 3]) -> [u8; 4] {
    let all = usize::from(some[0]) << 16 | usize::from(some[1]) << 8 | usize::from(some[2]);
    let both = u32::from(PAIRS[all >> 12]) | u32::from(PAIRS[all & 4095]) << 16;
    both.to_le_bytes()
}

pub fn base64(bytes: &[u8], out: &mut Vec<u8>) {
    let (threes, rest) = bytes.as_chunks::<3>();
    let start = out.len();
    out.resize(start + threes.len() * 4, 0);
    let (fours, _) = out[start..].as_chunks_mut::<4>();
    for (to, some) in fours.iter_mut().zip(threes) {
        *to = four(some);
    }
    if let Some(a) = rest.first() {
        let b = rest.get(1).copied();
        let [first, second, third, _] = four(&[*a, b.unwrap_or(0), 0]);
        let third = if b.is_some() { third } else { b'=' };
        out.extend_from_slice(&[first, second, third, b'=']);
    }
}

fn encoded(word: &str) -> String {
    let mut out = b"=?utf-8?B?".to_vec();
    base64(word.as_bytes(), &mut out);
    out.extend_from_slice(b"?=");
    String::from_utf8(out).unwrap_or_default()
}

fn is_simple(text: &str) -> bool {
    let is_plain = |c: char| c == ' ' || c.is_ascii_graphic();
    text.chars().all(is_plain)
        && !text.contains("=?")
        && text.split(' ').all(|word| word.len() < LINE - 2)
}

fn pieces(text: &str) -> Vec<String> {
    let mut all = Vec::new();
    let mut open = String::new();
    for c in text.chars() {
        if open.len() + c.len_utf8() > WORD {
            all.push(encoded(&open));
            open.clear();
        }
        open.push(c);
    }
    if !open.is_empty() {
        all.push(encoded(&open));
    }
    all
}

pub fn plain(text: &str) -> String {
    let text: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    text.trim().to_owned()
}

pub fn text(value: &str) -> Vec<String> {
    let value = plain(value);
    match is_simple(&value) {
        true => value.split(' ').map(str::to_owned).collect(),
        false => pieces(&value),
    }
}

pub fn person(name: &str, address: &str) -> Vec<String> {
    let name = plain(name);
    let mut all = if name.is_empty() {
        Vec::new()
    } else if is_simple(&name) {
        let quoted = name.replace('\\', "\\\\").replace('"', "\\\"");
        format!("\"{quoted}\"")
            .split(' ')
            .map(str::to_owned)
            .collect()
    } else {
        pieces(&name)
    };
    all.push(format!("<{address}>"));
    all
}

pub fn parameter(name: &str, value: &str) -> Vec<String> {
    let value = plain(value);
    let is_short = value.len() < LINE - name.len() - 6;
    if is_short && is_simple(&value) {
        let quoted = value.replace('\\', "\\\\").replace('"', "\\\"");
        return vec![format!("{name}=\"{quoted}\"")];
    }
    let mut all: Vec<String> = Vec::new();
    let mut open = String::new();
    for byte in value.bytes() {
        if open.len() + 3 > WORD + 10 {
            all.push(std::mem::take(&mut open));
        }
        match byte.is_ascii_alphanumeric() || b"-._".contains(&byte) {
            true => open.push(char::from(byte)),
            false => open.push_str(&format!("%{byte:02X}")),
        }
    }
    all.push(open);
    let last = all.len() - 1;
    all.iter()
        .enumerate()
        .map(|(index, piece)| {
            let start = if index == 0 { "utf-8''" } else { "" };
            let end = if index == last { "" } else { ";" };
            format!("{name}*{index}*={start}{piece}{end}")
        })
        .collect()
}

pub fn line(name: &str, words: &[String]) -> String {
    let mut out = format!("{name}:");
    let mut used = out.len();
    for (index, word) in words.iter().enumerate() {
        if used + 1 + word.len() > LINE && index > 0 {
            out.push_str("\r\n");
            used = 0;
        }
        out.push(' ');
        out.push_str(word);
        used += 1 + word.len();
    }
    out.push_str("\r\n");
    out
}
