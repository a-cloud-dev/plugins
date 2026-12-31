use acloud::ErrorKind;
use acloud::db;
use acloud::prelude::*;
use acloud::sharing::{Grantee, Resource};

use super::events::texts;
use super::roles::Role;
use super::tables::{CalendarDetails, CalendarOwn, Event, Searched};
use super::{Access, Calendar, Head};

const AT_ONCE: u32 = 100;
const MOST_BYTES: i64 = 500_000;

pub struct Stored {
    pub name: String,
    pub uid: String,
    pub is_task: bool,
    pub is_open: bool,
    pub starts: i64,
    pub changed: i64,
    pub data: String,
}

pub struct Page {
    pub calendar: Id,
    pub found: Vec<Stored>,
    pub gone: Vec<String>,
    pub next: (i64, i64, i64, String),
    pub is_done: bool,
}

fn of(calendar: Id) -> Result<Option<Searched>> {
    Searched::query()
        .filter(Searched::CALENDAR.eq(calendar))
        .first()
}

fn shared_as(role: Role) -> &'static [&'static str] {
    match role {
        Role::Busy => &[],
        Role::View | Role::Edit => &["view"],
        Role::Manage | Role::Owner => &["view", "share"],
    }
}

pub fn mirror(calendar: Id, grantee: &Grantee, role: Option<Role>) -> Result<()> {
    if of(calendar)?.is_none() {
        return Ok(());
    }
    let details = CalendarDetails::item(calendar);
    let actions = role.map_or(&[][..], shared_as);
    if !actions.is_empty() {
        return details.share(grantee, actions).map(drop);
    }
    let held = details.shares()?;
    for share in held.iter().filter(|share| share.grantee == *grantee) {
        acloud::sharing::revoke(share.id)?;
    }
    Ok(())
}

pub fn unmirror_own(calendar: Id, myself: &Grantee) -> Result<()> {
    if of(calendar)?.is_none() {
        return Ok(());
    }
    match CalendarDetails::item(calendar).share(myself, &["view"]) {
        Ok(own) => acloud::sharing::revoke(own.id),
        Err(why) if why.kind() == ErrorKind::Denied => Ok(()),
        Err(why) => Err(why),
    }
}

fn claim(thing: &Resource) -> Result<()> {
    thing.register().or_else(|why| match why.kind() {
        ErrorKind::Conflict => Ok(()),
        _ => Err(why),
    })
}

fn hand_on(thing: &Resource, owner: &str) -> Result<()> {
    thing.transfer(owner).or_else(|why| match why.kind() {
        ErrorKind::Denied => Ok(()),
        _ => Err(why),
    })
}

pub fn open_for_search(calendar: &Calendar) -> Result<bool> {
    if of(calendar.id)?.is_some() {
        return Ok(false);
    }
    let details = CalendarDetails::item(calendar.id);
    let own = CalendarOwn::item(calendar.id);
    claim(&details)?;
    claim(&own)?;
    db::statement(
        r#"INSERT INTO "searched" ("calendar", "seq", "event", "gone", "gone_name")
           VALUES ($1, 0, 0, 0, '') ON CONFLICT DO NOTHING"#,
    )
    .bind(calendar.id)
    .execute()?;
    if me()?.id != calendar.owner {
        hand_on(&details, &calendar.owner)?;
        hand_on(&own, &calendar.owner)?;
        return Ok(true);
    }
    for share in calendar.resource().shares()? {
        if let Some(role) = Role::of(&share.actions) {
            mirror(calendar.id, &share.grantee, Some(role))?;
        }
    }
    Ok(true)
}

pub fn close_for_search(calendar: Id) -> Result<()> {
    if of(calendar)?.is_none() {
        return Ok(());
    }
    CalendarDetails::item(calendar).unregister()?;
    CalendarOwn::item(calendar).unregister()
}

