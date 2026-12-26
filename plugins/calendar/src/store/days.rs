use acloud::db;
use acloud::prelude::*;

use super::Access;
use super::roles::Sight;

const PAGE: i64 = 1_000;
const HIDING: &str = "PRIVATE";

pub type Tally = (i64, i64, i64);

fn page(access: &Access, (from, to): (i64, i64), zone: &str, at: i64) -> Result<Vec<Tally>> {
    let is_hidden = access.role.sight(HIDING) == Sight::Hidden;
    db::statement(
        r#"SELECT floor("start" / 86400.0)::bigint AS "first",
             floor(greatest("end" - 1, "start") / 86400.0)::bigint AS "last", count(*) AS "count"
           FROM (
             SELECT
               CASE WHEN "floats" THEN "starts" ELSE extract(epoch FROM to_timestamp("starts") AT TIME ZONE $5)::bigint END AS "start",
               CASE WHEN "floats" THEN "ends" ELSE extract(epoch FROM to_timestamp("ends") AT TIME ZONE $5)::bigint END AS "end"
             FROM "event"
             WHERE "calendar" = $1 AND "kind" = 'VEVENT' AND NOT "repeats"
               AND "ends" >= $2 AND "starts" < $3 AND ("ends" > $2 OR "starts" = "ends")
               AND NOT ($4 AND "class" = 'PRIVATE')
           ) AS "local"
           GROUP BY 1, 2 ORDER BY 1, 2 LIMIT $6 OFFSET $7"#,
    )
    .bind(access.calendar.id)
    .bind(from)
    .bind(to)
    .bind(is_hidden)
    .bind(zone.to_owned())
    .bind(PAGE)
    .bind(at)
    .rows()
}

pub fn tally(access: &Access, span: (i64, i64), zone: &str) -> Result<Vec<Tally>> {
    let mut found = Vec::new();
    loop {
        let at = i64::try_from(found.len()).unwrap_or(i64::MAX);
        let rows = page(access, span, zone, at)?;
        let is_last = rows.is_empty() || rows.len() < 1_000;
        found.extend(rows);
        if is_last {
            return Ok(found);
        }
    }
}
