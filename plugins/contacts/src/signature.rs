use crate::record::same_number;
use crate::text::digits;
use crate::vcard::Labeled;

const LAST_LINES: usize = 15;
const MOST_LINE: usize = 160;
const MOBILE: [&str; 6] = ["mobile", "mobil", "handy", "cell", "cellphone", "m"];
const FIXED: [&str; 8] = [
    "phone",
    "telephone",
    "tel",
    "telefon",
    "fon",
    "t",
    "p",
    "direct",
];
const FAX: [&str; 3] = ["fax", "telefax", "f"];

fn is_quote(line: &str) -> bool {
    let line = line.trim();
    line.starts_with('>')
        || line.starts_with("-----")
        || line.ends_with("wrote:")
        || line.ends_with("schrieb:")
        || (line.starts_with("Am ") && line.contains(" schrieb "))
}

fn is_sign(sign: char) -> bool {
    sign.is_ascii_digit() || " +()-/.\u{a0}".contains(sign)
}

fn label_of(before: &str) -> Option<&'static str> {
    let word = before
        .rsplit(|sign: char| !sign.is_alphabetic())
        .find(|word| !word.is_empty())?
        .to_lowercase();
    let word = word.as_str();
    if MOBILE.contains(&word) {
        Some("mobile")
    } else if FIXED.contains(&word) {
        Some("work")
    } else {
        None
    }
}

fn is_fax(before: &str) -> bool {
    let word = before
        .rsplit(|sign: char| !sign.is_alphabetic())
        .find(|word| !word.is_empty());
    word.is_some_and(|word| FAX.contains(&word.to_lowercase().as_str()))
}

fn numbers_in(line: &str) -> Vec<Labeled> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(start) = line[from..].find(|sign: char| sign.is_ascii_digit() || sign == '+') {
        let mut start = from + start;
        let end = line[start..]
            .find(|sign: char| !is_sign(sign))
            .map_or(line.len(), |length| start + length);
        let before = line[from..start].trim_end_matches(['(', ' ']);
        if line[..start].ends_with('(') {
            start -= 1;
        }
        let value = line[start..end].trim_matches(|sign: char| " /.-\u{a0}".contains(sign));
        let is_whole = !line[end..].starts_with(char::is_alphanumeric)
            && !line[..start].ends_with(char::is_alphanumeric);
        let is_number = (7..=15).contains(&digits(value).len()) && is_whole && !is_fax(before);
        let label = label_of(before);
        if is_number && (label.is_some() || value.starts_with('+')) {
            found.push(Labeled::new(label.unwrap_or("other"), value));
        }
        from = end;
    }
    found
}

pub fn numbers(text: &str, known: &[Labeled]) -> Vec<Labeled> {
    let own: Vec<&str> = text
        .lines()
        .take_while(|line| !is_quote(line))
        .filter(|line| !line.trim().is_empty())
        .collect();
    let mut found: Vec<Labeled> = Vec::new();
    for line in own.iter().skip(own.len().saturating_sub(LAST_LINES)) {
        if line.chars().count() > MOST_LINE {
            continue;
        }
        for one in numbers_in(line) {
            let mut all = known.iter().chain(&found);
            if !all.any(|had| same_number(&had.value, &one.value)) {
                found.push(one);
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::numbers;
    use crate::vcard::Labeled;

    #[test]
    fn numbers_of_a_signature_are_found_and_told_apart() {
        let text = "See you at 1500, order 4711008150.\n\nBest\nTilda Fern\nHarbour Ltd\n\
            Tel.: 030 5550 1234 | Fax: 030 5550 9999\nMobil (0155) 501 2345\n+49 1555 0099887\n\
            IBAN DE12 3456 7890 1234 5678 90\n\nAm Montag schrieb Ada:\n> Tel. 030 5550 0000";
        let known = [Labeled::new("mobile", "+49 1555 0099887")];
        assert_eq!(
            numbers(text, &known),
            [
                Labeled::new("work", "030 5550 1234"),
                Labeled::new("mobile", "(0155) 501 2345"),
            ]
        );
        assert!(numbers("On 2026-12-23 we met 1234567 people", &[]).is_empty());
    }
}
