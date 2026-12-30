use super::lines::Line;
use super::money::{COUNTRIES, cents, currency, split};
use super::reckoned::Reckoned;
use super::sums::{LAST, OTHER, PART, WHOLE};
use super::torn::beside;
use super::{Class, Found};

const RATES: &[&str] = &["pro", "per", "je", "a", "par", "por", "each", "al", "für"];
const SURE: i32 = 55;
const SURER: i32 = 80;

pub struct Money {
    pub cents: i64,
    pub currency: Option<&'static str>,
}

fn torn(line: &Line<'_>, at: usize) -> Option<Money> {
    let word = |at: usize| line.tokens.get(at).map(|token| token.text);
    let is_all = |text: &str| !text.is_empty() && text.chars().all(|one| one.is_ascii_digit());
    let whole = word(at)?.strip_suffix(',')?;
    let part = word(at + 1).filter(|part| part.len() == 2 && is_all(part))?;
    let currency = word(at + 2).and_then(currency)?;
    let is_plain = is_all(&whole.replace('.', ""));
    let (value, _) = cents(&format!("{whole},{part}")).filter(|_| is_plain)?;
    Some(Money {
        cents: value,
        currency: Some(currency),
    })
}

pub fn read(line: &Line<'_>, at: usize) -> Option<Money> {
    if let Some(money) = torn(line, at) {
        return Some(money);
    }
    if at > 0 && torn(line, at - 1).is_some() {
        return None;
    }
    let word = |at: usize| line.tokens.get(at).map(|token| token.text);
    let (own, rest) = split(word(at)?);
    let (value, is_exact) = cents(rest)?;
    let beside = word(at + 1)
        .and_then(currency)
        .or_else(|| at.checked_sub(1).and_then(word).and_then(currency));
    let currency = own.or(beside);
    let is_share = rest.ends_with('%')
        || line.tokens.get(at + 1).is_some_and(|next| {
            next.text.starts_with('%') || matches!(next.low.as_str(), "prozent" | "percent")
        });
    let is_money = (is_exact || currency.is_some()) && !is_share;
    let thousands = at.checked_sub(1).and_then(word).and_then(|before| {
        let is_group = before.len() <= 3 && before.chars().all(|one| one.is_ascii_digit());
        let is_rest = is_exact && rest.trim_matches(|one: char| !one.is_ascii_digit()).len() == 6;
        let is_label = line.tokens[..at - 1]
            .iter()
            .all(|token| !token.text.chars().any(|one| one.is_ascii_digit()));
        (is_group && is_rest && is_label && at > 1).then(|| before.parse::<i64>().ok())?
    });
    is_money.then(|| Money {
        cents: thousands.unwrap_or_default() * 100_000 + value,
        currency,
    })
}

pub fn count(line: &Line<'_>) -> usize {
    (0..line.tokens.len())
        .filter(|at| read(line, *at).is_some())
        .count()
}

fn score(line: &Line<'_>) -> i32 {
    if line.has(&["vorauszahlung", "vorausbezahlt", "abschlagszahlung"]) {
        return 10;
    }
    let last = line.has(LAST);
    let whole = line.has(WHOLE);
    let part = line.has(PART);
    let is_gross = line.has(&[
        "inkl.",
        "incl.",
        "including",
        "ttc",
        "einschl.",
        "einschliesslich",
        "inclusief",
    ]);
    let other = line.has_beside(OTHER, LAST) && !is_gross;
    match (last, whole, part, other) {
        (true, .., false) => 80,
        (true, .., true) => 25,
        (_, true, _, false) => 60,
        (_, true, _, true) => 25,
        (_, _, true, false) => 30,
        _ => -100,
    }
}

fn is_aside(line: &Line<'_>, at: usize) -> bool {
    let words = line.tokens[..=at].iter().map(|token| token.text);
    let many = |sign: char| words.clone().map(|word| word.matches(sign).count()).sum();
    let (opened, closed): (usize, usize) = (many('('), many(')'));
    opened > closed || (opened > 0 && line.tokens[at].text.ends_with(')'))
}

fn is_change(line: &Line<'_>) -> bool {
    line.has(&[
        "bisher",
        "statt",
        "previously",
        "instead of",
        "anhebung",
        "increase",
    ]) || (count(line) == 2
        && [
            ("von ", " auf "),
            ("from ", " to "),
            ("de ", " a "),
            ("van ", " naar "),
        ]
        .iter()
        .any(|(from, to)| {
            let after = line.low.find(from).map(|at| &line.low[at..]);
            after.is_some_and(|after| after.contains(to))
        }))
}

fn is_digit(one: char) -> bool {
    one.is_ascii_digit()
}

fn is_rate(line: &Line<'_>, at: usize) -> bool {
    let Some(place) = line.tokens.iter().position(|token| token.at == at) else {
        return false;
    };
    let after = line.tokens[place + 1..].iter();
    let next = after
        .map(|token| token.text)
        .find(|word| currency(word).is_none());
    next.is_some_and(|next| RATES.contains(&next))
}

