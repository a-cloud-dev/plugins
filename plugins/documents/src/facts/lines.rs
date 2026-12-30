use crate::folded::folded;

pub struct Token<'a> {
    pub at: usize,
    pub text: &'a str,
    pub low: String,
    pub column: usize,
}

pub struct Line<'a> {
    pub page: usize,
    pub number: usize,
    pub text: &'a str,
    pub low: String,
    pub tokens: Vec<Token<'a>>,
}

pub fn low(text: &str) -> String {
    folded(text).replace('ł', "l").replace('ı', "i")
}

pub fn joined(text: &str) -> String {
    let words: Vec<&str> = text.split(' ').collect();
    let is_spaced = words.len() > 4 && words.iter().all(|word| word.chars().count() == 1);
    if is_spaced {
        words.concat()
    } else {
        text.to_owned()
    }
}

pub fn columns(text: &str) -> impl Iterator<Item = &str> {
    text.split('\t')
        .flat_map(|part| part.split("  "))
        .map(str::trim)
        .filter(|part| !part.is_empty())
}

fn tokens(line: &str, start: usize) -> Vec<Token<'_>> {
    columns(line)
        .enumerate()
        .flat_map(|(column, part)| part.split_whitespace().map(move |word| (column, word)))
        .map(|(column, word)| Token {
            at: word.as_ptr() as usize - start,
            text: word,
            low: low(word.trim_matches(|one: char| !one.is_alphanumeric())),
            column,
        })
        .collect()
}

pub fn of(page: usize, text: &str) -> impl Iterator<Item = Line<'_>> {
    let start = text.as_ptr() as usize;
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .enumerate()
        .map(move |(number, line)| Line {
            page,
            number,
            text: line,
            low: low(line),
            tokens: tokens(line, start),
        })
}

fn has(low: &str, words: &[&str]) -> bool {
    words.iter().any(|word| {
        let is_edge = |one: Option<char>| one.is_none_or(|one| !one.is_alphanumeric());
        low.match_indices(word).any(|(at, _)| {
            word.len() > 5
                || (is_edge(low[..at].chars().next_back())
                    && (word.ends_with(' ') || is_edge(low[at + word.len()..].chars().next())))
        })
    })
}

impl Line<'_> {
    pub fn has(&self, words: &[&str]) -> bool {
        has(&self.low, words)
    }

    pub fn has_beside(&self, words: &[&str], known: &[&str]) -> bool {
        let without = |rest: String, word: &&str| rest.replace(*word, "\n");
        has(&known.iter().fold(self.low.clone(), without), words)
    }

    pub fn is_sentence(&self) -> bool {
        self.tokens.last().is_some_and(|last| last.column == 0) && self.tokens.len() > 7
    }

    pub fn before(&self, at: usize) -> String {
        let from = at.saturating_sub(4);
        let words: Vec<&str> = self.tokens[from..at]
            .iter()
            .map(|token| token.low.as_str())
            .collect();
        words.join(" ")
    }

    pub fn span(&self, (from, to): (usize, usize)) -> &str {
        let start = self.tokens[0].at;
        let lead = self.tokens[0].text.as_ptr() as usize - self.text.as_ptr() as usize;
        let last = &self.tokens[to];
        let begin = self.tokens[from].at - start + lead;
        &self.text[begin..last.at - start + lead + last.text.len()]
    }
}
