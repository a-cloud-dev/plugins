use std::collections::BTreeSet;

use acloud::db::statement;
use acloud::directory;
use acloud::live;
use acloud::prelude::*;

use super::subject;
use crate::tables::AddressBook;

const MEMBERS_AT_ONCE: u32 = 200;

pub fn orphan(person: &str) -> Result<()> {
    for text in [
        "DELETE FROM private_side WHERE book IN (SELECT id FROM address_book WHERE owner = $1)",
        "UPDATE address_book SET owner = '', usual = false, uri = gen_random_uuid()::text
         WHERE owner = $1",
    ] {
        statement(text).bind(person.to_owned()).execute()?;
    }
    Ok(())
}

pub fn owned_by(person: &str) -> Result<Vec<Id>> {
    let rows: Vec<(Id,)> = statement("SELECT id FROM address_book WHERE owner = $1 ORDER BY id")
        .bind(person.to_owned())
        .rows()?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

fn free_name(name: &str, taken: &BTreeSet<String>) -> String {
    let mut names = (2..).map(|number| format!("{name} {number}"));
    match taken.contains(name) {
        true => names.find(|one| !taken.contains(one)),
        false => None,
    }
    .unwrap_or_else(|| name.to_owned())
}

pub fn give(book: Id, person: &str) -> Result<()> {
    let rows: Vec<(String, bool)> =
        statement("SELECT name, id = $2 FROM address_book WHERE owner = $1 OR id = $2")
            .bind(person.to_owned())
            .bind(book)
            .rows()?;
    let (given, own): (Vec<_>, Vec<_>) = rows.into_iter().partition(|(_, is_given)| *is_given);
    let Some((name, _)) = given.first() else {
        return Ok(());
    };
    let own = own.into_iter().map(|(name, _)| name);
    let taken = own.chain([super::USUAL_NAME.to_owned()]).collect();
    statement(
        "UPDATE address_book
         SET owner = $2, name = $3, usual = false, uri = gen_random_uuid()::text
         WHERE id = $1 AND owner <> $2",
    )
    .bind(book)
    .bind(person.to_owned())
    .bind(free_name(name, &taken))
    .execute()?;
    live::changed(subject(book))
}

fn is_member(group: &str, person: &str) -> Result<bool> {
    let mut after: Option<String> = None;
    loop {
        let page = directory::members(group, after.as_deref(), MEMBERS_AT_ONCE)?;
        if page.iter().any(|one| one.id == person) {
            return Ok(true);
        }
        match page.last() {
            Some(last) if page.len() == MEMBERS_AT_ONCE as usize => after = Some(last.id.clone()),
            _ => return Ok(false),
        }
    }
}

pub(super) fn is_assigned(book: Id, person: &str) -> Result<bool> {
    for share in AddressBook::item(book).shares()? {
        if !share.actions.iter().any(|action| action == "share") {
            continue;
        }
        let is_shared_with_them = match &share.grantee {
            Grantee::User(id) => id == person,
            Grantee::Group(id) => is_member(id, person)?,
            _ => true,
        };
        if is_shared_with_them {
            return Ok(false);
        }
    }
    Ok(true)
}
