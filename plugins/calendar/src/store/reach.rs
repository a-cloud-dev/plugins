use acloud::db;
use acloud::prelude::*;

use super::calendars::first_of;
use super::fault::{Fault, Outcome};
use super::{Access, Calendar, Object, one};

pub struct Held {
    pub calendar: Calendar,
    pub object: Object,
}

pub fn held(person: &str, uid: &str) -> Outcome<Option<Held>> {
    let found = db::statement(
        r#"SELECT c."id", e."name" FROM "calendar" c JOIN "event" e ON e."calendar" = c."id"
           WHERE c."owner" = $1 AND e."uid" = $2 AND NOT c."fed"
           ORDER BY c."name" <> 'personal', c."id" LIMIT 1"#,
    )
    .bind(person.to_owned())
    .bind(uid.to_owned())
    .one::<(Id, String)>()?;
    let Some((id, name)) = found else {
        return Ok(None);
    };
    let access = Access::own(Calendar::find(id)?.ok_or(Fault::NotFound)?);
    let object = one(&access, &name)?;
    Ok(Some(Held {
        calendar: access.calendar,
        object,
    }))
}

pub fn first(person: &str) -> Outcome<Calendar> {
    first_of(person).map_err(Fault::from)
}

fn clean(uid: &str) -> String {
    let is_plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.');
    uid.chars()
        .take(100)
        .map(|c| if is_plain(c) { c } else { '_' })
        .collect()
}

pub fn unused(calendar: &Calendar, name: &str, uid: &str) -> Result<String> {
    if super::write::alike(calendar.id, name, "")?.is_empty() {
        return Ok(name.to_owned());
    }
    free_name(calendar, uid)
}

pub(super) fn plain_name(uid: &str) -> String {
    format!("{}.ics", clean(uid))
}

pub fn free_name(calendar: &Calendar, uid: &str) -> Result<String> {
    let name = plain_name(uid);
    let is_taken = !super::write::alike(calendar.id, &name, "")?.is_empty();
    let is_short = name.len() <= ".ics".len();
    if is_taken || is_short {
        return Ok(format!("{}-{}.ics", clean(uid), Uuid::random()));
    }
    Ok(name)
}
