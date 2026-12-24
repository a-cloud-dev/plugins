use acloud::ErrorKind;
use acloud::prelude::*;

use super::undo::{self, Held, Kept, Step};
use super::{Change, Changes, found, shown};
use crate::calendars;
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
            && !calendars::one(calendar)?.role.can_write()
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

fn outcome(write: &Write) -> Result<(Vec<Change>, Step)> {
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
            shown(object).map(|view| Change {
                id: view.id.clone(),
                after: Some(view),
            })
        })
        .transpose()?;
    let step = Step {
        uid: write.uid().to_owned(),
        before,
        after: after.map(|object| Held {
            calendar: object.key.calendar,
            etag: object.etag,
        }),
    };
    Ok((left.into_iter().chain(kept).collect(), step))
}

pub fn commit(writes: &[Write]) -> Result<Changes> {
    check_homes(writes)?;
    let not_notified = first(writes).apply()?;
    relocate(writes)?;
    settle(writes, not_notified)
}

pub fn settle(writes: &[Write], not_notified: Vec<String>) -> Result<Changes> {
    let outcomes = writes.iter().map(outcome).collect::<Result<Vec<_>>>()?;
    let (changes, steps): (Vec<_>, Vec<_>) = outcomes.into_iter().unzip();
    Ok(Changes {
        status: super::Status::Done,
        change_id: Some(undo::record(steps)?),
        changes: changes.into_iter().flatten().collect(),
        not_notified,
    })
}

pub fn unless_stale(outcome: Result<Changes>) -> Result<Changes> {
    match outcome {
        Err(error) if error.kind() == ErrorKind::Conflict => Ok(Changes::stale()),
        other => other,
    }
}
