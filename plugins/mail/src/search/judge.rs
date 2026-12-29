use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use acloud::prelude::*;

use super::parse::{Expr, Term};
use super::trust::is_told_apart;
use crate::doc;
use crate::index::{self, Hit};
use crate::labels::{self, LabelRow};
use crate::listing::Sight;
use crate::mailbox::{self, Head, Kind};
use crate::store::MOST_NAMED;

const MOST_LETTERS: usize = 40;
pub const LONGEST_QUERY: usize = 198;

#[derive(PartialEq)]
enum Told {
    Start,
    Piece,
    Quoted,
}

pub struct Judge<'a> {
    pub sight: &'a Sight<'a>,
    person: String,
    labels: Option<Vec<LabelRow>>,
    now: i64,
    waiting: RefCell<HashSet<String>>,
    bodies: RefCell<HashMap<String, HashMap<String, bool>>>,
    files: RefCell<HashMap<String, Vec<String>>>,
    pieces: RefCell<HashMap<String, String>>,
}

fn has(text: &str, wanted: &str) -> bool {
    text.to_lowercase().contains(wanted)
}

fn each<'e>(expr: &'e Expr, work: &mut impl FnMut(&'e Term)) {
    match expr {
        Expr::All(parts) | Expr::Any(parts) => parts.iter().for_each(|part| each(part, work)),
        Expr::Not(part) => each(part, work),
        Expr::Is(term) => work(term),
    }
}

fn all(answers: impl Iterator<Item = Option<bool>>) -> Option<bool> {
    let mut found = Some(true);
    for answer in answers {
        match answer {
            Some(true) => {}
            Some(false) => return answer,
            None => found = None,
        }
    }
    found
}

pub fn asked(words: &str) -> Option<String> {
    let words = words.replace('"', " ");
    let words = words.trim().trim_start_matches('-').trim();
    let is_fit = words.contains(char::is_alphanumeric) && words.chars().count() < LONGEST_QUERY;
    is_fit.then(|| match words.contains(char::is_whitespace) {
        true => format!("\"{words}\""),
        false => words.to_owned(),
    })
}

impl<'a> Judge<'a> {
    pub fn new(sight: &'a Sight<'a>, person: &str) -> Self {
        Self {
            sight,
            person: person.to_owned(),
            labels: None,
            now: Timestamp::now().unix_seconds(),
            waiting: RefCell::default(),
            bodies: RefCell::default(),
            files: RefCell::default(),
            pieces: RefCell::default(),
        }
    }

    pub fn learn_labels(&mut self, expr: &Expr) -> Result<()> {
        let mut is_asked = false;
        each(expr, &mut |term| {
            is_asked |= matches!(term, Term::Label(_) | Term::Labelled);
        });
        if is_asked && self.labels.is_none() {
            self.labels = Some(labels::all(&self.person)?);
        }
        Ok(())
    }

    pub fn keyword(&self, name: &str) -> Option<String> {
        let wanted = name.replace('-', " ");
        let mut all = self.labels.iter().flatten();
        let found = all.find(|label| {
            label.keyword == name || label.name.to_lowercase().replace('-', " ") == wanted
        });
        found.map(|label| label.keyword.clone())
    }

    fn kind(name: &str) -> Option<Kind> {
        Some(match name {
            "inbox" | "posteingang" => Kind::Inbox,
            "sent" | "gesendet" => Kind::Sent,
            "draft" | "drafts" | "entwürfe" => Kind::Drafts,
            "spam" | "junk" => Kind::Spam,
            "trash" | "papierkorb" => Kind::Trash,
            "archive" | "archiv" => Kind::Archive,
            _ => return None,
        })
    }

    pub fn folder(&self, name: &str) -> Option<String> {
        if let Some(kind) = Self::kind(name) {
            return self.sight.folders.of(kind).ok().map(str::to_owned);
        }
        let mut all = self.sight.folders.0.iter();
        let found = all.find(|folder| folder.name.to_lowercase() == name);
        found.map(|folder| folder.id.clone())
    }

    pub fn in_kind(&self, head: &Head, kind: Kind) -> bool {
        let folder = self.sight.folders.of(kind);
        folder.is_ok_and(|folder| head.is_in(folder))
    }

    pub fn met(&self, query: &str, hits: &[Hit]) {
        let ids = hits.iter().map(|hit| (hit.message.clone(), true));
        self.remember(query, ids);
        let pieces = hits.iter().filter(|hit| !hit.piece.trim().is_empty());
        let pieces = pieces.map(|hit| (hit.message.clone(), hit.piece.clone()));
        self.pieces.borrow_mut().extend(pieces);
    }

