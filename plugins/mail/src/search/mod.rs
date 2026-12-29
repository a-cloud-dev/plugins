mod judge;
mod marked;
pub mod parse;
mod trust;
mod walk;

#[cfg(test)]
mod tests;

use std::collections::HashSet;

use acloud::prelude::*;

use crate::index;
use crate::language::refuse;
use crate::listing::{Listing, Row, Sight, grouped};
use crate::mailbox::{self, Head, Kind, Narrow};
use crate::places::Place;
use crate::prefs;
pub use judge::Judge;
use judge::{LONGEST_QUERY, asked};
pub use marked::{Sought, marked};
pub use parse::{Expr, Term, parse};
use walk::{Step, Walk};

const STEPS_AT_ONCE: usize = 8;
const ENOUGH: usize = 30;
const ENOUGH_FOR_ALL: usize = 100;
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

fn is_exact(expr: &Expr, is_excluded: bool) -> bool {
    match expr {
        Expr::All(parts) | Expr::Any(parts) => parts.iter().any(|part| is_exact(part, is_excluded)),
        Expr::Not(part) => is_exact(part, true),
        Expr::Is(Term::Words(_)) => is_excluded,
        Expr::Is(term) => matches!(term, Term::Filename(_)),
    }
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

struct Search<'s> {
    judge: Judge<'s>,
    expr: Expr,
    query: Option<String>,
    marks: Vec<String>,
    anywhere: bool,
    is_exact: bool,
    is_unsure: bool,
    rows: Vec<Row>,
}

impl Search<'_> {
    fn gather(
        &mut self,
        talks: &[String],
        hits: Option<&HashSet<&str>>,
    ) -> Result<HashSet<String>> {
        let heads = mailbox::heads(talks)?;
        let judge = &self.judge;
        let near = heads
            .iter()
            .filter(|head| self.anywhere || !judge.sight.is_away(head));
        let near: Vec<&Head> = near.collect();
        judge.learn(&self.expr, &near, self.is_exact)?;
        let is_open = |head: &&Head| judge.fits(&self.expr, head).is_none();
        self.is_unsure |= self.is_exact && near.iter().any(is_open);
        let mut fitting = near;
        fitting.retain(|head| judge.fits(&self.expr, head) == Some(true));
        if let Some(query) = &self.query {
            judge.sift(query, &fitting)?;
        }
        let grouped = grouped(&heads);
        let mut gone = HashSet::new();
        for talk in talks {
            let Some(heads) = grouped.get(talk.as_str()) else {
                gone.insert(talk.clone());
                continue;
            };
            let is_fit = |head: &&&Head| fitting.iter().any(|one| one.id == head.id);
            let fits: Vec<&Head> = heads.iter().rev().filter(is_fit).copied().collect();
            let found = self.query.as_ref().and_then(|query| {
                let mut fits = fits.iter();
                fits.find(|head| judge.is_indexed(query, head) == Some(true))
            });
            let is_turn = match hits {
                Some(hits) => found.is_some_and(|head| hits.contains(head.id.as_str())),
                None => found.is_none() && self.rows.iter().all(|row| row.id != *talk),
            };
            if is_turn {
                self.rows.extend(row(judge, heads, &fits, &self.marks));
            }
        }
        Ok(gone)
    }

    fn take(&mut self, step: Step) -> Result<()> {
        let hits = match step {
            Step::Talks(talks) => return self.gather(&talks, None).map(drop),
            Step::Hits(hits) => hits,
        };
        self.judge
            .met(self.query.as_deref().unwrap_or_default(), &hits);
        let mut talks: Vec<String> = Vec::new();
        for hit in &hits {
            if !talks.contains(&hit.talk) {
                talks.push(hit.talk.clone());
            }
        }
        let ids = hits.iter().map(|hit| hit.message.as_str()).collect();
        let gone = self.gather(&talks, Some(&ids))?;
        let gone = hits.iter().filter(|hit| gone.contains(&hit.talk));
        index::forget(&gone.map(|hit| hit.message.clone()).collect::<Vec<_>>())
    }
}

