use acloud::db::statement;
use acloud::pages::{Answer, Presentation, show};
use acloud::prelude::*;

use crate::albums::{self, AlbumRow};
use crate::asking::Asked;
use crate::correcting;
use crate::days::{self, DAY};
use crate::finding;
use crate::narrowing::{self, Around, View};
use crate::people::{self, Known, PersonRow};
use crate::roaming;
use crate::ruling;
use crate::sight::{self, InSight};
use crate::sources::{self, Place, Reach};

macro_rules! seen {
    ($before:literal, $after:literal) => {
        concat!(
            $before,
            r#" FROM "photo" WHERE "person" = $1
                AND "gone" IS NULL AND "id" NOT IN (SELECT cast(jsonb_array_elements_text($2 -> 'photos') AS bigint))
                AND (jsonb_array_length($2 -> 'sources') = 0 OR EXISTS (
                    SELECT 1 FROM "within" WHERE "within"."photo" = "photo"."id"
                    AND "within"."source" NOT IN (
                        SELECT cast(jsonb_array_elements_text($2 -> 'sources') AS bigint)))) "#,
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
    Search,
    Area,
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
    pub correctable: Vec<i64>,
    pub sources: Vec<Place>,
    pub work: Work,
    pub albums: Vec<AlbumRow>,
    pub album: Option<AlbumRow>,
    pub person: Option<PersonRow>,
    pub others: Vec<Known>,
    pub folder: Option<Place>,
    pub faces: bool,
    pub query: String,
    pub around: Option<Around>,
    pub view: String,
}

struct Part {
    days: Vec<(i64, i64)>,
    total: i64,
    more: bool,
    start: i64,
    cells: Vec<Cell>,
}

impl Lens {
    pub fn archived(self) -> bool {
        self == Self::Archive
    }

    pub fn favourites(self) -> bool {
        self == Self::Favourites
    }

    pub fn days(self) -> Result<Json<Vec<i64>>> {
        Ok(Json(if self == Self::Memories {
            days::years_ago(days::today()?)
        } else {
            Vec::new()
        }))
    }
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

fn own_part(view: &View, reach: &Reach, wanted: &InSight) -> Result<Part> {
    let days = narrowing::days(view, &reach.lost)?;
    let total = days.iter().map(|(_, count)| count).sum();
    let start = start_of(wanted, total);
    Ok(Part {
        days,
        total,
        more: false,
        start,
        cells: narrowing::cells(view, &reach.lost, (start, wanted.most))?,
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

pub fn view(lens: Lens, one: Option<i64>, words: &str, reach: &Reach) -> Result<View> {
    let asked = match lens {
        Lens::Search => finding::asked(words, reach)?,
        Lens::Area => Asked {
            area: roaming::area_of(words)
                .ok_or_else(Error::not_found)?
                .to_vec(),
            ..Asked::default()
        },
        Lens::Person if !ruling::has_faces()? => return Err(Error::not_found()),
        _ => Asked::default(),
    };
    Ok(View { lens, one, asked })
}

pub fn screen(lens: Lens, seen: &str) -> Result<Answer> {
    shown(lens, Only::Nothing, seen)
}

pub fn album(id: i64, seen: &str) -> Result<Answer> {
    shown(Lens::Album, Only::Album(id), seen)
}

pub fn person(id: i64, seen: &str) -> Result<Answer> {
    shown(Lens::Person, Only::Person(people::one(id)?), seen)
}

pub fn folder(id: i64, seen: &str) -> Result<Answer> {
    shown(Lens::Folder, Only::Folder(id), seen)
}

pub fn found(words: &str, seen: &str) -> Result<Answer> {
    shown(Lens::Search, Only::Words(words.to_owned()), seen)
}

pub fn area(sides: &str, seen: &str) -> Result<Answer> {
    shown(Lens::Area, Only::Words(sides.to_owned()), seen)
}

enum Only {
    Nothing,
    Words(String),
    Album(i64),
    Person(PersonRow),
    Folder(i64),
}

struct Found {
    part: Part,
    whole: Vec<(i64, String)>,
    around: Option<Around>,
    folder: Option<Place>,
}

impl Only {
    fn album(&self) -> Option<i64> {
        match self {
            Self::Album(id) => Some(*id),
            _ => None,
        }
    }

    fn person(self) -> Option<PersonRow> {
        match self {
            Self::Person(person) => Some(person),
            _ => None,
        }
    }

    fn found(
        &self,
        lens: Lens,
        query: &str,
        wanted: &InSight,
        reach: &Reach,
    ) -> Result<(Found, Vec<String>)> {
        let folder = match self {
            Self::Folder(id) => {
                let found = reach.open.iter().find(|place| place.id == *id).cloned();
                Some(found.ok_or_else(Error::not_found)?)
            }
            _ => None,
        };
        let one = match self {
            Self::Person(person) => Some(person.id),
            Self::Folder(id) => Some(*id),
            _ => None,
        };
        let part = match self {
            Self::Album(id) => album_part(*id, wanted)?,
            _ => own_part(&view(lens, one, query, reach)?, reach, wanted)?,
        };
        let whole = sight::files_of(&wanted.whole, &reach.lost)?;
        let (around, sample) = around(lens, query, reach)?.unzip();
        let cells = part.cells.iter().filter(|_| self.album().is_none());
        let cells = cells.map(|cell| cell.file.clone());
        let files = cells.chain(sample).collect();
        let found = Found {
            part,
            whole,
            around,
            folder,
        };
        Ok((found, files))
    }
}

fn around(lens: Lens, sides: &str, reach: &Reach) -> Result<Option<(Around, String)>> {
    let area = roaming::area_of(sides).filter(|_| lens == Lens::Area);
    if area.is_some_and(roaming::is_one_region) {
        narrowing::commonest(&view(lens, None, sides, reach)?, &reach.lost)
    } else {
        Ok(None)
    }
}

fn shown(lens: Lens, only: Only, seen: &str) -> Result<Answer> {
    let query = match &only {
        Only::Words(words) => words.clone(),
        _ => String::new(),
    };
    let wanted = sight::kept(seen, only.album())?;
    let (found, reach) = sources::checked(|reach| only.found(lens, &query, &wanted, reach))?;
    let Found {
        part,
        whole,
        around,
        folder,
    } = found;
    let album = only.album();
    let person = only.person();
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
        correctable: correcting::possible(&whole, &wanted.whole)?,
        whole: whole.iter().map(|(id, _)| *id).collect(),
        sources: reach.open,
        work,
        album: albums.iter().find(|row| Some(row.id) == album).cloned(),
        albums,
        faces: ruling::has_faces()?,
        others: if person.is_some() {
            people::known()?
        } else {
            Vec::new()
        },
        person,
        folder,
        around,
        query,
        view: seen.to_owned(),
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
