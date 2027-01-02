use crate::facts::typed;
use crate::own::{Sort, decimal};

pub type Span = (Option<i64>, Option<i64>);

const EMPTY: [&str; 6] = ["leer", "empty", "none", "ohne", "without", "keine"];
const YES: [&str; 4] = ["ja", "yes", "true", "1"];
const NO: [&str; 4] = ["nein", "no", "false", "0"];

pub fn is_empty(folded: &str) -> bool {
    EMPTY.contains(&folded)
}

pub fn truth(folded: &str) -> Option<&'static str> {
    if YES.contains(&folded) {
        return Some("yes");
    }
    NO.contains(&folded).then_some("no")
}

fn whole(text: &str, long: usize) -> Option<i64> {
    let is_right = (1..=long).contains(&text.len()) && text.bytes().all(|one| one.is_ascii_digit());
    is_right.then(|| text.parse().ok()).flatten()
}

fn days(text: &str) -> Option<(i64, i64)> {
    let text = text.trim().trim_end_matches('.');
    let mut parts: Vec<&str> = text.split(['-', '.', '/']).collect();
    if text.contains(['.', '/']) {
        parts.reverse();
    }
    let year = whole(parts.first()?, 4).filter(|_| parts[0].len() == 4)?;
    let part = |at: usize, most: i64| match parts.get(at) {
        Some(text) => whole(text, 2)
            .filter(|one| (1..=most).contains(one))
            .map(|one| (one, one)),
        None => Some((1, most)),
    };
    let (month, day) = (part(1, 12)?, part(2, 31)?);
    let number = |month: i64, day: i64| year * 10_000 + month * 100 + day;
    (parts.len() <= 3).then(|| (number(month.0, day.0), number(month.1, day.1)))
}

fn plain(text: &str) -> String {
    let text: String = text.chars().filter(|one| !one.is_whitespace()).collect();
    match (text.rfind(','), text.rfind('.')) {
        (Some(comma), Some(point)) if comma > point => text.replace('.', "").replace(',', "."),
        (Some(_), Some(_)) => text.replace(',', ""),
        _ => text.replace(',', "."),
    }
}

fn values(sort: Sort, text: &str) -> Option<(i64, i64)> {
    let twice = |one: i64| (one, one);
    match sort {
        Sort::Day => days(text),
        Sort::Number => decimal(&plain(text)).map(twice),
        Sort::Money => typed(text).map(|(cents, _)| {
            let is_round = cents % 100 == 0 && !text.contains([',', '.']);
            if is_round && cents >= 0 {
                (cents, cents + 99)
            } else {
                twice(cents)
            }
        }),
        _ => None,
    }
}

pub fn span(sort: Sort, text: &str) -> Option<Span> {
    let text = text.trim();
    let signs: [(&str, bool, bool); 6] = [
        (">=", true, false),
        ("≥", true, false),
        ("<=", false, false),
        ("≤", false, false),
        (">", true, true),
        ("<", false, true),
    ];
    let sign = signs
        .iter()
        .find_map(|(sign, is_least, is_out)| Some((text.strip_prefix(sign)?, *is_least, *is_out)));
    if let Some((rest, is_least, is_out)) = sign {
        let (from, to) = values(sort, rest)?;
        let from_whole = if sort == Sort::Money { from } else { to };
        return Some(match (is_least, is_out) {
            (true, true) => (Some(from_whole + 1), None),
            (true, false) => (Some(from), None),
            (false, true) => (None, Some(from - 1)),
            (false, false) => (None, Some(from_whole)),
        });
    }
    if let Some((from, to)) = text.split_once("..") {
        let (from, to) = (from.trim(), to.trim().trim_start_matches('.'));
        let part = |text: &str| match text {
            "" => Some(None),
            _ => values(sort, text).map(Some),
        };
        let (from, to) = (part(from)?, part(to)?);
        let end = |(from, to): (i64, i64)| if sort == Sort::Money { from } else { to };
        return (from.is_some() || to.is_some()).then(|| (from.map(|one| one.0), to.map(end)));
    }
    values(sort, text).map(|(from, to)| (Some(from), Some(to)))
}

#[cfg(test)]
mod tests {
    use super::{Sort, Span, span};

    #[test]
    fn days_amounts_and_numbers_are_read_as_people_write_them() {
        let cases: [(Sort, &str, Option<Span>); 21] = [
            (Sort::Day, "2025", Some((Some(20250101), Some(20251231)))),
            (Sort::Day, "03.2025", Some((Some(20250301), Some(20250331)))),
            (
                Sort::Day,
                "1.3.2025",
                Some((Some(20250301), Some(20250301))),
            ),
            (Sort::Day, "2025-03", Some((Some(20250301), Some(20250331)))),
            (Sort::Day, ">2024", Some((Some(20241232), None))),
            (Sort::Day, "<2024", Some((None, Some(20240100)))),
            (
                Sort::Day,
                "2024..2025",
                Some((Some(20240101), Some(20251231))),
            ),
            (Sort::Day, "..2025", Some((None, Some(20251231)))),
            (Sort::Day, "2025-13", None),
            (Sort::Day, "..", None),
            (Sort::Day, "gestern", None),
            (Sort::Day, "1.2.3.2025", None),
            (Sort::Money, "100", Some((Some(10_000), Some(10_099)))),
            (Sort::Money, "11,90", Some((Some(1_190), Some(1_190)))),
            (Sort::Money, ">100", Some((Some(10_001), None))),
            (Sort::Money, "<=100", Some((None, Some(10_000)))),
            (Sort::Money, "50..100 €", Some((Some(5_000), Some(10_000)))),
            (
                Sort::Number,
                "1.234,5",
                Some((Some(12_345_000), Some(12_345_000))),
            ),
            (Sort::Number, "12", Some((Some(120_000), Some(120_000)))),
            (Sort::Number, "x", None),
            (Sort::Text, "2025", None),
        ];
        for (sort, text, wanted) in cases {
            assert_eq!(span(sort, text), wanted, "{text}");
        }
    }
}
