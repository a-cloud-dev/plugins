use std::collections::HashMap;
use std::sync::OnceLock;

const LIST: &str = include_str!("glyphlist.txt");

static NAMES: OnceLock<HashMap<&'static str, String>> = OnceLock::new();

fn character(code: &str) -> Option<char> {
    char::from_u32(u32::from_str_radix(code, 16).ok()?)
}

fn read_list() -> HashMap<&'static str, String> {
    let lines = LIST.lines().filter(|line| !line.starts_with('#'));
    let pairs = lines.filter_map(|line| line.split_once(';'));
    pairs
        .map(|(name, codes)| (name, codes.split(' ').filter_map(character).collect()))
        .collect()
}

fn by_number(name: &str) -> Option<String> {
    if let Some(codes) = name.strip_prefix("uni") {
        if codes.is_ascii() && codes.len() >= 4 && codes.len().is_multiple_of(4) {
            let parts = codes.as_bytes().chunks(4);
            let found = parts.map(|part| character(std::str::from_utf8(part).ok()?));
            return found.collect();
        }
    }
    let code = name.strip_prefix('u')?;
    if !(4..=6).contains(&code.len()) {
        return None;
    }
    character(code).map(String::from)
}

pub fn text(name: &str) -> Option<String> {
    let names = NAMES.get_or_init(read_list);
    if let Some(found) = names.get(name) {
        return Some(found.clone());
    }
    let whole = name.split('.').next().filter(|whole| !whole.is_empty())?;
    let parts = whole.split('_');
    parts
        .map(|part| names.get(part).cloned().or_else(|| by_number(part)))
        .collect()
}
