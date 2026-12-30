use acloud::prelude::*;

use crate::context::Caller;

pub fn near(caller: &Caller) -> Result<Vec<String>> {
    let rows: Vec<(String,)> = acloud::db::statement(
        r#"SELECT DISTINCT o."person" FROM "membership" m
            JOIN "conversation" t ON t."room" = m."room" AND t."encrypted"
            JOIN "membership" o ON o."room" = m."room" AND o."state" IN ('join', 'invite')
            WHERE m."person" = $1 AND m."state" = 'join'"#,
    )
    .bind(caller.id.clone())
    .rows()?;
    Ok(rows.into_iter().map(|(person,)| person).collect())
}

pub fn reachable(caller: &Caller, people: &[String]) -> Result<Vec<String>> {
    let rows: Vec<(String,)> = acloud::db::statement(
        r#"SELECT p.person FROM jsonb_array_elements_text($2::jsonb) AS p(person)
            WHERE p.person = $1 OR EXISTS (SELECT 1 FROM "membership" m
                JOIN "conversation" t ON t."room" = m."room" AND t."encrypted"
                JOIN "membership" o ON o."room" = m."room" AND o."state" IN ('join', 'invite')
                WHERE m."person" = $1 AND m."state" IN ('join', 'invite') AND o."person" = p.person)
            ORDER BY p.person"#,
    )
    .bind(caller.id.clone())
    .bind(Json(people.to_vec()))
    .rows()?;
    Ok(rows.into_iter().map(|(person,)| person).collect())
}

pub fn rooms_with(node: &str, after: &str, most: usize) -> Result<Vec<String>> {
    let rows: Vec<(String,)> =
        acloud::db::statement(r#"SELECT DISTINCT "room" FROM "said" WHERE "node" = $1 AND "room" > $2 ORDER BY "room" LIMIT $3"#)
            .bind(node.to_owned())
            .bind(after.to_owned())
            .bind(i64::try_from(most).map_err(Error::internal)?)
            .rows()?;
    Ok(rows.into_iter().map(|(room,)| room).collect())
}

pub fn may_read(caller: &Caller, blob: &str) -> Result<bool> {
    let found: Option<(bool,)> = acloud::db::statement(
        r#"SELECT EXISTS (SELECT 1 FROM "said" s JOIN "membership" m ON m."room" = s."room"
            AND m."person" = $1 AND m."state" = 'join' AND s."position" >= m."since"
            WHERE s."blob" = $2 OR s."event" = (SELECT "event" FROM "brought" WHERE "blob" = $2))"#,
    )
    .bind(caller.id.clone())
    .bind(blob.to_owned())
    .one()?;
    Ok(found.is_some_and(|(is_seen,)| is_seen))
}
