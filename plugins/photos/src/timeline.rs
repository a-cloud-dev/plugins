use acloud::db::statement;
use acloud::pages::{Answer, Presentation, show};
use acloud::prelude::*;

use crate::days::DAY;
use crate::sources::{self, Place, Reach};

const MOST_DAYS: i64 = 5_000;
const MOST_CELLS: i64 = 400;

macro_rules! seen {
    ($before:literal, $after:literal) => {
        concat!(
            $before,
            r#" FROM "photo" WHERE "person" = $1
                AND (jsonb_array_length($2) = 0 OR EXISTS (
                    SELECT 1 FROM "within" WHERE "within"."photo" = "photo"."id"
                    AND "within"."source" NOT IN (
                        SELECT cast(jsonb_array_elements_text($2) AS bigint)))) "#,
            $after
        )
    };
}

#[data]
#[derive(Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Lens {
    All,
    Favourites,
    Archive,
}

#[data]
#[derive(Clone)]
pub struct Cell {
    pub id: i64,
    pub file: String,
    pub version: String,
    pub name: String,
    pub media: String,
    pub seconds: i32,
    pub taken: i64,
    pub favourite: bool,
}

#[data]
pub struct Work {
    pub waiting: i64,
    pub odd: i64,
    pub looking: bool,
}

#[acloud::view]
pub struct Timeline {
    pub lens: Lens,
    pub days: Vec<i64>,
    pub total: i64,
    pub start: i64,
    pub cells: Vec<Cell>,
    pub sources: Vec<Place>,
    pub work: Work,
}

impl Lens {
    fn archived(self) -> bool {
        self == Self::Archive
    }

    fn favourites(self) -> bool {
        self == Self::Favourites
    }
}

fn days(lens: Lens, lost: &[i64]) -> Result<Vec<(i64, i64)>> {
    let mut all = Vec::new();
    let mut before = i64::MAX;
    loop {
        let page: Vec<(i64, i64)> = statement(seen!(
            r#"SELECT ("taken" - mod(mod("taken", $6) + $6, $6)) / $6 AS "day", count(*)"#,
            r#"AND "archived" = $3 AND ("favourite" OR NOT $4) AND "taken" < $5
               GROUP BY "day" ORDER BY "day" DESC LIMIT $7"#
        ))
        .bind(me()?.id)
        .bind(Json(lost.to_vec()))
        .bind(lens.archived())
        .bind(lens.favourites())
        .bind(before)
        .bind(DAY)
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

type Row = (Id, String, String, String, String, i32, i64, bool);

fn cells(lens: Lens, lost: &[i64], (start, most): (i64, i64)) -> Result<Vec<Cell>> {
    let rows: Vec<Row> = statement(seen!(
        r#"SELECT "id", "file", "version", "name", "media_type", "seconds", "taken", "favourite""#,
        r#"AND "archived" = $3 AND ("favourite" OR NOT $4)
           ORDER BY "taken" DESC, "id" DESC OFFSET $5 LIMIT $6"#
    ))
    .bind(me()?.id)
    .bind(Json(lost.to_vec()))
    .bind(lens.archived())
    .bind(lens.favourites())
    .bind(start)
    .bind(most)
    .rows()?;
    Ok(rows
        .into_iter()
        .map(
            |(id, file, version, name, media, seconds, taken, favourite)| Cell {
                id: id.get(),
                file,
                version,
                name,
                media,
                seconds,
                taken,
                favourite,
            },
        )
        .collect())
}

fn work(reach: &Reach) -> Result<Work> {
    let counted: Option<(i64, i64)> = statement(seen!(
        r#"SELECT count(*) FILTER (WHERE "state" = 'new'), count(*) FILTER (WHERE "state" = 'odd')"#,
        ""
    ))
    .bind(me()?.id)
    .bind(Json(reach.lost.clone()))
    .one()?;
    let (waiting, odd) = counted.unwrap_or_default();
    Ok(Work {
        waiting,
        odd,
        looking: reach.open.iter().any(|source| !source.walked),
    })
}

fn sight() -> Result<(i64, i64)> {
    let kept: Option<(i64, i64)> =
        statement(r#"SELECT "start", "most" FROM "sight" WHERE "person" = $1"#)
            .bind(me()?.id)
            .one()?;
    Ok(kept.unwrap_or((0, 120)))
}

pub fn look(start: i64, most: i64) -> Result<()> {
    statement(
        r#"INSERT INTO "sight" ("person", "start", "most") VALUES ($1, $2, $3)
           ON CONFLICT ("person") DO UPDATE SET "start" = excluded."start", "most" = excluded."most""#,
    )
    .bind(me()?.id)
    .bind(start.max(0))
    .bind(most.clamp(1, MOST_CELLS))
    .execute()?;
    Ok(())
}

pub fn screen(lens: Lens) -> Result<Answer> {
    let reach = sources::reach()?;
    let days = days(lens, &reach.lost)?;
    let total = days.iter().map(|(_, count)| count).sum();
    let (start, most) = sight()?;
    let start = if start < total { start } else { 0 };
    let cells = cells(lens, &reach.lost, (start, most))?;
    let work = work(&reach)?;
    let answer = show(&Timeline {
        lens,
        days: days
            .into_iter()
            .flat_map(|(day, count)| [day, count])
            .collect(),
        total,
        start,
        cells: cells.clone(),
        sources: reach.open,
        work,
    })?;
    let person = me()?.id;
    Ok(cells
        .iter()
        .fold(answer, |answer, cell| {
            answer.drive_file(&cell.id.to_string(), &cell.file, Presentation::Thumbnail)
        })
        .watch(
            Subject::person(&person),
            &["days", "total", "work", "sources"],
        ))
}
