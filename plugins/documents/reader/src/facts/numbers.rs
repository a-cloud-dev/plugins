use super::Found;
use super::dates::is_day;
use super::lines::{Line, Token};

const MARKS: &[&str] = &[
    "matricule",
    "n.o",
    "konto",
    "l.dz",
    "nr",
    "no",
    "nummer",
    "number",
    "num",
    "numero",
    "n",
    "numer",
    "ref",
    "reference",
    "referenz",
    "zeichen",
    "znak",
    "prot",
    "id",
    "referencia",
    "riferimento",
    "kenmerk",
];
const ROOTS: &[(&str, i32)] = &[
    ("kennzeichen", 0),
    ("catastral", 0),
    ("telefon", 0),
    ("phone", 0),
    ("tel", 0),
    ("fax", 0),
    ("steuer", 0),
    ("iban", 0),
    ("fahrgestell", 0),
    ("vehicle", 0),
    ("meter", 0),
    ("zahler", 0),
    ("sort code", 0),
    ("bankleitzahl", 0),
    ("mobil", 0),
    ("fragen", 0),
    ("grundbuch", 0),
    ("handelsregister", 0),
    ("hrb", 0),
    ("registered", 0),
    ("kostenplan", 9),
    ("kostenvoranschlag", 9),
    ("kontoauszug", 8),
    ("konta", 1),
    ("advice", 7),
    ("l.dz", 7),
    ("matricule", 4),
    ("rechnung", 9),
    ("invoice", 9),
    ("factur", 9),
    ("factuur", 9),
    ("faktur", 9),
    ("fattur", 9),
    ("fatura", 9),
    ("bescheid", 9),
    ("notice", 9),
    ("aanslag", 9),
    ("angebot", 9),
    ("quot", 9),
    ("offer", 9),
    ("devis", 9),
    ("presupuesto", 9),
    ("preventivo", 9),
    ("mahnung", 9),
    ("polis", 9),
    ("polic", 9),
    ("versicherungsschein", 9),
    ("trans", 8),
    ("beleg", 8),
    ("receipt", 8),
    ("bon", 7),
    ("gutschrift", 9),
    ("urkunde", 7),
    ("certificate", 7),
    ("zeichen", 7),
    ("znak", 7),
    ("prot", 7),
    ("vorgang", 7),
    ("dossier", 7),
    ("case", 7),
    ("claim", 7),
    ("schaden", 7),
    ("versicherung", 7),
    ("vertrag", 7),
    ("contra", 7),
    ("umow", 7),
    ("overeenkomst", 7),
    ("bei zahlung", 7),
    ("ref", 6),
    ("kenmerk", 6),
    ("auftrag", 6),
    ("order", 6),
    ("bestell", 6),
    ("pedido", 6),
    ("commande", 6),
    ("ordine", 6),
    ("buchung", 6),
    ("booking", 6),
    ("versichert", 4),
    ("mitglied", 4),
    ("member", 4),
    ("societaire", 4),
    ("personal", 4),
    ("employee", 4),
    ("account", 3),
    ("konto", 3),
    ("kunden", 2),
    ("customer", 2),
    ("client", 2),
    ("klant", 2),
    ("relatie", 2),
    ("patient", 2),
];
const NOT: &[&str] = &[
    "EUR", "USD", "GBP", "CHF", "PLN", "Nr", "No", "NR", "NO", "DE", "BIC", "PLZ", "Tel", "KW",
];

fn is_sum(text: &str) -> bool {
    let parts: Vec<&str> = text.split('.').collect();
    let is_plain = |part: &&str| part.chars().all(|one| one.is_ascii_digit());
    parts.len() > 1
        && parts.iter().all(is_plain)
        && parts[0].len() <= 3
        && parts[1..].iter().all(|part| matches!(part.len(), 2 | 3))
}

fn is_code(token: &Token<'_>) -> bool {
    let text = trimmed(token.text);
    let digits = text.chars().filter(char::is_ascii_digit).count();
    let is_plain = text
        .chars()
        .all(|one| one.is_alphanumeric() || matches!(one, '-' | '/' | '.' | '_'));
    let is_short_day = text.len() <= 5 && text.split('/').all(|part| part.len() <= 2);
    let is_year = text.len() == 4 && (text.starts_with("19") || text.starts_with("20"));
    let is_short = text.chars().count() <= 40;
    is_plain
        && is_short
        && digits >= 3
        && digits * 3 >= text.len()
        && !is_year
        && !is_sum(text)
        && !is_short_day
        && !is_day(token)
}

fn is_reference(text: &str) -> bool {
    let marks = text
        .chars()
        .filter(|one| matches!(one, '.' | '/' | '-'))
        .count();
    marks >= 2 && text.starts_with(|one: char| one.is_ascii_uppercase())
}

fn trimmed(text: &str) -> &str {
    text.trim_matches(|one: char| !one.is_alphanumeric())
}