    fn remember(&self, query: &str, answers: impl IntoIterator<Item = (String, bool)>) {
        let mut bodies = self.bodies.borrow_mut();
        bodies.entry(query.to_owned()).or_default().extend(answers);
    }

    pub fn is_indexed(&self, query: &str, head: &Head) -> Option<bool> {
        self.bodies.borrow().get(query)?.get(&head.id).copied()
    }

    pub fn sift(&self, query: &str, heads: &[&Head]) -> Result<()> {
        let open = heads.iter().filter(|head| !head.draft);
        let open = open.filter(|head| self.is_indexed(query, head).is_none());
        let ids: Vec<String> = open.map(|head| head.id.clone()).collect();
        self.remember(query, index::sift(query, &ids)?);
        Ok(())
    }

    fn doubt(&self, query: &str, heads: &[&Head]) -> Result<()> {
        let mut without = heads.to_vec();
        without.retain(|head| self.is_indexed(query, head) == Some(false));
        let mut doubted = Vec::new();
        if is_told_apart(query) {
            let is_long = |head: &&&Head| head.size > index::LONGEST as u64;
            let long: Vec<&Head> = without.iter().filter(is_long).copied().collect();
            let filed: Vec<&Head> = without.iter().filter(|head| head.files).copied().collect();
            for (word, some) in [(index::GOES_ON, long), (index::FILE_WAITS, filed)] {
                self.sift(word, &some)?;
                let open = some.into_iter();
                doubted.extend(open.filter(|head| self.is_indexed(word, head) != Some(false)));
            }
        } else {
            doubted = without;
        }
        let mut waiting = self.waiting.borrow_mut();
        let mut bodies = self.bodies.borrow_mut();
        for head in doubted {
            let waits = bodies.get(index::FILE_WAITS);
            if waits.and_then(|known| known.get(&head.id)) == Some(&true) {
                waiting.insert(head.id.clone());
            }
            if let Some(known) = bodies.get_mut(query) {
                known.remove(&head.id);
            }
        }
        Ok(())
    }

    pub fn learn(&self, expr: &Expr, heads: &[&Head], is_exact: bool) -> Result<()> {
        let mut wanted: Vec<(&str, String)> = Vec::new();
        each(expr, &mut |term| {
            if let Term::Words(words) = term {
                wanted.extend(asked(words).map(|query| (words.as_str(), query)));
            }
        });
        for (words, query) in wanted {
            let open = heads.iter().filter(|head| self.fits(expr, head).is_none());
            let open = open.filter(|head| self.says(words, head).is_none());
            self.sift(&query, &open.copied().collect::<Vec<_>>())?;
            if is_exact {
                self.doubt(&query, heads)?;
            }
        }
        if !is_exact {
            return Ok(());
        }
        let room = MOST_LETTERS.saturating_sub(self.files.borrow().len());
        let open = heads.iter().filter(|head| self.fits(expr, head).is_none());
        let open: Vec<&Head> = open.copied().take(room).collect();
        self.learn_letters(expr, &open)
    }

