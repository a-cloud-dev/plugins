use acloud::serde_json::{Value, json};

use crate::index;

const MOST_LETTERS: usize = 200;
const MOST_CLAUSES: usize = 6;
const MOST_CHOICES: usize = 4;
const QUOTES: [char; 6] = ['"', '„', '“', '”', '«', '»'];

#[derive(Clone, Debug, PartialEq)]
struct Exact {
    plain: String,
    pattern: String,
    like: String,
}

#[derive(Clone, Debug, PartialEq)]
struct Token {
    text: String,
    quoted: bool,
}

struct Choice {
    word: String,
    exact: Option<Exact>,
}

#[derive(Default)]
pub struct Wording {
    clauses: Vec<Vec<String>>,
    exact: Vec<Vec<Exact>>,
    never: Vec<Exact>,
}

fn length(word: &str) -> usize {
    word.chars().count()
}

fn escaped(text: &str) -> String {
    let mut out = String::new();
    for letter in text.chars() {
        if letter.is_ascii_punctuation() {
            out.push('\\');
        }
        out.push(letter);
    }
    out
}

fn rough(plain: &str) -> String {
    let letters = plain.chars().map(|letter| match letter {
        '%' | '_' | '\\' => '_',
        letter if letter.is_ascii() => letter,
        _ => '_',
    });
    letters.collect()
}

fn exact(text: &str, is_open: bool) -> Option<Exact> {
    let plain = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let plain = plain.to_lowercase();
    plain.chars().find(|letter| letter.is_alphanumeric())?;
    let before = match plain.chars().next() {
        Some(letter) if letter.is_alphanumeric() => "(^|[^[:alnum:]])",
        _ => "",
    };
    let after = match plain.chars().last() {
        Some(letter) if letter.is_alphanumeric() && !is_open => "($|[^[:alnum:]])",
        _ => "",
    };
    let pattern = format!("{before}{}{after}", escaped(&plain));
    let like = format!("%{}%", rough(&plain));
    Some(Exact {
        like,
        plain,
        pattern,
    })
}

fn any_of(clause: &[Exact]) -> String {
    let patterns: Vec<&str> = clause.iter().map(|one| one.pattern.as_str()).collect();
    patterns.join("|")
}

fn tokens(query: &str) -> Vec<Token> {
    let query: String = query.chars().take(MOST_LETTERS).collect();
    let query = query.replace(QUOTES, "\"");
    let mut found = Vec::new();
    let mut rest = query.as_str();
    while let Some(at) = rest.find('"') {
        let inside = &rest[at + 1..];
        let Some(end) = inside.find('"') else {
            break;
        };
        found.extend(bare(&rest[..at]));
        found.push(Token {
            text: inside[..end].to_owned(),
            quoted: true,
        });
        rest = &inside[end + 1..];
    }
    found.extend(bare(rest));
    found
}

fn bare(text: &str) -> impl Iterator<Item = Token> {
    text.split_whitespace().map(|word| Token {
        text: word.to_owned(),
        quoted: false,
    })
}

impl Token {
    fn is(&self, sign: &str) -> bool {
        !self.quoted && self.text == sign
    }

    fn words(&self) -> Vec<String> {
        let mut words: Vec<String> = index::words(&self.text).into_iter().collect();
        words.sort_by_key(|word| std::cmp::Reverse(length(word)));
        words
    }

    fn choice(&self) -> Option<Choice> {
        let words = self.words();
        let is_phrase = self.quoted || words.len() > 1;
        let word = words.into_iter().next()?;
        let exact = exact(&self.text, false).filter(|_| is_phrase);
        Some(Choice { word, exact })
    }

    fn refused(&self) -> Option<Exact> {
        let open = self.text.strip_suffix('*').filter(|_| !self.quoted);
        exact(open.unwrap_or(&self.text), open.is_some())
    }
}

impl Wording {
    pub fn of(query: &str) -> Self {
        let mut wording = Self::default();
        let mut choices: Vec<Token> = Vec::new();
        let mut is_or = false;
        let mut is_not = false;
        for mut token in tokens(query) {
            if token.is("OR") {
                is_or = true;
                continue;
            }
            if token.is("AND") {
                continue;
            }
            if token.is("NOT") || token.is("-") {
                is_not = token.is("NOT");
                continue;
            }
            if let Some(rest) = token.text.strip_prefix('-').filter(|_| !token.quoted) {
                is_not = true;
                token.text = rest.to_owned();
            }
            if is_not {
                wording.never.extend(token.refused());
            } else if is_or {
                choices.push(token);
            } else {
                wording.ask(&choices);
                choices = vec![token];
            }
            is_or = false;
            is_not = false;
        }
        wording.ask(&choices);
        wording.clauses.sort_by_key(|clause| {
            let longest = clause.iter().map(|word| length(word)).max();
            std::cmp::Reverse(longest)
        });
        wording.clauses.dedup();
        wording.clauses.truncate(MOST_CLAUSES);
        wording.exact.truncate(MOST_CLAUSES);
        wording.never.truncate(MOST_CLAUSES);
        wording
    }

