use acloud::ErrorKind;
use acloud::db::statement;
use acloud::directory::{self, PartyKind};
use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::sharing::Grantee;

use crate::editing::locked;
use crate::hiding::FIVE;
use crate::language::refuse;
use crate::rights;
use crate::tables::{Form, Sheet};

const PAGE: u32 = 200;
const MOST: usize = 5000;
const DAY: i64 = 24 * 3600;

#[data]
pub struct Turnout {
    pub answered: Option<i64>,
    pub asked: Option<i64>,
    pub unread: Vec<String>,
}

#[data]
pub struct Reminded {
    pub told: i64,
    pub unread: Vec<String>,
}

struct Asked {
    people: Vec<String>,
    unread: Vec<Grantee>,
}

fn members(group: &str) -> Result<Option<Vec<String>>> {
    let mut people = Vec::new();
    let mut after: Option<String> = None;
    loop {
        let found = match directory::members(group, after.as_deref(), PAGE) {
            Err(error) if error.kind() == ErrorKind::Denied => return Ok(None),
            found => found?,
        };
        if found.iter().any(|one| one.kind != PartyKind::User) {
            return Ok(None);
        }
        after = found.last().map(|one| one.id.clone());
        let is_last = found.len() < PAGE as usize;
        people.extend(found.into_iter().map(|one| one.id));
        if people.len() > MOST {
            return Ok(None);
        }
        if is_last {
            return Ok(Some(people));
        }
    }
}

fn asked(form: Id) -> Result<Asked> {
    let mut people = Vec::new();
    let mut unread = Vec::new();
    for share in Sheet::item(form).shares()? {
        match share.grantee {
            Grantee::User(id) => people.push(id),
            Grantee::Group(id) => match members(&id)? {
                Some(found) if people.len() + found.len() <= MOST => people.extend(found),
                _ => unread.push(Grantee::Group(id)),
            },
            _ => {}
        }
    }
    people.sort_unstable();
    people.dedup();
    Ok(Asked { people, unread })
}

fn names_of(groups: &[Grantee]) -> Result<Vec<String>> {
    let found = directory::lookup(groups)?;
    Ok(found.into_iter().map(|one| one.name).collect())
}

fn answered(form: Id, people: &[String]) -> Result<Vec<String>> {
    let found: Vec<(String,)> = statement(
        r#"SELECT DISTINCT "person" FROM "answer" WHERE "form" = $1
           AND "person" IN (SELECT "value" FROM jsonb_array_elements_text($2))"#,
    )
    .bind(form)
    .bind(Json(people.to_vec()))
    .rows()?;
    Ok(found.into_iter().map(|row| row.0).collect())
}

fn small(count: usize) -> i64 {
    i64::try_from(count).unwrap_or(i64::MAX)
}

pub fn turnout(form: &Form) -> Result<Option<Turnout>> {
    if form.wide || !(form.rules.names || form.rules.once) {
        return Ok(None);
    }
    let Asked { people, unread } = asked(form.id)?;
    if !unread.is_empty() {
        return Ok(Some(Turnout {
            answered: None,
            asked: None,
            unread: names_of(&unread)?,
        }));
    }
    let count = if form.rules.names {
        small(answered(form.id, &people)?.len())
    } else {
        crate::sending::count(form.id)?
    };
    let is_shown = !people.is_empty() && (form.rules.names || count >= FIVE);
    Ok(is_shown.then(|| Turnout {
        answered: Some(count),
        asked: Some(small(people.len())),
        unread: Vec::new(),
    }))
}

pub fn remind(id: Id) -> Result<Reminded> {
    let held = rights::to_edit(id)?;
    if !held.mine.share {
        return Err(Error::denied());
    }
    let form = locked(id)?;
    if !form.rules.names || form.state != "open" {
        return Err(refuse(
            "A reminder needs an open form that keeps names.",
            "Eine Erinnerung braucht ein offenes Formular, das Namen speichert.",
        ));
    }
    let now = Timestamp::now();
    let is_soon = |last: Timestamp| now.unix_seconds() - last.unix_seconds() < DAY;
    if form.reminded_at.is_some_and(is_soon) {
        return Err(refuse(
            "You can remind people once a day.",
            "Du kannst einmal am Tag erinnern.",
        ));
    }
    let Asked { mut people, unread } = asked(id)?;
    let done = answered(id, &people)?;
    people.retain(|person| !done.contains(person) && *person != form.owner);
    if !people.is_empty() {
        for some in people.chunks(PAGE as usize) {
            Notification::new("reminder", &Sheet::item(id), format!("/f/{id}"))
                .argument("title", form.title.clone())
                .send(some)?;
        }
        Form {
            reminded_at: Some(now),
            ..form
        }
        .update()?;
    }
    Ok(Reminded {
        told: small(people.len()),
        unread: names_of(&unread)?,
    })
}
