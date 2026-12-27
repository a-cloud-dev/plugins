use std::collections::BTreeSet;

const MOST: usize = 20;

pub fn numbers(text: &str, key: &str) -> BTreeSet<i64> {
    let bytes = text.as_bytes();
    let is_part = |at: usize| bytes.get(at).is_some_and(u8::is_ascii_alphanumeric);
    let mut found = BTreeSet::new();
    for (at, _) in text.match_indices('-') {
        let Some(start) = at.checked_sub(key.len()) else {
            continue;
        };
        let is_key = bytes[start..at].eq_ignore_ascii_case(key.as_bytes());
        if !is_key || start.checked_sub(1).is_some_and(is_part) {
            continue;
        }
        let digits = bytes[at + 1..]
            .iter()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        let end = at + 1 + digits;
        if let Ok(number) = text[at + 1..end].parse()
            && !is_part(end)
            && found.len() < MOST
        {
            found.insert(number);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(text: &str) -> Vec<i64> {
        numbers(text, "HARB").into_iter().collect()
    }

    #[test]
    fn keys_are_found_in_messages_and_names_of_branches() {
        assert_eq!(found("HARB-6: rope, see HARB-12"), [6, 12]);
        assert_eq!(found("feature/harb-6-new-rope"), [6]);
        assert_eq!(found("fix_HARB-7"), [7]);
        assert_eq!(found("(HARB-8) größer – HARB-8"), [8]);
    }

    #[test]
    fn what_only_looks_like_a_key_is_left_alone() {
        for text in ["XHARB-6", "HARB-6b", "HARB-", "HARB 6", "-6", "ü-6", ""] {
            assert!(found(text).is_empty(), "{text}");
        }
        assert!(found("HARB-99999999999999999999").is_empty());
    }
}
