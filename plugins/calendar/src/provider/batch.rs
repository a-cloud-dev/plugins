use std::collections::BTreeMap;

use acloud::ErrorKind;
use acloud::prelude::*;

use super::{AT_ONCE, Key, Stored};
use crate::schedule;
use crate::store::{self, Access, Condition, Fault, Head, Outcome, Sight, Transfer};

enum Step {
    Add {
        key: Key,
        data: String,
    },
    Replace {
        key: Key,
        etag: String,
        data: String,
    },
    Remove {
        key: Key,
        etag: String,
    },
    Move {
        key: Key,
        etag: String,
        to: String,
    },
}

#[derive(Default)]
#[must_use = "nothing changes until apply"]
pub struct Batch {
    steps: Vec<Step>,
    is_quiet: bool,
}

#[derive(Default)]
struct Work {
    open: BTreeMap<String, Access>,
    is_quiet: bool,
    not_told: Vec<String>,
}

impl Batch {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn quietly(self) -> Self {
        Self {
            is_quiet: true,
            ..self
        }
    }

    fn with(mut self, step: Step) -> Self {
        self.steps.push(step);
        self
    }

    pub fn add(self, calendar: &str, uid: &str, data: String) -> Self {
        let key = Key::new(calendar, uid);
        self.with(Step::Add { key, data })
    }

    pub fn replace(self, object: &Stored, data: String) -> Self {
        self.with(Step::Replace {
            key: object.key.clone(),
            etag: object.etag.clone(),
            data,
        })
    }

    pub fn remove(self, object: &Stored) -> Self {
        self.with(Step::Remove {
            key: object.key.clone(),
            etag: object.etag.clone(),
        })
    }

    pub(super) fn move_to(self, object: &Stored, calendar: &str) -> Self {
        self.with(Step::Move {
            key: object.key.clone(),
            etag: object.etag.clone(),
            to: calendar.to_owned(),
        })
    }

    pub fn apply(self) -> Result<()> {
        self.apply_and_tell().map(drop)
    }

    pub(super) fn apply_and_tell(self) -> Result<Vec<String>> {
        if self.steps.len() > AT_ONCE {
            return Err(Error::new(ErrorKind::Limit, "at most 200 changes at once"));
        }
        let mut work = Work {
            is_quiet: self.is_quiet,
            ..Work::default()
        };
        store::whole(|| {
            self.steps.into_iter().try_for_each(|step| work.run(step))?;
            work.open
                .values()
                .try_for_each(|access| store::tell(&access.calendar))
        })?;
        Ok(work.not_told)
    }
}

impl Work {
    fn open(&mut self, calendar: &str) -> Outcome<()> {
        if !self.open.contains_key(calendar) {
            let access = store::by_id(calendar)?;
            access.require_write()?;
            self.open.insert(calendar.to_owned(), access);
        }
        Ok(())
    }

    fn access(&self, calendar: &str) -> Outcome<&Access> {
        self.open.get(calendar).ok_or(Fault::NotFound)
    }

    fn existing(&self, key: &Key) -> Outcome<Option<Head>> {
        let access = self.access(&key.calendar)?;
        let found = store::of_uids(access, std::slice::from_ref(&key.uid))?;
        match found.into_iter().next() {
            Some(head) if access.role.sight(&head.class) != Sight::Full => {
                Err(Fault::Denied("this event is not shared in full"))
            }
            other => Ok(other),
        }
    }

    fn current(&self, key: &Key, etag: &str) -> Outcome<Head> {
        self.existing(key)?
            .filter(|head| head.etag() == etag)
            .ok_or(Fault::Changed)
    }

    fn put(&mut self, key: &Key, name: &str, data: &str, condition: &Condition) -> Outcome<()> {
        if store::uid_of(data)? != key.uid {
            let reason = "the UID differs from the key";
            return Err(Fault::Invalid(reason.to_owned()));
        }
        let access = self.access(&key.calendar)?;
        if self.is_quiet {
            return store::put(&access.calendar, name, data, condition).map(drop);
        }
        let written = schedule::put(access, name, data, condition)?;
        self.not_told.extend(written.not_told);
        Ok(())
    }

    fn run(&mut self, step: Step) -> Outcome<()> {
        match step {
            Step::Add { key, data } => {
                self.open(&key.calendar)?;
                if self.existing(&key)?.is_some() {
                    return Err(Fault::Changed);
                }
                let access = self.access(&key.calendar)?;
                let name = store::free_name(&access.calendar, &key.uid)?;
                self.put(&key, &name, &data, &Condition::Absent)
            }
            Step::Replace { key, etag, data } => {
                self.open(&key.calendar)?;
                let head = self.current(&key, &etag)?;
                self.put(&key, &head.name, &data, &Condition::Etag(etag))
            }
            Step::Remove { key, etag } => {
                self.open(&key.calendar)?;
                let head = self.current(&key, &etag)?;
                self.remove(&key, &head.name, &Condition::Etag(etag))
            }
            Step::Move { key, etag, to } => {
                self.open(&key.calendar)?;
                self.open(&to)?;
                self.shift(&key, &etag, &to)
            }
        }
    }

    fn remove(&mut self, key: &Key, name: &str, condition: &Condition) -> Outcome<()> {
        let access = self.access(&key.calendar)?;
        if self.is_quiet {
            return store::remove(&access.calendar, name, condition);
        }
        let not_told = schedule::remove(access, name, condition)?;
        self.not_told.extend(not_told);
        Ok(())
    }

    fn shift(&self, key: &Key, etag: &str, to: &str) -> Outcome<()> {
        let head = self.current(key, etag)?;
        let (from, to) = (self.access(&key.calendar)?, self.access(to)?);
        let is_one_owner = from.calendar.owner == to.calendar.owner;
        if !is_one_owner || from.calendar.id == to.calendar.id {
            let reason = "move between two calendars of one person";
            return Err(Fault::Invalid(reason.to_owned()));
        }
        store::transfer(&Transfer {
            from: &from.calendar,
            name: &head.name,
            to: &to.calendar,
            new_name: &store::unused(&to.calendar, &head.name, &key.uid)?,
            is_move: true,
            may_replace: false,
        })
        .map(drop)
    }
}
