use std::collections::BTreeSet;

use acloud::db::statement;
use acloud::live;
use acloud::prelude::*;

use super::{rows, subject};
use crate::text::id_list;

pub fn left_by(person: &str, books: &[Id], sides: &[Id]) -> Result<Vec<(Id, Option<Id>)>> {
    statement(
        "SELECT b.id, p.id FROM address_book b LEFT JOIN private_side p ON p.book = b.id
         WHERE b.owner = $1 OR b.id = ANY(cast(cast($2 AS text) AS bigint[]))
           OR p.id = ANY(cast(cast($3 AS text) AS bigint[])) ORDER BY b.id",
    )
    .bind(person.to_owned())
    .bind(id_list(books))
    .bind(id_list(sides))
    .rows()
}

pub fn is_empty(book: Id) -> Result<bool> {
    let row: Option<(bool,)> = statement(
        "SELECT NOT EXISTS (SELECT 1 FROM card WHERE book = $1)
           AND NOT EXISTS (SELECT 1 FROM change WHERE book = $1)",
    )
    .bind(book)
    .one()?;
    Ok(row.is_some_and(|(is_empty,)| is_empty))
}

pub fn said_of(book: Id) -> Result<(String, u64)> {
    let row: Option<(String, i64)> = statement(
        "SELECT name, (SELECT coalesce(sum(size), 0)::bigint FROM card WHERE book = $1)
         FROM address_book WHERE id = $1",
    )
    .bind(book)
    .one()?;
    let (name, size) = row.ok_or_else(Error::not_found)?;
    Ok((name, u64::try_from(size)?))
}

pub fn free(book: Id) -> Result<()> {
    statement(
        "UPDATE address_book SET
           address = CASE WHEN address = '' THEN uri || '_shared_by_' || owner ELSE address END,
           owner = '', usual = false, uri = gen_random_uuid()::text
         WHERE id = $1 AND owner <> ''",
    )
    .bind(book)
    .execute()?;
    live::changed(subject(book))
}

pub fn discard(book: Id) -> Result<()> {
    statement("DELETE FROM address_book WHERE id = $1")
        .bind(book)
        .execute()?;
    live::changed(subject(book))
}

pub fn without_side(book: Id) -> Result<Option<Id>> {
    rows::lock(vec![book])?;
    let side: Option<(Id,)> = statement("DELETE FROM private_side WHERE book = $1 RETURNING id")
        .bind(book)
        .one()?;
    Ok(side.map(|(id,)| id))
}

pub fn is_still_of(book: Id, person: &str) -> Result<bool> {
    rows::lock(vec![book])?;
    let row: Option<(bool,)> =
        statement("SELECT owner IN ('', $2) FROM address_book WHERE id = $1")
            .bind(book)
            .bind(person.to_owned())
            .one()?;
    Ok(row.is_some_and(|(is_left,)| is_left))
}

pub fn has_private(book: Id) -> Result<bool> {
    let row: Option<(bool,)> =
        statement("SELECT EXISTS (SELECT 1 FROM card WHERE book = $1 AND private)")
            .bind(book)
            .one()?;
    Ok(row.is_some_and(|(is_there,)| is_there))
}

fn count(book: Id) -> Result<()> {
    statement(
        "UPDATE address_book SET sheets = (SELECT count(*) FROM card WHERE book = $1)
         WHERE id = $1",
    )
    .bind(book)
    .execute()
    .map(drop)
}

pub fn part_off(book: Id) -> Result<Option<Id>> {
    rows::lock(vec![book])?;
    let made: Option<(Id,)> = statement(
        "INSERT INTO address_book
           (owner, uri, name, description, colour, usual, turn, floor, sheets, noted, made_at)
         SELECT owner, gen_random_uuid()::text, left(name, 100) || ' (private)', '', colour, false, turn, turn, 0, noted, now()
         FROM address_book WHERE id = $1
           AND (EXISTS (SELECT 1 FROM card WHERE book = $1 AND private)
             OR EXISTS (SELECT 1 FROM change WHERE scope = -cast($1 AS bigint)))
         RETURNING id",
    )
    .bind(book)
    .one()?;
    let Some((apart,)) = made else {
        return Ok(None);
    };
    for text in [
        "UPDATE private_side SET book = $2 WHERE book = $1",
        "UPDATE card_key SET scope = -cast($2 AS bigint) WHERE scope = -cast($1 AS bigint)",
        "UPDATE tally SET book = $2, scope = -cast($2 AS bigint)
         WHERE scope = -cast($1 AS bigint)",
        "UPDATE change SET book = $2, scope = -cast($2 AS bigint)
         WHERE scope = -cast($1 AS bigint)",
        "UPDATE card SET book = $2, scope = CASE WHEN scope = 0 THEN 0 ELSE -cast($2 AS bigint) END
         WHERE book = $1 AND private",
    ] {
        statement(text).bind(book).bind(apart).execute()?;
    }
    count(book)?;
    count(apart)?;
    Ok(Some(apart))
}

fn free_name(name: &str, taken: &BTreeSet<String>) -> String {
    let is_numbered_usual = name
        .strip_prefix(super::USUAL_NAME)
        .and_then(|rest| rest.strip_prefix(' '))
        .is_some_and(|number| number.parse::<u32>().is_ok());
    let base = if is_numbered_usual {
        super::USUAL_NAME
    } else {
        name
    };
    let mut names = (2..).map(|number| format!("{base} {number}"));
    match taken.contains(name) {
        true => names.find(|one| !taken.contains(one)),
        false => None,
    }
    .unwrap_or_else(|| name.to_owned())
}

fn show_private_as_new(book: Id) -> Result<()> {
    rows::lock(vec![book])?;
    for text in [
        "UPDATE card SET turn = b.turn + n.place
         FROM address_book b, (SELECT id, row_number() OVER (ORDER BY id) AS place
           FROM card WHERE book = $1 AND private) n
         WHERE b.id = $1 AND card.id = n.id",
        "UPDATE address_book SET turn = turn
           + (SELECT count(*) FROM card WHERE book = $1 AND private)
         WHERE id = $1",
    ] {
        statement(text).bind(book).execute()?;
    }
    Ok(())
}

pub fn give(book: Id, person: &str) -> Result<()> {
    let rows: Vec<(String, String, bool)> =
        statement("SELECT name, owner, id = $2 FROM address_book WHERE owner = $1 OR id = $2")
            .bind(person.to_owned())
            .bind(book)
            .rows()?;
    let (given, own): (Vec<_>, Vec<_>) = rows.into_iter().partition(|row| row.2);
    let Some((name, ..)) = given.first().filter(|row| row.1 != person) else {
        return Ok(());
    };
    let own = own.into_iter().map(|(name, ..)| name);
    let taken = own.chain([super::USUAL_NAME.to_owned()]).collect();
    show_private_as_new(book)?;
    free(book)?;
    statement("UPDATE address_book SET owner = $2, name = $3 WHERE id = $1")
        .bind(book)
        .bind(person.to_owned())
        .bind(free_name(name, &taken))
        .execute()?;
    live::changed(subject(book))
}
