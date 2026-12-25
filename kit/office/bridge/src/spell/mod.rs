use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::ops::Range;

use craft_proof::{ProofLang, is_correct_for, suggest_in};
use serde_json::{Value, json};

use crate::{german, read};

mod german;
mod guess;
mod numbers;
mod shelf;
#[cfg(test)]
mod tests;
mod text;

use german::German;
pub use text::words;

pub const LEARN: &str = "spell.learn";
pub const IGNORE: &str = "spell.ignore";
pub const GUESSES: &str = "spell.guesses";
pub const SLIPS: &str = "spell.slips";
pub const WAVES: &str = "spell.waves";
pub const NEAR: &str = "spell.near";
const MOST: usize = 6;
const MOST_SEEN: usize = 100_000;

pub type Tongue = (Range<usize>, Option<String>);

#[derive(Default)]
pub struct Speller {
    german: Option<German>,
    english: bool,
    seen: RefCell<HashMap<String, bool>>,
    own: BTreeSet<String>,
    ignored: BTreeSet<String>,
}

fn plain(word: &str) -> String {
    word.replace('\u{ad}', "")
}

fn swiss(lang: &str) -> bool {
    lang.to_ascii_uppercase().ends_with("-CH") || lang.to_ascii_uppercase().ends_with("-LI")
}

fn sharp(word: &str) -> Vec<String> {
    word.match_indices("ss")
        .map(|(at, _)| [&word[..at], "ß", &word[at + 2..]].concat())
        .collect()
}

impl Speller {
    pub fn with_english() -> Self {
        Self {
            english: true,
            ..Self::default()
        }
    }

    pub fn knows(&self, lang: &str) -> bool {
        if german(lang) {
            self.is_taught()
        } else {
            self.english && ProofLang::from_tag(Some(lang)).is_english()
        }
    }

    pub fn teach(&mut self, list: &[u8]) -> Result<(), String> {
        self.german = Some(German::new(list)?);
        self.seen.take();
        Ok(())
    }

    pub fn is_taught(&self) -> bool {
        self.german.is_some()
    }

    pub fn learn(&mut self, words: impl IntoIterator<Item = String>) {
        self.own = words.into_iter().collect();
    }

    pub fn ignore(&mut self, word: String) {
        self.ignored.insert(word);
    }

    fn chosen(&self, word: &str) -> bool {
        self.own.contains(word) || self.ignored.contains(word)
    }

    pub fn told(&mut self, id: &str, params: &Value) -> Option<Value> {
        let word = params["word"].as_str().unwrap_or_default();
        match id {
            LEARN => self.learn(read::<Vec<String>>(&params["words"]).unwrap_or_default()),
            IGNORE => self.ignore(word.to_owned()),
            GUESSES => {
                return Some(json!(
                    self.guesses(word, params["lang"].as_str().unwrap_or("de"))
                ));
            }
            _ => return None,
        }
        Some(Value::Null)
    }

    fn spelled(&self, word: &str, lang: &str) -> bool {
        let Some(list) = self.german.as_ref().filter(|_| german(lang)) else {
            return word.split('-').all(|part| is_correct_for(part, Some(lang)));
        };
        if !swiss(lang) {
            return list.right(word);
        }
        (list.right(word) && !word.contains('ß')) || sharp(word).iter().any(|word| list.right(word))
    }

    pub fn right(&self, word: &str, lang: &str) -> bool {
        if !self.knows(lang) {
            return true;
        }
        let word = plain(word);
        let stem = word
            .strip_suffix('s')
            .map(|stem| stem.trim_end_matches(['\'', '’']));
        if self.chosen(&word) || stem.is_some_and(|stem| self.chosen(stem)) {
            return true;
        }
        let key = format!("{lang} {word}");
        if let Some(right) = self.seen.borrow().get(&key) {
            return *right;
        }
        let right = self.spelled(&word, lang);
        let mut seen = self.seen.borrow_mut();
        if seen.len() >= MOST_SEEN {
            seen.clear();
        }
        seen.insert(key, right);
        right
    }

    pub fn slips(&self, text: &str, runs: &[Tongue]) -> Vec<(Range<usize>, String)> {
        let spoken = |place: &Range<usize>| {
            let mut met = runs
                .iter()
                .filter(|(run, _)| run.start < place.end && place.start < run.end);
            let known = |(_, lang): &'_ (_, Option<String>)| {
                lang.as_deref().is_some_and(|lang| self.knows(lang))
            };
            let lang = met
                .next()
                .filter(|run| known(run))
                .and_then(|(_, lang)| lang.as_deref())?;
            met.all(known).then_some(lang)
        };
        words(text)
            .into_iter()
            .filter_map(|place| {
                let (lang, word) = (spoken(&place)?, text.get(place.clone())?);
                (!self.right(word, lang)).then(|| (place, lang.to_owned()))
            })
            .collect()
    }

    pub fn guesses(&self, word: &str, lang: &str) -> Vec<String> {
        let word = plain(word);
        let Some(german) = self.german.as_ref().filter(|_| german(lang)) else {
            let known = self.knows(lang).then(|| ProofLang::from_tag(Some(lang)));
            return known.map_or_else(Vec::new, |lang| suggest_in(&word, MOST, lang));
        };
        if !swiss(lang) {
            return german.guesses(&word, MOST);
        }
        let mut shown: Vec<String> = Vec::new();
        for form in sharp(&word).into_iter().chain([word]) {
            for guess in german.guesses(&form, MOST) {
                let guess = guess.replace('ß', "ss");
                if shown.len() < MOST && !shown.contains(&guess) {
                    shown.push(guess);
                }
            }
        }
        shown
    }
}
