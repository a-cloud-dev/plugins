use acloud::db::statement;
use acloud::pages::{Answer, Presentation, show};
use acloud::prelude::*;

use crate::albums::{self, AlbumRow};
use crate::consent;
use crate::days::{self, DAY};
use crate::people::{self, Known, PersonRow};
use crate::sight::{self, InSight};
use crate::sources::{self, Place, Reach};

const MOST_DAYS: i64 = 5_000;
const MOST_CHOSEN: i64 = 5_000;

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
    Memories,
    Album,
    Person,
    Folder,
}

type View = (Lens, Option<i64>);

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
    pub glance: String,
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
    pub more: bool,
    pub start: i64,
    pub cells: Vec<Cell>,
    pub whole: Vec<i64>,
    pub sources: Vec<Place>,
    pub work: Work,
    pub albums: Vec<AlbumRow>,
    pub album: Option<AlbumRow>,
    pub person: Option<PersonRow>,
    pub others: Vec<Known>,
    pub folder: Option<Place>,
    pub faces: bool,
}

struct Part {
    days: Vec<(i64, i64)>,
    total: i64,
    more: bool,
    start: i64,
    cells: Vec<Cell>,
}

impl Lens {
    fn archived(self) -> bool {
        self == Self::Archive
    }

    fn favourites(self) -> bool {
        self == Self::Favourites
    }

    fn days(self) -> Result<Json<Vec<i64>>> {
        Ok(Json(if self == Self::Memories {
            days::years_ago(days::today()?)
        } else {
            Vec::new()
        }))
    }
}

fn days((lens, one): View, lost: &[i64]) -> Result<Vec<(i64, i64)>> {
    let mut all = Vec::new();
    let mut before = i64::MAX;
    loop {
        let page: Vec<(i64, i64)> = statement(seen!(
            r#"SELECT ("taken" - mod(mod("taken", $6) + $6, $6)) / $6 AS "day", count(*)"#,
            r#"AND ($9 = 0 OR CASE WHEN $10
               THEN "id" IN (SELECT "photo" FROM "within" WHERE "source" = $9)
               ELSE "id" IN (SELECT "photo" FROM "face" WHERE "someone" = $9) END)
           AND "archived" = $3 AND ("favourite" OR NOT $4) AND "taken" < $5
               AND (jsonb_array_length($8) = 0 OR ("taken" - mod(mod("taken", $6) + $6, $6)) / $6 IN (
                   SELECT cast(jsonb_array_elements_text($8) AS bigint)))
               GROUP BY "day" ORDER BY "day" DESC LIMIT $7"#
        ))
        .bind(me()?.id)
        .bind(Json(lost.to_vec()))
        .bind(lens.archived())
        .bind(lens.favourites())
        .bind(before)
        .bind(DAY)
        .bind(MOST_DAYS)
        .bind(lens.days()?)
        .bind(one.unwrap_or_default())
        .bind(lens == Lens::Folder)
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

fn cells((lens, one): View, lost: &[i64], (start, most): (i64, i64)) -> Result<Vec<Cell>> {
    let rows: Vec<Row> = statement(seen!(
        r#"SELECT "id", "file", "version", "name", "media_type", "seconds", "taken", "favourite", "glance""#,
        r#"AND ($9 = 0 OR CASE WHEN $10
               THEN "id" IN (SELECT "photo" FROM "within" WHERE "source" = $9)
               ELSE "id" IN (SELECT "photo" FROM "face" WHERE "someone" = $9) END)
           AND "archived" = $3 AND ("favourite" OR NOT $4)
           AND (jsonb_array_length($8) = 0 OR ("taken" - mod(mod("taken", $7) + $7, $7)) / $7 IN (
               SELECT cast(jsonb_array_elements_text($8) AS bigint)))
           ORDER BY "taken" DESC, "id" DESC OFFSET $5 LIMIT $6"#
    ))
    .bind(me()?.id)
    .bind(Json(lost.to_vec()))
    .bind(lens.archived())
    .bind(lens.favourites())
    .bind(start)
    .bind(most)
    .bind(DAY)
    .bind(lens.days()?)
        .bind(one.unwrap_or_default())
        .bind(lens == Lens::Folder)
    .rows()?;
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

pub fn range((lens, one): View, from: i64, to: i64) -> Result<Vec<i64>> {
    let rows: Vec<(Id,)> = statement(seen!(
        r#"SELECT "id""#,
        r#"AND ($9 = 0 OR CASE WHEN $10
               THEN "id" IN (SELECT "photo" FROM "within" WHERE "source" = $9)
               ELSE "id" IN (SELECT "photo" FROM "face" WHERE "someone" = $9) END)
           AND "archived" = $3 AND ("favourite" OR NOT $4)
           AND (jsonb_array_length($8) = 0 OR ("taken" - mod(mod("taken", $7) + $7, $7)) / $7 IN (
               SELECT cast(jsonb_array_elements_text($8) AS bigint)))
           ORDER BY "taken" DESC, "id" DESC OFFSET $5 LIMIT $6"#
    ))
    .bind(me()?.id)
    .bind(Json(sources::reach()?.lost))
    .bind(lens.archived())
    .bind(lens.favourites())
    .bind(from.max(0))
    .bind((to - from).clamp(0, MOST_CHOSEN))
    .bind(DAY)
    .bind(lens.days()?)
    .bind(one.unwrap_or_default())
    .bind(lens == Lens::Folder)
    .rows()?;
    Ok(rows.into_iter().map(|(id,)| id.get()).collect())
}

