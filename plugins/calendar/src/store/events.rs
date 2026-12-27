use std::collections::HashMap;

use acloud::db::{self, Select};
use acloud::http::Page;
use acloud::prelude::*;

use super::fault::{Fault, Outcome};
use super::mask::masked;
use super::roles::{Role, Sight};
use super::tables::Event;
use super::{Access, Calendar};

const PAGE: usize = 1_000;
const FIRST_PAGE: Page = Page {
    offset: 0,
    limit: 1_000,
};
const TOGETHER: usize = 400 * 1024;
const PIECE: i32 = 100_000;

#[derive(Clone, Debug, Fields)]
#[fields(Event)]
pub struct Head {
    pub id: Id,
    pub name: String,
    pub uid: String,
    pub kind: String,
    pub class: String,
    pub size: i32,
    pub seq: i64,
    pub changed: i64,
    pub starts: i64,
    pub ends: i64,
    pub repeats: bool,
    pub calendar: Id,
}

#[derive(Clone, Debug)]
pub struct Object {
    pub head: Head,
    pub data: String,
}

impl Head {
    pub fn etag(&self) -> String {
        etag(self.calendar, self.seq)
    }

    fn bytes(&self) -> usize {
        usize::try_from(self.size).unwrap_or(usize::MAX)
    }
}

pub(super) fn etag(calendar: Id, seq: i64) -> String {
    format!("{:x}-{seq:x}", calendar.get())
}

fn seen(role: Role, heads: Vec<Head>) -> Vec<Head> {
    heads
        .into_iter()
        .filter(|head| role.sight(&head.class) != Sight::Hidden)
        .collect()
}

pub fn visible(access: &Access, heads: Vec<Head>) -> Vec<Head> {
    seen(access.role, heads)
}

fn of(calendar: Id) -> Select<Event, Head> {
    Event::query()
        .filter(Event::CALENDAR.eq(calendar))
        .only::<Head>()
}

fn paged(page: impl Fn() -> Select<Event, Head>) -> Result<Vec<Head>> {
    let mut found: Vec<Head> = Vec::new();
    loop {
        let last = found.last().map_or(Id::from(0), |head| head.id);
        let rows = page()
            .filter(Event::ID.gt(last))
            .order_by(Event::ID)
            .page(FIRST_PAGE)
            .all()?;
        let is_last = rows.len() < PAGE;
        found.extend(rows);
        if is_last {
            return Ok(found);
        }
    }
}

pub fn following(access: &Access, after: Option<Id>) -> Result<(Vec<Head>, Option<Id>)> {
    let mut heads = of(access.calendar.id)
        .filter(Event::ID.gt(after.unwrap_or(Id::from(0))))
        .order_by(Event::ID)
        .page(FIRST_PAGE)
        .all()?;
    let count = together(&heads);
    let is_last = heads.len() < PAGE && heads.len() <= count;
    heads.truncate(count);
    let last = heads.last().filter(|_| !is_last).map(|head| head.id);
    Ok((heads, last))
}

pub fn count(access: &Access) -> Result<i64> {
    Event::query()
        .filter(Event::CALENDAR.eq(access.calendar.id))
        .count()
}

pub fn all(access: &Access) -> Result<Vec<Head>> {
    let heads = paged(|| of(access.calendar.id))?;
    Ok(seen(access.role, heads))
}

pub fn series_in_range(access: &Access, kind: &str, from: i64, to: i64) -> Result<Vec<Head>> {
    let heads = paged(|| {
        of(access.calendar.id)
            .filter(Event::ENDS.ge(from))
            .filter(Event::STARTS.lt(to))
            .filter(Event::KIND.eq(kind))
            .filter(Event::REPEATS.eq(true))
    })?;
    Ok(seen(access.role, heads))
}

pub fn in_range(access: &Access, kind: Option<&str>, from: i64, to: i64) -> Result<Vec<Head>> {
    let mut heads = paged(|| {
        let found = of(access.calendar.id)
            .filter(Event::ENDS.ge(from))
            .filter(Event::STARTS.lt(to));
        match kind {
            Some(kind) => found.filter(Event::KIND.eq(kind)),
            None => found,
        }
    })?;
    heads.retain(|head| head.ends > from || head.starts == head.ends);
    Ok(seen(access.role, heads))
}

pub(super) fn changed(calendar: &Calendar, since: i64) -> Result<Vec<Head>> {
    paged(|| {
        of(calendar.id)
            .filter(Event::SEQ.gt(since))
            .filter(Event::SEQ.le(calendar.seq))
    })
}

pub(super) fn of_names(calendar: Id, names: &[String]) -> Result<Vec<Head>> {
    let mut found = Vec::with_capacity(names.len());
    for some in names.chunks(PAGE) {
        let wanted = Event::NAME.is_in(some.iter().cloned());
        found.extend(of(calendar).filter(wanted).all()?);
    }
    Ok(found)
}

