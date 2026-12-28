use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use acloud::prelude::*;

use super::parse::{Expr, Term};
use crate::doc;
use crate::index::{self, Hit};
use crate::labels::{self, LabelRow};
use crate::listing::Sight;
use crate::mailbox::{self, Head, Kind};

const MOST_LETTERS: usize = 40;

#[derive(PartialEq)]
enum Told {
    Start,
    Piece,
    Quoted,
}

pub struct Judge<'a> {
    pub sight: &'a Sight<'a>,
    pub is_cut: Cell<bool>,
    pub misses_files: Cell<bool>,
    person: String,
    labels: Option<Vec<LabelRow>>,
    now: i64,
    bodies: RefCell<HashMap<String, HashSet<String>>>,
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

fn asks_for_all(expr: &Expr) -> bool {
    match expr {
        Expr::All(parts) => parts.iter().all(asks_for_all),
        Expr::Is(_) => true,
        Expr::Any(_) | Expr::Not(_) => false,
    }
}

impl<'a> Judge<'a> {
    pub fn new(sight: &'a Sight<'a>, person: &str) -> Self {
        Self {
            sight,
            is_cut: Cell::new(false),
            misses_files: Cell::new(false),
            person: person.to_owned(),
            labels: None,
            now: Timestamp::now().unix_seconds(),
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

    pub fn learn_words(&self, expr: &Expr) -> Result<Vec<Hit>> {
        let mut wanted: Vec<&str> = Vec::new();
        each(expr, &mut |term| {
            if let Term::Words(words) = term {
                wanted.push(words);
            }
        });
        if wanted.len() > 1 && asks_for_all(expr) {
            let found = index::find(&self.person, &wanted.join(" "))?;
            for words in wanted {
                self.remember(words, &found);
            }
            return Ok(found);
        }
        let mut found = Vec::new();
        for words in wanted {
            let hits = index::find(&self.person, words)?;
            self.remember(words, &hits);
            found.extend(hits);
        }
        Ok(found)
    }

    fn remember(&self, words: &str, hits: &[Hit]) {
        if hits.len() >= index::HITS as usize {
            self.is_cut.set(true);
        }
        let ids = hits.iter().map(|hit| hit.message.clone()).collect();
        self.bodies.borrow_mut().insert(words.to_owned(), ids);
        let pieces = hits.iter().filter(|hit| !hit.piece.trim().is_empty());
        let pieces = pieces.map(|hit| (hit.message.clone(), hit.piece.clone()));
        self.pieces.borrow_mut().extend(pieces);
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

    pub fn learn_names(&self, expr: &Expr, heads: &[Head]) -> Result<()> {
        let mut asks = false;
        each(expr, &mut |term| asks |= matches!(term, Term::Filename(_)));
        if !asks {
            return Ok(());
        }
        let room = MOST_LETTERS.saturating_sub(self.files.borrow().len());
        let with_files = heads.iter().filter(|head| head.files);
        let mut ids: Vec<String> = with_files.map(|head| head.id.clone()).collect();
        if ids.len() > room {
            self.misses_files.set(true);
            ids.truncate(room);
        }
        for letter in mailbox::letters(&ids)? {
            let names = letter.parts.into_iter().map(|part| part.name).collect();
            self.files.borrow_mut().insert(letter.head.id, names);
        }
        Ok(())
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
            let mut bodies = self.bodies.borrow_mut();
            for words in wanted.iter().filter(|words| has(&letter.text, words)) {
                let known = bodies.entry((*words).to_owned()).or_default();
                known.insert(letter.head.id.clone());
            }
            let names = letter.parts.into_iter().map(|part| part.name).collect();
            self.files.borrow_mut().insert(letter.head.id, names);
        }
        Ok(())
    }

    pub fn fits(&self, expr: &Expr, head: &Head) -> bool {
        match expr {
            Expr::All(parts) => parts.iter().all(|part| self.fits(part, head)),
            Expr::Any(parts) => parts.iter().any(|part| self.fits(part, head)),
            Expr::Not(part) => !self.fits(part, head),
            Expr::Is(term) => self.holds(term, head),
        }
    }

    fn says(&self, words: &str, head: &Head) -> bool {
        let shown = [
            &head.subject,
            &head.sender,
            &head.address,
            &head.recipients,
            &head.copies,
            &head.preview,
        ];
        let bodies = self.bodies.borrow();
        shown.iter().any(|text| has(text, words))
            || bodies.get(words).is_some_and(|ids| ids.contains(&head.id))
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
            Term::Words(words) => self.says(words, head),
            Term::From(who) if who == "me" || who == "mich" => self.sight.me.is(&head.address),
            Term::From(who) => has(&head.sender, who) || has(&head.address, who),
            Term::To(who) if who == "me" || who == "mich" => {
                let all = crate::people::read(&head.recipients);
                all.iter().any(|one| self.sight.me.is(&one.address))
            }
            Term::To(who) => has(&head.recipients, who),
            Term::Cc(who) => has(&head.copies, who),
            Term::Subject(words) => has(&head.subject, words),
            Term::Filename(name) => {
                let files = self.files.borrow();
                let names = files.get(&head.id);
                names.is_some_and(|names| names.iter().any(|one| has(one, name)))
            }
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
