mod judge;
mod marked;
pub mod parse;

#[cfg(test)]
mod tests;

use std::collections::HashSet;

use acloud::prelude::*;

use crate::index::{self, Hit};
use crate::language::refuse;
use crate::listing::{Listing, Row, Sight, grouped};
use crate::mailbox::{self, Head, Kind, Narrow};
use crate::places::Place;
pub use judge::Judge;
pub use marked::{Sought, marked};
pub use parse::{Expr, Term, parse};

const TALKS_AT_ONCE: u32 = 400;
const TALKS_A_STEP: usize = 50;
const AWAY_AT_ONCE: u32 = 50;
const ENOUGH: usize = 30;
const LONGEST: usize = 500;
const MOST_HITS: usize = 5;

fn leading(expr: &Expr) -> Vec<&Term> {
    match expr {
        Expr::All(parts) => parts.iter().flat_map(leading).collect(),
        Expr::Is(term) => vec![term],
        _ => Vec::new(),
    }
}

fn names_place(expr: &Expr) -> bool {
    match expr {
        Expr::All(parts) | Expr::Any(parts) => parts.iter().any(names_place),
        Expr::Not(part) => names_place(part),
        Expr::Is(term) => matches!(term, Term::In(_)),
    }
}

fn excludes(expr: &Expr, what: fn(&Term) -> bool, is_excluded: bool) -> bool {
    match expr {
        Expr::All(parts) | Expr::Any(parts) => {
            parts.iter().any(|part| excludes(part, what, is_excluded))
        }
        Expr::Not(part) => excludes(part, what, true),
        Expr::Is(term) => is_excluded && what(term),
    }
}

fn excludes_words(expr: &Expr) -> bool {
    excludes(expr, |term| matches!(term, Term::Words(_)), false)
}

fn excludes_files(expr: &Expr) -> bool {
    excludes(expr, |term| matches!(term, Term::Filename(_)), false)
}

fn narrowed(terms: &[&Term], judge: &Judge<'_>) -> Narrow {
    let mut narrow = Narrow::default();
    for term in terms {
        match term {
            Term::From(text) | Term::To(text) | Term::Subject(text) | Term::Words(text)
                if text.len() > narrow.text.len() && text.len() <= 200 =>
            {
                narrow.text.clone_from(text);
            }
            Term::Unread => narrow.unread = true,
            Term::Starred => narrow.starred = true,
            Term::Label(name) => {
                if let Some(keyword) = judge.keyword(name) {
                    narrow.label = keyword;
                }
            }
            Term::In(name) => narrow.folder = judge.folder(name),
            _ => {}
        }
    }
    narrow
}

fn gather(
    judge: &Judge<'_>,
    expr: &Expr,
    talks: &[String],
    seen: &mut HashSet<String>,
    into: &mut Vec<Row>,
) -> Result<Vec<String>> {
    let fresh: Vec<String> = talks
        .iter()
        .filter(|talk| seen.insert((*talk).clone()))
        .cloned()
        .collect();
    let mut vanished = Vec::new();
    if fresh.is_empty() {
        return Ok(vanished);
    }
    let heads = mailbox::heads(&fresh)?;
    judge.learn_names(expr, &heads)?;
    let grouped = grouped(&heads);
    let anywhere = names_place(expr);
    let words = marked(expr).text;
    for talk in &fresh {
        let Some(heads) = grouped.get(talk.as_str()) else {
            vanished.push(talk.clone());
            continue;
        };
        let fits = heads
            .iter()
            .filter(|head| (anywhere || !judge.sight.is_away(head)) && judge.fits(expr, head));
        let fits: Vec<&Head> = fits.rev().copied().collect();
        let Some((told, preview)) = judge.telling(&fits, &words) else {
            continue;
        };
        let others = fits.iter().copied().filter(|head| head.id != told.id);
        let found = std::iter::once(told).chain(others).take(MOST_HITS);
        let away = heads.iter().all(|head| judge.sight.is_away(head));
        let place = match away {
            false => Place::All,
            true if heads.iter().any(|head| judge.in_kind(head, Kind::Trash)) => Place::Trash,
            true => Place::Spam,
        };
        let row = judge.sight.row(heads, &place);
        into.extend(row.map(|row| Row {
            hits: found.map(|head| head.id.clone()).collect(),
            preview,
            ..row
        }));
    }
    Ok(vanished)
}

