mod amounts;
mod dates;
mod headings;
mod kinds;
mod lines;
mod money;
mod names;
mod numbers;
mod reckoned;
mod senders;
mod sums;
#[cfg(test)]
mod tests;
mod torn;

use acloud::prelude::*;

pub use amounts::typed;
pub use kinds::Class;
use lines::Line;

const CERTAIN: u8 = 90;

#[data]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Facts {
    pub date: Option<String>,
    pub amount: Option<i64>,
    pub currency: Option<String>,
    pub number: Option<String>,
    pub sender: Option<String>,
    pub kind: Option<Class>,
    pub doubted: Vec<String>,
}

pub struct Leaf<'a> {
    pub text: &'a str,
    pub sure: Option<&'a [(u32, u8)]>,
}

struct Found<T> {
    value: T,
    page: usize,
    at: usize,
}

fn is_doubted<T>(found: Option<&Found<T>>, leaves: &[Leaf<'_>]) -> bool {
    let sureness = |found: &Found<T>| {
        let spans = leaves.get(found.page)?.sure?;
        let span = spans.iter().find(|(end, _)| found.at < *end as usize)?;
        Some(span.1)
    };
    found.and_then(sureness).is_some_and(|sure| sure < CERTAIN)
}

#[must_use]
pub fn of(leaves: &[Leaf<'_>], today: &str) -> Facts {
    let lines: Vec<Line<'_>> = leaves
        .iter()
        .enumerate()
        .flat_map(|(page, leaf)| lines::of(page, leaf.text))
        .collect();
    let date = dates::find(&lines, today);
    let kind = kinds::find(&lines);
    let amount = amounts::find(&lines, kind);
    let number = numbers::find(&lines);
    let doubts = [
        ("date", is_doubted(date.as_ref(), leaves)),
        ("amount", is_doubted(amount.as_ref(), leaves)),
        ("number", is_doubted(number.as_ref(), leaves)),
    ];
    let (amount, currency) = amount.map_or((None, None), |found| {
        (Some(found.value.cents), found.value.currency)
    });
    Facts {
        date: date.map(|found| found.value),
        amount,
        currency: currency.map(str::to_owned),
        number: number.map(|found| found.value),
        sender: senders::find(&lines),
        kind,
        doubted: doubts
            .into_iter()
            .filter(|(_, is_doubted)| *is_doubted)
            .map(|(name, _)| name.to_owned())
            .collect(),
    }
}
