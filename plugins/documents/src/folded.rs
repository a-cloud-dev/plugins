use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

fn plain(one: char) -> impl Iterator<Item = char> {
    let sharp = one == 'ß' || one == 'ẞ';
    let marked = (!sharp).then_some(one);
    let letters = std::iter::repeat_n('s', if sharp { 2 } else { 0 });
    let marked = marked
        .into_iter()
        .nfkd()
        .filter(|one| !is_combining_mark(*one));
    letters.chain(marked.flat_map(char::to_lowercase))
}

fn is_hyphen(one: char) -> bool {
    matches!(one, '-' | '\u{ad}' | '\u{2010}' | '\u{2011}')
}

pub struct Folded {
    pub text: String,
    starts: Vec<usize>,
}

impl Folded {
    pub fn of(text: &str) -> Self {
        let mut folded = Self {
            text: String::with_capacity(text.len()),
            starts: Vec::with_capacity(text.len()),
        };
        let mut letters = text.char_indices().peekable();
        let mut before = ' ';
        while let Some((at, one)) = letters.next() {
            if is_hyphen(one)
                && before.is_alphabetic()
                && letters.next_if(|(_, next)| *next == '\n').is_some()
            {
                if letters.peek().is_some_and(|(_, next)| next.is_lowercase()) {
                    continue;
                }
                folded.put('-', at);
                before = '-';
                continue;
            }
            if one.is_whitespace() {
                if !folded.text.is_empty() && !folded.text.ends_with(' ') {
                    folded.put(' ', at);
                }
            } else {
                for letter in plain(one) {
                    folded.put(letter, at);
                }
            }
            before = one;
        }
        folded
    }

    fn put(&mut self, letter: char, at: usize) {
        self.text.push(letter);
        self.starts.resize(self.text.len(), at);
    }

    pub fn start(&self, at: usize) -> usize {
        self.starts.get(at).copied().unwrap_or_default()
    }
}

pub fn folded(text: &str) -> String {
    Folded::of(text).text.trim_end().to_owned()
}

#[cfg(test)]
mod tests {
    use super::{Folded, folded};

    #[test]
    fn accents_case_and_spaces_do_not_matter() {
        assert_eq!(
            folded("  Käthe\tSÜßmilch \n Übersee"),
            "kathe sussmilch ubersee"
        );
        assert_eq!(folded("Ærø № ﬁn 11,90 €"), "ærø no fin 11,90 €");
    }

    #[test]
    fn a_word_divided_at_the_end_of_a_line_is_one_word() {
        assert_eq!(folded("Miet-\nvertrag"), "mietvertrag");
        assert_eq!(folded("Nord-\nSüd"), "nord-sud");
        assert_eq!(folded("4711-\n08"), "4711- 08");
    }

    #[test]
    fn every_folded_letter_knows_where_it_stood() {
        let text = "Straße Übersee";
        let found = Folded::of(text);
        let at = found.text.find("ubersee").unwrap_or_default();
        assert_eq!(&text[found.start(at)..], "Übersee");
    }
}
