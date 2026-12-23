use acloud::collections::{self, Details, Kind, Role};
use acloud::directory::{self, PartyKind};
use acloud::prelude::*;

use crate::books::{Book, Books};
use crate::language::refuse;
use crate::mirror::ids_json;

const MOST_NAME: usize = 100;
const COLOUR: &str = "#1855EE";

#[acloud::data]
pub struct ShareRow {
    pub id: String,
    pub kind: String,
    pub party: String,
    pub name: String,
    pub role: String,
}

#[acloud::data]
pub struct BookRow {
    pub id: String,
    pub name: String,
    pub description: String,
    pub colour: String,
    pub role: String,
    pub owner: String,
    pub usual: bool,
    pub count: i64,
    pub shares: Vec<ShareRow>,
}

#[acloud::data]
pub struct BookInput {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub colour: String,
}

#[acloud::data]
pub struct GrantInput {
    pub kind: String,
    pub party: String,
    pub role: String,
}

#[acloud::data]
pub struct PartyRow {
    pub kind: String,
    pub id: String,
    pub name: String,
}

pub fn role_name(role: Role) -> &'static str {
    match role {
        Role::Busy => "busy",
        Role::View => "view",
        Role::Edit => "edit",
        Role::Manage => "manage",
        Role::Owner => "owner",
    }
}

fn role(name: &str) -> Result<Role> {
    match name {
        "view" => Ok(Role::View),
        "edit" => Ok(Role::Edit),
        "manage" => Ok(Role::Manage),
        _ => Err(Error::invalid("the right is view, edit or manage")),
    }
}

fn grantee(kind: &str, id: &str) -> Result<Grantee> {
    match kind {
        "user" => Ok(Grantee::User(id.to_owned())),
        "group" => Ok(Grantee::Group(id.to_owned())),
        _ => Err(Error::invalid("share with a person or a group")),
    }
}

fn manager<'a>(books: &'a Books, id: &str) -> Result<&'a Book> {
    let book = books.by_id(id)?;
    if book.held.role < Role::Manage {
        return Err(Error::denied());
    }
    Ok(book)
}

fn counts(books: &Books) -> Result<Vec<(Id, i64)>> {
    acloud::db::statement(
        "SELECT mirror, count(*) FROM card
         WHERE mirror IN (SELECT value::bigint FROM jsonb_array_elements_text($1)) GROUP BY mirror",
    )
    .bind(ids_json(&books.mirrors()))
    .rows()
}

fn shares(book: &Book) -> Result<Vec<ShareRow>> {
    if book.held.role < Role::Manage {
        return Ok(Vec::new());
    }
    let rows = collections::shares(&book.held.id)?.into_iter();
    let shown = rows.map(|share| {
        let (kind, party) = match &share.grantee {
            Grantee::User(id) => ("user", id.clone()),
            Grantee::Group(id) => ("group", id.clone()),
        };
        ShareRow {
            id: share.id,
            kind: kind.to_owned(),
            party,
            name: share.name,
            role: role_name(share.role).to_owned(),
        }
    });
    Ok(shown.collect())
}

pub fn rows(books: &Books, with_shares: bool) -> Result<Vec<BookRow>> {
    let counts = counts(books)?;
    let shown = books.all.iter().map(|book| {
        let count = counts.iter().find(|(mirror, _)| *mirror == book.mirror);
        Ok(BookRow {
            id: book.held.id.clone(),
            name: book.held.name.clone(),
            description: book.held.description.clone(),
            colour: book.held.color.clone(),
            role: role_name(book.held.role).to_owned(),
            owner: book.held.owner_name.clone(),
            usual: book.held.is_default,
            count: count.map_or(0, |(_, count)| *count),
            shares: if with_shares {
                shares(book)?
            } else {
                Vec::new()
            },
        })
    });
    shown.collect()
}

fn details(input: &BookInput) -> Result<Details> {
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > MOST_NAME {
        return Err(refuse(
            "An address book needs a name of at most 100 characters",
            "Ein Adressbuch braucht einen Namen mit höchstens 100 Zeichen",
        ));
    }
    Ok(Details {
        name: name.to_owned(),
        description: input.description.trim().to_owned(),
        color: if input.colour.is_empty() {
            COLOUR.to_owned()
        } else {
            input.colour.clone()
        },
        timezone: String::new(),
    })
}

pub fn create(input: &BookInput) -> Result<String> {
    Ok(collections::create(Kind::AddressBook, &details(input)?)?.id)
}

pub fn update(books: &Books, id: &str, input: &BookInput) -> Result<()> {
    let book = manager(books, id)?;
    let mut details = details(input)?;
    details.timezone.clone_from(&book.held.timezone);
    if input.colour.is_empty() && !book.held.color.is_empty() {
        details.color.clone_from(&book.held.color);
    }
    collections::update(id, &details)?;
    Ok(())
}

pub fn delete(books: &Books, id: &str, name: &str) -> Result<()> {
    let book = books.by_id(id)?;
    if !book.is_own() {
        return Err(Error::denied());
    }
    if book.held.is_default {
        return Err(refuse(
            "The default address book cannot be deleted",
            "Das Standard-Adressbuch kann nicht gelöscht werden",
        ));
    }
    if name.trim() != book.held.name.trim() {
        return Err(refuse(
            "Type the name of the address book to delete it",
            "Schreib den Namen des Adressbuchs, um es zu löschen",
        ));
    }
    collections::delete(id)?;
    acloud::db::statement("DELETE FROM mirror WHERE collection = $1")
        .bind(id.to_owned())
        .execute()?;
    Ok(())
}

pub fn grant(books: &Books, id: &str, input: &GrantInput) -> Result<()> {
    manager(books, id)?;
    let grantee = grantee(&input.kind, &input.party)?;
    collections::grant(id, &grantee, role(&input.role)?)?;
    Ok(())
}

pub fn revoke(books: &Books, id: &str, share: &str) -> Result<()> {
    manager(books, id)?;
    collections::revoke(id, share)
}

pub fn leave(books: &Books, id: &str) -> Result<()> {
    if books.by_id(id)?.is_own() {
        return Err(Error::denied());
    }
    collections::leave(id)
}

pub fn parties(text: &str) -> Result<Vec<PartyRow>> {
    let mine = me()?.id;
    let found = directory::find(text.trim(), 12)?.into_iter();
    let shown = found
        .filter(|party| party.kind == PartyKind::Group || party.id != mine)
        .map(|party| PartyRow {
            kind: match party.kind {
                PartyKind::User => "user".to_owned(),
                PartyKind::Group => "group".to_owned(),
            },
            id: party.id,
            name: party.name,
        });
    Ok(shown.collect())
}