pub fn album_range(album: i64, from: i64, to: i64) -> Result<Vec<i64>> {
    let window = |count: i64| usize::try_from(count).unwrap_or_default();
    let shown = albums::pictures(album, to)?.cells.into_iter();
    Ok(shown.skip(window(from)).map(|cell| cell.id).collect())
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

fn start_of(wanted: &InSight, total: i64) -> i64 {
    if wanted.start < total {
        wanted.start
    } else {
        0
    }
}

fn own_part(view: View, reach: &Reach, wanted: &InSight) -> Result<Part> {
    let days = days(view, &reach.lost)?;
    let total = days.iter().map(|(_, count)| count).sum();
    let start = start_of(wanted, total);
    Ok(Part {
        days,
        total,
        more: false,
        start,
        cells: cells(view, &reach.lost, (start, wanted.most))?,
    })
}

fn album_part(album: i64, wanted: &InSight) -> Result<Part> {
    let shown = albums::pictures(album, wanted.start + wanted.most)?;
    let all = shown.cells;
    let mut days: Vec<(i64, i64)> = Vec::new();
    for cell in &all {
        let day = cell.taken.div_euclid(DAY);
        match days.last_mut() {
            Some((last, count)) if *last == day => *count += 1,
            _ => days.push((day, 1)),
        }
    }
    let total = i64::try_from(all.len()).unwrap_or_default();
    let start = start_of(wanted, total);
    let window = |count: i64| usize::try_from(count).unwrap_or_default();
    Ok(Part {
        days,
        total,
        more: shown.more,
        start,
        cells: all
            .into_iter()
            .skip(window(start))
            .take(window(wanted.most))
            .collect(),
    })
}

pub fn screen(lens: Lens) -> Result<Answer> {
    shown(lens, Only::Nothing)
}

pub fn album(id: i64) -> Result<Answer> {
    shown(Lens::Album, Only::Album(id))
}

pub fn person(id: i64) -> Result<Answer> {
    shown(Lens::Person, Only::Person(people::one(id)?))
}

pub fn folder(id: i64) -> Result<Answer> {
    shown(Lens::Folder, Only::Folder(id))
}

enum Only {
    Nothing,
    Album(i64),
    Person(PersonRow),
    Folder(i64),
}

type Parts = (Option<i64>, Option<PersonRow>, Option<Place>);

impl Only {
    fn parts(self, reach: &Reach) -> Result<Parts> {
        Ok(match self {
            Self::Nothing => (None, None, None),
            Self::Album(id) => (Some(id), None, None),
            Self::Person(person) => (None, Some(person), None),
            Self::Folder(id) => {
                let found = reach.open.iter().find(|place| place.id == id).cloned();
                (None, None, Some(found.ok_or_else(Error::not_found)?))
            }
        })
    }
}

fn shown(lens: Lens, only: Only) -> Result<Answer> {
    let reach = sources::reach()?;
    let (album, person, folder) = only.parts(&reach)?;
    let one = person
        .as_ref()
        .map(|one| one.id)
        .or(folder.as_ref().map(|one| one.id));
    let wanted = sight::kept(album)?;
    let part = match album {
        Some(id) => album_part(id, &wanted)?,
        None => own_part((lens, one), &reach, &wanted)?,
    };
    let whole = sight::files_of(&wanted.whole, &reach.lost)?;
    let work = work(&reach)?;
    let albums = albums::all()?;
    let answer = show(&Timeline {
        lens,
        days: part
            .days
            .into_iter()
            .flat_map(|(day, count)| [day, count])
            .collect(),
        total: part.total,
        more: part.more,
        start: part.start,
        cells: part.cells.clone(),
        whole: whole.iter().map(|(id, _)| *id).collect(),
        sources: reach.open,
        work,
        album: albums.iter().find(|row| Some(row.id) == album).cloned(),
        albums,
        faces: consent::IS_OFFERED,
        others: if person.is_some() {
            people::known()?
        } else {
            Vec::new()
        },
        person,
        folder,
    })?;
    let answer = part
        .cells
        .iter()
        .fold(sight::with_whole(answer, &whole), |answer, cell| {
            answer.drive_file(&cell.id.to_string(), &cell.file, Presentation::Thumbnail)
        })
        .watch(sources::subject(&me()?.id), &[]);
    Ok(match album {
        Some(id) => answer.watch(albums::subject(id), &[]),
        None => answer,
    })
}
