use acloud::db::statement;
use acloud::prelude::*;

use super::reach::REACH;
use super::sight::still;

const AT_ONCE: i64 = 200;
const LOOKED_AT: i64 = 500;

fn roots(person: &str) -> Result<Vec<String>> {
    let roots: Vec<(String,)> = statement(
        r#"SELECT "folder" FROM "source" WHERE "person" = $1 AND NOT "is_out"
           ORDER BY "id" LIMIT $2"#,
    )
    .bind(person.to_owned())
    .bind(AT_ONCE)
    .rows()?;
    Ok(roots.into_iter().map(|(folder,)| folder).collect())
}

fn some_files(person: &str) -> Result<Vec<String>> {
    let files: Vec<(String,)> = statement(
        r#"SELECT w."file" FROM "document" d JOIN "paper" w ON w."id" = d."paper"
           WHERE d."person" = $1 ORDER BY d."lost" DESC NULLS FIRST LIMIT $2"#,
    )
    .bind(person.to_owned())
    .bind(LOOKED_AT)
    .rows()?;
    Ok(files.into_iter().map(|(file,)| file).collect())
}

fn is_shut_out(person: &str) -> Result<bool> {
    let (reached, folders): (Vec<_>, Vec<_>) = roots(person)?
        .into_iter()
        .partition(|folder| folder == REACH);
    if reached.is_empty() && folders.is_empty() {
        return Ok(true);
    }
    if !still(Some(person), &folders)?.is_empty() {
        return Ok(false);
    }
    Ok(reached.is_empty() || still(Some(person), &some_files(person)?)?.is_empty())
}

pub fn forget_lost(before: Timestamp) -> Result<()> {
    let another_order = Timestamp::now().unix_micros().to_string();
    let people: Vec<(String,)> = statement(
        r#"SELECT "person" FROM "document" WHERE "place" = 0 AND "lost" < $1
           GROUP BY "person" ORDER BY md5(concat("person", $3)) LIMIT $2"#,
    )
    .bind(before)
    .bind(AT_ONCE)
    .bind(another_order)
    .rows()?;
    for (person,) in people {
        let is_shut_out = match is_shut_out(&person) {
            Ok(is_shut_out) => is_shut_out,
            Err(error) => {
                acloud::log::warn!("lost notes are looked at later: {:?}", error.kind());
                continue;
            }
        };
        if is_shut_out {
            statement(
                r#"UPDATE "document" SET "lost" = $2
                   WHERE "person" = $1 AND "place" = 0 AND "lost" IS NOT NULL"#,
            )
            .bind(person)
            .bind(Timestamp::now())
            .execute()?;
        } else {
            statement(
                r#"DELETE FROM "document" WHERE "person" = $1 AND "place" = 0 AND "lost" < $2"#,
            )
            .bind(person)
            .bind(before)
            .execute()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use acloud::db::statement;
    use acloud::http::Method;
    use acloud::prelude::*;
    use acloud::serde_json::json;
    use acloud::testing::TestApp;

    use super::forget_lost;

    fn lost(person: &str, folder: &str) -> Result<()> {
        statement(
            r#"INSERT INTO "source" ("person", "folder", "name", "run", "is_open", "due", "is_out")
               VALUES ($1, $2, 'Letters', 1, false, $3, false)
               ON CONFLICT ("person", "folder") DO NOTHING"#,
        )
        .bind(person.to_owned())
        .bind(folder.to_owned())
        .bind(Timestamp::now())
        .execute()?;
        statement(
            r#"INSERT INTO "document" ("person", "paper", "place", "run", "added", "lost",
                                       "is_stale", "settled")
               SELECT $1, "id", 0, 1, $2, $2, false, '' FROM "paper""#,
        )
        .bind(person.to_owned())
        .bind(Timestamp::from_unix_seconds(0))
        .execute()
        .map(|_| ())
    }

    #[test]
    fn one_person_who_cannot_be_asked_about_stops_nobody_behind() -> Result<()> {
        let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
        let folder = app.stand_ins().add_folder(None, "Letters");
        app.stand_ins().give_file("1", &folder, false);
        app.visit(Method::Post, "/folders", &json!({ "folder": folder }));
        let left = app.run(|| {
            statement(
                r#"INSERT INTO "paper" ("file", "version", "name", "folded", "size", "changed",
                                        "state", "turn", "due", "tries", "pages", "told", "wordless")
                   VALUES ('gone', '1', 'a.pdf', 'a.pdf', 1, $1, 'done', 0, $1, 0, 1, 99, false)"#,
            )
            .bind(Timestamp::now())
            .execute()?;
            for person in ["0", "1", "2"] {
                lost(person, &folder)?;
            }
            forget_lost(Timestamp::now())?;
            statement(r#"SELECT "person" FROM "document" ORDER BY "person""#).rows::<(String,)>()
        })?;

        assert_eq!(left, [("0".to_owned(),), ("2".to_owned(),)]);
        Ok(())
    }
}
