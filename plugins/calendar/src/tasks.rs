use acloud::Timestamp;
use acloud::prelude::*;
use serde::{Deserialize, Serialize};

use crate::ical::{self, Task, Wish};
use crate::provider::{self, Access, Batch, Key, Stored};
use crate::room::{self, Room};
use crate::store;

const STEP: i64 = 1024;
const ROOM: i64 = 16;
const AT_ONCE: usize = 180;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shown {
    pub calendar_id: String,
    pub uid: String,
    #[serde(flatten)]
    pub task: Task,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub followed: Vec<Followed>,
}

#[derive(Clone, Serialize)]
pub struct Followed {
    pub uid: String,
    pub etag: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Asked {
    pub etag: Option<String>,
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
    pub etag: Option<String>,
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
            etag: None,
            followed: Vec::new(),
        })
    }
}

pub fn list() -> Result<Vec<Shown>> {
    listed(&provider::all()?)
}

pub fn listed(all: &[Access]) -> Result<Vec<Shown>> {
    let held = store::tasks(all)?.into_iter();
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

pub(crate) fn held(calendar: &str) -> Result<Vec<Shown>> {
    let held = store::tasks_of(&store::by_id(calendar)?)?.into_iter();
    Ok(held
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
    let order_at = |index: usize| beside.get(index).map(|one| one.task.order);
    let before = at.checked_sub(1).and_then(order_at).unwrap_or(0);
    let room = |taken: usize| i64::try_from(taken + 2).unwrap_or(i64::MAX);
    let mut taken = 1;
    while order_at(at + taken).is_some_and(|next| next - before < room(taken) * ROOM) {
        taken += 1;
    }
    let end = order_at(at + taken).unwrap_or_else(|| before + room(taken) * STEP);
    let step = ((end - before) / room(taken)).max(1);
    let others = beside.iter().skip(at).take(taken).zip(2..);
    let others = others
        .map(|(one, place)| (one.uid.clone(), before + step * place))
        .collect();
    (before + step, others)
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
    unchanged(&one(calendar, uid)?, asked.etag.as_deref())?;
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
    rewritten(Batch::new(), calendar, uid, &wish)?.apply()?;
    let others = others.into_iter().map(|(other, order)| {
        let wish = Wish {
            order: Some(order),
            ..Wish::default()
        };
        (other, wish)
    });
    rewrite(home, &others.collect::<Vec<_>>())?;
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
    let shown = Shown::of(key.calendar, key.uid, &found.data).ok_or_else(Error::not_found)?;
    Ok(Shown {
        etag: Some(found.etag),
        ..shown
    })
}

fn follow(calendar: &str, parent: &str, has_gone_on: bool) -> Result<Vec<Followed>> {
    let wish = Wish {
        is_done: Some(!has_gone_on),
        ..Wish::default()
    };
    let below = subtasks(&held(calendar)?, parent);
    let changed: Vec<(String, Wish)> = below
        .into_iter()
        .filter(|one| one.task.done_at.is_some() == has_gone_on)
        .map(|one| (one.uid, wish.clone()))
        .collect();
    rewrite(calendar, &changed)?;
    changed
        .into_iter()
        .map(|(uid, _)| {
            let etag = one(calendar, &uid)?.etag;
            Ok(Followed { uid, etag })
        })
        .collect()
}

pub(crate) fn rewrite(calendar: &str, changed: &[(String, Wish)]) -> Result<()> {
    changed.chunks(AT_ONCE).try_for_each(|some| {
        let batch = some.iter().try_fold(Batch::new(), |batch, (uid, wish)| {
            rewritten(batch, calendar, uid, wish)
        })?;
        batch.apply()
    })
}

fn unchanged(found: &Stored, known: Option<&str>) -> Result<()> {
    match known.is_some_and(|etag| etag != found.etag) {
        true => Err(Error::conflict("somebody changed the task")),
        false => Ok(()),
    }
}

pub fn change(asked: &Asked) -> Result<Shown> {
    let (calendar, uid) = (&asked.calendar_id, &asked.uid);
    let found = one(calendar, uid)?;
    unchanged(&found, asked.etag.as_deref())?;
    let data = ical::changed_task(&found.data, &asked.wish, now())?;
    let is_open = ical::task(&data).is_some_and(|task| task.done_at.is_none());
    Batch::new().replace(&found, data).apply()?;
    let followed = match asked.wish.is_done {
        Some(true) => follow(calendar, uid, is_open)?,
        _ => Vec::new(),
    };
    let home = asked.move_to.as_ref().unwrap_or(calendar);
    if home != calendar {
        place(&Spot {
            etag: None,
            calendar_id: calendar.clone(),
            uid: uid.clone(),
            move_to: Some(home.clone()),
            parent: None,
            before: None,
        })?;
    }
    let shown = shown(home, uid)?;
    Ok(Shown { followed, ..shown })
}

pub(crate) fn drop_all(calendar: &str, uids: &[String]) -> Result<()> {
    uids.chunks(AT_ONCE).try_for_each(|some| {
        let batch = some.iter().try_fold(Batch::new(), |batch, uid| {
            Ok::<_, Error>(batch.remove(&one(calendar, uid)?))
        })?;
        batch.apply()
    })
}

pub fn remove(asked: &Asked) -> Result<Vec<String>> {
    let calendar = &asked.calendar_id;
    one(calendar, &asked.uid)?;
    let below = subtasks(&held(calendar)?, &asked.uid);
    let below = below.into_iter().map(|one| one.uid);
    let uids: Vec<String> = std::iter::once(asked.uid.clone()).chain(below).collect();
    drop_all(calendar, &uids)?;
    Ok(uids)
}
