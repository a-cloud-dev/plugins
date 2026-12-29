use acloud::Timestamp;
use acloud::prelude::*;
use serde::{Deserialize, Serialize};

use crate::ical::{self, Task, Wish};
use crate::provider::{self, Batch, Key, Stored};
use crate::room::{self, Room};
use crate::store;

const STEP: i64 = 1024;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shown {
    pub calendar_id: String,
    pub uid: String,
    #[serde(flatten)]
    pub task: Task,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Asked {
    pub calendar_id: String,
    pub uid: String,
    pub move_to: Option<String>,
    pub parent: Option<String>,
    #[serde(default)]
    pub wish: Wish,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Spot {
    pub calendar_id: String,
    pub uid: String,
    pub move_to: Option<String>,
    pub parent: Option<String>,
    pub before: Option<String>,
}

impl Shown {
    pub fn of(calendar_id: String, uid: String, data: &str) -> Option<Self> {
        let task = ical::task(data)?;
        Some(Self {
            calendar_id,
            uid,
            task,
        })
    }
}

pub fn list() -> Result<Vec<Shown>> {
    let held = store::tasks(&provider::all()?)?.into_iter();
    let shown = held.filter_map(|one| Shown::of(one.calendar, one.uid, &one.data));
    let mut room = Room::of(room::TASKS);
    shown
        .filter_map(|task| {
            room.takes(&task)
                .map(|fits| fits.then_some(task))
                .transpose()
        })
        .collect()
}

fn one(calendar: &str, uid: &str) -> Result<Stored> {
    let found = provider::one(Key::new(calendar, uid))?.ok_or_else(Error::not_found)?;
    match ical::task(&found.data) {
        Some(_) if found.masked => Err(Error::denied()),
        Some(_) => Ok(found),
        None => Err(Error::not_found()),
    }
}

fn now() -> i64 {
    Timestamp::now().unix_seconds()
}

pub fn put_back(calendar: &str, uid: &str, data: String) -> Result<()> {
    Batch::new().add(calendar, uid, data).apply()
}

fn held(calendar: &str) -> Result<Vec<Shown>> {
    let held = store::tasks(&provider::all()?)?.into_iter();
    Ok(held
        .filter(|one| one.calendar == calendar)
        .filter_map(|one| Shown::of(one.calendar, one.uid, &one.data))
        .collect())
}

fn subtasks(held: &[Shown], uid: &str) -> Vec<Shown> {
    let below = held
        .iter()
        .filter(|one| one.task.parent.as_deref() == Some(uid));
    below.cloned().collect()
}

fn check_parent(held: &[Shown], uid: &str, parent: &str, has_subtasks: bool) -> Result<()> {
    let is_top = held
        .iter()
        .any(|one| one.uid == parent && one.task.parent.is_none());
    if parent == uid || !is_top || has_subtasks {
        return Err(Error::invalid("a subtask stands below a task of its list"));
    }
    Ok(())
}

fn siblings(held: &[Shown], uid: &str, parent: Option<&String>) -> Vec<Shown> {
    let mut beside: Vec<Shown> = held
        .iter()
        .filter(|one| one.uid != uid && one.task.parent.as_ref() == parent)
        .cloned()
        .collect();
    beside.sort_by(|a, b| (a.task.order, &a.uid).cmp(&(b.task.order, &b.uid)));
    beside
}

fn new_place(held: &[Shown], parent: Option<&String>) -> i64 {
    let beside = siblings(held, "", parent);
    let next_to = match parent {
        Some(_) => beside.last().map(|last| last.task.order + STEP),
        None => beside.first().map(|first| first.task.order - STEP),
    };
    next_to.unwrap_or_else(|| ical::first_order(now()))
}

fn orders(beside: &[Shown], at: usize) -> (i64, Vec<(String, i64)>) {
    let before = at.checked_sub(1).and_then(|at| beside.get(at));
    let after = beside.get(at);
    match (before, after) {
        (None, None) => (ical::first_order(now()), Vec::new()),
        (None, Some(after)) => (after.task.order.saturating_sub(STEP), Vec::new()),
        (Some(before), None) => (before.task.order.saturating_add(STEP), Vec::new()),
        (Some(before), Some(after)) if after.task.order.saturating_sub(before.task.order) > 1 => (
            before.task.order + (after.task.order - before.task.order) / 2,
            Vec::new(),
        ),
        _ => spread(beside, at),
    }
}

fn spread(beside: &[Shown], at: usize) -> (i64, Vec<(String, i64)>) {
    let first = beside.first().map_or(0, |one| one.task.order);
    let mut next = (first..).step_by(STEP.unsigned_abs() as usize);
    let mut others = Vec::new();
    let mut own = first;
    for (index, one) in beside.iter().enumerate() {
        if index == at {
            own = next.next().unwrap_or(first);
        }
        let order = next.next().unwrap_or(first);
        if order != one.task.order {
            others.push((one.uid.clone(), order));
        }
    }
    (own, others)
}

fn rewritten(batch: Batch, calendar: &str, uid: &str, wish: &Wish) -> Result<Batch> {
    let found = one(calendar, uid)?;
    let data = ical::changed_task(&found.data, wish, now())?;
    Ok(batch.replace(&found, data))
}

fn relocate(calendar: &str, home: &str, uids: &[&str]) -> Result<()> {
    uids.iter()
        .try_for_each(|uid| provider::relocate(&one(calendar, uid)?, home))
}

pub fn place(asked: &Spot) -> Result<Shown> {
    let (calendar, uid) = (&asked.calendar_id, &asked.uid);
    one(calendar, uid)?;
    let home = asked.move_to.as_ref().unwrap_or(calendar);
    let source = held(calendar)?;
    let below = subtasks(&source, uid);
    let target = if home == calendar {
        source
    } else {
        held(home)?
    };
    if let Some(parent) = &asked.parent {
        check_parent(&target, uid, parent, !below.is_empty())?;
    }
    let beside = siblings(&target, uid, asked.parent.as_ref());
    let found = asked
        .before
        .as_ref()
        .and_then(|before| beside.iter().position(|one| one.uid == *before));
    let (order, others) = orders(&beside, found.unwrap_or(beside.len()));
    let wish = Wish {
        order: Some(order),
        parent: Some(asked.parent.clone()),
        ..Wish::default()
    };
    let mut batch = rewritten(Batch::new(), calendar, uid, &wish)?;
    for (other, order) in others {
        let wish = Wish {
            order: Some(order),
            ..Wish::default()
        };
        batch = rewritten(batch, home, &other, &wish)?;
    }
    batch.apply()?;
    if home != calendar {
        let below = below.iter().map(|one| one.uid.as_str());
        let moved: Vec<&str> = std::iter::once(uid.as_str()).chain(below).collect();
        relocate(calendar, home, &moved)?;
    }
    shown(home, uid)
}

pub fn create(asked: &Asked) -> Result<Shown> {
    if asked.uid.parse::<Uuid>().is_err() {
        return Err(Error::invalid("the task needs a UUID"));
    }
    let beside = held(&asked.calendar_id)?;
    if let Some(parent) = &asked.parent {
        check_parent(&beside, &asked.uid, parent, false)?;
    }
    let wish = Wish {
        order: Some(new_place(&beside, asked.parent.as_ref())),
        parent: Some(asked.parent.clone()),
        ..asked.wish.clone()
    };
    let data = ical::new_task(&asked.uid, &wish, now())?;
    put_back(&asked.calendar_id, &asked.uid, data)?;
    shown(&asked.calendar_id, &asked.uid)
}

fn shown(calendar: &str, uid: &str) -> Result<Shown> {
    let found = one(calendar, uid)?;
    let key = found.key;
    Shown::of(key.calendar, key.uid, &found.data).ok_or_else(Error::not_found)
}

fn followed(batch: Batch, calendar: &str, parent: &str, has_gone_on: bool) -> Result<Batch> {
    let below = subtasks(&held(calendar)?, parent);
    let wish = Wish {
        is_done: Some(!has_gone_on),
        ..Wish::default()
    };
    below
        .iter()
        .filter(|one| one.task.done_at.is_some() == has_gone_on)
        .try_fold(batch, |batch, one| {
            rewritten(batch, calendar, &one.uid, &wish)
        })
}

pub fn change(asked: &Asked) -> Result<Shown> {
    let (calendar, uid) = (&asked.calendar_id, &asked.uid);
    let found = one(calendar, uid)?;
    let data = ical::changed_task(&found.data, &asked.wish, now())?;
    let is_open = ical::task(&data).is_some_and(|task| task.done_at.is_none());
    let mut batch = Batch::new().replace(&found, data);
    if asked.wish.is_done == Some(true) {
        batch = followed(batch, calendar, uid, is_open)?;
    }
    batch.apply()?;
    let home = asked.move_to.as_ref().unwrap_or(calendar);
    if home != calendar {
        place(&Spot {
            calendar_id: calendar.clone(),
            uid: uid.clone(),
            move_to: Some(home.clone()),
            parent: None,
            before: None,
        })?;
    }
    shown(home, uid)
}

pub fn remove(asked: &Asked) -> Result<()> {
    let found = one(&asked.calendar_id, &asked.uid)?;
    let mut batch = Batch::new().remove(&found);
    for below in subtasks(&held(&asked.calendar_id)?, &asked.uid) {
        batch = batch.remove(&one(&asked.calendar_id, &below.uid)?);
    }
    batch.apply()
}
