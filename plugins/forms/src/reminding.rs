use acloud::ErrorKind;
use acloud::db::statement;
use acloud::directory::{self, PartyKind};
use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::sharing::Grantee;

use crate::editing::locked;
use crate::language::refuse;
use crate::rights;
use crate::tables::{Form, Sheet};

const PAGE: u32 = 200;
const MOST: usize = 5000;
const DAY: i64 = 24 * 3600;
const HIDING: i64 = 5;

#[data]
pub struct Turnout {
    pub answered: i64,
    pub asked: i64,
}

fn members(group: &str, people: &mut Vec<String>) -> Result<()> {
    let mut after: Option<String> = None;
    loop {
        let found = directory::members(group, after.as_deref(), PAGE)?;
        let users = found.iter().filter(|one| one.kind == PartyKind::User);
        people.extend(users.map(|one| one.id.clone()));
        let is_last = found.len() < PAGE as usize || people.len() > MOST;
        after = found.last().map(|one| one.id.clone());
        if is_last {
            return Ok(());
        }
    }
}

fn asked(form: Id) -> Result<Vec<String>> {
    let mut people = Vec::new();
    for share in Sheet::item(form).shares()? {
        match share.grantee {
            Grantee::User(id) => people.push(id),
            Grantee::Group(id) => match members(&id, &mut people) {
                Err(error) if error.kind() == ErrorKind::Denied => {}
                done => done?,
            },
            _ => {}
        }
    }
    people.sort_unstable();
    people.dedup();
    Ok(people)
}

fn answered(form: Id) -> Result<Vec<String>> {
    let found: Vec<(String,)> = statement(
        r#"SELECT DISTINCT "person" FROM "answer" WHERE "form" = $1 AND "person" IS NOT NULL LIMIT 5000"#,
    )
    .bind(form)
    .rows()?;
    Ok(found.into_iter().map(|row| row.0).collect())
}

pub fn turnout(form: &Form) -> Result<Option<Turnout>> {
    let people = asked(form.id)?;
    if people.is_empty() || form.wide {
        return Ok(None);
    }
    let count = if form.rules.names {
        let done = answered(form.id)?;
        i64::try_from(people.iter().filter(|one| done.contains(one)).count()).unwrap_or_default()
    } else {
        crate::sending::count(form.id)?
    };
    let is_shown = form.rules.names || (form.rules.once && count >= HIDING);
    Ok(is_shown.then(|| Turnout {
        answered: count,
        asked: i64::try_from(people.len()).unwrap_or_default(),
    }))
}

pub fn remind(id: Id) -> Result<i64> {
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
    let done = answered(id)?;
    let mut people = asked(id)?;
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
    Ok(i64::try_from(people.len()).unwrap_or_default())
}
