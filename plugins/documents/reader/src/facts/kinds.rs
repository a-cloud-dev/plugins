use acloud::prelude::*;

use super::headings::{HELLO, WORDS};
use super::lines::Line;
use crate::folded::folded;

#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Class {
    Invoice,
    Reminder,
    Contract,
    Notice,
    Offer,
    Termination,
    Statement,
    Payslip,
    Policy,
    Receipt,
    Certificate,
    Letter,
}

impl Class {
    pub fn all() -> [Self; 12] {
        CLASSES
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Invoice => "invoice",
            Self::Reminder => "reminder",
            Self::Contract => "contract",
            Self::Notice => "notice",
            Self::Offer => "offer",
            Self::Termination => "termination",
            Self::Statement => "statement",
            Self::Payslip => "payslip",
            Self::Policy => "policy",
            Self::Receipt => "receipt",
            Self::Certificate => "certificate",
            Self::Letter => "letter",
        }
    }

    pub fn words(self) -> [&'static str; 2] {
        match self {
            Self::Invoice => ["Invoice", "Rechnung"],
            Self::Reminder => ["Reminder", "Mahnung"],
            Self::Contract => ["Contract", "Vertrag"],
            Self::Notice => ["Notice", "Bescheid"],
            Self::Offer => ["Offer", "Angebot"],
            Self::Termination => ["Termination", "Kündigung"],
            Self::Statement => ["Statement", "Kontoauszug"],
            Self::Payslip => ["Payslip", "Gehaltsabrechnung"],
            Self::Policy => ["Policy", "Versicherungsschein"],
            Self::Receipt => ["Receipt", "Quittung"],
            Self::Certificate => ["Certificate", "Bescheinigung"],
            Self::Letter => ["Letter", "Brief"],
        }
    }

    pub fn coded(code: &str) -> Option<Self> {
        CLASSES.into_iter().find(|class| class.name() == code)
    }

    pub fn named(word: &str) -> Option<Self> {
        let word = folded(word);
        let is_it = |class: &Self| class.words().iter().any(|one| folded(one) == word);
        CLASSES.into_iter().find(is_it)
    }
}

const CLASSES: [Class; 12] = [
    Class::Invoice,
    Class::Reminder,
    Class::Contract,
    Class::Notice,
    Class::Offer,
    Class::Termination,
    Class::Statement,
    Class::Payslip,
    Class::Policy,
    Class::Receipt,
    Class::Certificate,
    Class::Letter,
];

const LOOKED: usize = 45;
const LEAST: usize = 24;

fn is_whole(low: &str, word: &str) -> Option<bool> {
    let at = low.find(word)?;
    let is_free = |one: Option<char>| one.is_none_or(|one| !one.is_alphanumeric());
    let is_start = is_free(low[..at].chars().next_back());
    let is_end = is_free(low[at + word.len()..].chars().next());
    Some(is_end && (is_start || word.len() >= 6))
}

fn weight(line: &Line<'_>, column: &str, word: &str) -> usize {
    let part = super::lines::joined(&super::lines::low(column));
    let Some(is_whole) = is_whole(&part, word) else {
        return 0;
    };
    let is_sentence = column.ends_with(['.', ',', ';', '-'])
        || column.starts_with(char::is_lowercase)
        || line.has(HELLO);
    let words = part.split(' ').count();
    let is_first = part
        .trim_start_matches(|one: char| one.is_ascii_digit() || matches!(one, '.' | ' '))
        .starts_with(word)
        || word.len() >= 12
        || (is_whole
            && part
                .split(' ')
                .next()
                .is_some_and(|one| one.ends_with(word)));
    let is_earlier = [
        "vertrag",
        "devis",
        "angebot",
        "preventivo",
        "presupuesto",
        "quot",
    ]
    .iter()
    .any(|one| word.contains(one));
    let is_older = is_earlier && [" vom ", " accept"].iter().any(|one| part.contains(one));
    let is_loud = !column.chars().any(char::is_lowercase);
    let is_phrase = word.contains(' ') && word.len() > 14;
    let is_row = super::amounts::count(line) > 0 && words > 2;
    if is_phrase && is_whole {
        return 7;
    }
    match (is_whole, is_sentence || is_older || is_row, is_first) {
        (_, true, _) => 1,
        (true, _, true) if is_loud || words <= 6 => 14,
        (true, _, true) => 9,
        (true, ..) if is_loud && words <= 8 => 11,
        (true, ..) if words <= 7 => 7,
        (false, _, true) => 3,
        _ => 1,
    }
}

fn heading(lines: &[&Line<'_>], words: &[&str]) -> usize {
    let (mut most, mut sum) = (0, 0);
    for line in lines {
        for column in super::lines::columns(line.text) {
            let one = words.iter().map(|word| weight(line, column, word)).max();
            let one = one.unwrap_or_default();
            most = most.max(one);
            sum += one;
        }
    }
    most * 4 + sum.min(12)
}

pub fn find(lines: &[Line<'_>]) -> Option<Class> {
    let first: Vec<&Line<'_>> = lines
        .iter()
        .filter(|line| line.page == 0 && line.number < LOOKED)
        .collect();
    let mut best = (LEAST, None);
    for (class, words) in WORDS {
        let weight = heading(&first, words);
        if weight > best.0 {
            best = (weight, Some(*class));
        }
    }
    let is_letter = || first.iter().any(|line| line.has(HELLO));
    best.1.or_else(|| is_letter().then_some(Class::Letter))
}
