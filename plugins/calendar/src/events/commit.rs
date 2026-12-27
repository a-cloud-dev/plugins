use acloud::ErrorKind;
use acloud::prelude::*;

use super::undo::{self, Held, Kept, Step};
use super::{Change, Changes, found, readable};
use crate::calendars;
use crate::invitations::{self, Told};
use crate::provider::{self, Batch, Stored};

pub enum Write {
    Add {
        calendar: String,
        uid: String,
        data: String,
    },
    Replace {
        object: Stored,
        data: String,
    },
    Relocate {
        object: Stored,
        calendar: String,
        data: String,
    },
    Remove {
        object: Stored,
    },
}

impl Write {
    fn uid(&self) -> &str {
        match self {
            Self::Add { uid, .. } => uid,
            Self::Replace { object, .. }
            | Self::Relocate { object, .. }
            | Self::Remove { object } => &object.key.uid,
        }
    }

    fn before(&self) -> Option<Kept> {
        match self {
            Self::Add { .. } => None,
            Self::Replace { object, .. }
            | Self::Relocate { object, .. }
            | Self::Remove { object } => Some(Kept {
                calendar: object.key.calendar.clone(),
                data: object.data.clone(),
                etag: object.etag.clone(),
            }),
        }
    }

    fn home(&self) -> Option<&str> {
        match self {
            Self::Add { calendar, .. } | Self::Relocate { calendar, .. } => Some(calendar),
            Self::Replace { object, .. } => Some(&object.key.calendar),
            Self::Remove { .. } => None,
        }
    }
}

fn first(writes: &[Write]) -> Batch {
    writes
        .iter()
        .fold(Batch::new(), |batch, write| match write {
            Write::Add {
                calendar,
                uid,
                data,
            } => batch.add(calendar, uid, data.clone()),
            Write::Replace { object, data } | Write::Relocate { object, data, .. } => {
                batch.replace(object, data.clone())
            }
            Write::Remove { object } => batch.remove(object),
        })
}

fn check_homes(writes: &[Write]) -> Result<()> {
    for write in writes {
        if let Write::Relocate { calendar, .. } = write
            && !calendars::one(calendar)?.can_write()
        {
            return Err(Error::denied());
        }
    }
    Ok(())
}

fn relocate(writes: &[Write]) -> Result<()> {
    for write in writes {
        let Write::Relocate {
            object, calendar, ..
        } = write
        else {
            continue;
        };
        let current = super::one(&object.key.calendar, &object.key.uid)?;
        provider::relocate(&current, calendar)?;
    }
    Ok(())
}

struct Outcome {
    changes: Vec<Change>,
    step: Step,
    now: Option<String>,
}

impl Outcome {
    fn told(&self) -> Told {
        let before = self.step.before.as_ref().map(|kept| kept.data.as_str());
        invitations::tell(before, self.now.as_deref())
    }
}

fn outcome(write: &Write) -> Result<Outcome> {
    let after = match write.home() {
        Some(home) => found(home, write.uid())?,
        None => None,
    };
    let before = write.before();
    let left = before
        .as_ref()
        .filter(|kept| write.home() != Some(kept.calendar.as_str()))
        .map(|kept| Change {
            id: format!("{}/{}", kept.calendar, write.uid()),
            after: None,
        });
    let kept = after
        .as_ref()
        .map(|object| {
            readable(object).map(|view| Change {
                id: view.id.clone(),
                after: Some(view),
            })
        })
        .transpose()?;
    Ok(Outcome {
        changes: left.into_iter().chain(kept).collect(),
        now: after.as_ref().map(|object| object.data.clone()),
        step: Step {
            uid: write.uid().to_owned(),
            before,
            after: after.map(|object| Held {
                calendar: object.key.calendar,
                etag: object.etag,
            }),
            by_guest: false,
            left: None,
        },
    })
}

fn written(writes: &[Write]) -> Result<Vec<Outcome>> {
    check_homes(writes)?;
    first(writes).apply()?;
    relocate(writes)?;
    writes.iter().map(outcome).collect()
}

pub fn commit(writes: &[Write]) -> Result<Changes> {
    let outcomes = written(writes)?;
    let told = outcomes.iter().map(Outcome::told).collect();
    settled(outcomes, told)
}

pub fn commit_after(writes: &[Write], mails: &[String]) -> Result<Changes> {
    let outcomes = written(writes)?;
    let told = if invitations::called_back(mails) {
        Told::default()
    } else {
        outcomes.iter().map(Outcome::told).collect()
    };
    settled(outcomes, told)
}

pub fn answered(object: Stored, told: Told) -> Result<Changes> {
    let data = object.data.clone();
    settled(vec![outcome(&Write::Replace { object, data })?], told)
}

fn settled(outcomes: Vec<Outcome>, told: Told) -> Result<Changes> {
    let (changes, steps): (Vec<_>, Vec<_>) = outcomes
        .into_iter()
        .map(|outcome| (outcome.changes, outcome.step))
        .unzip();
    let id = undo::record(steps)?;
    if !told.mails.is_empty() {
        undo::remember(id, told.mails)?;
    }
    Ok(Changes {
        status: super::Status::Done,
        change_id: Some(id.to_string()),
        changes: changes.into_iter().flatten().collect(),
        not_notified: told.missed,
    })
}

pub fn unless_stale(outcome: Result<Changes>) -> Result<Changes> {
    match outcome {
        Err(error) if error.kind() == ErrorKind::Conflict => Ok(Changes::stale()),
        other => other,
    }
}
