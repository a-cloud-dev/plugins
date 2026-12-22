use rand::Rng;

const LETTERS: &[u8; 26] = b"abcdefghijklmnopqrstuvwxyz";
const GROUPS: [usize; 3] = [3, 4, 3];

pub fn generate_code() -> String {
    let mut random = rand::rng();
    let mut code = String::with_capacity(12);
    for (index, length) in GROUPS.iter().enumerate() {
        if index > 0 {
            code.push('-');
        }
        for _ in 0..*length {
            code.push(char::from(LETTERS[random.random_range(0..LETTERS.len())]));
        }
    }
    code
}

pub fn is_code(candidate: &str) -> bool {
    let parts: Vec<&str> = candidate.split('-').collect();
    parts.len() == GROUPS.len()
        && parts.iter().zip(GROUPS).all(|(part, length)| {
            part.len() == length && part.bytes().all(|byte| byte.is_ascii_lowercase())
        })
}

pub fn parse_code(typed: &str) -> Option<String> {
    let last = typed.trim().trim_end_matches('/').rsplit('/').next()?;
    let letters: String = last
        .chars()
        .filter(char::is_ascii_alphabetic)
        .map(|letter| letter.to_ascii_lowercase())
        .collect();
    let [first, second, third] = GROUPS;
    if letters.len() != first + second + third {
        return None;
    }
    let code = format!(
        "{}-{}-{}",
        &letters[..first],
        &letters[first..first + second],
        &letters[first + second..]
    );
    Some(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_codes_have_the_meet_shape() {
        for _ in 0..200 {
            let code = generate_code();
            assert!(is_code(&code), "{code}");
            assert_eq!(code.len(), 12);
        }
    }

    #[test]
    fn rejects_other_shapes() {
        for bad in [
            "",
            "abc-defg-hi",
            "ABC-defg-hij",
            "abcdefghij",
            "abc-defg-hij-k",
            "ab1-defg-hij",
        ] {
            assert!(!is_code(bad), "{bad}");
        }
    }

    #[test]
    fn typed_codes_and_links_are_understood() {
        let expected = Some("abc-defg-hij".to_owned());
        for typed in [
            "abc-defg-hij",
            " ABC-DEFG-HIJ ",
            "abcdefghij",
            "abc defg hij",
            "https://cloud.example.com/meet/abc-defg-hij",
            "https://cloud.example.com/meet/abc-defg-hij/",
        ] {
            assert_eq!(parse_code(typed), expected, "{typed}");
        }
        for typed in ["", "abc-defg", "meeting", "abc-defg-hijk"] {
            assert_eq!(parse_code(typed), None, "{typed}");
        }
    }

    #[test]
    fn codes_do_not_repeat() {
        let first: std::collections::HashSet<String> = (0..500).map(|_| generate_code()).collect();
        assert_eq!(first.len(), 500);
    }
}
