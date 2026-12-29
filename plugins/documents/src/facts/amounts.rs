use super::lines::Line;
use super::{Class, Found};

const LAST: &[&str] = &[
    "zu zahlen",
    "zahlbetrag",
    "zahlungsbetrag",
    "auszahlungsbetrag",
    "auszahlung",
    "please pay",
    "amount due",
    "total due",
    "balance due",
    "amount payable",
    "to pay",
    "a payer",
    "a pagar",
    "da pagare",
    "te betalen",
    "do zaplaty",
    "odenecek",
    "ihr guthaben",
    "guthaben von",
    "wird erstattet",
    "nachzahlung",
    "totale dovuto",
    "offener betrag",
    "restbetrag",
    "net pay",
    "net a payer",
    "total a pagar",
    "fordern",
    "erstattungsbetrag",
    "af te schrijven",
    "refund of",
    "zu bezahlen",
    "offen",
    "te voldoen",
    "pendiente",
    "da versare",
    "uberweisung",
    "still to pay",
    "reste a payer",
];
const WHOLE: &[&str] = &[
    "gesamt",
    "rechnungsbetrag",
    "endbetrag",
    "endsumme",
    "bruttobetrag",
    "forderung",
    "erstattung",
    "grand total",
    "total",
    "montant",
    "totaal",
    "totale",
    "razem",
    "toplam",
    "rechnungssumme",
    "angebotssumme",
    "summe brutto",
    "ihr beitrag",
    "jahresbeitrag",
    "monatsbeitrag",
    "ogolem",
    "lacznie",
    "suma",
    "entschadigung",
    "festpreis",
    "endpreis",
    "laczna",
    "komplettpreis",
    "gesamtpreis",
    "inkl. ust",
    "inkl. mwst",
    "incl. vat",
    "including vat",
    "ttc",
];
const PART: &[&str] = &[
    "summe",
    "betrag",
    "brutto",
    "sum",
    "amount",
    "importe",
    "kwota",
    "bedrag",
    "charge of",
    "fee of",
    "geldbusse",
    "gebuhr",
    "miete",
    "renta",
    "loyer",
    "rent ",
    "contribution",
    "guthaben",
    "beitrag",
    "in hohe von",
];
const OTHER: &[&str] = &[
    "netto",
    "net ",
    "mwst",
    "ust",
    "umsatzsteuer",
    "vat",
    "tax",
    "tva",
    "iva",
    "btw",
    "kdv",
    "zwischensumme",
    "subtotal",
    "sub total",
    "sub-total",
    "rabatt",
    "skonto",
    "discount",
    "ubertrag",
    "stundensatz",
    "total ht",
    "imponible",
    "versicherungssumme",
    "selbstbeteiligung",
    "einkommen",
    "abschlag",
    "raten",
    "kapital",
    "capital",
    "increased",
    "deposit",
    "saldo",
    "balance brought",
    "paid out",
    "paid in",
    "enthalten",
    "mahngebuhr",
    "gerundet",
    "vorauszahlung",
    "income",
];
const MONEY: &[(&str, &str)] = &[
    ("€", "EUR"),
    ("eur", "EUR"),
    ("euro", "EUR"),
    ("$", "USD"),
    ("usd", "USD"),
    ("£", "GBP"),
    ("gbp", "GBP"),
    ("chf", "CHF"),
    ("fr", "CHF"),
    ("zł", "PLN"),
    ("pln", "PLN"),
    ("₺", "TRY"),
    ("tl", "TRY"),
    ("try", "TRY"),
];

const COUNTRIES: &[(&str, &str)] = &[
    ("de", "EUR"),
    ("at", "EUR"),
    ("fr", "EUR"),
    ("it", "EUR"),
    ("es", "EUR"),
    ("nl", "EUR"),
    ("be", "EUR"),
    ("ie", "EUR"),
    ("gb", "GBP"),
    ("pl", "PLN"),
    ("ch", "CHF"),
    ("tr", "TRY"),
];
const SURE: i32 = 60;

pub struct Money {
    pub cents: i64,
    pub currency: Option<&'static str>,
}

fn currency(word: &str) -> Option<&'static str> {
    let word = word.trim_matches(|one: char| matches!(one, '.' | ',' | ':' | '(' | ')'));
    let low = word.to_lowercase();
    MONEY
        .iter()
        .find(|(sign, _)| low == *sign)
        .map(|(_, name)| *name)
}

