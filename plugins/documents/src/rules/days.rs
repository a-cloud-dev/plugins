use acloud::db::statement;
use acloud::prelude::*;

pub fn wake() -> Result<bool> {
    let due = statement(
        r#"WITH "now" AS (SELECT "id", "person", "base", "zone", "days", "looked", "day_field",
                  to_char((now() AT TIME ZONE "zone") - interval '8 hours', 'YYYY-MM-DD') AS "today"
               FROM "rule" WHERE "moment" = 'day')
           SELECT "id", "person", "base", "zone", "today",
                  to_char(coalesce("looked", "today")::date - "days" * interval '1 day', 'YYYY-MM-DD'),
                  to_char("today"::date - "days" * interval '1 day', 'YYYY-MM-DD'), "day_field"
           FROM "now" WHERE "looked" IS NULL OR "looked" < "today" ORDER BY "id" LIMIT 1"#,
    )
    .one::<(i64, String, String, String, String, String, String, Option<i64>)>()?;
    let Some((rule, person, base, zone, today, after, last, field)) = due else {
        return Ok(false);
    };
    statement(
        r#"UPDATE "document" SET "is_stale" = true FROM "paper" w
           WHERE w."id" = "document"."paper" AND "document"."person" = $1
             AND CASE WHEN $2 = 'own' THEN (SELECT o."text" FROM "value" o
                          WHERE o."document" = "document"."id" AND o."field" = $6)
                      WHEN $2 = 'added'
                          THEN to_char("document"."added" AT TIME ZONE $3, 'YYYY-MM-DD')
                      WHEN strpos("document"."settled", 'd') > 0 THEN "document"."date"
                      ELSE w."day" END BETWEEN $4 AND $5"#,
    )
    .bind(person)
    .bind(base)
    .bind(zone)
    .bind(after)
    .bind(last)
    .bind(field)
    .execute()?;
    statement(r#"UPDATE "rule" SET "looked" = $2 WHERE "id" = $1"#)
        .bind(rule)
        .bind(today)
        .execute()?;
    Ok(true)
}
