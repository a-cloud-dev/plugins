use acloud::prelude::*;

use crate::context::Caller;
use crate::shelves::named;
use crate::tables::{NewTag, Tag};
use crate::writing::{EVERYBODY, holds_name};
use crate::{live, teams};

const MOST_TAGS: usize = 50;

#[data]
pub struct TagView {
    pub id: Id,
    pub name: String,
    pub people: Vec<String>,
}

#[data]
#[derive(Clone)]
pub struct TagLine {
    pub name: String,
    pub mine: bool,
}

#[data]
pub struct WantedTag {
    pub name: String,
    pub people: Vec<String>,
}

pub fn of_team(caller: &Caller, team: Id) -> Result<Vec<TagView>> {
    teams::mate(caller, team)?;
    let found: Vec<(Id, String, Json<Vec<String>>)> = acloud::db::statement(
        r#"SELECT g."id", g."name", coalesce(jsonb_agg(m."person" ORDER BY m."name")
                FILTER (WHERE m."id" IS NOT NULL), '[]'::jsonb)
            FROM "tag" g LEFT JOIN "tagged" d ON d."tag" = g."id" LEFT JOIN "teammate" m ON m."id" = d."mate"
            WHERE g."team" = $1 GROUP BY g."id", g."name" ORDER BY lower(g."name")"#,
    )
    .bind(team)
    .rows()?;
    Ok(found
        .into_iter()
        .map(|(id, name, people)| TagView {
            id,
            name,
            people: people.0,
        })
        .collect())
}

fn called(room: &str) -> Result<Vec<(String, Json<Vec<String>>)>> {
    acloud::db::statement(
        r#"SELECT g."name", jsonb_agg(m."person") FROM "channel" c JOIN "tag" g ON g."team" = c."team"
            JOIN "tagged" d ON d."tag" = g."id" JOIN "teammate" m ON m."id" = d."mate"
            WHERE c."room" = $1 GROUP BY g."id", g."name" ORDER BY lower(g."name")"#,
    )
    .bind(room.to_owned())
    .rows()
}

pub fn of_room(caller: &Caller, room: &str) -> Result<Vec<TagLine>> {
    Ok(called(room)?
        .into_iter()
        .map(|(name, people)| TagLine {
            name,
            mine: people.0.contains(&caller.id),
        })
        .collect())
}

pub fn mentioned(room: &str, text: &str) -> Result<Vec<String>> {
    if !text.contains('@') {
        return Ok(Vec::new());
    }
    Ok(called(room)?
        .into_iter()
        .filter(|(name, _)| holds_name(text, &format!("@{name}")))
        .flat_map(|(_, people)| people.0)
        .collect())
}

fn fitting(team: Id, own: Option<Id>, typed: &str) -> Result<String> {
    let name = named(typed.trim().trim_start_matches('@'))?;
    let lowered = name.to_lowercase();
    if name.contains('@') || EVERYBODY.contains(&format!("@{lowered}").as_str()) {
        return Err(Error::invalid("problem.tagName"));
    }
    let known = Tag::query().filter(Tag::TEAM.eq(team)).all()?;
    let is_taken = known
        .iter()
        .any(|tag| Some(tag.id) != own && tag.name.to_lowercase() == lowered);
    if is_taken {
        return Err(Error::conflict("problem.tagTaken"));
    }
    if own.is_none() && known.len() >= MOST_TAGS {
        return Err(Error::conflict("problem.tooMany"));
    }
    Ok(name)
}

fn fill(tag: Id, team: Id, people: &[String]) -> Result<()> {
    acloud::db::statement(r#"DELETE FROM "tagged" WHERE "tag" = $1"#)
        .bind(tag)
        .execute()?;
    acloud::db::statement(
        r#"INSERT INTO "tagged" ("tag", "mate") SELECT $1, "id" FROM "teammate" WHERE "team" = $2
            AND "person" = ANY(ARRAY(SELECT jsonb_array_elements_text($3::jsonb)))"#,
    )
    .bind(tag)
    .bind(team)
    .bind(Json(people.to_vec()))
    .execute()
    .map(drop)
}

pub fn save(caller: &Caller, team: Id, own: Option<Id>, wanted: &WantedTag) -> Result<()> {
    teams::owned(caller, team)?;
    let name = fitting(team, own, &wanted.name)?;
    if wanted.people.is_empty() {
        return Err(Error::invalid("problem.nobody"));
    }
    let tag = match own {
        None => Tag::insert(NewTag { team, name })?,
        Some(id) => Tag {
            name,
            ..one(team, id)?
        }
        .update()?,
    };
    fill(tag.id, team, &wanted.people)?;
    live::inboxes_changed(&teams::everybody(team)?)
}

fn one(team: Id, id: Id) -> Result<Tag> {
    Tag::query()
        .filter(Tag::ID.eq(id))
        .filter(Tag::TEAM.eq(team))
        .first()?
        .ok_or_else(Error::not_found)
}

pub fn drop_one(caller: &Caller, team: Id, id: Id) -> Result<()> {
    teams::owned(caller, team)?;
    Tag::delete(one(team, id)?.id)?;
    live::inboxes_changed(&teams::everybody(team)?)
}
