pub const MONEY: &[(&str, &str)] = &[
    ("€", "EUR"),
    ("eur", "EUR"),
    ("euro", "EUR"),
    ("$", "USD"),
    ("usd", "USD"),
    ("£", "GBP"),
    ("gbp", "GBP"),
    ("chf", "CHF"),
    ("fr", "CHF"),
    ("zł", "PLN"),
    ("pln", "PLN"),
    ("₺", "TRY"),
    ("tl", "TRY"),
    ("try", "TRY"),
];

pub const COUNTRIES: &[(&str, &str)] = &[
    ("de", "EUR"),
    ("at", "EUR"),
    ("fr", "EUR"),
    ("it", "EUR"),
    ("es", "EUR"),
    ("nl", "EUR"),
    ("be", "EUR"),
    ("ie", "EUR"),
    ("gb", "GBP"),
    ("pl", "PLN"),
    ("ch", "CHF"),
    ("tr", "TRY"),
];
pub fn currency(word: &str) -> Option<&'static str> {
    let word = word.trim_matches(|one: char| matches!(one, '.' | ',' | ':' | '(' | ')'));
    let low = word.to_lowercase();
    MONEY
        .iter()
        .find(|(sign, _)| low == *sign)
        .map(|(_, name)| *name)
}

pub fn cents(word: &str) -> Option<(i64, bool)> {
    let round = word.trim_end_matches(['-', '\u{2013}', '\u{2014}']);
    let word = match round.strip_suffix([',', '.']) {
        Some(whole) if round != word && !whole.is_empty() => &format!("{whole},00"),
        _ => word,
    };
    let word = word.trim_matches(|one: char| !one.is_ascii_digit() && one != '-');
    let (is_less, word) = match word.strip_prefix('-') {
        Some(word) => (true, word),
        None => (false, word),
    };
    let is_plain = word
        .chars()
        .all(|one| one.is_ascii_digit() || matches!(one, '.' | ',' | '\''));
    if !is_plain || word.is_empty() || word.len() > 14 {
        return None;
    }
    let word = match word.find([',', '.']) {
        Some(at) if at + 2 == word.len() => &format!("{word}0"),
        _ => word,
    };
    let (whole, part) = match word.len().checked_sub(3).map(|at| word.split_at(at)) {
        Some((whole, part)) if part.starts_with(['.', ',']) => (whole, &part[1..]),
        _ => (word, ""),
    };
    let mut groups = whole.split(['.', ',', '\'']);
    let first = groups.next()?;
    let mut digits = first.to_owned();
    for group in groups {
        if group.len() != 3 || first.len() > 3 {
            return None;
        }
        digits.push_str(group);
    }
    let value = digits.parse::<i64>().ok()? * 100 + part.parse::<i64>().unwrap_or_default();
    Some((if is_less { -value } else { value }, !part.is_empty()))
}

pub fn split(word: &str) -> (Option<&'static str>, &str) {
    for sign in ['€', '$', '£', '₺'] {
        if word.contains(sign) {
            let rest = word.trim_start_matches(sign).trim_end_matches(sign);
            return (currency(&sign.to_string()), rest);
        }
    }
    (None, word)
}
