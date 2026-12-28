use acloud::prelude::*;

use crate::context::Caller;

pub fn of(people: &[String]) -> Result<Vec<(String, String)>> {
    let found = acloud::people(people)?;
    if found.len() < people.len() {
        return Err(Error::not_found());
    }
    Ok(found
        .into_iter()
        .map(|person| (person.id, person.name))
        .collect())
}

pub fn keep(caller: &Caller) -> Result<()> {
    acloud::db::statement(
        r#"UPDATE "membership" SET "name" = $2 WHERE "person" = $1 AND "name" <> $2"#,
    )
    .bind(caller.id.clone())
    .bind(caller.name.clone())
    .execute()
    .map(drop)
}

pub fn others(caller: &Caller, rooms: &[String]) -> Result<Vec<(String, String, String)>> {
    acloud::db::statement(
        r#"SELECT o."room", o."person", o."name"
            FROM (SELECT jsonb_array_elements_text($2::jsonb) AS "room") wanted
            CROSS JOIN LATERAL (SELECT m."id", m."room", m."person", m."name" FROM "membership" m
                WHERE m."room" = wanted."room" AND m."person" <> $1 AND m."state" IN ('join', 'invite')
                ORDER BY m."id" LIMIT 3) o
            ORDER BY o."id""#,
    )
    .bind(caller.id.clone())
    .bind(Json(rooms.to_vec()))
    .rows()
}

pub fn partners(caller: &Caller) -> Result<Vec<String>> {
    let found: Vec<(String,)> = acloud::db::statement(
        r#"SELECT o."person" FROM "membership" m
            JOIN "conversation" t ON t."room" = m."room" AND t."kind" = 'dm'
            JOIN "membership" o ON o."room" = m."room" AND o."person" <> m."person" AND o."state" = 'join'
            WHERE m."person" = $1 AND m."state" = 'join' ORDER BY t."heard" DESC LIMIT 200"#,
    )
    .bind(caller.id.clone())
    .rows()?;
    Ok(found.into_iter().map(|(person,)| person).collect())
}

pub fn together(caller: &Caller, all: &[String]) -> Result<Vec<String>> {
    let found: Vec<(String,)> = acloud::db::statement(
        r#"SELECT m."room" FROM "membership" m
            JOIN "conversation" t ON t."room" = m."room"
            CROSS JOIN LATERAL (SELECT count(*) AS "count",
                    bool_and("person" IN (SELECT jsonb_array_elements_text($2::jsonb))) AS "known"
                FROM (SELECT o."person" FROM "membership" o
                    WHERE o."room" = m."room" AND o."state" IN ('join', 'invite')
                    LIMIT jsonb_array_length($2::jsonb) + 1) few) seated
            WHERE m."person" = $1 AND m."state" = 'join'
                AND seated."known" AND seated."count" = jsonb_array_length($2::jsonb)
            ORDER BY t."heard" DESC LIMIT 50"#,
    )
    .bind(caller.id.clone())
    .bind(Json(all.to_vec()))
    .rows()?;
    Ok(found.into_iter().map(|(room,)| room).collect())
}
