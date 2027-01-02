use super::lines::{Line, columns, low};
use super::names::{BYE, ENDS, FIRMS, LEGAL, NOT, PEOPLE, ROLES};

const LOOKED: usize = 14;
const LEAST: i32 = 16;

struct Name<'a> {
    text: &'a str,
    low: String,
    is_firm: bool,
}

fn trimmed(text: &str) -> &str {
    let text = unnumbered(text.trim())
        .trim_matches(['(', '_', '-', ':', '*', '|', '/', ';', ','])
        .trim();
    let last = text.rsplit(' ').next().unwrap_or_default();
    match text.strip_suffix('.') {
        Some(short)
            if last.matches('.').count() == 1
                && !is_legal(&low(last))
                && !low(text).ends_with(" e. v.") =>
        {
            short
        }
        _ => text,
    }
}

fn is_legal(word: &str) -> bool {
    let plain: String = word.chars().filter(|one| one.is_alphanumeric()).collect();
    LEGAL.contains(&plain.as_str())
}

fn has_digit(text: &str) -> bool {
    text.contains(|one: char| one.is_ascii_digit())
}

fn has_legal(text: &str) -> bool {
    text.split(' ').skip(1).any(|word| is_legal(&low(word)))
}

fn unnumbered(text: &str) -> &str {
    match text.split_once(' ') {
        Some((first, rest))
            if first.len() <= 3 && has_digit(first) && first.ends_with(['.', ')']) =>
        {
            rest
        }
        _ => text,
    }
}

fn fuller<'a>(name: &'a str, others: &[&'a str]) -> &'a str {
    let short = low(name);
    let is_fuller = |other: &&&str| {
        let long = low(other);
        long != short && long.contains(&short) && !has_digit(other) && !other.contains(':')
    };
    let others = others.iter().filter(is_fuller);
    others
        .max_by_key(|other| other.len())
        .copied()
        .unwrap_or(name)
}

fn named_by_role(column: &str) -> Option<&str> {
    let (role, name) = column.split_once(':')?;
    let role = low(role);
    ROLES
        .iter()
        .any(|one| role.trim_end().ends_with(one))
        .then(|| name.trim())
}

fn pieces(column: &str) -> Vec<&str> {
    let mut pieces = Vec::new();
    for part in column.split(['·', '•', '|', '–']) {
        for part in part.split(" - ") {
            let mut start = 0;
            for (at, _) in part.match_indices(',') {
                let next = part[at + 1..].trim().split([' ', ',']).next();
                if next.is_some_and(|next| is_legal(&low(next))) {
                    continue;
                }
                pieces.push(trimmed(&part[start..at]));
                start = at + 1;
            }
            pieces.push(trimmed(&part[start..]));
        }
    }
    pieces.retain(|piece| !piece.is_empty());
    pieces
}

fn is_firm(words: &[&str]) -> bool {
    words.iter().any(|word| {
        let word = word.trim_matches(|one: char| !one.is_alphanumeric());
        let is_end = |end: &&str| {
            word.len() > end.len() + 2 && word.ends_with(*end) && !word.ends_with("gesamt")
        };
        (words.len() > 1 && is_legal(word))
            || (FIRMS.contains(&word) && (word != "stadt" || words[0] == word))
            || ENDS.iter().any(is_end)
    })
}

fn name(text: &str) -> Option<Name<'_>> {
    let letters = text.chars().filter(|one| one.is_alphabetic()).count();
    let long = text.chars().count();
    let low = low(text);
    let words: Vec<&str> = low.split(' ').collect();
    let is_text = letters >= 4 && long <= 70 && letters * 10 >= long * 6 && words.len() <= 9;
    let clean =
        |word: &str| -> String { word.chars().filter(|one| one.is_alphanumeric()).collect() };
    let first = clean(words.first()?);
    let is_person = PEOPLE.contains(&first.as_str()) && words.len() < 6;
    let is_other = words.iter().any(|word| {
        let word = word.trim_matches(|one: char| !one.is_alphanumeric());
        NOT.iter().any(|not| match not.len() {
            0..=5 => word == *not,
            _ => word.starts_with(not),
        })
    });
    let is_title = text
        .split_whitespace()
        .filter(|word| word.chars().count() > 3)
        .all(|word| !word.starts_with(char::is_lowercase) || word.contains(char::is_uppercase));
    let is_firm = is_firm(&words);
    let is_named = is_title && (is_firm || words.len() > 1);
    (is_text && !is_person && !is_other && is_named).then_some(Name { text, low, is_firm })
}

fn is_addressee(line: &Line<'_>) -> bool {
    columns(line.text).any(|column| {
        let first = low(column.split(' ').next().unwrap_or_default());
        let first: String = first.chars().filter(|one| one.is_alphanumeric()).collect();
        PEOPLE.contains(&first.as_str())
    })
}

pub fn find(lines: &[Line<'_>]) -> Option<String> {
    let first: Vec<&Line<'_>> = lines.iter().filter(|line| line.page == 0).collect();
    let bye = first.iter().rposition(|line| line.has(BYE));
    let person = first
        .iter()
        .position(|line| is_addressee(line))
        .unwrap_or(LOOKED);
    let is_signed = |at: usize| bye.is_some_and(|bye| at > bye && at <= bye + 4);
    let mut firms = Vec::new();
    let mut best: Option<(i32, &str)> = None;
    for (at, line) in first.iter().enumerate() {
        let has_day = super::dates::has_day(line);
        let is_near = at > person && at <= person + 3;
        let has_owner = line.low.contains(", inh. ") || line.low.contains(", prop. ");
        for (place, piece) in columns(line.text)
            .map(|column| named_by_role(column).unwrap_or(column))
            .flat_map(pieces)
            .enumerate()
        {
            let Some(mut name) = name(piece) else {
                continue;
            };
            name.is_firm |= has_owner && place == 0;
            if at >= LOOKED && !is_signed(at) && !name.is_firm {
                continue;
            }
            if name.is_firm {
                firms.push(name.text);
            }
            let said = first
                .iter()
                .filter(|line| line.low.contains(&name.low))
                .count();
            let early = 12 - i32::try_from(at.min(12)).unwrap_or(12);
            let words = name.low.split(' ').count();
            let score = early - i32::try_from(place.min(5)).unwrap_or(5)
                + if name.is_firm { 25 } else { 0 }
                + if said > 1 { 12 } else { 0 }
                + if is_signed(at) { 18 } else { 0 }
                + if at < 2 && place == 0 { 4 } else { 0 }
                - match (words, FIRMS.contains(&name.low.as_str())) {
                    (1, true) => 25,
                    (1, false) => 12,
                    _ => 0,
                }
                - if piece.contains(':') || (has_digit(piece) && !has_legal(piece)) {
                    20
                } else {
                    0
                }
                - if is_near && place == 0 { 40 } else { 0 }
                - if has_day && !name.is_firm { 20 } else { 0 };
            if score >= LEAST && best.is_none_or(|best| score > best.0) {
                best = Some((score, name.text));
            }
        }
    }
    best.map(|best| fuller(best.1, &firms).to_owned())
}
