use std::time::Duration;

use acloud::ErrorKind;
use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{json, to_string};
use acloud::sharing::Right;

use crate::tables::{Restriction, Space, WikiPage};

const MOST_LOCKS: usize = 9;
const PRESENT: Duration = Duration::from_secs(100);

#[acloud::resource("be", "share", to_see = "be")]
pub struct Author;

#[acloud::resource("share", to_see = "share", live(guarded))]
#[derive(Table)]
pub struct Room {
    pub id: Id,
    #[unique]
    #[references(WikiPage, on_delete = cascade)]
    pub page: Id,
    pub locks: String,
    pub saved: i64,
    pub opened_at: Timestamp,
}

#[derive(Table)]
#[table(unique(room, person))]
pub struct Presence {
    pub id: Id,
    #[references(Room, on_delete = cascade)]
    pub room: Id,
    #[person(goes)]
    pub person: String,
    pub seen_at: Timestamp,
}

struct Locks {
    text: String,
    is_private: bool,
    restrictions: Vec<Id>,
}

impl Locks {
    fn of(page: &WikiPage) -> Result<Option<Self>> {
        if page.published.is_none() {
            return Ok(Some(Self {
                text: to_string(&json!([page.space, page.owner, "author"]))?,
                is_private: true,
                restrictions: Vec::new(),
            }));
        }
        let rows: Vec<(Id,)> = statement(
            "SELECT DISTINCT ON (r.page) r.id FROM guard g JOIN restriction r ON r.id = g.restriction
             WHERE g.page = $1 ORDER BY r.page, r.kind",
        )
        .bind(page.id)
        .rows()?;
        let restrictions: Vec<Id> = rows.into_iter().map(|(id,)| id).collect();
        if restrictions.len() > MOST_LOCKS {
            return Ok(None);
        }
        let text = to_string(&json!([page.space, page.owner, restrictions]))?;
        Ok(Some(Self {
            text,
            is_private: false,
            restrictions,
        }))
    }

    fn set(&self, room: Id, page: &WikiPage) -> Result<()> {
        let space = Space::item(page.space);
        let mut keys = vec![space.right("share")];
        if !self.restrictions.is_empty() {
            keys.extend(author(&page.owner)?);
        }
        let item = Room::item(room);
        let mut guard = item.live().guard().require(&[space.right("edit")]);
        if self.is_private {
            let alone = author(&page.owner)?.ok_or_else(Error::not_found)?;
            guard = guard.require(&[alone]);
        }
        for restriction in &self.restrictions {
            let mut one_of = vec![Restriction::item(*restriction).right("view")];
            one_of.extend(keys.iter().cloned());
            guard = guard.require(&one_of);
        }
        guard.set()
    }
}

fn author(person: &str) -> Result<Option<Right>> {
    let item = Author::item(person);
    let grantee = Grantee::User(person.to_owned());
    match item.register_shared(&[(grantee, &["be", "share"])]) {
        Err(error) if error.kind() == ErrorKind::Invalid => Ok(None),
        Err(error) if error.kind() != ErrorKind::Conflict => Err(error),
        _ => Ok(Some(item.right("be"))),
    }
}

pub fn of(page: Id) -> Result<Option<Room>> {
    Room::query().filter(Room::PAGE.eq(page)).first()
}

pub fn open(page: &WikiPage) -> Result<Option<(Room, bool)>> {
    if let Some(room) = of(page.id)? {
        return Ok(Some((room, false)));
    }
    let Some(locks) = Locks::of(page)? else {
        return Ok(None);
    };
    let made = statement(
        "INSERT INTO room (page, locks, saved, opened_at) VALUES ($1, $2, 0, $3) ON CONFLICT DO NOTHING",
    )
    .bind(page.id)
    .bind(locks.text.clone())
    .bind(Timestamp::now())
    .execute()?;
    let room = of(page.id)?.ok_or_else(Error::not_found)?;
    if made == 0 {
        return Ok(Some((room, false)));
    }
    Room::item(room.id).register_shared(&[(Grantee::Everyone, &["share"])])?;
    locks.set(room.id, page)?;
    Ok(Some((room, true)))
}

pub fn close(page: Id) -> Result<()> {
    let Some(room) = of(page)? else {
        return Ok(());
    };
    Room::delete(room.id)?;
    unregister(room.id)?;
    crate::live::draft_changed(page)
}

pub fn unregister(room: Id) -> Result<()> {
    let item = Room::item(room);
    match item.can("share") {
        Ok(true) => item.unregister(),
        Ok(false) => Ok(()),
        Err(error) if error.kind() == ErrorKind::Denied => Ok(()),
        Err(error) => Err(error),
    }
}

pub fn align(pages: &[Id]) -> Result<()> {
    let rows: Vec<(Id, Id, String)> = statement(
        "SELECT id, page, locks FROM room WHERE page = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))",
    )
    .bind(Json(json!(pages)))
    .rows()?;
    for (room, page, held) in rows {
        let page = WikiPage::get(page)?;
        let Some(locks) = Locks::of(&page)? else {
            close(page.id)?;
            continue;
        };
        if locks.text != held {
            locks.set(room, &page)?;
            statement("UPDATE room SET locks = $2 WHERE id = $1")
                .bind(room)
                .bind(locks.text)
                .execute()?;
        }
    }
    Ok(())
}

pub fn enter(room: Id, person: &str) -> Result<()> {
    let now = Timestamp::now();
    for text in [
        "UPDATE presence SET seen_at = $3 WHERE room = $1 AND person = $2",
        "INSERT INTO presence (room, person, seen_at) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
    ] {
        statement(text)
            .bind(room)
            .bind(person.to_owned())
            .bind(now)
            .execute()?;
    }
    Ok(())
}

pub fn note_saved(room: Id, version: i64) -> Result<()> {
    statement("UPDATE room SET saved = $2 WHERE id = $1")
        .bind(room)
        .bind(version)
        .execute()?;
    Ok(())
}

pub fn leave(room: Id, person: &str) -> Result<()> {
    statement("DELETE FROM presence WHERE room = $1 AND person = $2")
        .bind(room)
        .bind(person.to_owned())
        .execute()?;
    Ok(())
}

pub fn present(room: Id) -> Result<Vec<String>> {
    let rows: Vec<(String,)> =
        statement("SELECT person FROM presence WHERE room = $1 AND seen_at > $2 ORDER BY person")
            .bind(room)
            .bind(Timestamp::now().minus(PRESENT))
            .rows()?;
    Ok(rows.into_iter().map(|(person,)| person).collect())
}
