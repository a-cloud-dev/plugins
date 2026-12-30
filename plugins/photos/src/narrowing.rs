use acloud::db::{Statement, statement};
use acloud::prelude::*;

use crate::asking::Asked;
use crate::days::DAY;
use crate::timeline::{Cell, Lens};

const MOST_DAYS: i64 = 5_000;
const MOST_CHOSEN: i64 = 5_000;

#[derive(Clone)]
pub struct View {
    pub lens: Lens,
    pub one: Option<i64>,
    pub asked: Asked,
}

macro_rules! linked {
    ($at:literal) => {
        concat!(
            " AND (jsonb_array_length($10 -> 'terms') <= ",
            $at,
            r#" OR ("title" || ' ' || "words") LIKE ($10 -> 'terms' -> "#,
            $at,
            r#" ->> 'text') OR "id" IN (SELECT "photo" FROM "face" WHERE "someone" IN (
                SELECT cast(jsonb_array_elements_text($10 -> 'terms' -> "#,
            $at,
            r#" -> 'people') AS bigint))) OR "id" IN (SELECT "photo" FROM "within" WHERE "source" IN (
                SELECT cast(jsonb_array_elements_text($10 -> 'terms' -> "#,
            $at,
            " -> 'sources') AS bigint))))"
        )
    };
}

macro_rules! narrowed {
    ($before:literal, $after:literal) => {
        concat!(
            $before,
            r#" FROM "photo" WHERE "person" = $1
                AND (jsonb_array_length($2) = 0 OR "id" IN (
                    SELECT "photo" FROM "within" WHERE "source" NOT IN (
                        SELECT cast(jsonb_array_elements_text($2) AS bigint))))
                AND ("archived" = $3 OR $9)
                AND ("favourite" OR NOT $4)
                AND (jsonb_array_length($5) = 0
                     OR ("taken" - mod(mod("taken", $6) + $6, $6)) / $6 IN (
                         SELECT cast(jsonb_array_elements_text($5) AS bigint)))
                AND ($7 = 0 OR CASE WHEN $8
                     THEN "id" IN (SELECT "photo" FROM "within" WHERE "source" = $7)
                     ELSE "id" IN (SELECT "photo" FROM "face" WHERE "someone" = $7) END)
                AND (NOT $9 OR (
                    "taken" >= cast($10 ->> 'from' AS bigint)
                    AND "taken" < cast($10 ->> 'to' AS bigint)
                    AND (jsonb_array_length($10 -> 'months') = 0
                         OR extract(month FROM to_timestamp("taken") AT TIME ZONE 'UTC') IN (
                             SELECT cast(jsonb_array_elements_text($10 -> 'months') AS bigint)))
                    AND (NOT cast($10 ->> 'videos' AS boolean) OR "media_type" LIKE 'video/%')
                    AND (NOT cast($10 ->> 'pictures' AS boolean) OR "media_type" LIKE 'image/%')
                    AND (NOT cast($10 ->> 'favourites' AS boolean) OR "favourite")
                    AND ("title" || ' ' || "words") LIKE ALL (
                        ARRAY(SELECT jsonb_array_elements_text($10 -> 'patterns'))) "#,
            linked!("0"),
            linked!("1"),
            linked!("2"),
            linked!("3"),
            linked!("4"),
            linked!("5"),
            ")) ",
            $after
        )
    };
}

fn bound(sql: &'static str, view: &View, lost: &[i64]) -> Result<Statement> {
    let View { lens, one, asked } = view;
    Ok(statement(sql)
        .bind(me()?.id)
        .bind(Json(lost.to_vec()))
        .bind(lens.archived())
        .bind(lens.favourites())
        .bind(lens.days()?)
        .bind(DAY)
        .bind(one.unwrap_or_default())
        .bind(*lens == Lens::Folder)
        .bind(*lens == Lens::Search)
        .bind(Json(asked.clone())))
}

pub fn days(view: &View, lost: &[i64]) -> Result<Vec<(i64, i64)>> {
    let mut all = Vec::new();
    let mut before = i64::MAX;
    loop {
        let sql = narrowed!(
            r#"SELECT ("taken" - mod(mod("taken", $6) + $6, $6)) / $6 AS "day", count(*)"#,
            r#"AND "taken" < $11 GROUP BY "day" ORDER BY "day" DESC LIMIT $12"#
        );
        let page: Vec<(i64, i64)> = bound(sql, view, lost)?
            .bind(before)
            .bind(MOST_DAYS)
            .rows()?;
        let is_last = i64::try_from(page.len()).unwrap_or(i64::MAX) < MOST_DAYS;
        before = page.last().map_or(before, |(day, _)| day * DAY);
        all.extend(page);
        if is_last {
            return Ok(all);
        }
    }
}

type Row = (Id, String, String, String, String, i32, i64, bool, String);

pub fn cells(view: &View, lost: &[i64], (start, most): (i64, i64)) -> Result<Vec<Cell>> {
    let sql = narrowed!(
        r#"SELECT "id", "file", "version", "name", "media_type", "seconds", "taken", "favourite", "glance""#,
        r#"ORDER BY "taken" DESC, "id" DESC OFFSET $11 LIMIT $12"#
    );
    let rows: Vec<Row> = bound(sql, view, lost)?.bind(start).bind(most).rows()?;
    Ok(rows
        .into_iter()
        .map(
            |(id, file, version, name, media, seconds, taken, favourite, glance)| Cell {
                id: id.get(),
                file,
                version,
                name,
                media,
                seconds,
                taken,
                favourite,
                glance,
            },
        )
        .collect())
}

pub fn range(view: &View, lost: &[i64], from: i64, to: i64) -> Result<Vec<i64>> {
    let sql = narrowed!(
        r#"SELECT "id""#,
        r#"ORDER BY "taken" DESC, "id" DESC OFFSET $11 LIMIT $12"#
    );
    let rows: Vec<(Id,)> = bound(sql, view, lost)?
        .bind(from.max(0))
        .bind((to - from).clamp(0, MOST_CHOSEN))
        .rows()?;
    Ok(rows.into_iter().map(|(id,)| id.get()).collect())
}
