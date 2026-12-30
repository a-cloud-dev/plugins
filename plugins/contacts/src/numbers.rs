use crate::text::digits;

const SHORTEST: usize = 6;
const LONGEST: usize = 15;
const AREAS: std::ops::RangeInclusive<usize> = 2..=5;
const TWO_DIGITS: [u8; 44] = [
    20, 27, 30, 31, 32, 33, 34, 36, 39, 40, 41, 43, 44, 45, 46, 47, 48, 49, 51, 52, 53, 54, 55, 56,
    57, 58, 60, 61, 62, 63, 64, 65, 66, 81, 82, 84, 86, 90, 91, 92, 93, 94, 95, 98,
];

fn country(number: &str) -> usize {
    let starts_with = |code: &u8| number.starts_with(&code.to_string());
    if number.starts_with(['1', '7']) {
        1
    } else if TWO_DIGITS.iter().any(starts_with) {
        2
    } else {
        3
    }
}

pub fn plain(written: &str) -> String {
    let written = written.trim().replace("(0)", "");
    let number = digits(&written);
    match number.strip_prefix("00") {
        Some(abroad) => format!("+{abroad}"),
        None if written.starts_with(['+', '(']) && written.contains('+') => format!("+{number}"),
        None => number,
    }
}

fn parts(plain: &str) -> (Option<&str>, &str) {
    match plain.strip_prefix('+') {
        Some(abroad) => match abroad.split_at_checked(country(abroad)) {
            Some((code, rest)) => (Some(code), rest.trim_start_matches('0')),
            None => (None, abroad),
        },
        None => (None, plain.trim_start_matches('0')),
    }
}

pub fn at_home(written: &str) -> String {
    parts(&plain(written)).1.to_owned()
}

pub fn is_plain(word: &str) -> bool {
    let number = word.strip_prefix('+').unwrap_or(word);
    (SHORTEST..=LONGEST).contains(&number.len()) && number.bytes().all(|one| one.is_ascii_digit())
}

pub fn ways_to_write(plain: &str) -> Vec<String> {
    let (code, home) = parts(plain);
    let mut ways = vec![format!("0{home}"), home.to_owned()];
    if let Some(code) = code {
        ways.push(format!("+{code}"));
        ways.push(code.to_owned());
        ways.extend(["+", "", "00"].map(|before| format!("{before}{code}{home}")));
    }
    for (area, rest) in AREAS.filter_map(|at| home.split_at_checked(at)) {
        if rest.len() > 1 {
            ways.push(format!(
                "0{area} {area} {rest} 0{area}-{rest} 0{area}/{rest}"
            ));
        }
    }
    ways
}

#[cfg(test)]
mod tests {
    use super::{at_home, is_plain, plain, ways_to_write};

    #[test]
    fn a_number_is_the_same_however_it_is_written() {
        for written in [
            "+49 1555 0117915",
            "0049 (1555) 0117915",
            "+49 (0)1555/0117915",
            "(+49) 1555-0117915",
        ] {
            assert_eq!(plain(written), "+4915550117915", "{written}");
            assert_eq!(at_home(written), "15550117915", "{written}");
        }
        assert_eq!(at_home("01555 0117915"), "15550117915");
        assert_eq!(at_home("+1 212 555 0199"), "2125550199");
        assert_eq!(at_home("+353 1 555 0199"), "15550199");
    }

    #[test]
    fn every_usual_way_to_type_a_number_is_there() {
        let ways = ways_to_write("+4915550117915").join(" ");
        let words: Vec<&str> = ways.split(' ').collect();
        for typed in [
            "+49 1555 0117915",
            "+4915550117915",
            "004915550117915",
            "49 1555 0117915",
            "01555 0117915",
            "01555/0117915",
            "01555-0117915",
            "0155 50117915",
            "015550117915",
        ] {
            assert!(
                typed.split(' ').all(|word| words.contains(&word)),
                "{typed}"
            );
        }
    }

    #[test]
    fn short_and_long_digits_are_no_numbers() {
        assert!(is_plain("+4915550117915") && is_plain("110110"));
        assert!(!is_plain("20095") && !is_plain("a123456") && !is_plain("1234567890123456"));
    }
}
