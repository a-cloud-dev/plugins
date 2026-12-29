use super::Found;
use super::lines::{Line, Token};

const MONTHS: [&[&str]; 12] = [
    &[
        "januar", "jan", "january", "janner", "janvier", "enero", "gennaio", "januari", "stycznia",
        "ocak",
    ],
    &[
        "februar", "feb", "february", "fevrier", "febrero", "febbraio", "februari", "lutego",
        "subat",
    ],
    &[
        "marz", "maerz", "mrz", "mar", "march", "mars", "marzo", "maart", "marca", "mart",
    ],
    &[
        "april", "apr", "avril", "abril", "aprile", "kwietnia", "nisan",
    ],
    &[
        "mai", "may", "mayo", "maggio", "mei", "maja", "mayıs", "mayis",
    ],
    &[
        "juni", "jun", "june", "juin", "junio", "giugno", "czerwca", "haziran",
    ],
    &[
        "juli", "jul", "july", "juillet", "julio", "luglio", "lipca", "temmuz",
    ],
    &[
        "august", "aug", "aout", "agosto", "augustus", "sierpnia", "agustos",
    ],
    &[
        "september",
        "sep",
        "sept",
        "septembre",
        "septiembre",
        "settembre",
        "wrzesnia",
        "eylul",
    ],
    &[
        "oktober",
        "okt",
        "october",
        "oct",
        "octobre",
        "octubre",
        "ottobre",
        "pazdziernika",
        "ekim",
    ],
    &[
        "november",
        "nov",
        "novembre",
        "noviembre",
        "listopada",
        "kasım",
        "kasim",
    ],
    &[
        "dezember",
        "dez",
        "december",
        "dec",
        "decembre",
        "diciembre",
        "dicembre",
        "grudnia",
        "aralık",
        "aralik",
    ],
];
const OWN: &[&str] = &[
    "datum",
    "date",
    "fecha",
    "data",
    "tarih",
    "dagtekening",
    "ausgestellt",
    "erstellt am",
    "issued",
    "emision",
    "emissione",
    "wystawienia",
    "afgifte",
    "tarihi",
    "emission",
    "emess",
    "dated",
    "typed",
    "tax point",
    "zawarta",
    "w dniu",
];
const NEAR: &[&str] = &["den", "le", "a", "du", "del", "dnia", "il"];
const OTHER: &[&str] = &[
    "fallig",
    "due",
    "bis",
    "until",
    "geb",
    "born",
    "birth",
    "geburt",
    "geboren",
    "dob",
    "nee",
    "ne",
    "nato",
    "nata",
    "nacido",
    "nacida",
    "naissance",
    "nascita",
    "zahlbar",
    "zahlung",
    "gultig",
    "valid",
    "liefer",
    "leistung",
    "ablauf",
    "beginn",
    "ab",
    "termin",
    "echeance",
    "vencimiento",
    "scadenza",
    "scadut",
    "vervaldatum",
    "vade",
    "zeitraum",
    "period",
    "spatestens",
    "frist",
    "antrag",
    "ortstermin",
    "ausgefuhrt",
    "visited",
    "contravention",
    "prelevement",
    "sprzedazy",
    "service",
    "ingangsdatum",
    "eintritt",
    "annahme",
    "erstzulassung",
    "effective",
    "expir",
    "bestell",
    "delivery",
    "livraison",
    "livre",
    "entrega",
    "consegna",
    "levering",
    "von",
    "from",
    "au",
    "al",
    "to",
    "rechnung vom",
    "vertrag vom",
    "by",
    "before",
    "after",
    "order date",
    "appointment",
    "reise",
    "abreise",
    "anreise",
    "buchung",
    "schadentag",
    "loss",
    "unfall",
    "decorrenza",
    "presentata",
    "nacimiento",
    "fecha nac",
    "montag",
    "dienstag",
    "mittwoch",
    "donnerstag",
    "freitag",
    "samstag",
    "sonntag",
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
    "lundi",
    "mardi",
    "mercredi",
    "jeudi",
    "vendredi",
    "samedi",
    "dimanche",
];
const PAPERS: &[&str] = &[
    "rechnung",
    "bescheid",
    "mahnung",
    "angebot",
    "facture",
    "factura",
    "fattura",
    "factuur",
    "faktura",
    "prot",
    "gutschrift",
    "invoice",
    "beleg",
    "quittung",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum First {
    Day,
    Month,
}

fn month(word: &str) -> Option<u32> {
    let at = MONTHS.iter().position(|names| names.contains(&word))?;
    u32::try_from(at + 1).ok()
}

fn day_number(word: &str) -> Option<u32> {
    let digits = word.trim_end_matches(|one: char| one.is_alphabetic());
    let rest = &word[digits.len()..];
    let is_day = digits.len() <= 2 && matches!(rest, "" | "st" | "nd" | "rd" | "th" | "er" | "o");
    is_day.then(|| digits.parse().ok())?
}

fn year(word: &str) -> Option<u32> {
    let year: u32 = word.parse().ok()?;
    match word.len() {
        4 => Some(year),
        2 => Some(if year < 70 { 2000 + year } else { 1900 + year }),
        _ => None,
    }
}

fn written((year, month, day): (u32, u32, u32)) -> Option<String> {
    let longest = match month {
        2 if year.is_multiple_of(4) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return None,
    };
    let is_day = (1..=longest).contains(&day) && (1950..2100).contains(&year);
    is_day.then(|| format!("{year:04}-{month:02}-{day:02}"))
}

fn numeric(word: &str, first: First) -> Option<String> {
    let mark = word.chars().find(|one| matches!(one, '.' | '/' | '-'))?;
    let parts: Vec<&str> = word.split(mark).collect();
    let [one, two, three] = parts.as_slice() else {
        return None;
    };
    if one.len() == 4 {
        return written((year(one)?, two.parse().ok()?, three.parse().ok()?));
    }
    if one.len() > 2 || two.len() > 2 {
        return None;
    }
    let (one, two, year) = (one.parse().ok()?, two.parse().ok()?, year(three)?);
    if mark != '.' && (two > 12 || (mark == '/' && first == First::Month && one <= 12)) {
        return written((year, one, two));
    }
    written((year, two, one))
}

fn read(tokens: &[Token<'_>], order: First) -> Option<String> {
    let first = tokens.first()?;
    if let Some(day) = numeric(&first.low, order) {
        return Some(day);
    }
    let mut rest = tokens[1..]
        .iter()
        .filter(|token| token.column == first.column)
        .map(|token| token.low.as_str())
        .filter(|word| !matches!(*word, "de" | "of" | "" | "del" | "day"));
    let second = rest.next()?;
    let last = rest.next().filter(|word| matches!(word.len(), 2 | 4))?;
    if let Some(month) = month(&first.low) {
        return written((year(last)?, month, day_number(second)?));
    }
    written((year(last)?, month(second)?, day_number(&first.low)?))
}

pub fn has_day(line: &Line<'_>) -> bool {
    (0..line.tokens.len()).any(|at| read(&line.tokens[at..], First::Day).is_some())
}

pub fn is_day(token: &Token<'_>) -> bool {
    numeric(&token.low, First::Day).is_some()
}

fn order(lines: &[Line<'_>]) -> First {
    let words = || lines.iter().flat_map(|line| &line.tokens);
    let slashed = |at: usize| {
        words()
            .filter(|token| is_day(token) && token.low.contains('/'))
            .filter_map(move |token| token.low.split('/').nth(at)?.parse::<u32>().ok())
            .any(|part| (13..=31).contains(&part))
    };
    let is_dollar = || words().any(|token| token.text.contains('$'));
    if slashed(1) || (!slashed(0) && is_dollar()) {
        First::Month
    } else {
        First::Day
    }
}

fn is_place(line: &Line<'_>, at: usize) -> bool {
    let is_near = |at: usize| NEAR.contains(&line.tokens[at].low.as_str());
    let before = at.checked_sub(1).filter(|at| !is_near(*at));
    let before = before.or_else(|| at.checked_sub(2));
    before.is_some_and(|before| {
        let word = line.tokens[before].text;
        let is_same = line.tokens[before].column == line.tokens[at].column;
        is_same && word.ends_with(',') && word.starts_with(char::is_uppercase) && before < 5
    })
}

fn is_own_column(line: &Line<'_>, at: usize) -> bool {
    let column = line.tokens[at].column;
    let same = line.tokens.iter().filter(|token| token.column == column);
    let is_first = at == 0 || line.tokens[at - 1].column != column;
    let long = if is_day(&line.tokens[at]) { 1 } else { 4 };
    is_first && same.count() <= long
}

fn is_old(day: &str, last: &str) -> bool {
    let year = |day: &str| day.get(..4).and_then(|year| year.parse::<i32>().ok());
    year(day)
        .zip(year(last))
        .is_some_and(|(year, last)| last - year > 25)
}

fn score(line: &Line<'_>, at: usize, (day, last): (&str, &str)) -> i32 {
    let before = line.before(at);
    let words: Vec<&str> = before.split(' ').collect();
    let own = OWN.iter().any(|word| before.contains(word));
    let near = words.last().is_some_and(|word| NEAR.contains(word));
    let from = matches!(
        words.last(),
        Some(&("vom" | "dated" | "del" | "du" | "van" | "dnia"))
    );
    let is_paper = PAPERS.iter().any(|word| line.low.starts_with(word));
    let other = OTHER.iter().any(|other| match other.len() {
        0..=3 => words.contains(other),
        _ => before.contains(other),
    });
    let low = i32::try_from(line.number.min(30)).unwrap_or(30);
    let page = i32::try_from(line.page.min(3)).unwrap_or(3);
    let is_row = line.tokens.len() > 5 && super::amounts::count(line) > 1;
    let is_place = is_place(line, at);
    let is_entry = at == 0 && line.tokens.len() > 2 && super::amounts::count(line) > 0;
    30 - low - page * 40
        + if own { 30 } else { 0 }
        + if near { 8 } else { 0 }
        + if is_place { 35 } else { 0 }
        + if from && is_paper { 15 } else { 0 }
        + if line.tokens.len() <= 5 { 10 } else { 0 }
        - if line.is_sentence() && !is_place {
            15
        } else {
            0
        }
        - if from && !near && !is_paper { 25 } else { 0 }
        - if other && !is_place { 60 } else { 0 }
        + if is_own_column(line, at) { 15 } else { 0 }
        - if is_row || is_entry { 25 } else { 0 }
        - if is_old(day, last) { 40 } else { 0 }
        - if day > last { 60 } else { 0 }
}

pub fn find(lines: &[Line<'_>], last: &str) -> Option<Found<String>> {
    let order = order(lines);
    let mut best: Option<(i32, Found<String>)> = None;
    for line in lines {
        for at in 0..line.tokens.len() {
            let Some(value) = read(&line.tokens[at..], order) else {
                continue;
            };
            let score = score(line, at, (&value, last));
            if score > best.as_ref().map_or(-1, |best| best.0) {
                let found = Found {
                    value,
                    page: line.page,
                    at: line.tokens[at].at,
                };
                best = Some((score, found));
            }
        }
    }
    best.map(|best| best.1)
}