fn last(line: &Line<'_>, is_yearly: bool) -> Option<Found<Money>> {
    let all = (0..line.tokens.len()).filter(|at| read(line, *at).is_some());
    let mut said = all.filter(|at| !is_aside(line, *at));
    let at = if is_yearly {
        said.next()
    } else {
        said.next_back()
    }?;
    found(line, at)
}

fn found(line: &Line<'_>, at: usize) -> Option<Found<Money>> {
    Some(Found {
        value: read(line, at)?,
        page: line.page,
        at: line.tokens[at].at,
    })
}

fn under<'l, 'a>(lines: &'l [Line<'a>], at: usize) -> Option<&'l Line<'a>> {
    match beside(lines, at) {
        Some(line) => Some(line),
        None => lines.get(at + 1).filter(|next| next.tokens.len() <= 3),
    }
}

fn labelled(lines: &[Line<'_>], least: i32) -> Option<Found<Money>> {
    let is_yearly = lines
        .iter()
        .any(|line| line.has(&["year to date", "ytd", "this year"]));
    let reckoned = Reckoned::of(lines);
    let mut best: Option<(i32, Found<Money>)> = None;
    for (at, line) in lines.iter().enumerate() {
        let score = score(line) - if line.is_sentence() { 25 } else { 0 };
        let is_row = least == SURER && line.text.trim_start().starts_with(is_digit);
        if score < least || is_row || is_change(line) {
            continue;
        }
        let (found, score) = match last(line, is_yearly) {
            Some(found) => {
                let many = i32::from(count(line) > 2) * 15;
                (Some(found), score - many)
            }
            None => (
                under(lines, at).and_then(|line| last(line, is_yearly)),
                score - 5,
            ),
        };
        let Some(found) = found.filter(|found| found.value.cents != 0) else {
            continue;
        };
        let score = score
            + if found.value.currency.is_some() { 5 } else { 0 }
            + if reckoned.is_last(found.value.cents) {
                12
            } else {
                0
            }
            - if found.value.cents < 0 { 15 } else { 0 }
            - if is_rate(line, found.at) { 50 } else { 0 };
        if score < least {
            continue;
        }
        let is_better = best.as_ref().is_none_or(|(most, before)| {
            score > *most || (score == *most && found.value.cents >= before.value.cents)
        });
        if is_better {
            best = Some((score, found));
        }
    }
    best.map(|best| best.1)
}

fn reckoned(lines: &[Line<'_>]) -> Option<Found<Money>> {
    let (line, at) = Reckoned::of(lines).last?;
    found(&lines[line], at)
}

fn only(lines: &[Line<'_>]) -> Option<Found<Money>> {
    let mut all = lines.iter().flat_map(|line| {
        (0..line.tokens.len()).filter_map(|at| {
            let value = read(line, at).filter(|money| money.currency.is_some())?;
            let page = line.page;
            let at = line.tokens[at].at;
            Some(Found { value, page, at })
        })
    });
    let first = all.next()?;
    let is_exact = first.value.cents % 100 != 0 || first.value.cents >= 1_000;
    let is_alone = all.all(|other| other.value.cents == first.value.cents);
    (is_exact && is_alone).then_some(first)
}

fn at_home(lines: &[Line<'_>]) -> Option<&'static str> {
    let mut words = lines.iter().flat_map(|line| &line.tokens);
    words.find(|token| token.low == "iban")?;
    let country = words.next()?.low.get(..2)?;
    let found = COUNTRIES.iter().find(|(name, _)| *name == country)?;
    Some(found.1)
}

pub fn find(lines: &[Line<'_>], kind: Option<Class>) -> Option<Found<Money>> {
    let currency = || {
        let words = lines.iter().flat_map(|line| &line.tokens);
        words
            .filter(|token| token.text.chars().count() != 2 || token.text != "Fr")
            .find_map(|token| split(token.text).0.or_else(|| currency(token.text)))
    };
    let least = match kind {
        Some(Class::Contract | Class::Termination) => return None,
        Some(Class::Statement) => SURER,
        None | Some(Class::Letter) => SURE,
        Some(_) => 5,
    };
    let mut found = if least < SURE {
        labelled(lines, least)
            .or_else(|| reckoned(lines))
            .or_else(|| only(lines))?
    } else {
        labelled(lines, least)?
    };
    found.value.cents = found.value.cents.abs();
    found.value.currency = found
        .value
        .currency
        .or_else(currency)
        .or_else(|| at_home(lines));
    Some(found)
}

pub fn typed(text: &str) -> Option<(i64, Option<&'static str>)> {
    let mut currency_found = None;
    let mut number = String::new();
    for word in text.split_whitespace() {
        let (own, rest) = split(word);
        match own.or_else(|| currency(word)) {
            Some(found) => {
                currency_found = Some(found);
                if own.is_some() {
                    number.push_str(rest);
                }
            }
            None => number.push_str(word),
        }
    }
    let (value, _) = cents(&number)?;
    Some((value, currency_found))
}
