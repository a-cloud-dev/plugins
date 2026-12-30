use acloud::db::{Statement, statement};
use acloud::prelude::*;

use crate::asking::Asked;
use crate::days::DAY;
use crate::roaming::{Frame, Spot};
use crate::sources::Lost;
use crate::timeline::{Cell, Lens};

const MOST_DAYS: i64 = 5_000;
const MOST_CHOSEN: i64 = 5_000;
const MOST_SPOTS: i64 = 2_000;

#[data]
pub struct Around {
    pub english: String,
    pub german: String,
}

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
                AND "gone" IS NULL AND "id" NOT IN (SELECT cast(jsonb_array_elements_text($2 -> 'photos') AS bigint))
                AND (jsonb_array_length($2 -> 'sources') = 0 OR "id" IN (
                    SELECT "photo" FROM "within" WHERE "source" NOT IN (
                        SELECT cast(jsonb_array_elements_text($2 -> 'sources') AS bigint))))
                AND ("archived" = $3 OR $9)
                AND ("favourite" OR NOT $4)
                AND (jsonb_array_length($5) = 0
                     OR ("taken" - mod(mod("taken", $6) + $6, $6)) / $6 IN (
                         SELECT cast(jsonb_array_elements_text($5) AS bigint)))
                AND ($7 = 0 OR CASE WHEN $8
                     THEN "id" IN (SELECT "photo" FROM "within" WHERE "source" = $7)
                     ELSE "id" IN (SELECT "photo" FROM "face" WHERE "someone" = $7) END)
                AND (jsonb_array_length($10 -> 'area') = 0 OR (
                    "latitude" >= cast($10 -> 'area' ->> 0 AS double precision)
                    AND "longitude" >= cast($10 -> 'area' ->> 1 AS double precision)
                    AND "latitude" <= cast($10 -> 'area' ->> 2 AS double precision)
                    AND "longitude" <= cast($10 -> 'area' ->> 3 AS double precision)))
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

fn bound(sql: &'static str, view: &View, lost: &Lost) -> Result<Statement> {
    let View { lens, one, asked } = view;
    Ok(statement(sql)
        .bind(me()?.id)
        .bind(Json(lost.clone()))
        .bind(lens.archived())
        .bind(lens.favourites())
        .bind(lens.days()?)
        .bind(DAY)
        .bind(one.unwrap_or_default())
        .bind(*lens == Lens::Folder)
        .bind(*lens == Lens::Search)
        .bind(Json(asked.clone())))
}

pub fn days(view: &View, lost: &Lost) -> Result<Vec<(i64, i64)>> {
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

pub fn cells(view: &View, lost: &Lost, (start, most): (i64, i64)) -> Result<Vec<Cell>> {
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

pub fn range(view: &View, lost: &Lost, from: i64, to: i64) -> Result<Vec<i64>> {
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

pub struct Extent {
    pub frame: Option<Frame>,
    pub placed: i64,
    pub unplaced: i64,
}

type Sides = (Option<f64>, Option<f64>, Option<f64>, Option<f64>);
type Ends = (i64, i64, Option<f64>, Option<f64>, Option<f64>, Option<f64>);

pub fn extent(view: &View, lost: &Lost) -> Result<Extent> {
    let sql = narrowed!(
        r#"SELECT count("latitude"), count(*), min("latitude"), min("longitude"), max("latitude"), max("longitude")"#,
        ""
    );
    let found: Option<Ends> = bound(sql, view, lost)?.one()?;
    let (placed, all, south, west, north, east) = found.unwrap_or_default();
    let sides: Sides = (south, west, north, east);
    let frame = match sides {
        (Some(south), Some(west), Some(north), Some(east)) => Some(Frame {
            south,
            west,
            north,
            east,
            zoom: 0.0,
        }),
        _ => None,
    };
    Ok(Extent {
        frame,
        placed,
        unplaced: all - placed,
    })
}

type Group = (Id, String, String, i64, f64, f64, f64, f64, f64, f64);

pub fn spots(view: &View, lost: &Lost, frame: Frame, side: f64) -> Result<Vec<Spot>> {
    let sql = narrowed!(
        r#"SELECT "id", "file", "version", "many", "middle", "across", "south", "west", "north", "east" FROM (
             SELECT "id", "file", "version", count(*) OVER "all" AS "many",
               avg("latitude") OVER "all" AS "middle", avg("longitude") OVER "all" AS "across",
               min("latitude") OVER "all" AS "south", min("longitude") OVER "all" AS "west",
               max("latitude") OVER "all" AS "north", max("longitude") OVER "all" AS "east",
               row_number() OVER (PARTITION BY "column", "row" ORDER BY "taken" DESC, "id" DESC) AS "at"
             FROM (SELECT "id", "file", "version", "taken", "latitude", "longitude",
               floor(("longitude" / 360 + 0.5) * $11) AS "column",
               floor("latitude" / 360 * $11 * $13) AS "row""#,
        r#"AND "latitude" IS NOT NULL AND "longitude" IS NOT NULL) AS "placed"
             WINDOW "all" AS (PARTITION BY "column", "row")) AS "grouped"
           WHERE "at" = 1 ORDER BY "many" DESC, "id" LIMIT $12"#
    );
    let mut narrowed = view.clone();
    narrowed.asked.area = frame.sides().to_vec();
    let rows: Vec<Group> = bound(sql, &narrowed, lost)?
        .bind(frame.world() / side)
        .bind(MOST_SPOTS)
        .bind(frame.steepness())
        .rows()?;
    Ok(rows
        .into_iter()
        .map(
            |(photo, file, version, count, latitude, longitude, south, west, north, east)| Spot {
                photo: photo.get(),
                file,
                version,
                count,
                latitude,
                longitude,
                south,
                west,
                north,
                east,
            },
        )
        .collect())
}

pub fn commonest(view: &View, lost: &Lost) -> Result<Option<(Around, String)>> {
    let sql = narrowed!(
        r#"SELECT "place", "place_de", min("file")"#,
        r#"AND "place" <> '' GROUP BY "place", "place_de" ORDER BY count(*) DESC, "place" LIMIT 1"#
    );
    let found: Option<(String, String, String)> = bound(sql, view, lost)?.one()?;
    Ok(found.map(|(english, german, file)| (Around { english, german }, file)))
}
