use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

const MOST_WORDS: usize = 8;

pub fn plain(text: &str) -> String {
    let bare = text.nfd().filter(|letter| !is_combining_mark(*letter));
    bare.collect::<String>().to_lowercase().replace('ß', "ss")
}

pub fn terms(text: &str) -> Vec<String> {
    let text = plain(text);
    let words = text.split_whitespace().take(MOST_WORDS);
    words.map(str::to_owned).collect()
}

pub fn holds(text: &str, terms: &[String]) -> bool {
    let text = plain(text);
    terms.iter().all(|term| text.contains(term))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_found_in_any_order_and_without_their_accents() {
        assert_eq!(plain("Café STRAẞE Übung"), "cafe strasse ubung");
        assert!(holds("Übung im Café", &terms("cafe  übung")));
        assert!(!holds("Übung im Café", &terms("cafe lamp")));
        assert_eq!(terms("a b c d e f g h i j").len(), 8);
        assert!(terms("  ").is_empty());
    }
}
