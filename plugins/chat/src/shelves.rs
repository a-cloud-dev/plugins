use acloud::prelude::*;

use crate::context::{Caller, shortened};
use crate::live;
use crate::shelf::own_shelf;
use crate::tables::{NewShelf, Shelf};

const MOST_SHELVES: i64 = 50;

pub fn named(typed: &str) -> Result<String> {
    let name = shortened(typed, 60);
    if name.is_empty() {
        return Err(Error::invalid("problem.name"));
    }
    Ok(name)
}

pub fn add(caller: &Caller, name: &str) -> Result<Id> {
    let known = Shelf::query()
        .filter(Shelf::PERSON.eq(caller.id.as_str()))
        .count()?;
    if known >= MOST_SHELVES {
        return Err(Error::conflict("problem.tooMany"));
    }
    let shelf = Shelf::insert(NewShelf {
        person: caller.id.clone(),
        name: named(name)?,
        position: i32::try_from(known).unwrap_or(i32::MAX),
    })?;
    live::inbox_changed(&caller.id)?;
    Ok(shelf.id)
}

pub fn rename(caller: &Caller, id: Id, name: &str) -> Result<()> {
    let shelf = own_shelf(caller, id)?;
    Shelf {
        name: named(name)?,
        ..shelf
    }
    .update()?;
    live::inbox_changed(&caller.id)
}

pub fn remove(caller: &Caller, id: Id) -> Result<()> {
    own_shelf(caller, id)?;
    acloud::db::statement(r#"UPDATE "placement" SET "shelf" = NULL WHERE "shelf" = $1"#)
        .bind(id)
        .execute()?;
    Shelf::delete(id)?;
    live::inbox_changed(&caller.id)
}
