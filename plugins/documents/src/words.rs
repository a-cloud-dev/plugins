use crate::folded::folded;

const MOST: usize = 8;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Words {
    pub wanted: Vec<String>,
    pub unwanted: Vec<String>,
}

impl Words {
    pub fn of(text: &str) -> Self {
        let mut words = Self::default();
        let mut rest = text.trim_start();
        while !rest.is_empty() {
            let is_unwanted = rest.starts_with('-');
            rest = rest.trim_start_matches('-');
            let (word, after) = match rest.strip_prefix('"') {
                Some(quoted) => quoted.split_once('"').unwrap_or((quoted, "")),
                None => rest.split_once(char::is_whitespace).unwrap_or((rest, "")),
            };
            let word = folded(word.trim_matches('"'));
            let list = if is_unwanted {
                &mut words.unwanted
            } else {
                &mut words.wanted
            };
            if !word.is_empty() && list.len() < MOST {
                list.push(word);
            }
            rest = after.trim_start();
        }
        words
    }
}

#[cfg(test)]
mod tests {
    use super::Words;

    #[test]
    fn words_quotes_and_what_is_left_out_are_told_apart() {
        let words = Words::of("  Süßmilch \"Am Grünen Weg\" -Mahnung -\"zweite Rate\" \"offen");
        assert_eq!(words.wanted, ["sussmilch", "am grunen weg", "offen"]);
        assert_eq!(words.unwanted, ["mahnung", "zweite rate"]);
        assert_eq!(Words::of(" - \"\" "), Words::default());
    }
}