fn from_index(hits: &[Hit]) -> Vec<String> {
    let mut talks: Vec<String> = Vec::new();
    for hit in hits {
        if !talks.contains(&hit.talk) {
            talks.push(hit.talk.clone());
        }
    }
    talks
}

fn look_away(judge: &Judge<'_>, narrow: &Narrow) -> Result<Vec<String>> {
    let mut talks = Vec::new();
    for kind in [Kind::Spam, Kind::Trash] {
        let within = Narrow {
            folder: Some(judge.sight.folders.of(kind)?.to_owned()),
            ..narrow.clone()
        };
        let page = mailbox::talks(&within, None, AWAY_AT_ONCE)?;
        talks.extend(page.talks);
    }
    Ok(talks)
}

pub fn run(sight: &Sight<'_>, person: &str, text: &str, after: Option<&str>) -> Result<Listing> {
    let text: String = text.chars().take(LONGEST).collect();
    let expr = parse(&text);
    let terms = leading(&expr);
    let mut judge = Judge::new(sight, person);
    judge.learn_labels(&expr)?;
    let narrow = narrowed(&terms, &judge);
    let mut seen = HashSet::new();
    let mut rows = Vec::new();
    let words = judge.learn_words(&expr)?;
    if after.is_none() {
        let gone = gather(&judge, &expr, &from_index(&words), &mut seen, &mut rows)?;
        let gone = words.iter().filter(|hit| gone.contains(&hit.talk));
        index::forget(&gone.map(|hit| hit.message.clone()).collect::<Vec<_>>())?;
    }
    if after.is_none()
        && terms
            .iter()
            .any(|term| **term == Term::In("anywhere".to_owned()))
    {
        gather(
            &judge,
            &expr,
            &look_away(&judge, &narrow)?,
            &mut seen,
            &mut rows,
        )?;
    }
    let page = mailbox::talks(&narrow, after, TALKS_AT_ONCE)?;
    let mut next = page.next;
    let steps = page.talks.chunks(TALKS_A_STEP);
    for (talks, places) in steps.zip(page.places.chunks(TALKS_A_STEP)) {
        gather(&judge, &expr, talks, &mut seen, &mut rows)?;
        if rows.len() >= ENOUGH {
            let is_last = places.last() == page.places.last();
            next = if is_last {
                next
            } else {
                places.last().cloned()
            };
            break;
        }
    }
    rows.sort_by_key(|row| std::cmp::Reverse(row.at));
    Ok(Listing {
        rows,
        next,
        cut: judge.is_cut.get(),
        unsure: judge.is_cut.get() && excludes_words(&expr)
            || judge.misses_files.get() && excludes_files(&expr),
    })
}

pub fn for_all(sight: &Sight<'_>, text: &str, after: Option<&str>) -> Result<Listing> {
    if after.is_none() && excludes_words(&parse(text)) {
        let is_read = index::step()?.complete;
        acloud::db::save()?;
        if !is_read {
            return Err(refuse(
                "The mails were left as they are. The search is still reading your mail and cannot rule out the excluded words yet.",
                "Die E-Mails bleiben, wie sie sind. Die Suche liest deine E-Mails noch ein und kann die ausgeschlossenen Wörter noch nicht sicher finden.",
            ));
        }
    }
    let found = run(sight, &sight.me.id, text, after)?;
    if found.unsure {
        return Err(refuse(
            "The mails were left as they are. The excluded words occur in too many mails to rule them all out.",
            "Die E-Mails bleiben, wie sie sind. Die ausgeschlossenen Wörter stehen in zu vielen E-Mails, um alle sicher zu finden.",
        ));
    }
    Ok(found)
}