fn row(judge: &Judge<'_>, heads: &[&Head], fits: &[&Head], marks: &[String]) -> Option<Row> {
    let (told, preview) = judge.telling(fits, marks)?;
    let others = fits.iter().filter(|head| head.id != told.id);
    let found = std::iter::once(&told).chain(others).take(MOST_HITS);
    let away = heads.iter().all(|head| judge.sight.is_away(head));
    let place = match away {
        false => Place::All,
        true if heads.iter().any(|head| judge.in_kind(head, Kind::Trash)) => Place::Trash,
        true => Place::Spam,
    };
    let row = judge.sight.row(heads, &place)?;
    Some(Row {
        hits: found.map(|head| head.id.clone()).collect(),
        at: fits.first()?.at,
        preview,
        ..row
    })
}

fn required(terms: &[&Term]) -> Option<String> {
    let mut query = String::new();
    for term in terms {
        let Term::Words(words) = term else { continue };
        let Some(words) = asked(words) else { continue };
        if query.chars().count() + words.chars().count() < LONGEST_QUERY {
            query = format!("{query} {words}");
        }
    }
    let query = query.trim();
    (!query.is_empty()).then(|| query.to_owned())
}

fn shelves(judge: &Judge<'_>, terms: &[&Term]) -> Result<Vec<Narrow>> {
    let narrow = narrowed(terms, judge);
    let mut found = vec![narrow.clone()];
    if terms.contains(&&Term::In("anywhere".to_owned())) {
        for kind in [Kind::Spam, Kind::Trash] {
            found.push(Narrow {
                folder: Some(judge.sight.folders.of(kind)?.to_owned()),
                ..narrow.clone()
            });
        }
    }
    Ok(found)
}

fn walk(sight: &Sight<'_>, text: &str, after: Option<&str>, is_for_all: bool) -> Result<Listing> {
    let text: String = text.chars().take(LONGEST).collect();
    let expr = parse(&text);
    let mut judge = Judge::new(sight, &sight.me.id);
    judge.learn_labels(&expr)?;
    let terms = leading(&expr);
    let query = required(&terms);
    let shelves = shelves(&judge, &terms)?;
    let prefs = prefs::load(&sight.me.id)?;
    let texts = query.clone().map(|query| (index::subject(prefs.id), query));
    let is_exact = is_exact(&expr, false);
    let enough = if is_for_all { ENOUGH_FOR_ALL } else { ENOUGH };
    let mut walk = Walk::new(texts, shelves).go_on(after)?;
    let mut search = Search {
        judge,
        query,
        marks: marked(&expr).text,
        anywhere: names_place(&expr),
        is_exact,
        is_unsure: is_for_all && is_exact && !prefs.indexed_all,
        rows: Vec::new(),
        expr,
    };
    for _ in 0..STEPS_AT_ONCE {
        let Some(step) = walk.step()? else { break };
        search.take(step)?;
        if search.rows.len() >= enough {
            break;
        }
    }
    search.rows.sort_by_key(|row| std::cmp::Reverse(row.at));
    Ok(Listing {
        rows: search.rows,
        next: walk.next(),
        unsure: search.is_unsure,
    })
}

pub fn run(sight: &Sight<'_>, text: &str, after: Option<&str>) -> Result<Listing> {
    walk(sight, text, after, false)
}

pub fn for_all(sight: &Sight<'_>, text: &str, after: Option<&str>) -> Result<Listing> {
    let found = walk(sight, text, after, true)?;
    if found.unsure {
        return Err(refuse(
            "The search cannot say yet whether some mails have the excluded words, so they were left as they are.",
            "Die Suche kann bei einigen E-Mails noch nicht sagen, ob die ausgeschlossenen Wörter darin stehen. Darum bleiben sie, wie sie sind.",
        ));
    }
    Ok(found)
}