    pub fn telling<'h>(&self, fits: &[&'h Head], words: &[String]) -> Option<(&'h Head, String)> {
        let pieces = self.pieces.borrow();
        let mut best: Option<((usize, bool), &Head, String)> = None;
        for head in fits {
            let piece = pieces.get(&head.id).map(|piece| format!("… {piece}"));
            let texts = [
                (Told::Start, Some(doc::lead(&head.preview).to_owned())),
                (Told::Piece, piece),
                (Told::Quoted, Some(head.preview.clone())),
            ];
            for (told, text) in texts {
                let Some(text) = text else { continue };
                let shown = [
                    &head.subject,
                    &head.sender,
                    &head.address,
                    &head.recipients,
                    &head.copies,
                    &text,
                ];
                let seen = words.iter().filter(|word| {
                    let word = word.to_lowercase();
                    shown.iter().any(|text| has(text, &word))
                });
                let seen = seen.count();
                let wanted = match seen == words.len() {
                    true => Told::Start,
                    false => Told::Piece,
                };
                let rank = (seen, told == wanted);
                if best.as_ref().is_none_or(|(most, _, _)| rank > *most) {
                    best = Some((rank, head, text));
                }
            }
        }
        best.map(|(_, head, text)| (head, text))
    }

    pub fn learn_letters(&self, expr: &Expr, heads: &[&Head]) -> Result<()> {
        let mut wanted: Vec<&str> = Vec::new();
        let mut names = false;
        each(expr, &mut |term| match term {
            Term::Words(words) => wanted.push(words),
            Term::Filename(_) => names = true,
            _ => {}
        });
        if wanted.is_empty() && !names {
            return Ok(());
        }
        let ids: Vec<String> = heads.iter().map(|head| head.id.clone()).collect();
        for letter in mailbox::letters(&ids)? {
            for query in &wanted {
                let is_said = has(&letter.text, query);
                if is_said || !self.waiting.borrow().contains(&letter.head.id) {
                    self.remember(query, [(letter.head.id.clone(), is_said)]);
                }
            }
            let names = letter.parts.into_iter().map(|part| part.name).collect();
            self.files.borrow_mut().insert(letter.head.id, names);
        }
        Ok(())
    }

    pub fn fits(&self, expr: &Expr, head: &Head) -> Option<bool> {
        match expr {
            Expr::All(parts) => all(parts.iter().map(|part| self.fits(part, head))),
            Expr::Any(parts) => {
                let none = all(parts
                    .iter()
                    .map(|part| self.fits(part, head).map(|fits| !fits)));
                none.map(|none| !none)
            }
            Expr::Not(part) => self.fits(part, head).map(|fits| !fits),
            Expr::Is(Term::Words(words)) => self.says(words, head),
            Expr::Is(Term::Filename(name)) => self.encloses(name, head),
            Expr::Is(term) => Some(self.holds(term, head)),
        }
    }

    fn says(&self, words: &str, head: &Head) -> Option<bool> {
        let shown = [
            &head.subject,
            &head.sender,
            &head.address,
            &head.recipients,
            &head.copies,
            &head.preview,
        ];
        if shown.iter().any(|text| has(text, words)) {
            return Some(true);
        }
        self.is_indexed(words, head)
            .or_else(|| self.is_indexed(&asked(words)?, head))
    }

    fn encloses(&self, name: &str, head: &Head) -> Option<bool> {
        let is_known = !head.files || (1..MOST_NAMED).contains(&head.enclosed.len());
        if head.enclosed.iter().any(|file| has(&file.name, name)) {
            return Some(true);
        }
        let files = self.files.borrow();
        let read = files.get(&head.id);
        read.map(|names| names.iter().any(|one| has(one, name)))
            .or(is_known.then_some(false))
    }

    fn is_within(&self, name: &str, head: &Head) -> bool {
        match name {
            "anywhere" | "überall" => true,
            "snoozed" => self.sight.snoozed.contains_key(&head.talk),
            "starred" => head.starred,
            _ => {
                let folder = self.folder(name);
                folder.is_some_and(|folder| head.is_in(&folder)) || self.is_labelled(name, head)
            }
        }
    }

    fn is_labelled(&self, name: &str, head: &Head) -> bool {
        let keyword = self.keyword(name);
        keyword.is_some_and(|keyword| head.labels.contains(&keyword))
    }

    fn holds(&self, term: &Term, head: &Head) -> bool {
        let at = head.at.unix_seconds();
        match term {
            Term::Words(_) | Term::Filename(_) => false,
            Term::From(who) if who == "me" || who == "mich" => self.sight.me.is(&head.address),
            Term::From(who) => has(&head.sender, who) || has(&head.address, who),
            Term::To(who) if who == "me" || who == "mich" => {
                let all = crate::people::read(&head.recipients);
                all.iter().any(|one| self.sight.me.is(&one.address))
            }
            Term::To(who) => has(&head.recipients, who),
            Term::Cc(who) => has(&head.copies, who),
            Term::Subject(words) => has(&head.subject, words),
            Term::Label(name) => self.is_labelled(name, head),
            Term::In(name) => self.is_within(name, head),
            Term::Unread => !head.read,
            Term::Read => head.read,
            Term::Starred => head.starred,
            Term::Muted => self.sight.muted.contains(&head.talk),
            Term::Snoozed => self.sight.snoozed.contains_key(&head.talk),
            Term::File => head.files,
            Term::Labelled => {
                let mut all = self.labels.iter().flatten();
                all.any(|label| head.labels.contains(&label.keyword))
            }
            Term::After(day) => at >= *day,
            Term::Before(day) => at < *day,
            Term::NewerThan(span) => at >= self.now - span,
            Term::OlderThan(span) => at < self.now - span,
            Term::Larger(size) => head.size > *size,
            Term::Smaller(size) => head.size < *size,
        }
    }
}
