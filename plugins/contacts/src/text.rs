use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

const NAMELESS: &str = "zzzz ";
const COUNTED: usize = 12;
pub const MOST_INDEXED: usize = 1_000;

pub fn id_list<T: ToString>(ids: &[T]) -> String {
    let ids: Vec<String> = ids.iter().map(T::to_string).collect();
    format!("{{{}}}", ids.join(","))
}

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
    let mut folded = fold(&joined);
    folded.truncate(folded.floor_char_boundary(MOST_INDEXED));
    let starts_well = folded.chars().next().is_some_and(char::is_alphabetic);
    if starts_well {
        folded
    } else {
        format!("{NAMELESS}{folded}")
    }
}

pub fn counted_key(text: &str) -> String {
    let mut key = String::with_capacity(text.len() + COUNTED);
    let mut number = String::new();
    for character in fold(text).chars().chain([' ']) {
        if character.is_ascii_digit() {
            number.push(character);
            continue;
        }
        if !number.is_empty() {
            let value = number.trim_start_matches('0');
            key.extend(std::iter::repeat_n(
                '0',
                COUNTED.saturating_sub(value.len()),
            ));
            key.push_str(value);
            number.clear();
        }
        key.push(character);
    }
    key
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
    use super::{counted_key, fold, letter, sort_key, words};

    #[test]
    fn accents_and_case_do_not_matter() {
        assert_eq!(fold("Zoë Müller-Weiß"), "zoe muller-weiss");
        assert_eq!(letter(&sort_key(&["Émile"])), "E");
        assert_eq!(letter(&sort_key(&["+49 170"])), "#");
        assert_eq!(letter(&sort_key(&["", ""])), "#");
    }

    #[test]
    fn labels_stand_in_the_order_people_count_in() {
        let mut labels = [
            "Zoo", "Team 10", "team 2", "Ämter", "Team 1", "Berg", "Team 02b",
        ];
        labels.sort_by_key(|name| counted_key(name));
        assert_eq!(
            labels,
            [
                "Ämter", "Berg", "Team 1", "team 2", "Team 02b", "Team 10", "Zoo"
            ]
        );
    }

    #[test]
    fn a_number_is_found_however_it_is_typed() {
        assert_eq!(words("0170 / 123"), ["170123"]);
        assert_eq!(words("+49 (170) 123"), ["49170123"]);
        assert_eq!(words("Ada  Berg"), ["ada", "berg"]);
    }
}
