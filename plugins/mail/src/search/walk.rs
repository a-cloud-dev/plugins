use std::collections::VecDeque;

use acloud::prelude::*;

use crate::index::{self, Hit};
use crate::mailbox::{self, Narrow};

const HITS_A_STEP: u32 = 50;
const TALKS_AT_ONCE: u32 = 400;
const TALKS_A_STEP: usize = 50;
const OVER: &str = "-";

struct Texts {
    about: Subject,
    query: String,
    after: Option<String>,
    at: i64,
    is_over: bool,
}

struct Shelf {
    narrow: Narrow,
    after: Option<String>,
    is_over: bool,
    waiting: VecDeque<(String, String)>,
    is_last: bool,
}

pub enum Step {
    Hits(Vec<Hit>),
    Talks(Vec<String>),
}

pub struct Walk {
    texts: Option<Texts>,
    shelves: Vec<Shelf>,
}

impl Texts {
    fn step(&mut self) -> Result<Step> {
        let (hits, next) =
            index::newest(&self.about, &self.query, self.after.as_deref(), HITS_A_STEP)?;
        self.at = hits.last().map_or(self.at, |hit| hit.at);
        self.is_over = next.is_none();
        self.after = next;
        Ok(Step::Hits(hits))
    }

    fn told(&self) -> String {
        match &self.after {
            _ if self.is_over => OVER.to_owned(),
            Some(next) => format!("{}:{next}", self.at),
            None => String::new(),
        }
    }

    fn go_on(&mut self, place: &str) -> Option<()> {
        self.is_over = place == OVER;
        if !self.is_over && !place.is_empty() {
            let (at, next) = place.split_once(':')?;
            self.at = at.parse().ok()?;
            self.after = Some(next.to_owned());
        }
        Some(())
    }
}

impl Shelf {
    fn at(&self) -> i64 {
        let place = self
            .after
            .as_deref()
            .and_then(|place| place.split_once('.'));
        place
            .and_then(|(at, _)| at.parse().ok())
            .unwrap_or(i64::MAX)
    }

    fn step(&mut self) -> Result<Step> {
        if self.waiting.is_empty() {
            let page = mailbox::talks(&self.narrow, self.after.as_deref(), TALKS_AT_ONCE)?;
            self.is_last = page.next.is_none();
            self.waiting = page.talks.into_iter().zip(page.places).collect();
        }
        let many = self.waiting.len().min(TALKS_A_STEP);
        let (talks, places): (Vec<String>, Vec<String>) = self.waiting.drain(..many).unzip();
        self.after = places.last().cloned().or(self.after.take());
        self.is_over = self.is_last && self.waiting.is_empty();
        Ok(Step::Talks(talks))
    }

    fn told(&self) -> String {
        match self.is_over {
            true => OVER.to_owned(),
            false => self.after.clone().unwrap_or_default(),
        }
    }
}

impl Walk {
    pub fn new(texts: Option<(Subject, String)>, shelves: Vec<Narrow>) -> Self {
        Self {
            texts: texts.map(|(about, query)| Texts {
                about,
                query,
                after: None,
                at: i64::MAX,
                is_over: false,
            }),
            shelves: shelves
                .into_iter()
                .map(|narrow| Shelf {
                    narrow,
                    after: None,
                    is_over: false,
                    waiting: VecDeque::new(),
                    is_last: false,
                })
                .collect(),
        }
    }

    pub fn go_on(mut self, after: Option<&str>) -> Result<Self> {
        let Some(after) = after else {
            return Ok(self);
        };
        let mut places = after.splitn(self.shelves.len() + 1, ',');
        for shelf in &mut self.shelves {
            let place = places.next().ok_or_else(Error::not_found)?;
            shelf.is_over = place == OVER;
            shelf.after = (!shelf.is_over && !place.is_empty()).then(|| place.to_owned());
        }
        if let Some(texts) = &mut self.texts {
            let read = places.next().and_then(|place| texts.go_on(place));
            read.ok_or_else(Error::not_found)?;
        }
        Ok(self)
    }

    pub fn step(&mut self) -> Result<Option<Step>> {
        let shelves = self.shelves.iter_mut().filter(|shelf| !shelf.is_over);
        let shelf = shelves.max_by_key(|shelf| shelf.at());
        let texts = self.texts.as_mut().filter(|texts| !texts.is_over);
        match (texts, shelf) {
            (Some(texts), Some(shelf)) if texts.at < shelf.at() => shelf.step(),
            (Some(texts), _) => texts.step(),
            (None, Some(shelf)) => shelf.step(),
            (None, None) => return Ok(None),
        }
        .map(Some)
    }

    pub fn next(&self) -> Option<String> {
        let mut places: Vec<String> = self.shelves.iter().map(Shelf::told).collect();
        places.extend(self.texts.as_ref().map(Texts::told));
        let is_over = places.iter().all(|place| place == OVER);
        (!is_over).then(|| places.join(","))
    }
}
