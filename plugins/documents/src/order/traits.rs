use std::collections::BTreeSet;

use crate::facts::Leaf;
use crate::folded::folded;

const FIRST: usize = 42;
const LAST: usize = 14;
const LONG: usize = 6;
const MOST: usize = 62;

pub fn mark(word: &str) -> u32 {
    let hash = blake3::hash(word.as_bytes());
    let [one, two, three, four, ..] = *hash.as_bytes();
    u32::from_le_bytes([one, two, three, four])
}

fn is_word(word: &str) -> bool {
    word.chars().count() >= 3 && !word.chars().any(|one| one.is_ascii_digit())
}

fn is_long_number(word: &str) -> bool {
    word.len() >= LONG && word.chars().all(|one| one.is_ascii_digit())
}

pub fn of(leaves: &[Leaf<'_>]) -> Vec<u32> {
    let Some(first) = leaves.first() else {
        return Vec::new();
    };
    let text = folded(first.text);
    let all: Vec<&str> = text.split(|one: char| !one.is_alphanumeric()).collect();
    let mut kept = BTreeSet::new();
    let words = || all.iter().filter(|word| is_word(word));
    for word in words() {
        if kept.len() >= FIRST {
            break;
        }
        kept.insert(mark(word));
    }
    let most = kept.len() + LAST;
    for word in words().rev() {
        if kept.len() >= most {
            break;
        }
        kept.insert(mark(word));
    }
    let numbers = all.iter().filter(|word| is_long_number(word));
    kept.extend(numbers.take(MOST - FIRST - LAST).map(|word| mark(word)));
    kept.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::{mark, of};
    use crate::facts::Leaf;

    #[test]
    fn the_head_the_end_and_long_numbers_are_kept_as_numbers_only() {
        let middle: String = (0..200)
            .map(|at| format!("wort{} ", char::from(b'a' + at % 26)))
            .collect();
        let text = format!("Käthe Übersee {middle} 20250417 12 Schluss");
        let kept = of(&[Leaf {
            text: &text,
            sure: None,
        }]);
        for word in ["kathe", "ubersee", "20250417", "schluss"] {
            assert!(kept.contains(&mark(word)), "{word}");
        }
        assert!(!kept.contains(&mark("12")));
        assert!(kept.len() <= 62);
        assert!(of(&[]).is_empty());
    }
}
