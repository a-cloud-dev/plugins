use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

pub fn fold(text: &str) -> String {
    let mut folded = String::with_capacity(text.len());
    for sign in text.nfkd().filter(|sign| !is_combining_mark(*sign)) {
        for low in sign.to_lowercase() {
            match low {
                'ß' => folded.push_str("ss"),
                'ø' => folded.push('o'),
                'ł' => folded.push('l'),
                'đ' => folded.push('d'),
                'æ' => folded.push_str("ae"),
                'œ' => folded.push_str("oe"),
                'ı' => folded.push('i'),
                other => folded.push(other),
            }
        }
    }
    folded
}

#[cfg(test)]
mod tests {
    use super::fold;

    #[test]
    fn words_are_the_same_with_and_without_their_marks() {
        assert_eq!(fold("MÜNCHEN"), "munchen");
        assert_eq!(fold("Mu\u{308}nchen"), "munchen");
        assert_eq!(fold("Straße São Łódź Tromsø"), "strasse sao lodz tromso");
    }
}
