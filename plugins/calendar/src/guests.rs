use acloud::prelude::*;
use acloud::{Timestamp, db};

const FOUND: i64 = 20;

pub fn remember(guests: &[(String, String)]) -> Result<()> {
    let person = me()?.id;
    let at = Timestamp::now().unix_seconds();
    for (address, name) in guests {
        let name = if name.eq_ignore_ascii_case(address) {
            ""
        } else {
            name
        };
        db::statement(
            r#"INSERT INTO "invited" ("person", "address", "name", "at") VALUES ($1, $2, $3, $4)
               ON CONFLICT ("tenant", "person", "address") DO UPDATE
               SET "at" = $4, "name" = CASE WHEN $3 = '' THEN "invited"."name" ELSE $3 END"#,
        )
        .bind(person.clone())
        .bind(address.to_lowercase())
        .bind(name.to_owned())
        .bind(at)
        .execute()?;
    }
    Ok(())
}

pub fn invited_before(text: &str) -> Result<Vec<(String, String)>> {
    let wanted: String = text
        .to_lowercase()
        .chars()
        .flat_map(|one| {
            let is_special = matches!(one, '%' | '_' | '\\');
            is_special.then_some('\\').into_iter().chain([one])
        })
        .collect();
    db::statement(
        r#"SELECT "address", "name" FROM "invited"
           WHERE "person" = $1 AND ("address" LIKE $2 OR lower("name") LIKE $2)
           ORDER BY "at" DESC, "id" LIMIT $3"#,
    )
    .bind(me()?.id)
    .bind(format!("%{wanted}%"))
    .bind(FOUND)
    .rows()
}

pub fn forget(person: &str) -> Result<()> {
    db::statement(r#"DELETE FROM "invited" WHERE "person" = $1"#)
        .bind(person.to_owned())
        .execute()
        .map(drop)
}
