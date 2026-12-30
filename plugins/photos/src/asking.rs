use acloud::prelude::*;

use crate::days::{DAY, civil, from_civil};
use crate::fold::fold;

const MOST_WORDS: usize = 12;
const MOST_LINKED: usize = 6;
const LONGEST: usize = 200;
const ALWAYS: (i64, i64) = (i64::MIN / 2, i64::MAX / 2);
const SMALL_WORDS: &[&str] = &[
    "a", "am", "an", "and", "at", "auf", "aus", "bei", "by", "das", "dem", "den", "der", "die",
    "from", "im", "in", "mit", "near", "of", "on", "the", "und", "vom", "von", "with",
];
const MONTHS: [&[&str]; 12] = [
    &["january", "januar", "jan"],
    &["february", "februar", "feb"],
    &["march", "marz", "maerz", "mar"],
    &["april", "apr"],
    &["may", "mai"],
    &["june", "juni", "jun"],
    &["july", "juli", "jul"],
    &["august", "aug"],
    &["september", "sep", "sept"],
    &["october", "oktober", "oct", "okt"],
    &["november", "nov"],
    &["december", "dezember", "dec", "dez"],
];
const SEASONS: [(&[&str], i64); 4] = [
    (&["spring", "fruhling", "fruhjahr", "fruehling"], 3),
    (&["summer", "sommer"], 6),
    (&["autumn", "fall", "herbst"], 9),
    (&["winter"], 12),
];

#[data]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Term {
    pub text: String,
    pub people: Vec<i64>,
    pub sources: Vec<i64>,
}

#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    pub from: i64,
    pub to: i64,
    pub months: Vec<i64>,
    pub videos: bool,
    pub pictures: bool,
    pub favourites: bool,
    pub terms: Vec<Term>,
    pub patterns: Vec<String>,
    pub area: Vec<f64>,
}

impl Default for Asked {
    fn default() -> Self {
        Self {
            from: ALWAYS.0,
            to: ALWAYS.1,
            months: Vec::new(),
            videos: false,
            pictures: false,
            favourites: false,
            terms: Vec::new(),
            patterns: Vec::new(),
            area: Vec::new(),
        }
    }
}

pub fn tokens(words: &str) -> Vec<String> {
    let short: String = words.chars().take(LONGEST).collect();
    fold(&short)
        .split(|sign: char| sign.is_whitespace() || matches!(sign, ',' | ';' | '"'))
        .map(|word| word.trim_matches('.').to_owned())
        .filter(|word| !word.is_empty())
        .take(MOST_WORDS)
        .collect()
}

fn number(word: &str) -> Option<i64> {
    word.parse().ok()
}

fn year(word: &str) -> Option<i64> {
    number(word).filter(|year| word.len() == 4 && (1826..=2200).contains(year))
}

fn month(word: &str) -> Option<i64> {
    let at = MONTHS.iter().position(|names| names.contains(&word))?;
    i64::try_from(at + 1).ok()
}

fn season(word: &str) -> Option<i64> {
    let found = SEASONS.iter().find(|(names, _)| names.contains(&word));
    found.map(|(_, first)| *first)
}

fn start_of(year: i64, month: i64) -> i64 {
    let (more, month) = ((month - 1).div_euclid(12), (month - 1).rem_euclid(12) + 1);
    from_civil(year + more, month, 1)
}

fn day_of(year: i64, month: i64, day: i64) -> Option<i64> {
    let is_date = (1..=12).contains(&month) && day >= 1;
    let found = is_date.then(|| from_civil(year, month, day))?;
    (found < start_of(year, month + 1)).then_some(found)
}

fn date(word: &str) -> Option<(i64, i64)> {
    let one = |day: i64| (day, day + 1);
    if let [first, second, third] = word.split('-').collect::<Vec<_>>()[..] {
        return day_of(year(first)?, number(second)?, number(third)?).map(one);
    }
    if let [first, second] = word.split('-').collect::<Vec<_>>()[..] {
        let (year, month) = (year(first)?, number(second)?);
        return (1..=12)
            .contains(&month)
            .then(|| (start_of(year, month), start_of(year, month + 1)));
    }
    if let [first, second, third] = word.split('.').collect::<Vec<_>>()[..] {
        return day_of(year(third)?, number(second)?, number(first)?).map(one);
    }
    None
}

