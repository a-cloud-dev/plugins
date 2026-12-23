use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

const NAMELESS: &str = "zzzz ";

pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    if text.is_ascii() {
        out.push_str(text);
        out.make_ascii_lowercase();
        return out;
    }
    for character in text.nfd().filter(|c| !is_combining_mark(*c)) {
        match character {
            'ß' | 'ẞ' => out.push_str("ss"),
            'æ' | 'Æ' => out.push_str("ae"),
            'œ' | 'Œ' => out.push_str("oe"),
            'ø' | 'Ø' => out.push('o'),
            'ł' | 'Ł' => out.push('l'),
            'đ' | 'Đ' => out.push('d'),
            other => out.extend(other.to_lowercase()),
        }
    }
    out
}

pub fn digits(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

pub fn sort_key(parts: &[&str]) -> String {
    let joined = parts
        .iter()
        .map(|part| part.trim())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let folded = fold(&joined);
    let starts_well = folded.chars().next().is_some_and(char::is_alphabetic);
    if starts_well {
        folded
    } else {
        format!("{NAMELESS}{folded}")
    }
}

pub fn letter(key: &str) -> String {
    match key.chars().next() {
        Some(first) if !key.starts_with(NAMELESS) => first.to_uppercase().collect(),
        _ => "#".to_owned(),
    }
}

pub fn words(query: &str) -> Vec<String> {
    let looks_like_phone = query.chars().any(|c| c.is_ascii_digit())
        && query
            .chars()
            .all(|c| c.is_ascii_digit() || " +()-/.".contains(c));
    if looks_like_phone {
        let number = digits(query);
        let number = number.trim_start_matches('0');
        if !number.is_empty() {
            return vec![number.to_owned()];
        }
    }
    fold(query)
        .split_whitespace()
        .take(8)
        .map(str::to_owned)
        .collect()
}

pub fn cut(text: &str, bytes: usize) -> &str {
    &text[..text.floor_char_boundary(bytes)]
}

#[cfg(test)]
mod tests {
    use super::{fold, letter, sort_key, words};

    #[test]
    fn accents_and_case_do_not_matter() {
        assert_eq!(fold("Zoë Müller-Weiß"), "zoe muller-weiss");
        assert_eq!(letter(&sort_key(&["Émile"])), "E");
        assert_eq!(letter(&sort_key(&["+49 170"])), "#");
        assert_eq!(letter(&sort_key(&["", ""])), "#");
    }

    #[test]
    fn a_number_is_found_however_it_is_typed() {
        assert_eq!(words("0170 / 123"), ["170123"]);
        assert_eq!(words("+49 (170) 123"), ["49170123"]);
        assert_eq!(words("Ada  Berg"), ["ada", "berg"]);
    }
}