fn cents(word: &str) -> Option<(i64, bool)> {
    let round = word.trim_end_matches(['-', '\u{2013}', '\u{2014}']);
    let word = match round.strip_suffix([',', '.']) {
        Some(whole) if round != word && !whole.is_empty() => &format!("{whole},00"),
        _ => word,
    };
    let word = word.trim_matches(|one: char| !one.is_ascii_digit() && one != '-');
    let (is_less, word) = match word.strip_prefix('-') {
        Some(word) => (true, word),
        None => (false, word),
    };
    let is_plain = word
        .chars()
        .all(|one| one.is_ascii_digit() || matches!(one, '.' | ',' | '\''));
    if !is_plain || word.is_empty() || word.len() > 14 {
        return None;
    }
    let word = match word.find([',', '.']) {
        Some(at) if at + 2 == word.len() => &format!("{word}0"),
        _ => word,
    };
    let (whole, part) = match word.len().checked_sub(3).map(|at| word.split_at(at)) {
        Some((whole, part)) if part.starts_with(['.', ',']) => (whole, &part[1..]),
        _ => (word, ""),
    };
    let mut groups = whole.split(['.', ',', '\'']);
    let first = groups.next()?;
    let mut digits = first.to_owned();
    for group in groups {
        if group.len() != 3 || first.len() > 3 {
            return None;
        }
        digits.push_str(group);
    }
    let value = digits.parse::<i64>().ok()? * 100 + part.parse::<i64>().unwrap_or_default();
    Some((if is_less { -value } else { value }, !part.is_empty()))
}

fn split(word: &str) -> (Option<&'static str>, &str) {
    for sign in ['€', '$', '£', '₺'] {
        if word.contains(sign) {
            let rest = word.trim_start_matches(sign).trim_end_matches(sign);
            return (currency(&sign.to_string()), rest);
        }
    }
    (None, word)
}

fn read(line: &Line<'_>, at: usize) -> Option<Money> {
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
    let last = line.has(LAST);
    let whole = line.has(WHOLE);
    let part = line.has(PART);
    let is_gross = line.has(&["inkl.", "incl.", "including", "ttc"]);
    let other = line.has(OTHER) && !is_gross;
    match (last, whole, part, other) {
        (true, .., false) => 80,
        (true, .., true) => 25,
        (_, true, _, false) => 60,
        (_, true, _, true) => 25,
        (_, _, true, false) => 30,
        _ => -100,
    }
}

fn last(line: &Line<'_>, is_yearly: bool) -> Option<Found<Money>> {
    let mut all = (0..line.tokens.len()).filter(|at| read(line, *at).is_some());
    let at = if is_yearly {
        all.next()
    } else {
        all.next_back()
    }?;
    Some(Found {
        value: read(line, at)?,
        page: line.page,
        at: line.tokens[at].at,
    })
}

fn labelled(lines: &[Line<'_>], least: i32) -> Option<Found<Money>> {
    let is_yearly = lines.iter().any(|line| line.has(&["year to date", "ytd"]));
    let mut best: Option<(i32, Found<Money>)> = None;
    for (at, line) in lines.iter().enumerate() {
        let score = score(line) - if line.is_sentence() { 25 } else { 0 };
        if score < least {
            continue;
        }
        let under = || {
            let next = lines.get(at + 1).filter(|next| next.tokens.len() <= 3);
            next.and_then(|line| last(line, is_yearly))
        };
        let (found, score) = match last(line, is_yearly) {
            Some(found) => {
                let many = i32::from(count(line) > 2) * 15;
                (Some(found), score - many)
            }
            None => (under(), score - 10),
        };
        let Some(found) = found.filter(|found| found.value.cents != 0) else {
            continue;
        };
        let score = score + if found.value.currency.is_some() { 5 } else { 0 };
        let is_better = best.as_ref().is_none_or(|(most, before)| {
            score > *most || (score == *most && found.value.cents >= before.value.cents)
        });
        if is_better {
            best = Some((score, found));
        }
    }
    best.map(|best| best.1)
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
    let is_about_money = match kind {
        Some(Class::Statement | Class::Contract | Class::Termination) => return None,
        None | Some(Class::Letter) => false,
        Some(_) => true,
    };
    let mut found = if is_about_money {
        labelled(lines, 5).or_else(|| only(lines))?
    } else {
        labelled(lines, SURE)?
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
