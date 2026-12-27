const OPENS_AFTER: &str = "([{<\u{2014}\u{2013}\u{201E}\u{201A}\u{BB}\u{203A}/";

pub fn german(language: &str) -> bool {
    language
        .get(..2)
        .is_some_and(|start| start.eq_ignore_ascii_case("de"))
}

pub fn german_quote(before: &str, sign: &str) -> Option<&'static str> {
    let opens = before
        .chars()
        .next_back()
        .is_none_or(|last| last.is_whitespace() || OPENS_AFTER.contains(last));
    match sign {
        "\"" if opens => Some("\u{201E}"),
        "\"" => Some("\u{201C}"),
        "'" if opens => Some("\u{201A}"),
        "'" if before.rfind('\u{201A}') > before.rfind('\u{2018}') => Some("\u{2018}"),
        "'" => Some("\u{2019}"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{german, german_quote};

    fn written(text: &str) -> String {
        text.split_inclusive(['"', '\''])
            .fold(String::new(), |before, part| {
                let (words, sign) = part
                    .char_indices()
                    .next_back()
                    .map_or((part, ""), |(at, _)| part.split_at(at));
                let before = before + words;
                let turned = german_quote(&before, sign).unwrap_or(sign);
                before + turned
            })
    }

    #[test]
    fn quotes_open_low_and_close_high() {
        assert_eq!(written("Er sagt \"ja\"."), "Er sagt „ja“.");
        assert_eq!(written("(\"Ein 'Wort' hier\")"), "(„Ein ‚Wort‘ hier“)");
        assert_eq!(written("\"'So' ist's\""), "„‚So‘ ist’s“");
    }

    #[test]
    fn only_german_text_takes_german_quotes() {
        assert!(german("de-AT") && german("DE"));
        assert!(!german("en-GB") && !german("d") && !german(""));
    }
}
