const LINE: usize = 76;
const WORD: usize = 42;
pub const IN_A_LINE: usize = LINE / 4 * 3;
const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

static FIRST: [u16; 65_536] = pairs(true);
static SECOND: [u16; 65_536] = pairs(false);

const fn pairs(is_first: bool) -> [u16; 65_536] {
    let mut all = [0; 65_536];
    let mut at = 0;
    while at < all.len() {
        let (low, high) = (at & 255, at >> 8);
        let twelve = match is_first {
            true => low << 4 | high >> 4,
            false => (low & 15) << 8 | high,
        };
        all[at] = u16::from_le_bytes([LETTERS[twelve >> 6], LETTERS[twelve & 63]]);
        at += 1;
    }
    all
}

fn four(some: &[u8; 3]) -> [u8; 4] {
    let [a, b, c] = *some;
    let eight = eight(&[a, b, c, 0, 0, 0]);
    [eight[0], eight[1], eight[2], eight[3]]
}

fn eight(some: &[u8; 6]) -> [u8; 8] {
    let [a, b, c, d, e, f] = *some;
    let all = u64::from_le_bytes([a, b, c, d, e, f, 0, 0]);
    let at = |shift: u32| (all >> shift) as usize & 65_535;
    let first = u64::from(FIRST[at(0)]) | u64::from(SECOND[at(8)]) << 16;
    let second = u64::from(FIRST[at(24)]) | u64::from(SECOND[at(32)]) << 16;
    (first | second << 32).to_le_bytes()
}

fn fours(from: &[u8], to: &mut [u8]) {
    let (sixes, _) = from.as_chunks::<6>();
    let (eights, _) = to.as_chunks_mut::<8>();
    for (to, some) in eights.iter_mut().zip(sixes) {
        *to = eight(some);
    }
    let (threes, rest) = from[sixes.len() * 6..].as_chunks::<3>();
    let (fours, _) = to[sixes.len() * 8..].as_chunks_mut::<4>();
    for (to, some) in fours.iter_mut().zip(threes) {
        *to = four(some);
    }
    if let (Some(a), Some(to)) = (rest.first(), fours.get_mut(threes.len())) {
        let b = rest.get(1).copied();
        let [first, second, third, _] = four(&[*a, b.unwrap_or(0), 0]);
        let third = if b.is_some() { third } else { b'=' };
        *to = [first, second, third, b'='];
    }
}

pub fn base64(bytes: &[u8]) -> Vec<u8> {
    let mut out = vec![0; bytes.len().div_ceil(3) * 4];
    fours(bytes, &mut out);
    out
}

pub fn base64_lines(bytes: &[u8]) -> Vec<u8> {
    let rest = (bytes.len() % IN_A_LINE).div_ceil(3) * 4;
    let end = if rest > 0 { rest + 2 } else { 0 };
    let mut out = vec![0; bytes.len() / IN_A_LINE * (LINE + 2) + end];
    for (row, line) in bytes.chunks(IN_A_LINE).zip(out.chunks_mut(LINE + 2)) {
        let (line, ending) = line.split_at_mut(line.len() - 2);
        fours(row, line);
        ending.copy_from_slice(b"\r\n");
    }
    out
}

fn encoded(word: &str) -> String {
    let word = String::from_utf8(base64(word.as_bytes())).unwrap_or_default();
    format!("=?utf-8?B?{word}?=")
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