fn is_beside(line: &Line<'_>, (one, other): (usize, usize)) -> bool {
    let (first, second) = (&line.tokens[one], &line.tokens[other]);
    let is_joined = first.at + first.text.len() + 1 == second.at;
    is_joined && first.column == second.column && !first.text.ends_with([',', ':', ';', ')'])
}

fn is_prefix(token: &Token<'_>) -> bool {
    let is_loud = token.text.chars().all(char::is_uppercase);
    is_loud && token.text.chars().count() <= 4 && !NOT.contains(&token.text)
}

fn is_group(token: &Token<'_>) -> bool {
    let text = trimmed(token.text);
    text.len() <= 6 && text.chars().all(|one| one.is_ascii_digit()) && text.len() >= 2
}

fn is_piece(token: &Token<'_>) -> bool {
    !is_day(token) && (is_code(token) || is_group(token) || is_prefix(token))
}

fn run(line: &Line<'_>, from: usize) -> Option<(usize, usize)> {
    let tokens = &line.tokens;
    if !is_piece(&tokens[from]) {
        return None;
    }
    let mut to = from;
    while to + 1 < tokens.len() && is_beside(line, (to, to + 1)) && is_piece(&tokens[to + 1]) {
        to += 1;
    }
    while to > from && is_prefix(&tokens[to]) && tokens[to].text.len() > 1 {
        to -= 1;
    }
    let run = &tokens[from..=to];
    let digits = run.iter().flat_map(|token| token.text.chars());
    let digits = digits.filter(char::is_ascii_digit).count();
    let groups = run.iter().filter(|token| is_group(token)).count();
    let is_number = run.iter().any(is_code) || (groups > 1 && digits >= 4);
    is_number.then_some((from, to))
}

fn above<'a>(lines: &'a [Line<'_>], at: usize, column: usize) -> Vec<&'a str> {
    let Some(line) = at.checked_sub(1).and_then(|at| lines.get(at)) else {
        return Vec::new();
    };
    let last = line.tokens.last().map_or(0, |token| token.column);
    let is_single = lines[at].tokens.iter().all(|token| token.column == 0);
    let column = if is_single { last } else { column };
    let same = line.tokens.iter().filter(|token| token.column == column);
    let words: Vec<&str> = same.map(|token| token.low.as_str()).collect();
    let is_label = words.len() <= 4;
    if is_label { words } else { Vec::new() }
}

fn rank(words: &[&str], is_marked: bool) -> i32 {
    let words = &words[words.len().saturating_sub(5)..];
    let mut best = -1;
    let mut is_banned = false;
    for (far, word) in words.iter().rev().enumerate() {
        for (root, rank) in ROOTS {
            let is_there = match root.len() {
                0..=3 => word == root,
                _ => word.contains(root),
            };
            if is_there {
                is_banned |= *rank == 0 && far < 2;
                best = best.max(*rank);
            }
        }
    }
    let ends = |mark: &&str| {
        words
            .iter()
            .any(|word| word == mark || word.ends_with(&format!("-{mark}")))
    };
    let is_long = |word: &&str| {
        let ends = ["nummer", "number", "zeichen", "snr", "nr"];
        word.len() > 4 && ends.iter().any(|end| word.ends_with(end))
    };
    let has_mark = is_marked || MARKS.iter().any(ends) || words.iter().any(is_long);
    let last = words.last().copied().unwrap_or_default();
    let is_named = ROOTS
        .iter()
        .any(|(root, rank)| *rank >= 3 && last.contains(root));
    match (is_banned && best < 9, has_mark || is_named) {
        (true, _) | (_, false) => 0,
        _ => best.max(3),
    }
}

pub fn find(lines: &[Line<'_>]) -> Option<Found<String>> {
    let mut best: Option<(i32, Found<String>)> = None;
    for (number, line) in lines.iter().enumerate() {
        let mut from = 0;
        for at in 0..line.tokens.len() {
            if at < from {
                continue;
            }
            let Some((first, last)) = run(line, at) else {
                continue;
            };
            let before = &line.tokens[from.min(first)..first];
            let words: Vec<&str> = before.iter().map(|token| token.low.as_str()).collect();
            let is_marked = before
                .last()
                .is_some_and(|token| token.text.contains(['#', '№']));
            let above = above(lines, number, line.tokens[at].column);
            let rank = if words.is_empty()
                || line.tokens[first].column > before[before.len() - 1].column
            {
                rank(&words, is_marked).max(rank(&above, false) - 1)
            } else {
                rank(&words, is_marked)
            };
            let is_alone =
                words.is_empty() && number < 12 && is_reference(line.span((first, last)));
            let rank = if is_alone { rank.max(4) } else { rank };
            from = last + 1;
            let rank = rank - i32::from(line.page > 0) * 3;
            if rank > best.as_ref().map_or(0, |best| best.0) {
                let found = Found {
                    value: trimmed(line.span((first, last))).to_owned(),
                    page: line.page,
                    at: line.tokens[at].at,
                };
                best = Some((rank, found));
            }
        }
    }
    best.map(|best| best.1)
}
