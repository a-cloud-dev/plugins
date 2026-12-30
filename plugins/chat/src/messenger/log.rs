use std::collections::BTreeSet;

use acloud::Uuid;
use acloud::blobs::Blob;
use acloud::prelude::*;

use super::tables::{Mention, NewMention, NewSaid, Said};
use super::tally::Numbers;
use crate::live;

#[derive(Clone, Default)]
pub struct Fresh {
    pub room: String,
    pub person: String,
    pub kind: &'static str,
    pub emote: bool,
    pub whom: Option<String>,
    pub text: String,
    pub file: Option<Blob>,
    pub node: Option<String>,
    pub shown: bool,
    pub root: Option<String>,
    pub quoted: Option<String>,
    pub about: Option<String>,
    pub key: Option<String>,
    pub mentions: Vec<String>,
}

pub struct Placed {
    pub event: String,
    pub position: i64,
}

impl Fresh {
    fn row(&self, placed: &Placed, at: Timestamp) -> NewSaid {
        NewSaid {
            position: placed.position,
            event: placed.event.clone(),
            room: self.room.clone(),
            person: self.person.clone(),
            kind: self.kind.to_owned(),
            emote: self.emote,
            whom: self.whom.clone(),
            text: self.text.clone(),
            blob: self.file.as_ref().map(|blob| blob.id.clone()),
            file: self.file.clone().map(Json),
            node: self.node.clone(),
            shown: self.shown,
            root: self.root.clone(),
            quoted: self.quoted.clone(),
            about: self.about.clone(),
            replies: 0,
            edited: false,
            redacted: false,
            key: self.key.clone(),
            at,
        }
    }
}

pub fn new_id() -> String {
    Uuid::random().to_string().replace('-', "")
}

pub fn append(numbers: &mut Numbers, fresh: &[Fresh]) -> Result<Vec<Placed>> {
    let now = Timestamp::now();
    let placed: Vec<Placed> = fresh
        .iter()
        .map(|_| Placed {
            event: new_id(),
            position: numbers.take(),
        })
        .collect();
    let rows = fresh.iter().zip(&placed);
    Said::insert_all(rows.map(|(one, at)| one.row(at, now)).collect::<Vec<_>>())?;
    let mentions: Vec<NewMention> = fresh.iter().zip(&placed).flat_map(mentioned).collect();
    if !mentions.is_empty() {
        Mention::insert_all(mentions)?;
    }
    for one in fresh {
        if one.shown || one.root.is_some() {
            moved(&one.room, now)?;
        }
    }
    Ok(placed)
}

fn mentioned((fresh, placed): (&Fresh, &Placed)) -> Vec<NewMention> {
    let people: BTreeSet<&String> = fresh.mentions.iter().collect();
    people
        .into_iter()
        .filter(|person| **person != fresh.person)
        .map(|person| NewMention {
            event: placed.event.clone(),
            room: fresh.room.clone(),
            person: person.clone(),
            position: placed.position,
        })
        .collect()
}

fn moved(room: &str, now: Timestamp) -> Result<()> {
    acloud::db::statement(r#"UPDATE "conversation" SET "heard" = $2 WHERE "room" = $1"#)
        .bind(room.to_owned())
        .bind(now)
        .execute()
        .map(drop)
}

pub fn known(person: &str, key: &str) -> Result<Option<String>> {
    let found: Option<(String,)> =
        acloud::db::statement(r#"SELECT "event" FROM "said" WHERE "person" = $1 AND "key" = $2"#)
            .bind(person.to_owned())
            .bind(key.to_owned())
            .one()?;
    Ok(found.map(|(event,)| event))
}

pub fn announce(room: &str) -> Result<()> {
    announce_all(&[room.to_owned()], None)
}

pub fn announce_all(rooms: &[String], gone: Option<&str>) -> Result<()> {
    if rooms.is_empty() {
        return Ok(());
    }
    let found: Vec<(String,)> = acloud::db::statement(
        r#"SELECT DISTINCT "person" FROM "membership" WHERE "state" IN ('join', 'invite')
            AND "room" = ANY(ARRAY(SELECT jsonb_array_elements_text($1::jsonb))) LIMIT 1000"#,
    )
    .bind(Json(rooms.to_vec()))
    .rows()?;
    let mut people: Vec<String> = found.into_iter().map(|(person,)| person).collect();
    people.extend(gone.map(str::to_owned));
    live::inboxes_changed(&people)?;
    rooms.iter().try_for_each(|room| live::room_changed(room))
}
