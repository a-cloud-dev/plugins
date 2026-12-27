use super::numbers::counted;
use super::shelf::Shelf;

const NOUN: u8 = 1;
const TRAIT: u8 = 2;
const VERB: u8 = 16;
const WRONG: u8 = 32;
const PLURAL: usize = 5;
const BEFORE: [&str; 44] = [
    "ab", "an", "auf", "aus", "bei", "da", "dabei", "daran", "davon", "dazu", "durch", "ein",
    "empor", "fertig", "fest", "fort", "frei", "her", "heran", "herauf", "heraus", "herein",
    "herum", "herunter", "hervor", "hin", "hinaus", "hinein", "hinunter", "hinzu", "hoch", "los",
    "mit", "nach", "rein", "runter", "statt", "um", "vor", "weg", "weiter", "wieder", "zu",
    "zurück",
];
const ROAD: &str = "strasse";
const ROADS: &str = "strassen";
const LEAST: usize = 3;
const PARTS: usize = 4;
const ABLE: [&str; 6] = ["bar", "bare", "barer", "baren", "barem", "bares"];
const ABILITY: [&str; 2] = ["barkeit", "barkeiten"];
const AFTER: [&str; 6] = ["", "s", "n", "ne", "nen", "sche"];

pub struct German {
    pub words: Shelf,
    firsts: Shelf,
}

pub fn capital(word: &str) -> String {
    let mut signs = word.chars();
    signs.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(signs).collect()
    })
}

fn big(word: &str) -> bool {
    word.chars().next().is_some_and(char::is_uppercase)
}

impl German {
    pub fn new(data: &[u8]) -> Result<Self, String> {
        let (length, rest) = data
            .split_first_chunk::<4>()
            .ok_or("the word list is damaged")?;
        let length = usize::try_from(u32::from_le_bytes(*length)).map_err(|e| e.to_string())?;
        let (words, firsts) = rest
            .split_at_checked(length)
            .ok_or("the word list is damaged")?;
        Ok(Self {
            words: Shelf::new(words.to_vec())?,
            firsts: Shelf::new(firsts.to_vec())?,
        })
    }

    pub fn flags(&self, word: &str) -> Option<u8> {
        self.words.find(word).filter(|flags| flags & WRONG == 0)
    }

    pub fn right(&self, word: &str) -> bool {
        if let Some((before, after)) = word.rsplit_once(['\'', '’']) {
            return AFTER.contains(&after) && self.right(before);
        }
        self.whole(word) || (word.contains('-') && word.split('-').all(|part| self.part(part)))
    }

    fn part(&self, part: &str) -> bool {
        part.is_empty()
            || self.whole(part)
            || self.whole(&capital(part))
            || self.firsts.find(&part.to_lowercase()).is_some()
    }

    fn whole(&self, word: &str) -> bool {
        let shout = word.chars().all(char::is_uppercase);
        shout || self.known(word) || (self.words.find(word).is_none() && self.joined(word))
    }

    pub fn known(&self, word: &str) -> bool {
        let banned = self
            .words
            .find(word)
            .is_some_and(|flags| flags & WRONG != 0);
        !banned
            && (self.flags(word).is_some()
                || (big(word) && self.flags(&word.to_lowercase()).is_some()))
    }

    fn joined(&self, word: &str) -> bool {
        let lower = word.to_lowercase();
        if lower.ends_with(ROAD) || lower.ends_with(ROADS) {
            return false;
        }
        let tail_is_plain = word.chars().skip(1).all(char::is_lowercase);
        let not = lower
            .strip_prefix("un")
            .is_some_and(|rest| self.has(rest, TRAIT));
        tail_is_plain
            && (not
                || self.done(&lower)
                || self.doable(&lower, big(word))
                || counted(&lower)
                || self.compound(&lower, big(word), PARTS))
    }

    fn done(&self, lower: &str) -> bool {
        BEFORE.iter().any(|before| {
            let rest = lower.strip_prefix(before);
            let after = rest.and_then(|rest| rest.strip_prefix("zu"));
            rest.is_some_and(|rest| self.has(rest, VERB) || self.done(rest))
                || after.is_some_and(|rest| rest.ends_with('n') && self.has(rest, VERB))
        })
    }

    fn doable(&self, lower: &str, noun: bool) -> bool {
        let ends = ABLE
            .iter()
            .chain(if noun { ABILITY.iter() } else { [].iter() });
        ends.filter_map(|end| lower.strip_suffix(end)).any(|stem| {
            [stem, stem.strip_prefix("un").unwrap_or(stem)]
                .map(|stem| format!("{stem}en"))
                .iter()
                .any(|verb| self.has(verb, VERB) || self.done(verb))
        })
    }

    fn has(&self, word: &str, kind: u8) -> bool {
        self.flags(word).is_some_and(|flags| flags & kind != 0)
    }

    fn first(&self, part: &str) -> bool {
        let plural = part.len() >= PLURAL && part.ends_with(['n', 'r', 'e']);
        self.firsts.find(part).is_some() || (plural && self.has(&capital(part), NOUN))
    }

    fn compound(&self, lower: &str, noun: bool, left: usize) -> bool {
        if left < 2 {
            return false;
        }
        lower
            .char_indices()
            .map(|(place, _)| place)
            .filter(|&place| place >= LEAST && lower.len() - place >= LEAST)
            .any(|place| {
                let (first, rest) = lower.split_at(place);
                self.first(first)
                    && (self.has(rest, TRAIT)
                        || (noun && self.has(&capital(rest), NOUN))
                        || self.compound(rest, noun, left - 1))
            })
    }
}