pub fn forget_search(calendar: Id) -> Result<()> {
    db::statement(r#"DELETE FROM "searched" WHERE "calendar" = $1"#)
        .bind(calendar)
        .execute()
        .map(drop)
}

pub fn searched_after(after: i64) -> Result<Option<Id>> {
    let found = Searched::query()
        .filter(Searched::CALENDAR.gt(Id::from(after)))
        .order_by(Searched::CALENDAR)
        .first()?;
    Ok(found.map(|found| found.calendar))
}

fn stored(calendar: Calendar, heads: Vec<Head>) -> Result<Vec<Stored>> {
    let changed: Vec<(Id, i64)> = heads.iter().map(|head| (head.id, head.changed)).collect();
    let objects = texts(&Access::own(calendar), heads)
        .map_err(|_| Error::internal("an event cannot be read"))?;
    Ok(objects
        .into_iter()
        .filter(|object| object.head.kind != "VJOURNAL")
        .map(|object| Stored {
            is_task: object.head.kind == "VTODO",
            is_open: object.head.class == "PUBLIC",
            changed: changed
                .iter()
                .find(|(id, _)| *id == object.head.id)
                .map_or(0, |(_, at)| *at),
            name: object.head.name,
            uid: object.head.uid,
            starts: object.head.starts,
            data: object.data,
        })
        .collect())
}

fn later(calendar: Id, seq: i64, event: i64) -> Result<(Vec<(i64, i64)>, bool)> {
    let mut found = db::statement(
        r#"SELECT "seq", "id", (sum("size") OVER (ORDER BY "seq", "id"))::bigint FROM "event"
             WHERE "calendar" = $1 AND ("seq", "id") > ($2, $3) ORDER BY "seq", "id" LIMIT $4"#,
    )
    .bind(calendar)
    .bind(seq)
    .bind(event)
    .bind(i64::from(AT_ONCE))
    .rows::<(i64, i64, i64)>()?;
    let read = found.len();
    let fits = found.iter().take_while(|one| one.2 <= MOST_BYTES).count();
    found.truncate(fits.max(1));
    let is_last = found.len() == read && read < AT_ONCE as usize;
    let events = found.into_iter().map(|(seq, id, _)| (seq, id)).collect();
    Ok((events, is_last))
}

fn removed(calendar: Id, seq: i64, name: &str) -> Result<Vec<(i64, String)>> {
    db::statement(
        r#"SELECT "seq", "name" FROM "gone" WHERE "calendar" = $1
             AND ("seq", "name") > ($2, $3) ORDER BY "seq", "name" LIMIT $4"#,
    )
    .bind(calendar)
    .bind(seq)
    .bind(name.to_owned())
    .bind(i64::from(AT_ONCE))
    .rows::<(i64, String)>()
}

pub fn page(calendar: Id, after: (i64, i64, i64, String)) -> Result<Option<Page>> {
    let Some(found) = Calendar::find(calendar)? else {
        return Ok(None);
    };
    let (seq, event, gone, gone_name) = after;
    let (events, is_last) = later(calendar, seq, event)?;
    let dropped = removed(calendar, gone, &gone_name)?;
    let is_done = is_last && dropped.len() < AT_ONCE as usize;
    let (seq, event) = events.last().copied().unwrap_or((seq, event));
    let last_gone = dropped.last().cloned().unwrap_or((gone, gone_name));
    let ids: Vec<Id> = events.iter().map(|(_, id)| Id::from(*id)).collect();
    let heads = Event::query()
        .filter(Event::ID.is_in(ids))
        .only::<Head>()
        .all()?;
    Ok(Some(Page {
        calendar,
        found: stored(found, heads)?,
        gone: dropped.into_iter().map(|(_, name)| name).collect(),
        next: (seq, event, last_gone.0, last_gone.1),
        is_done,
    }))
}

pub fn cursor(calendar: Id) -> Result<Option<(i64, i64, i64, String)>> {
    Ok(of(calendar)?.map(|held| (held.seq, held.event, held.gone, held.gone_name)))
}

pub fn keep_cursor(calendar: Id, next: (i64, i64, i64, String)) -> Result<()> {
    db::statement(
        r#"UPDATE "searched" SET "seq" = $2, "event" = $3, "gone" = $4, "gone_name" = $5
           WHERE "calendar" = $1"#,
    )
    .bind(calendar)
    .bind(next.0)
    .bind(next.1)
    .bind(next.2)
    .bind(next.3)
    .execute()
    .map(drop)
}
