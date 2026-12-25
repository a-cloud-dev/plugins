use super::german::{German, capital};

const LETTERS: &str = "abcdefghijklmnopqrstuvwxyzäöüß";
const USUAL: u8 = 4;
const OFTEN: u8 = 8;
const NEAR: usize = 2;
const SAME: usize = 0;
const SOUND: usize = 2;
const SLIP: usize = 5;
const FAR: usize = 10;
const MADE: usize = 20;
const LONG: usize = 24;
const SWAPS: [(&str, &str); 24] = [
    ("ss", "ß"),
    ("ß", "ss"),
    ("ae", "ä"),
    ("oe", "ö"),
    ("ue", "ü"),
    ("ie", "i"),
    ("i", "ie"),
    ("f", "ph"),
    ("ph", "f"),
    ("t", "th"),
    ("th", "t"),
    ("e", "ä"),
    ("ä", "e"),
    ("eu", "äu"),
    ("äu", "eu"),
    ("k", "ck"),
    ("ck", "k"),
    ("z", "tz"),
    ("tz", "z"),
    ("seit", "seid"),
    ("v", "f"),
    ("ah", "a"),
    ("entf", "empf"),
    ("st", "ßt"),
];

fn swapped(word: &str) -> impl Iterator<Item = String> + '_ {
    SWAPS.iter().flat_map(move |(old, new)| {
        word.match_indices(old)
            .map(move |(at, _)| [&word[..at], new, &word[at + old.len()..]].concat())
    })
}

fn edited(word: &str) -> Vec<String> {
    let signs: Vec<char> = word.chars().collect();
    let made = |before: &[char], put: &[char], after: &[char]| -> String {
        before.iter().chain(put).chain(after).collect()
    };
    let mut found = Vec::new();
    for at in 0..=signs.len() {
        let (before, after) = signs.split_at(at);
        if let [first, rest @ ..] = after {
            found.push(made(before, &[], rest));
            found.extend(LETTERS.chars().map(|sign| made(before, &[sign], rest)));
            if let [second, rest @ ..] = rest {
                found.push(made(before, &[*second, *first], rest));
            }
        }
        found.extend(LETTERS.chars().map(|sign| made(before, &[sign], after)));
    }
    found
}

fn distance(one: &[char], two: &[char]) -> usize {
    let mut row: Vec<usize> = (0..=two.len()).collect();
    for (line, sign) in one.iter().enumerate() {
        let mut corner = line;
        let mut left = line + 1;
        if let Some(first) = row.first_mut() {
            *first = left;
        }
        for (cell, other) in row.iter_mut().skip(1).zip(two) {
            let cost = if sign == other { corner } else { corner + 1 };
            corner = *cell;
            left = cost.min(left + 1).min(corner + 1);
            *cell = left;
        }
    }
    row.last().copied().unwrap_or_default()
}

fn weight(flags: u8) -> usize {
    if flags & OFTEN != 0 {
        0
    } else if flags & USUAL != 0 {
        3
    } else {
        7
    }
}

struct Found<'a> {
    german: &'a German,
    word: String,
    big: bool,
    list: Vec<(usize, String)>,
}

impl Found<'_> {
    fn put(&mut self, lower: &str, cost: usize) {
        let noun = capital(lower);
        let small = self.german.flags(lower);
        let large = self.german.flags(&noun);
        let same = lower.chars().next() == self.word.chars().next();
        let base = cost + usize::from(!same) * 3;
        if let Some(flags) = small {
            let shown = if self.big {
                noun.clone()
            } else {
                lower.to_owned()
            };
            self.list.push((base + weight(flags), shown));
        }
        if let Some(flags) = large {
            let turned = usize::from(!self.big) * 2;
            self.list.push((base + weight(flags) + turned, noun));
        } else if small.is_none() && self.german.right(&noun) {
            let shown = if self.german.right(lower) && !self.big {
                lower.to_owned()
            } else {
                noun
            };
            self.list.push((base + MADE, shown));
        }
    }

    fn parted(&mut self) {
        let word = self.word.clone();
        for (at, _) in word.char_indices().skip(2) {
            let (one, two) = word.split_at(at);
            let often = |part: &str| {
                let plain = self.german.flags(part);
                let shown = plain.map(|flags| (flags, part.to_owned()));
                let noun = capital(part);
                shown
                    .or_else(|| self.german.flags(&noun).map(|flags| (flags, noun)))
                    .filter(|(flags, _)| flags & OFTEN != 0 && part.chars().count() > 1)
            };
            if let (Some((_, one)), Some((_, two))) = (often(one), often(two)) {
                let one = if self.big { capital(&one) } else { one };
                self.list.push((9, format!("{one} {two}")));
            }
        }
    }

    fn far(&mut self) {
        let signs: Vec<char> = self.word.chars().collect();
        let mut near = Vec::new();
        self.german.words.each(|text, flags| {
            if flags & (USUAL | OFTEN) == 0 || text.len().abs_diff(self.word.len()) > NEAR * 2 {
                return;
            }
            let lower = text.to_lowercase();
            let other: Vec<char> = lower.chars().collect();
            if other.len().abs_diff(signs.len()) <= NEAR && distance(&signs, &other) <= NEAR {
                near.push(lower);
            }
        });
        for lower in near {
            self.put(&lower, FAR);
        }
    }
}

impl German {
    pub fn guesses(&self, word: &str, most: usize) -> Vec<String> {
        if let Some((before, after)) = word.rsplit_once('-') {
            return self.hyphened(before, after, most);
        }
        let big = word.chars().next().is_some_and(char::is_uppercase);
        let mut found = Found {
            german: self,
            word: word.to_lowercase(),
            big,
            list: Vec::new(),
        };
        let lower = found.word.clone();
        if lower.chars().count() > LONG * 2 {
            return Vec::new();
        }
        found.put(&lower, SAME);
        swapped(&lower).for_each(|text| found.put(&text, SOUND));
        edited(&lower).iter().for_each(|text| found.put(text, SLIP));
        found.parted();
        if found.list.len() < 3 && lower.chars().count() > 3 {
            found.far();
        }
        found.list.sort();
        if found.list.first().is_some_and(|(cost, _)| *cost < MADE) {
            found.list.retain(|(cost, _)| *cost < MADE);
        }
        let mut shown: Vec<String> = Vec::new();
        for (_, text) in found.list {
            if text != word && !shown.contains(&text) && shown.len() < most {
                shown.push(text);
            }
        }
        shown
    }

    fn hyphened(&self, before: &str, after: &str, most: usize) -> Vec<String> {
        let (left, right) = (self.right(before), self.right(after));
        if left == right {
            return Vec::new();
        }
        let wrong = if left { after } else { before };
        let whole = |text: String| {
            if left {
                format!("{before}-{text}")
            } else {
                format!("{text}-{after}")
            }
        };
        self.guesses(wrong, most).into_iter().map(whole).collect()
    }
}
