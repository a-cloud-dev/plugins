use acloud::directory::{self, PartyKind};
use acloud::prelude::*;

use crate::books::{Book, Books};
use crate::language::refuse;
use crate::shelf::{self, Face, Party, Right};
use crate::tally;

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

fn right_name(right: Right) -> &'static str {
    match right {
        Right::Unknown => "unknown",
        Right::View => "view",
        Right::Edit => "edit",
        Right::Manage => "manage",
        Right::Owner => "owner",
    }
}

fn right(name: &str) -> Result<Right> {
    match name {
        "view" => Ok(Right::View),
        "edit" => Ok(Right::Edit),
        "manage" => Ok(Right::Manage),
        _ => Err(Error::invalid("the right is view, edit or manage")),
    }
}

fn party(kind: &str, id: &str) -> Result<Party> {
    match kind {
        "user" => Ok(Party::User(id.to_owned())),
        "group" => Ok(Party::Group(id.to_owned())),
        "everyone" => Ok(Party::Everyone),
        _ => Err(Error::invalid("share with a person or a group")),
    }
}

fn manager<'a>(books: &'a Books, id: &str) -> Result<&'a Book> {
    let book = books.by_id(id)?;
    if book.held.right < Right::Manage {
        return Err(Error::denied());
    }
    Ok(book)
}

fn shares(book: &Book) -> Result<Vec<ShareRow>> {
    if book.held.right < Right::Manage {
        return Ok(Vec::new());
    }
    let rows = shelf::shares(&book.held)?.into_iter();
    let shown = rows.map(|share| {
        let (kind, party) = match share.party {
            Party::User(id) => ("user", id),
            Party::Group(id) => ("group", id),
            Party::Everyone => ("everyone", String::new()),
            Party::Unknown => ("unknown", String::new()),
        };
        ShareRow {
            id: share.id,
            kind: kind.to_owned(),
            party,
            name: share.name,
            role: right_name(share.right).to_owned(),
        }
    });
    Ok(shown.collect())
}

pub fn rows(books: &Books, with_shares: bool) -> Result<Vec<BookRow>> {
    let counted = tally::of(&books.mirrors(), &["all", "starred"])?;
    let shown = books.all.iter().map(|book| {
        let held = counted.iter().filter(|one| one.mirror == book.mirror);
        Ok(BookRow {
            id: book.held.id.clone(),
            name: book.held.name.clone(),
            description: book.held.description.clone(),
            colour: book.held.colour.clone(),
            role: right_name(book.held.right).to_owned(),
            owner: book.held.owner_name.clone(),
            usual: book.held.is_default,
            count: held.map(|one| one.count).sum(),
            shares: if with_shares {
                shares(book)?
            } else {
                Vec::new()
            },
        })
    });
    shown.collect()
}

fn face(input: &BookInput) -> Result<Face> {
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > MOST_NAME {
        return Err(refuse(
            "An address book needs a name of at most 100 characters",
            "Ein Adressbuch braucht einen Namen mit höchstens 100 Zeichen",
        ));
    }
    Ok(Face {
        name: name.to_owned(),
        description: input.description.trim().to_owned(),
        colour: if input.colour.is_empty() {
            COLOUR.to_owned()
        } else {
            input.colour.clone()
        },
    })
}

pub fn create(input: &BookInput) -> Result<String> {
    shelf::create(face(input)?)
}

pub fn update(books: &Books, id: &str, input: &BookInput) -> Result<()> {
    let book = manager(books, id)?;
    let mut face = face(input)?;
    if input.colour.is_empty() && !book.held.colour.is_empty() {
        face.colour.clone_from(&book.held.colour);
    }
    shelf::update(&book.held, face)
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
    shelf::delete(&book.held)?;
    acloud::db::statement("DELETE FROM mirror WHERE collection = $1")
        .bind(id.to_owned())
        .execute()?;
    Ok(())
}

pub fn grant(books: &Books, id: &str, input: &GrantInput) -> Result<()> {
    let book = manager(books, id)?;
    let party = party(&input.kind, &input.party)?;
    shelf::grant(&book.held, &party, right(&input.role)?)
}

pub fn revoke(books: &Books, id: &str, share: &str) -> Result<()> {
    shelf::revoke(&manager(books, id)?.held, share)
}

pub fn leave(books: &Books, id: &str) -> Result<()> {
    let book = books.by_id(id)?;
    match shelf::leave(&book.held) {
        Err(error) if error.kind() == acloud::ErrorKind::Denied && !book.is_own() => Err(refuse(
            "This address book is shared with a group or with everyone, not with you alone. Whoever shares it can change that",
            "Dieses Adressbuch ist für eine Gruppe oder für alle freigegeben, nicht für dich allein. Wer es freigibt, kann das ändern",
        )),
        other => other,
    }
}

pub fn parties(text: &str) -> Result<Vec<PartyRow>> {
    let mine = me()?.id;
    let found = directory::find(text.trim(), 12)?.into_iter();
    let shown = found.filter_map(|party| {
        let kind = match party.kind {
            PartyKind::User if party.id != mine => "user",
            PartyKind::Group => "group",
            _ => return None,
        };
        Some(PartyRow {
            kind: kind.to_owned(),
            id: party.id,
            name: party.name,
        })
    });
    Ok(shown.collect())
}
