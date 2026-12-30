use std::collections::BTreeMap;

use acloud::prelude::*;

use super::{each, words_of};
use crate::answer::Value;
use crate::paper::{Item, Kind, OTHER};
use crate::tables::{Answer, Form};

const MOST_WORDS: usize = 20;
const MOST_KNOWN: usize = 1000;
const MOST_BARS: usize = 50;

#[data]
pub struct Bar {
    pub label: String,
    pub count: u32,
}

#[data]
pub struct Lane {
    pub label: String,
    pub counts: Vec<u32>,
}

#[data]
pub struct Summed {
    pub id: String,
    pub kind: Kind,
    pub title: String,
    pub answered: u32,
    pub average: Option<f64>,
    pub bars: Vec<Bar>,
    pub lanes: Vec<Lane>,
    pub words: Vec<Bar>,
}

#[derive(Default)]
struct Tally {
    answered: u32,
    counts: BTreeMap<String, u32>,
    total: f64,
    words: BTreeMap<String, (u32, usize)>,
}

impl Tally {
    fn add(&mut self, key: String) {
        *self.counts.entry(key).or_default() += 1;
    }

    fn hear(&mut self, words: String) {
        let place = self.words.len();
        if let Some((times, _)) = self.words.get_mut(&words) {
            *times += 1;
        } else if place < MOST_KNOWN {
            self.words.insert(words, (1, place));
        }
    }

    fn heard(self) -> Vec<Bar> {
        let mut heard: Vec<(String, (u32, usize))> = self.words.into_iter().collect();
        heard.sort_by_key(|(_, (times, place))| (std::cmp::Reverse(*times), *place));
        let bar = |(label, (count, _))| Bar { label, count };
        heard.into_iter().take(MOST_WORDS).map(bar).collect()
    }

    fn take(&mut self, item: &Item, value: &Value) {
        self.answered += 1;
        for pick in &value.picks {
            self.add(pick.clone());
        }
        for (row, picks) in &value.lines {
            for pick in picks {
                self.add(format!("{row}.{pick}"));
            }
        }
        if let Some(number) = value.number {
            self.total += f64::from(number);
            self.add(number.to_string());
        }
        if item.kind == Kind::Number {
            let text = value.text.as_deref().unwrap_or_default().trim();
            self.total += text.parse::<f64>().unwrap_or_default();
            self.add(text.to_owned());
        }
        if value.other.is_some() {
            self.add(OTHER.to_owned());
        }
        let own = value.other.clone().filter(|own| !own.is_empty());
        let is_open = matches!(
            item.kind,
            Kind::Short | Kind::Long | Kind::Date | Kind::Time | Kind::Address | Kind::File
        );
        let words = own.or_else(|| is_open.then(|| words_of(item, value)));
        if let Some(words) = words.filter(|words| !words.is_empty()) {
            self.hear(words);
        }
    }

    fn count(&self, key: &str) -> u32 {
        self.counts.get(key).copied().unwrap_or_default()
    }

    fn bars(&self, item: &Item) -> Vec<Bar> {
        let bar = |label: String, key: &str| Bar {
            label,
            count: self.count(key),
        };
        match item.kind {
            Kind::One | Kind::Many | Kind::Drop => {
                let options = item
                    .options
                    .iter()
                    .map(|one| bar(one.text.clone(), &one.id));
                let other = item.other.then(|| bar(String::new(), OTHER));
                options.chain(other).collect()
            }
            Kind::Scale | Kind::Stars => {
                let low = if item.kind == Kind::Stars {
                    1
                } else {
                    item.low
                };
                (low..=item.high)
                    .map(|step| bar(step.to_string(), &step.to_string()))
                    .collect()
            }
            Kind::Number => {
                let mut keys: Vec<&String> = self.counts.keys().collect();
                keys.sort_by(|one, other| {
                    let number = |text: &str| text.parse::<f64>().unwrap_or_default();
                    number(one).total_cmp(&number(other))
                });
                keys.into_iter()
                    .take(MOST_BARS)
                    .map(|key| bar(key.clone(), key))
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    fn lanes(&self, item: &Item) -> Vec<Lane> {
        let lane = |option: &crate::paper::Choice| Lane {
            label: option.text.clone(),
            counts: item
                .rows
                .iter()
                .map(|row| self.count(&format!("{}.{}", row.id, option.id)))
                .collect(),
        };
        if item.kind == Kind::Grid {
            item.options.iter().map(lane).collect()
        } else {
            Vec::new()
        }
    }
}

pub fn of(form: &Form, items: &[Item], fits: impl Fn(&Answer) -> bool) -> Result<Vec<Summed>> {
    let mut tallies: Vec<Tally> = items.iter().map(|_| Tally::default()).collect();
    each(form, fits, |answer| {
        for (item, tally) in items.iter().zip(&mut tallies) {
            if let Some(value) = answer.given.get(&item.id) {
                tally.take(item, value);
            }
        }
        Ok(())
    })?;
    let summed = |(item, tally): (&Item, Tally)| {
        let is_measured = matches!(item.kind, Kind::Scale | Kind::Stars | Kind::Number);
        let is_told = is_measured && tally.answered > 0;
        let bars = if item.kind == Kind::Grid {
            item.rows
                .iter()
                .map(|row| Bar {
                    label: row.text.clone(),
                    count: 0,
                })
                .collect()
        } else {
            tally.bars(item)
        };
        Summed {
            id: item.id.clone(),
            kind: item.kind,
            title: item.title.clone(),
            answered: tally.answered,
            average: is_told.then(|| tally.total / f64::from(tally.answered)),
            bars,
            lanes: tally.lanes(item),
            words: tally.heard(),
        }
    };
    Ok(items.iter().zip(tallies).map(summed).collect())
}
