use std::collections::{BTreeSet, HashMap};

use acloud::prelude::*;

use crate::category::Sorter;
use crate::mailbox::{self, Folders, Head, Kind, Narrow};
use crate::store;
use crate::tables::{Lesson, NewLesson};

const MOST_LESSONS: i64 = 500;
const SHORTEST: usize = 4;
const LONGEST: usize = 40;
const MOST_WORDS: usize = 20;
const OFTEN: usize = 2;
const CLEARLY: usize = 3;
const LOOKED_BACK: u32 = 100;
const ENOUGH: usize = 3;
const REPORTERS: i64 = 2;

#[data]
pub struct Learned {
    pub message: String,
    pub before: Option<bool>,
}

pub fn words(subject: &str) -> BTreeSet<String> {
    let all = subject.split(|letter: char| !letter.is_alphabetic());
    all.map(str::to_lowercase)
        .filter(|word| (SHORTEST..=LONGEST).contains(&word.chars().count()))
        .take(MOST_WORDS)
        .collect()
}

fn held(person: &str, message: &str) -> Result<Option<Lesson>> {
    Lesson::query()
        .filter(Lesson::PERSON.eq(person.to_owned()))
        .filter(Lesson::MESSAGE.eq(message.to_owned()))
        .first()
}

pub fn learn(person: &str, head: &Head, spam: bool) -> Result<Learned> {
    let row = held(person, &head.id)?;
    let before = row.as_ref().map(|row| row.spam);
    if let Some(row) = row {
        Lesson::delete(row.id)?;
    }
    let words: Vec<String> = words(&head.subject).into_iter().collect();
    Lesson::insert(NewLesson {
        person: person.to_owned(),
        message: head.id.clone(),
        address: head.address.to_lowercase(),
        words: words.join(" "),
        spam,
    })?;
    acloud::db::statement(
        "DELETE FROM lesson WHERE person = $1 AND id NOT IN \
         (SELECT id FROM lesson WHERE person = $1 ORDER BY id DESC LIMIT $2)",
    )
    .bind(person.to_owned())
    .bind(MOST_LESSONS)
    .execute()?;
    Ok(Learned {
        message: head.id.clone(),
        before,
    })
}

pub fn unlearn(person: &str, learned: &Learned) -> Result<()> {
    let Some(row) = held(person, &learned.message)? else {
        return Ok(());
    };
    match learned.before {
        Some(spam) => Lesson { spam, ..row }.update().map(|_| ()),
        None => Lesson::delete(row.id),
    }
}

fn is_reported(address: &str) -> Result<bool> {
    let counted = acloud::db::statement(
        "SELECT count(DISTINCT person) FILTER (WHERE spam), count(*) FILTER (WHERE NOT spam) \
         FROM lesson WHERE address = $1",
    )
    .bind(address.to_owned())
    .one::<(i64, i64)>()?;
    let (reporters, doubts) = counted.unwrap_or_default();
    if reporters < REPORTERS || doubts > 0 {
        return Ok(false);
    }
    let domain = address.rsplit('@').next().unwrap_or_default();
    Ok(!store::domains()?.iter().any(|own| own == domain))
}

pub struct Nose {
    senders: HashMap<String, bool>,
    spam: HashMap<String, usize>,
    good: BTreeSet<String>,
}

fn everyday(folders: &Folders) -> Result<HashMap<String, usize>> {
    let folder = folders.of(Kind::Inbox)?;
    let inbox = Narrow {
        folder: Some(folder.to_owned()),
        ..Narrow::default()
    };
    let talks = mailbox::talks(&inbox, None, LOOKED_BACK)?.talks;
    let mut found = HashMap::new();
    let mut heads = mailbox::heads(&talks)?;
    heads.retain(|head| head.read && head.is_in(folder));
    for head in &heads {
        for word in words(&head.subject) {
            *found.entry(word).or_default() += 1;
        }
    }
    Ok(found)
}

impl Nose {
    pub fn load(person: &str) -> Result<Self> {
        let rows = Lesson::query()
            .filter(Lesson::PERSON.eq(person.to_owned()))
            .order_by_desc(Lesson::ID)
            .all()?;
        let mut nose = Self {
            senders: HashMap::new(),
            spam: HashMap::new(),
            good: BTreeSet::new(),
        };
        let mut heard = BTreeSet::new();
        for row in rows {
            for word in row.words.split_whitespace().map(str::to_owned) {
                if !row.spam {
                    nose.good.insert(word);
                } else if heard.insert((row.address.clone(), word.clone())) {
                    *nose.spam.entry(word).or_default() += 1;
                }
            }
            nose.senders.entry(row.address).or_insert(row.spam);
        }
        Ok(nose)
    }

    fn smells(&self, subject: &str, wanted: &HashMap<String, usize>) -> bool {
        let words = words(subject);
        let is_bad = |word: &&String| {
            let least = OFTEN.max(wanted.get(*word).map_or(0, |times| times * CLEARLY));
            !self.good.contains(*word) && self.spam.get(*word).is_some_and(|times| *times >= least)
        };
        let bad = words.iter().filter(is_bad).count();
        bad >= ENOUGH && bad * 3 >= words.len() * 2
    }

    pub fn finds(&self, head: &Head, sorter: &Sorter<'_>, folders: &Folders) -> Result<bool> {
        let address = head.address.to_lowercase();
        if let Some(spam) = self.senders.get(&address) {
            return Ok(*spam);
        }
        let is_reported = is_reported(&address)?;
        let is_suspect = is_reported || self.smells(&head.subject, &HashMap::new());
        if !is_suspect || sorter.knows(&address)? {
            return Ok(false);
        }
        Ok(is_reported || self.smells(&head.subject, &everyday(folders)?))
    }
}
