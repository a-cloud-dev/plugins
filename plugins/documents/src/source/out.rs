use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;

use super::reach::REACH;
use super::walk::Found;
use super::{drop_unheld, look_again};

pub fn take_out(source: i64, person: &str) -> Result<()> {
    statement(
        r#"UPDATE "document" SET "place" = 0, "lost" = $3
           FROM "place" p JOIN "source" s ON s."id" = p."source", "paper" w, "source" r
           WHERE p."id" IN ("document"."place", -"document"."place") AND w."id" = "document"."paper"
             AND s."id" = $1 AND "document"."person" = $2 AND s."folder" <> $4
             AND r."person" = $2 AND r."folder" = $4 AND NOT r."is_out"
             AND right(lower(w."name"), 4) = '.pdf'"#,
    )
    .bind(source)
    .bind(person.to_owned())
    .bind(Timestamp::now())
    .bind(REACH.to_owned())
    .execute()?;
    statement(
        r#"DELETE FROM "document" USING "place" WHERE "place"."id" IN ("document"."place", -"document"."place")
           AND "place"."source" = $1 AND "document"."person" = $2"#,
    )
    .bind(source)
    .bind(person.to_owned())
    .execute()?;
    statement(
        r#"UPDATE "source" SET "is_out" = true, "is_open" = false, "walked" = coalesce("walked", $3)
           WHERE "id" = $1 AND "person" = $2"#,
    )
    .bind(source)
    .bind(person.to_owned())
    .bind(Timestamp::now())
    .execute()?;
    look_again()?;
    drop_unheld()
}

fn note_unknown() -> Result<()> {
    let granted = files::granted()?;
    let pairs: Vec<[String; 2]> = granted
        .iter()
        .map(|grant| [grant.folder.id.clone(), grant.person.clone()])
        .collect();
    let unknown: Vec<(i64,)> = statement(
        r#"SELECT g.at FROM jsonb_array_elements($1) WITH ORDINALITY AS g(pair, at)
           WHERE NOT EXISTS (SELECT 1 FROM "place" p
               WHERE p."folder" = g.pair->>0 AND p."person" = g.pair->>1)"#,
    )
    .bind(Json(pairs))
    .rows()?;
    for (at,) in unknown {
        let at = usize::try_from(at - 1).unwrap_or_default();
        if let Some(grant) = granted.get(at) {
            note(&grant.folder, &grant.person)?;
        }
    }
    Ok(())
}

fn note(folder: &files::Entry, person: &str) -> Result<()> {
    let noted = statement(
        r#"INSERT INTO "source" ("person", "folder", "name", "run", "is_open", "due", "walked",
                                 "is_out")
           VALUES ($1, $2, $3, 0, false, $4, $4, true)
           ON CONFLICT ("person", "folder") DO NOTHING RETURNING "id""#,
    )
    .bind(person.to_owned())
    .bind(folder.id.clone())
    .bind(folder.name.clone())
    .bind(Timestamp::now())
    .one::<(i64,)>()?;
    let Some((source,)) = noted else {
        return Ok(());
    };
    let place = Found {
        source,
        person,
        parent: None,
        run: 0,
    };
    place.keep(folder, &folder.name)
}

pub fn is_mixed(folder: &str, parent: Option<&str>, person: &str) -> Result<bool> {
    note_unknown()?;
    let mixed = statement(
        r#"SELECT EXISTS (SELECT 1 FROM "place" WHERE "folder" = $1 AND "person" <> $3)
               OR EXISTS (SELECT 1 FROM "place" WHERE "folder" = $2 AND "person" = $3 AND "mixed")
               OR EXISTS (SELECT 1 FROM "source" WHERE "person" <> $3 AND "walked" IS NULL)"#,
    )
    .bind(folder.to_owned())
    .bind(parent.unwrap_or_default().to_owned())
    .bind(person.to_owned())
    .one::<(bool,)>()?;
    Ok(mixed.is_none_or(|(mixed,)| mixed))
}
