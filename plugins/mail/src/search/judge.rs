use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use acloud::prelude::*;

use super::parse::{Expr, Term};
use crate::index::{self, Hit};
use crate::labels::{self, LabelRow};
use crate::listing::Sight;
use crate::mailbox::{self, Head, Kind};

const MOST_LETTERS: usize = 40;
const ENOUGH_TOGETHER: usize = 30;

pub struct Judge<'a> {
    pub sight: &'a Sight<'a>,
    person: String,
    labels: Option<Vec<LabelRow>>,
    now: i64,
    bodies: RefCell<HashMap<String, HashSet<String>>>,
    files: RefCell<HashMap<String, Vec<String>>>,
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
            person: person.to_owned(),
            labels: None,
            now: Timestamp::now().unix_seconds(),
            bodies: RefCell::default(),
            files: RefCell::default(),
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
        let mut found = Vec::new();
        if wanted.len() > 1 {
            let all = wanted.join(" ");
            found.extend(index::find(&self.person, &all)?);
        }
        let together: HashSet<String> = found.iter().map(|hit| hit.message.clone()).collect();
        let is_enough = asks_for_all(expr) && together.len() >= ENOUGH_TOGETHER;
        for words in wanted {
            let hits = match is_enough {
                true => Vec::new(),
                false => index::find(&self.person, words)?,
            };
            let ids = hits.iter().map(|hit| hit.message.clone());
            let ids = ids.chain(together.iter().cloned()).collect();
            self.bodies.borrow_mut().insert(words.to_owned(), ids);
            found.extend(hits);
        }
        Ok(found)
    }

    pub fn learn_names(&self, expr: &Expr, heads: &[Head]) -> Result<()> {
        let mut asks = false;
        each(expr, &mut |term| asks |= matches!(term, Term::Filename(_)));
        if !asks {
            return Ok(());
        }
        let room = MOST_LETTERS.saturating_sub(self.files.borrow().len());
        let ids = heads.iter().filter(|head| head.files).take(room);
        let ids: Vec<String> = ids.map(|head| head.id.clone()).collect();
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