fn recent(word: &str, today: i64) -> Option<(i64, i64)> {
    match word {
        "today" | "heute" => Some((today, today + 1)),
        "yesterday" | "gestern" => Some((today - 1, today)),
        _ => None,
    }
}

impl Asked {
    fn within(&mut self, (first, end): (i64, i64)) {
        self.from = self.from.max(first * DAY);
        self.to = self.to.min(end * DAY);
    }

    fn time(&mut self, words: &[String], today: i64) -> usize {
        let word = |at: usize| words.get(at).map(String::as_str).unwrap_or_default();
        if let Some(span) = date(word(0)).or_else(|| recent(word(0), today)) {
            self.within(span);
            return 1;
        }
        if let (Some(day), Some(month)) = (number(word(0)), month(word(1))) {
            let year = year(word(2));
            let near = year.unwrap_or_else(|| last_year_with(month, day, today));
            if let Some(found) = day_of(near, month, day) {
                self.within((found, found + 1));
                return if year.is_some() { 3 } else { 2 };
            }
        }
        if let Some(first) = month(word(0)) {
            return self.months(first, 1, year(word(1)));
        }
        if let Some(first) = season(word(0)) {
            return self.months(first, 3, year(word(1)));
        }
        if let Some(year) = year(word(0)) {
            self.within((start_of(year, 1), start_of(year + 1, 1)));
            return 1;
        }
        0
    }

    fn months(&mut self, first: i64, many: i64, year: Option<i64>) -> usize {
        if let Some(year) = year {
            self.within((start_of(year, first), start_of(year, first + many)));
            return 2;
        }
        self.months
            .extend((first..first + many).map(|month| (month - 1) % 12 + 1));
        1
    }

    fn kind(&mut self, word: &str) -> bool {
        match word {
            "video" | "videos" | "film" | "filme" => self.videos = true,
            "photo" | "photos" | "foto" | "fotos" | "picture" | "pictures" | "bild" | "bilder" => {
                self.pictures = true;
            }
            "favourite" | "favourites" | "favorite" | "favorites" | "favorit" | "favoriten" => {
                self.favourites = true;
            }
            _ => return false,
        }
        true
    }

    pub fn settle(&mut self) {
        let terms = std::mem::take(&mut self.terms);
        let (plain, linked) = terms
            .into_iter()
            .partition::<Vec<_>, _>(|term| term.people.is_empty() && term.sources.is_empty());
        self.patterns = plain.iter().map(|term| pattern(&term.text)).collect();
        for term in linked {
            if self.terms.len() < MOST_LINKED {
                let text = pattern(&term.text);
                self.terms.push(Term { text, ..term });
            } else {
                self.patterns.push(pattern(&term.text));
            }
        }
    }

    pub fn of(words: &str, today: i64, is_name: impl Fn(&str) -> bool) -> Self {
        let words = tokens(words);
        let mut asked = Self::default();
        let mut at = 0;
        while let Some(word) = words.get(at) {
            let is_dated = words.get(at + 1).is_some_and(|next| year(next).is_some());
            let used = if is_name(word) && !is_dated {
                0
            } else {
                asked.time(&words[at..], today)
            };
            if used == 0 && !asked.kind(word) && !SMALL_WORDS.contains(&word.as_str()) {
                asked.terms.push(Term {
                    text: word.clone(),
                    ..Term::default()
                });
            }
            at += used.max(1);
        }
        asked
    }
}

fn pattern(text: &str) -> String {
    let mut pattern = "%".to_owned();
    for sign in text.chars() {
        if matches!(sign, '%' | '_' | '\\') {
            pattern.push('\\');
        }
        pattern.push(sign);
    }
    pattern.push('%');
    pattern
}

fn last_year_with(month: i64, day: i64, today: i64) -> i64 {
    let (year, ..) = civil(today);
    match day_of(year, month, day) {
        Some(found) if found <= today => year,
        _ => year - 1,
    }
}
