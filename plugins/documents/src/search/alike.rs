use acloud::db::statement;
use acloud::prelude::*;

use crate::own::{Linked, own, with_names};
use crate::shelf::mine;
use crate::source::{fresh, still};

const LOOKED: i64 = 20;
const MOST: usize = 8;
const NEAR: f64 = 0.2;
const MARKED: i64 = 100;

type Row = (i64, Option<i64>, String, String, String, Option<i64>);

const ALIKE: &str = concat!(
    mine!(),
    r#", "all" AS (SELECT count(*) AS "many" FROM "mine"),
    "known" AS (SELECT m."id", t.one::bigint AS "one" FROM "mine" m JOIN "paper" w ON w."id" = m."paper"
                CROSS JOIN LATERAL jsonb_array_elements_text(w."traits") AS t(one)),
    "rare" AS (SELECT "one", power((1 + (SELECT "many" FROM "all"))::float8 / (1 + count(*)), 0.65) AS "weight"
               FROM "known" GROUP BY "one"),
    "long" AS (SELECT k."id", sqrt(sum(r."weight")) AS "long"
               FROM "known" k JOIN "rare" r ON r."one" = k."one" GROUP BY k."id"),
    "near" AS (SELECT k."id", sum(r."weight") AS "near"
               FROM "known" k JOIN "rare" r ON r."one" = k."one"
               WHERE k."id" <> $3 AND k."one" IN (SELECT "one" FROM "known" WHERE "id" = $3)
               GROUP BY k."id")
    SELECT m."id", m."mark", m."file", m."name", m."day", m."sender"
    FROM "near" n JOIN "long" g ON g."id" = n."id" JOIN "long" o ON o."id" = $3
    JOIN "mine" m ON m."id" = n."id" JOIN "mine" e ON e."id" = $3
    WHERE n."near" >= $4 * g."long" * o."long"
    ORDER BY n."near" / (g."long" * o."long")
                 + CASE WHEN m."sender" = e."sender" OR m."named" = e."named" THEN 0.2 ELSE 0 END
                 + CASE WHEN m."class" = e."class" OR m."kind" = e."kind" THEN 0.1 ELSE 0 END DESC,
             m."day" DESC, m."id" DESC LIMIT $5"#
);

fn near(person: &str, document: i64, most: i64) -> Result<Vec<Row>> {
    statement(ALIKE)
        .bind(person.to_owned())
        .bind(fresh())
        .bind(document)
        .bind(NEAR)
        .bind(most)
        .rows()
}

pub fn alike(document: i64) -> Result<Vec<Linked>> {
    let person = me()?.id;
    own(&person, document)?;
    let rows = near(&person, document, LOOKED)?;
    let files: Vec<String> = rows.iter().map(|row| row.2.clone()).collect();
    let open = still(None, &files)?;
    let rows = rows.into_iter().filter(|row| open.contains(&row.2));
    let found = rows
        .take(MOST)
        .map(|(id, _, _, name, date, sender)| Linked {
            field: 0,
            id,
            name,
            date,
            sender,
            named: None,
        });
    with_names(found.collect())
}

pub fn marks(person: &str, mark: i64) -> Result<Vec<i64>> {
    let found = statement(r#"SELECT "id" FROM "document" WHERE "person" = $1 AND "mark" = $2"#)
        .bind(person.to_owned())
        .bind(mark)
        .one::<(i64,)>()?;
    let Some((document,)) = found else {
        return Ok(vec![-1]);
    };
    if own(person, document).is_err() {
        return Ok(vec![-1]);
    }
    let rows = near(person, document, MARKED)?;
    let marks: Vec<i64> = rows.into_iter().filter_map(|row| row.1).collect();
    Ok(if marks.is_empty() { vec![-1] } else { marks })
}
