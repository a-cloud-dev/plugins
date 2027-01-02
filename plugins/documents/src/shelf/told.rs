use std::collections::BTreeMap;

use acloud::prelude::*;

use super::about::{About, Field, about};
use super::fields::is_day;
use super::labels::{Named, groups};
use super::list::{Hit, SHOWN, find_from};
use super::passage::{Passage, passages};
use super::{Show, Wanted};
use crate::archive::{archive, numbered};
use crate::due::dues;
use crate::facts::Class;
use crate::folded::folded;
use crate::notes::notes;
use crate::search::Search;
use crate::source::still;

const MOST: usize = 20;
const MOST_WORDS: usize = 400;
const MOST_NAMES: usize = 100;

#[data]
#[derive(Clone, Debug)]
pub struct Told {
    pub document: i64,
    pub file: String,
    pub sender: Option<String>,
    pub kind: Option<String>,
    pub date: Option<String>,
    pub amount: Option<String>,
    pub number: Option<String>,
    pub due: Option<String>,
    pub archived: Option<String>,
    pub notes: Option<String>,
    pub pages: i64,
    pub unconfirmed: Vec<Field>,
    pub hard_to_read: Vec<Field>,
    pub passage: Option<String>,
}

pub struct Asked {
    pub words: Option<String>,
    pub sender: Option<String>,
    pub kind: Option<String>,
    pub tag: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
}

fn word_of(named: &Named) -> String {
    match named.code.filter(|_| named.name.is_empty()) {
        Some(class) => class.words()[0].to_owned(),
        None => named.name.clone(),
    }
}

fn known(names: &[Named], name: Option<String>, what: &str) -> Result<Option<i64>> {
    let Some(name) = name.filter(|name| !name.trim().is_empty()) else {
        return Ok(None);
    };
    let wanted = folded(name.trim());
    let found = names.iter().find(|one| folded(&one.name) == wanted);
    let found = found.map(|one| Some(one.id));
    found.ok_or_else(|| {
        Error::invalid(format!(
            "no {what} of this name is known. Leave it out and look for it with words"
        ))
    })
}

fn kind_of(kinds: &[Named], name: Option<String>) -> Result<(Option<i64>, Option<Class>)> {
    match name.as_deref().and_then(Class::named) {
        Some(class) => Ok((None, Some(class))),
        None => Ok((known(kinds, name, "kind")?, None)),
    }
}

fn day(text: Option<String>) -> Result<Option<String>> {
    match text.filter(|text| !text.is_empty()) {
        Some(text) if !is_day(&text) => Err(Error::invalid("write days as 2025-12-31")),
        text => Ok(text),
    }
}

pub fn asked(asked: Asked) -> Result<Wanted> {
    let names = groups(&me()?.id)?;
    let (kind, class) = kind_of(&names.kinds, asked.kind)?;
    Ok(Wanted {
        class,
        words: asked.words.unwrap_or_default(),
        sender: known(&names.senders, asked.sender, "sender")?,
        kind,
        tag: known(&names.tags, asked.tag, "tag")?,
        from: day(asked.from)?,
        to: day(asked.to)?,
        ..Wanted::default()
    })
}

pub fn due_until(until: Option<String>) -> Result<Wanted> {
    let until = day(until)?;
    Ok(Wanted {
        show: Some(Show::Due),
        words: until.map(|day| format!("due:..{day}")).unwrap_or_default(),
        ..Wanted::default()
    })
}

fn visible(hits: Vec<Hit>, from: i64) -> Result<(Vec<Hit>, Option<i64>)> {
    let files: Vec<String> = hits.iter().map(|hit| hit.file.clone()).collect();
    let open = still(None, &files)?;
    let mut seen = Vec::new();
    for (hit, at) in hits.into_iter().zip(from..) {
        if !open.contains(&hit.file) {
            continue;
        }
        if seen.len() == MOST {
            return Ok((seen, Some(at)));
        }
        seen.push(hit);
    }
    Ok((seen, None))
}

pub fn told(wanted: &Wanted, from: i64) -> Result<(Vec<Told>, Option<i64>)> {
    let person = me()?.id;
    let search = Search::wanted(&person, wanted)?;
    let from = from.clamp(0, 100_000);
    let (hits, next) = visible(find_from(&person, wanted, &search, (from, SHOWN))?, from)?;
    let ids: Vec<i64> = hits.iter().map(|hit| hit.id).collect();
    let mut facts = about(&ids)?;
    let mut dues = dues(&ids)?;
    let archive = archive(&person)?;
    let mut numbers = match &archive {
        Some(archive) => numbered(archive, &ids)?,
        None => BTreeMap::new(),
    };
    let mut noted: BTreeMap<i64, Vec<String>> = BTreeMap::new();
    for (document, note) in notes(&ids)? {
        noted.entry(document).or_default().push(note.text);
    }
    let papers: Vec<i64> = hits.iter().map(|hit| hit.paper).collect();
    let mut found = passages(&papers, &search.words)?;
    let names = groups(&person)?;
    let rows = hits.into_iter().map(|hit| {
        let about = facts.remove(&hit.id).unwrap_or_default();
        let passage = found.iter().position(|(paper, _)| *paper == hit.paper);
        let passage = passage.map(|at| found.swap_remove(at).1);
        let name = |names: &[Named], id: Option<i64>| {
            names.iter().find(|one| Some(one.id) == id).map(word_of)
        };
        let sender = name(&names.senders, hit.sender);
        let kind = name(&names.kinds, hit.kind);
        let due = dues.remove(&hit.id).filter(|due| !due.done);
        let number = numbers.remove(&hit.id).and_then(|one| one.number);
        let prefix = archive.as_ref().map_or("", |archive| &archive.prefix);
        let notes = noted.remove(&hit.id).map(|notes| notes.join(" / "));
        Told {
            due: due.map(|due| due.day),
            archived: number.map(|number| format!("{prefix}{number:05}")),
            notes: notes.map(|notes| notes.chars().take(MOST_WORDS).collect()),
            ..one(hit, about, (sender, kind), passage)
        }
    });
    Ok((rows.collect(), next))
}

fn one(
    hit: Hit,
    about: About,
    (sender, kind): (Option<String>, Option<String>),
    passage: Option<Passage>,
) -> Told {
    let class = about.class.map(|class| class.words()[0].to_owned());
    let currency = about.currency.unwrap_or_default();
    let money = |cents: i64| {
        let sign = if cents < 0 { "-" } else { "" };
        let cents = cents.unsigned_abs();
        format!("{sign}{}.{:02} {currency}", cents / 100, cents % 100)
    };
    Told {
        document: hit.id,
        file: hit.name,
        sender: sender.or(about.named),
        kind: kind.or(class),
        date: about.dated.then_some(hit.date),
        amount: about.amount.map(|cents| money(cents).trim_end().to_owned()),
        number: about.number,
        due: None,
        archived: None,
        notes: None,
        pages: hit.pages,
        unconfirmed: about.proposed,
        hard_to_read: about.doubted,
        passage: passage.map(|one| format!("{}{}{}", one.before, one.word, one.after)),
    }
}

pub fn names() -> Result<[Vec<String>; 3]> {
    let names = groups(&me()?.id)?;
    let words = |names: &[Named]| names.iter().map(word_of).take(MOST_NAMES).collect();
    Ok([
        words(&names.senders),
        words(&names.kinds),
        words(&names.tags),
    ])
}
