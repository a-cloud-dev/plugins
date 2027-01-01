use std::collections::{BTreeSet, HashMap, HashSet};
use std::slice;

use acloud::db::statement;
use acloud::http::Page;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use crate::addressees;
use crate::category::Sorter;
use crate::connected;
use crate::mailbox::{self, Folders, Head, Kind, Marks};
use crate::people::Me;
use crate::store;
use crate::tables::Lesson;

const MOST_LESSONS: u32 = 500;
const KEPT_LESSONS: i64 = 2000;
const TAUGHT_AT_ONCE: usize = 100;
const SHORTEST: usize = 4;
const LONGEST: usize = 40;
const MOST_WORDS: usize = 20;
const OFTEN: usize = 2;
const CLEARLY: usize = 3;
const LOOKED_BACK: i64 = 300;
const ENOUGH: usize = 3;
const REPORTERS: i64 = 2;
const ASKED_AT_ONCE: i64 = 50;
const GUESSED: &str = "$guessed";
const PRESSED: &str = "$pressed";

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

pub fn learn(person: &str, heads: &[&Head], spam: bool) -> Result<Vec<Learned>> {
    let mut met = HashSet::new();
    let newest = heads
        .iter()
        .rev()
        .filter(|head| met.insert((head.address.to_lowercase(), head.talk.clone())));
    let mut heads: Vec<&Head> = newest.take(MOST_LESSONS as usize).copied().collect();
    heads.reverse();
    if heads.is_empty() {
        return Ok(Vec::new());
    }
    let lesson = |head: &&Head| {
        let words: Vec<String> = words(&head.subject).into_iter().collect();
        json!({
            "message": head.id, "talk": head.talk,
            "address": head.address.to_lowercase(), "words": words.join(" "),
        })
    };
    let messages: Vec<&str> = heads.iter().map(|head| head.id.as_str()).collect();
    let before = statement(
        "DELETE FROM lesson WHERE person = $1
            AND message IN (SELECT jsonb_array_elements_text($2)) RETURNING message, spam",
    )
    .bind(person.to_owned())
    .bind(Json(json!(messages)))
    .rows::<(String, bool)>()?;
    let before: HashMap<String, bool> = before.into_iter().collect();
    for some in heads.chunks(TAUGHT_AT_ONCE) {
        let lessons: Vec<Value> = some.iter().map(lesson).collect();
        statement(
            "INSERT INTO lesson (person, message, talk, address, words, spam)
             SELECT $1, one ->> 'message', one ->> 'talk', one ->> 'address', one ->> 'words', $3
             FROM jsonb_array_elements($2) one",
        )
        .bind(person.to_owned())
        .bind(Json(json!(lessons)))
        .bind(spam)
        .execute()?;
    }
    statement(
        "DELETE FROM lesson WHERE person = $1 AND id NOT IN \
         (SELECT id FROM lesson WHERE person = $1 ORDER BY id DESC LIMIT $2)",
    )
    .bind(person.to_owned())
    .bind(KEPT_LESSONS)
    .execute()?;
    let learned = heads.iter().map(|head| Learned {
        message: head.id.clone(),
        before: before.get(&head.id).copied(),
    });
    Ok(learned.collect())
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
    let counted = statement(
        "SELECT count(DISTINCT coalesce(c.person, i.person, l.person)) FILTER (WHERE l.spam), \
           count(*) FILTER (WHERE NOT l.spam) \
         FROM lesson l LEFT JOIN connected c ON l.person = $2 || c.id \
         LEFT JOIN inherited i ON i.owner = l.person WHERE l.address = $1",
    )
    .bind(address.to_owned())
    .bind(connected::MARK.to_owned())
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
    let mut found = HashMap::new();
    for subject in mailbox::lately_read(folders.of(Kind::Inbox)?, LOOKED_BACK)? {
        for word in words(&subject) {
            *found.entry(word).or_default() += 1;
        }
    }
    Ok(found)
}

pub fn is_guessed(head: &Head) -> bool {
    head.labels.iter().any(|label| label == GUESSED)
}

pub fn is_pressed(head: &Head) -> bool {
    head.labels.iter().any(|label| label == PRESSED)
}

pub fn guess(by_hand: bool) -> Vec<String> {
    let words = [GUESSED, PRESSED].into_iter().map(str::to_owned);
    words.take(1 + usize::from(by_hand)).collect()
}

pub fn settle<'h>(heads: impl IntoIterator<Item = &'h Head>) -> Result<()> {
    let guessed = heads.into_iter().filter(|head| is_guessed(head));
    let guessed: Vec<String> = guessed.map(|head| head.id.clone()).collect();
    let marks = Marks {
        remove: guess(true),
        ..Marks::default()
    };
    mailbox::mark(&guessed, &marks)
}

pub fn wrongly_guessed(me: &Me, folders: &Folders) -> Result<Vec<Head>> {
    let held = mailbox::marked(folders.of(Kind::Spam)?, GUESSED, ASKED_AT_ONCE)?;
    if held.is_empty() {
        return Ok(held);
    }
    let senders: BTreeSet<String> = held
        .iter()
        .map(|head| head.address.to_lowercase())
        .collect();
    let senders: Vec<String> = senders.into_iter().collect();
    let Some(known) = addressees::in_books(&senders)? else {
        return Ok(Vec::new());
    };
    let ids: Vec<String> = held.iter().map(|head| head.id.clone()).collect();
    let unsure = mailbox::unsure(&ids)?;
    let (good, bad): (Vec<Head>, Vec<Head>) = held.into_iter().partition(|head| {
        known.contains(&head.address.to_lowercase())
            && !me.is(&head.address)
            && !unsure.contains(&head.id)
    });
    settle(&bad)?;
    Ok(good)
}

impl Nose {
    pub fn load(person: &str) -> Result<Self> {
        let rows = Lesson::query()
            .filter(Lesson::PERSON.eq(person.to_owned()))
            .order_by_desc(Lesson::ID)
            .page(Page {
                offset: 0,
                limit: MOST_LESSONS,
            })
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
                    continue;
                }
                let is_new_sender = heard.insert((row.address.clone(), word.clone()));
                let is_new_talk =
                    row.talk.is_empty() || heard.insert((row.talk.clone(), word.clone()));
                if is_new_sender && is_new_talk {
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
        let is_bad = is_reported || self.smells(&head.subject, &everyday(folders)?);
        if is_bad {
            let marks = Marks {
                add: guess(false),
                ..Marks::default()
            };
            mailbox::mark(slice::from_ref(&head.id), &marks)?;
        }
        Ok(is_bad)
    }
}
