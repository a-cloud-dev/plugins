use std::collections::{BTreeSet, HashMap};

use acloud::prelude::*;

use crate::category::Sorter;
use crate::mailbox::Head;
use crate::tables::{Lesson, NewLesson};

const MOST_LESSONS: i64 = 500;
const SHORTEST: usize = 4;
const LONGEST: usize = 40;
const MOST_WORDS: usize = 20;
const OFTEN: usize = 3;
const ENOUGH: usize = 3;

#[data]
pub struct Learned {
    pub message: String,
    pub before: Option<bool>,
}

fn words(subject: &str) -> BTreeSet<String> {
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

pub struct Nose {
    senders: HashMap<String, bool>,
    spam: HashMap<String, usize>,
    good: BTreeSet<String>,
}

impl Nose {
    pub fn load(person: &str) -> Result<Option<Self>> {
        let rows = Lesson::query()
            .filter(Lesson::PERSON.eq(person.to_owned()))
            .order_by_desc(Lesson::ID)
            .all()?;
        if rows.is_empty() {
            return Ok(None);
        }
        let mut nose = Self {
            senders: HashMap::new(),
            spam: HashMap::new(),
            good: BTreeSet::new(),
        };
        for row in rows {
            for word in row.words.split_whitespace().map(str::to_owned) {
                if row.spam {
                    *nose.spam.entry(word).or_default() += 1;
                } else {
                    nose.good.insert(word);
                }
            }
            nose.senders.entry(row.address).or_insert(row.spam);
        }
        Ok(Some(nose))
    }

    fn smells(&self, subject: &str) -> bool {
        let words = words(subject);
        let is_bad = |word: &&String| {
            !self.good.contains(*word) && self.spam.get(*word).is_some_and(|times| *times >= OFTEN)
        };
        let bad = words.iter().filter(is_bad).count();
        bad >= ENOUGH && bad * 3 >= words.len() * 2
    }

    pub fn finds(&self, head: &Head, sorter: &Sorter<'_>) -> Result<bool> {
        let address = head.address.to_lowercase();
        if let Some(spam) = self.senders.get(&address) {
            return Ok(*spam);
        }
        Ok(self.smells(&head.subject) && !sorter.knows(&address)?)
    }
}
