const SKIPPED: &str = include_str!("skipped.txt");
const FIRST_WITHOUT_SPACES: char = '\u{0e00}';

fn is_kept(word: &str) -> bool {
    !word.is_empty() && !SKIPPED.lines().any(|skipped| skipped == word)
}

pub fn is_told_apart(query: &str) -> bool {
    let query = query.to_lowercase();
    let is_spaced = |letter: char| !letter.is_alphabetic() || letter < FIRST_WITHOUT_SPACES;
    let mut words = query.split(|letter: char| !letter.is_alphanumeric());
    query.chars().all(is_spaced) && words.any(is_kept)
}

#[cfg(test)]
mod tests {
    use super::is_told_apart;

    #[test]
    fn a_word_the_search_skips_is_never_told_apart() {
        for query in [
            "will",
            "Will",
            "und",
            "the",
            "\"und so\"",
            "港口",
            "don't",
            "--",
        ] {
            assert!(!is_told_apart(query), "{query}");
        }
        for query in ["hangar", "\"the hangar\"", "Straße", "гавань", "4711"] {
            assert!(is_told_apart(query), "{query}");
        }
    }
}