    fn ask(&mut self, tokens: &[Token]) {
        if let [one] = tokens {
            self.clauses
                .extend(one.words().into_iter().map(|word| vec![word]));
            if one.quoted {
                self.exact
                    .extend(exact(&one.text, false).map(|exact| vec![exact]));
            }
            return;
        }
        let choices = tokens.iter().filter_map(Token::choice).take(MOST_CHOICES);
        let choices: Vec<Choice> = choices.collect();
        if choices.is_empty() {
            return;
        }
        if choices.iter().any(|choice| choice.exact.is_some()) {
            let all = choices.iter().filter_map(|choice| {
                let word = || exact(&choice.word, true);
                choice.exact.clone().or_else(word)
            });
            self.exact.push(all.collect());
        }
        let words = choices.into_iter().map(|choice| choice.word);
        self.clauses.push(words.collect());
    }

    pub fn is_empty(&self) -> bool {
        self.clauses.is_empty()
    }

    pub fn is_plain(&self) -> bool {
        self.exact.is_empty()
            && self.never.is_empty()
            && self.clauses.iter().all(|clause| clause.len() == 1)
    }

    pub fn told(&self) -> Value {
        let terms = self.clauses.iter().enumerate().flat_map(|(at, clause)| {
            let one = move |word: &String| json!({"clause": at, "word": word});
            clause.iter().map(one)
        });
        let phrases = self.exact.iter().flatten().map(|exact| &exact.plain);
        let looks: Vec<&String> = phrases.chain(self.clauses.iter().flatten()).collect();
        let single = self.exact.iter().filter_map(|clause| match &clause[..] {
            [one] => Some(&one.like),
            _ => None,
        });
        let like: Vec<&String> = single.collect();
        json!({
            "terms": terms.collect::<Vec<_>>(),
            "clauses": self.clauses.len(),
            "looks": looks,
            "like": like,
            "exact": self.exact.iter().map(|clause| any_of(clause)).collect::<Vec<_>>(),
            "unlike": self.never.iter().map(|one| &one.like).collect::<Vec<_>>(),
            "never": self.never.iter().map(|one| &one.pattern).collect::<Vec<_>>(),
            "strict": !(self.exact.is_empty() && self.never.is_empty()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Wording;

    fn plain(query: &str) -> (Vec<Vec<String>>, Vec<String>, Vec<String>) {
        let found = Wording::of(query);
        let exact = found.exact.iter().flatten().map(|one| one.plain.clone());
        let never = found.never.iter().map(|one| one.plain.clone());
        (found.clauses.clone(), exact.collect(), never.collect())
    }

    fn all(clauses: &[&[&str]]) -> Vec<Vec<String>> {
        let owned = |clause: &&[&str]| clause.iter().map(|&word| word.to_owned()).collect();
        clauses.iter().map(owned).collect()
    }

    #[test]
    fn words_stay_words() {
        assert!(Wording::of("ship harb").is_plain());
        let (clauses, exact, never) = plain("Crane follow-up AND - ship*");
        assert_eq!(clauses, all(&[&["follow"], &["crane"], &["ship"], &["up"]]));
        assert!(exact.is_empty() && never.is_empty());
        assert_eq!(plain("\"opens a").0, all(&[&["opens"], &["a"]]));
        assert!(Wording::of("-old").is_empty() && Wording::of("OR").is_empty());
    }

    #[test]
    fn signs_ask_for_phrases_choices_and_what_must_be_missing() {
        let (clauses, exact, never) = plain("„Opens  at“ pier OR quay -old NOT \"in use\"");
        assert_eq!(clauses, all(&[&["opens"], &["pier", "quay"], &["at"]]));
        assert_eq!(
            (exact, never),
            (
                vec!["opens at".to_owned()],
                vec!["old".to_owned(), "in use".to_owned()],
            )
        );
        let (clauses, exact, _) = plain("\"opens at\" OR pier");
        assert_eq!(clauses, all(&[&["opens", "pier"]]));
        assert_eq!(exact, ["opens at", "pier"]);
    }

    #[test]
    fn a_pattern_takes_signs_as_they_are() {
        let found = Wording::of("\"c++ (new)\" -pre*");
        assert_eq!(found.exact[0][0].pattern, r"(^|[^[:alnum:]])c\+\+ \(new\)");
        assert_eq!(found.never[0].pattern, "(^|[^[:alnum:]])pre");
    }
}
