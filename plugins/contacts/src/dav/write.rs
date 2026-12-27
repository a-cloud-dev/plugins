use acloud_dav::{Answer, CARDDAV, Change, Refusal, Saved, Transfer, When, names};

use super::books::{Library, is_shared_name};
use super::entries::DESCRIPTION;
use super::fault::too_large;
use super::tree::take;
use crate::shelf::{self, Condition, Face, Kept, LARGEST_CARD};
use crate::text::cut;

const LONGEST: usize = 200;
const LONGEST_NAME: usize = 250;

fn condition(when: When) -> Condition {
    match when {
        When::Always => Condition::None,
        When::Absent => Condition::Absent,
        When::Present => Condition::Present,
        When::Unchanged(tag) => Condition::Etag(tag),
    }
}

fn saved(kept: Kept) -> Saved {
    let saved = if kept.is_new {
        Saved::created(kept.etag)
    } else {
        Saved::replaced(kept.etag)
    };
    if kept.is_as_sent {
        saved
    } else {
        saved.changed()
    }
}

/// Why something that is no contact in a book cannot be used as one.
pub fn outside(path: &[&str]) -> Refusal {
    let refused = Refusal::not_allowed("Contacts live inside an address book");
    match path {
        [book] => take(book).map_or_else(|refusal| refusal, |_| refused),
        _ => refused,
    }
}

fn check_name(name: &str) -> Answer<()> {
    let is_plain = name.len() <= LONGEST_NAME && !name.contains(char::is_control);
    if is_plain {
        return Ok(());
    }
    Err(Refusal::bad_request("The name of the contact is too long"))
}

pub fn put(path: &[&str], body: &[u8], when: When) -> Answer<Saved> {
    let [book, card] = path else {
        return Err(outside(path));
    };
    check_name(card)?;
    if body.len() > LARGEST_CARD {
        return Err(too_large());
    }
    let data = std::str::from_utf8(body)
        .map_err(|_| Refusal::bad_request("The request body is not UTF-8"))?
        .to_owned();
    let book = take(book)?;
    let done = shelf::put(&book.shelf, card, data, &condition(when))?;
    Ok(saved(done))
}

pub fn delete(path: &[&str], when: When) -> Answer<()> {
    let (name, card) = match path {
        [name] => (name, None),
        [name, card] => (name, Some(card)),
        _ => return Err(Refusal::not_allowed("The home cannot be deleted")),
    };
    let book = take(name)?;
    match card {
        Some(card) => shelf::remove(&book.shelf, card, &condition(when))?,
        None if book.is_own() => shelf::delete(&book.shelf)?,
        None => shelf::leave(&book.shelf).map_err(|error| match error.kind() {
            acloud::ErrorKind::Invalid => Refusal::forbidden(error.message()),
            _ => error.into(),
        })?,
    }
    Ok(())
}

pub fn transfer(from: &[&str], to: &[&str], how: Transfer) -> Answer<Saved> {
    let [from, uri] = from else {
        return Err(Refusal::not_allowed("Only contacts can be copied or moved"));
    };
    let [to, new_uri] = to else {
        let reason = "The destination must be a contact in an address book";
        return Err(Refusal::bad_request(reason));
    };
    if is_shared_name(from) || is_shared_name(to) {
        let reason = "Contacts cannot be copied or moved to or from shared address books";
        return Err(Refusal::forbidden(reason));
    }
    check_name(new_uri)?;
    let library = Library::open()?;
    let missing = |_| Refusal::conflict("The destination address book does not exist");
    let done = shelf::transfer(&shelf::Transfer {
        from: &library.find(from)?.shelf,
        uri,
        to: &library.find(to).map_err(missing)?.shelf,
        new_uri,
        is_move: how.is_move,
        may_replace: how.overwrite,
    })?;
    Ok(saved(done))
}

fn apply(face: &mut Face, change: &Change<'_>) -> bool {
    let text = cut(&change.text(), LONGEST).to_owned();
    if change.is(names::DISPLAY_NAME) {
        if !text.is_empty() {
            face.name = text;
        }
    } else if change.is(DESCRIPTION) {
        face.description = text;
    } else {
        return false;
    }
    true
}

fn declares_book(changes: &[Change<'_>]) -> bool {
    changes.iter().any(|change| {
        change.is(names::RESOURCE_TYPE) && change.element.child(CARDDAV, "addressbook").is_some()
    })
}

pub fn make(path: &[&str], changes: &[Change<'_>]) -> Answer<()> {
    let [name] = path else {
        let reason = "Address books live directly below the home";
        return Err(Refusal::not_allowed(reason));
    };
    if !declares_book(changes) {
        let reason = "Only address books can be created here";
        return Err(Refusal::forbidden(reason));
    }
    if is_shared_name(name) || name.len() > LONGEST_NAME || name.contains(char::is_control) {
        let reason = "An address book cannot have this name";
        return Err(Refusal::forbidden(reason));
    }
    let mut face = Face::from(cut(name, LONGEST));
    for change in changes {
        apply(&mut face, change);
    }
    shelf::create_at(name, face)?;
    Ok(())
}

pub fn change(path: &[&str], changes: &[Change<'_>]) -> Answer<Vec<bool>> {
    let [name] = path else {
        let reason = "Only address books have properties to change";
        return Err(Refusal::forbidden(reason));
    };
    let book = take(name)?;
    let mut face = Face {
        name: book.shelf.name.clone(),
        description: book.shelf.description.clone(),
        colour: book.shelf.colour.clone(),
    };
    let made: Vec<bool> = changes.iter().map(|one| apply(&mut face, one)).collect();
    if made.iter().all(|done| *done) {
        shelf::update(&book.shelf, face)?;
    }
    Ok(made)
}