pub fn named(access: &Access, names: &[String]) -> Result<Vec<Head>> {
    let found = of_names(access.calendar.id, names)?;
    Ok(seen(access.role, found))
}

pub fn of_uids(access: &Access, uids: &[String]) -> Result<Vec<Head>> {
    let mut found = Vec::with_capacity(uids.len());
    for some in uids.chunks(PAGE) {
        let wanted = Event::UID.is_in(some.iter().cloned());
        found.extend(of(access.calendar.id).filter(wanted).all()?);
    }
    Ok(found)
}

pub fn one(access: &Access, name: &str) -> Outcome<Object> {
    let heads = named(access, &[name.to_owned()])?;
    let found = texts(access, heads)?;
    found.into_iter().next().ok_or(Fault::NotFound)
}

pub fn to_change(access: &Access, name: &str) -> Outcome<Option<Object>> {
    let wanted = Event::NAME.eq(name.to_owned());
    let heads = of(access.calendar.id).filter(wanted).all()?;
    for head in &heads {
        access.require_full(&head.class)?;
    }
    Ok(texts(access, heads)?.into_iter().next())
}

pub(super) fn raw_text(id: Id) -> Result<String> {
    long_text(id)
}

fn long_text(id: Id) -> Result<String> {
    text_in(
        r#"SELECT substr("data", $2, $3) FROM "event" WHERE "id" = $1"#,
        id,
    )
}

pub(super) fn text_in(statement: &'static str, id: Id) -> Result<String> {
    let mut text = String::new();
    let mut from = 1;
    loop {
        let piece = db::statement(statement)
            .bind(id)
            .bind(from)
            .bind(PIECE)
            .one::<(String,)>()?;
        let Some((piece,)) = piece.filter(|(piece,)| !piece.is_empty()) else {
            return Ok(text);
        };
        text.push_str(&piece);
        from += PIECE;
    }
}

fn short_texts(ids: Vec<Id>) -> Result<Vec<(Id, String)>> {
    db::statement(
        r#"SELECT "id", "data" FROM "event"
           WHERE "id" IN (SELECT jsonb_array_elements_text($1)::bigint)"#,
    )
    .bind(Json(ids))
    .rows()
}

fn bundles(heads: &[Head]) -> Vec<Vec<Id>> {
    let mut bundles = Vec::new();
    let mut held = 0;
    for head in heads.iter().filter(|head| head.bytes() <= TOGETHER) {
        held += head.bytes();
        match bundles.last_mut() {
            Some(bundle) if held <= TOGETHER => Vec::push(bundle, head.id),
            _ => {
                held = head.bytes();
                bundles.push(vec![head.id]);
            }
        }
    }
    bundles
}

fn together(heads: &[Head]) -> usize {
    let mut held = 0;
    let fitting = heads.iter().take_while(|head| {
        held += head.bytes();
        held <= TOGETHER
    });
    fitting.count().max(1)
}

pub fn in_ranges(all: &[Access], kind: &str, from: i64, to: i64) -> Result<Vec<Head>> {
    let ids: Vec<Id> = all.iter().map(|access| access.calendar.id).collect();
    let mut heads = paged(|| {
        Event::query()
            .filter(Event::CALENDAR.is_in(ids.iter().copied()))
            .filter(Event::ENDS.ge(from))
            .filter(Event::STARTS.lt(to))
            .filter(Event::KIND.eq(kind))
            .only::<Head>()
    })?;
    heads.retain(|head| {
        let is_seen =
            role_in(all, head).is_some_and(|role| role.sight(&head.class) != Sight::Hidden);
        is_seen && (head.ends > from || head.starts == head.ends)
    });
    Ok(heads)
}

fn role_in(all: &[Access], head: &Head) -> Option<Role> {
    let own = all
        .iter()
        .find(|access| access.calendar.id == head.calendar);
    own.map(|access| access.role)
}

pub fn texts(access: &Access, heads: Vec<Head>) -> Outcome<Vec<Object>> {
    texts_of(std::slice::from_ref(access), heads)
}

pub fn texts_of(all: &[Access], heads: Vec<Head>) -> Outcome<Vec<Object>> {
    let mut data = HashMap::with_capacity(heads.len());
    for bundle in bundles(&heads) {
        data.extend(short_texts(bundle)?);
    }
    let mut found = Vec::with_capacity(heads.len());
    for head in heads {
        let text = match data.remove(&head.id) {
            Some(text) => text,
            None if head.bytes() > TOGETHER => long_text(head.id)?,
            None => continue,
        };
        let role = role_in(all, &head).ok_or(Fault::NotFound)?;
        found.push(shown(role, head, text)?);
    }
    Ok(found)
}

fn shown(role: Role, head: Head, data: String) -> Outcome<Object> {
    if role.sight(&head.class) != Sight::Masked {
        return Ok(Object { head, data });
    }
    let data = masked(&data)?;
    let size = i32::try_from(data.len()).unwrap_or(i32::MAX);
    Ok(Object {
        head: Head { size, ..head },
        data,
    })
}
