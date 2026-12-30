use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use acloud::db::statement;
use acloud::pages::{Answer, show};
use acloud::prelude::*;

use crate::likeness;
use crate::sources::{self, Lost, Place};
use crate::{albums, marks, ruling};

const AT_ONCE: i64 = 4_000;
const FACTS_AT_ONCE: usize = 1_000;
const MOST_FACTS: usize = 10_000;
const MOST_GROUPS: usize = 30;
const MOST_IN_GROUP: usize = 50;

#[data]
#[derive(Clone)]
pub struct Twin {
    pub id: i64,
    pub file: String,
    pub version: String,
    pub name: String,
    pub size: i64,
    pub taken: i64,
    pub width: i32,
    pub height: i32,
    pub favourite: bool,
}

#[data]
#[derive(Clone)]
pub struct Twins {
    pub exact: bool,
    pub pictures: Vec<Twin>,
}

#[data]
pub struct Tidied {
    pub ids: Vec<i64>,
}

#[acloud::view]
pub struct Duplicates {
    pub groups: Vec<Twins>,
    pub total: i64,
    pub copies: i64,
    pub waiting: i64,
    pub sources: Vec<Place>,
    pub albums: Vec<albums::AlbumRow>,
    pub faces: bool,
}

struct Copy {
    twin: Twin,
    print: Vec<u8>,
    sum: String,
}

impl Copy {
    fn shape(&self) -> f64 {
        f64::from(self.twin.width) / f64::from(self.twin.height.max(1))
    }

    fn is_exact(&self, other: &Self) -> bool {
        !self.sum.is_empty() && self.sum == other.sum && self.twin.size == other.twin.size
    }

    fn is_like(&self, other: &Self) -> bool {
        self.is_exact(other)
            || likeness::is_alike((&self.print, self.shape()), (&other.print, other.shape()))
    }

    fn rank(&self) -> (i64, i64, bool, Reverse<usize>, Reverse<i64>) {
        let twin = &self.twin;
        let pixels = i64::from(twin.width) * i64::from(twin.height);
        (
            pixels,
            twin.size,
            twin.favourite,
            Reverse(twin.name.len()),
            Reverse(twin.id),
        )
    }
}

macro_rules! own {
    ($before:literal, $after:literal) => {
        concat!(
            $before,
            r#" FROM "photo" WHERE "person" = $1 AND "state" = 'read' AND NOT "archived"
                AND "gone" IS NULL AND "id" NOT IN (SELECT cast(jsonb_array_elements_text($2 -> 'photos') AS bigint))
                AND (jsonb_array_length($2 -> 'sources') = 0 OR "id" IN (
                    SELECT "photo" FROM "within" WHERE "source" NOT IN (
                        SELECT cast(jsonb_array_elements_text($2 -> 'sources') AS bigint)))) "#,
            $after
        )
    };
}

fn near(person: &str, lost: &Lost) -> Result<Vec<(i64, i64)>> {
    let (mut ids, mut hashes) = (Vec::new(), Vec::new());
    loop {
        let page: Vec<(i64, Vec<u8>)> = statement(own!(
            r#"SELECT "id", substring("print" FROM 1 FOR 16)"#,
            r#"AND "id" > $3 AND length("print") > 0 ORDER BY "id" LIMIT $4"#
        ))
        .bind(person.to_owned())
        .bind(Json(lost.clone()))
        .bind(ids.last().copied().unwrap_or_default())
        .bind(AT_ONCE)
        .rows()?;
        let is_last = page.len() < usize::try_from(AT_ONCE).unwrap_or(usize::MAX);
        for (id, print) in page {
            ids.push(id);
            hashes.push(likeness::hash_of(&print).unwrap_or_default());
        }
        if is_last {
            break;
        }
    }
    let pairs = likeness::pairs(&hashes).into_iter();
    Ok(pairs.map(|(one, other)| (ids[one], ids[other])).collect())
}

fn exact(person: &str, lost: &Lost) -> Result<Vec<(i64, i64)>> {
    let rows: Vec<(i64, i64)> = statement(own!(
        r#"SELECT "first", "id" FROM (SELECT "id", min("id") OVER (PARTITION BY "sum", "size") AS "first""#,
        r#"AND "sum" <> '') AS "all" WHERE "first" <> "id" ORDER BY "first", "id" LIMIT $3"#
    ))
    .bind(person.to_owned())
    .bind(Json(lost.clone()))
    .bind(AT_ONCE)
    .rows()?;
    Ok(rows)
}

type Row = (
    i64,
    String,
    String,
    String,
    i64,
    i64,
    i32,
    i32,
    bool,
    Vec<u8>,
    String,
);

fn copies(ids: &[i64]) -> Result<Vec<Copy>> {
    let mut found = Vec::new();
    for ids in ids.chunks(FACTS_AT_ONCE) {
        let rows: Vec<Row> = statement(
            r#"SELECT "id", "file", "version", "name", "size", "taken", "width", "height",
                      "favourite", "print", "sum" FROM "photo"
               WHERE "id" IN (SELECT cast(jsonb_array_elements_text($1) AS bigint))"#,
        )
        .bind(Json(ids.to_vec()))
        .rows()?;
        found.extend(rows.into_iter().map(
            |(id, file, version, name, size, taken, width, height, favourite, print, sum)| Copy {
                twin: Twin {
                    id,
                    file,
                    version,
                    name,
                    size,
                    taken,
                    width,
                    height,
                    favourite,
                },
                print,
                sum,
            },
        ));
    }
    found.sort_unstable_by_key(|copy| Reverse(copy.rank()));
    Ok(found)
}

fn parted(person: &str) -> Result<HashSet<(i64, i64)>> {
    let rows: Vec<(i64, i64)> = statement(
        r#"SELECT "one", "other" FROM "parted" JOIN "photo" ON "photo"."id" = "one"
           WHERE "person" = $1 ORDER BY "parted"."id" DESC LIMIT 5000"#,
    )
    .bind(person.to_owned())
    .rows()?;
    Ok(rows.into_iter().collect())
}

fn in_order(one: i64, other: i64) -> (i64, i64) {
    (one.min(other), one.max(other))
}

fn beside(copies: &[Copy], sames: &[(i64, i64)]) -> HashMap<usize, Vec<usize>> {
    let places = copies.iter().zip(0..);
    let at: HashMap<i64, usize> = places.map(|(copy, at)| (copy.twin.id, at)).collect();
    let mut beside: HashMap<usize, Vec<usize>> = HashMap::new();
    for (one, other) in sames {
        if let (Some(one), Some(other)) = (at.get(one), at.get(other)) {
            beside.entry(*one).or_default().push(*other);
            beside.entry(*other).or_default().push(*one);
        }
    }
    beside
}

fn gathered(copies: &[Copy], sames: &[(i64, i64)], parted: &HashSet<(i64, i64)>) -> Vec<Twins> {
    let mut beside = beside(copies, sames);
    let mut taken = HashSet::new();
    let mut groups = Vec::new();
    for (place, first) in copies.iter().enumerate() {
        let mut others = beside.remove(&place).unwrap_or_default();
        if taken.contains(&place) {
            continue;
        }
        others.sort_unstable();
        others.dedup();
        others.retain(|other| {
            let pair = in_order(first.twin.id, copies[*other].twin.id);
            !taken.contains(other) && !parted.contains(&pair) && first.is_like(&copies[*other])
        });
        others.truncate(MOST_IN_GROUP - 1);
        if others.is_empty() {
            continue;
        }
        taken.insert(place);
        taken.extend(others.iter().copied());
        let members = others.iter().map(|other| &copies[*other]);
        groups.push(Twins {
            exact: members.clone().all(|copy| first.is_exact(copy)),
            pictures: std::iter::once(first)
                .chain(members)
                .map(|copy| copy.twin.clone())
                .collect(),
        });
    }
    groups
}

fn groups(person: &str, lost: &Lost) -> Result<Vec<Twins>> {
    let mut sames = with_common_first(&exact(person, lost)?);
    sames.extend(near(person, lost)?);
    let mut ids: Vec<i64> = Vec::new();
    let mut known = HashSet::new();
    for id in sames.iter().flat_map(|(one, other)| [*one, *other]) {
        if known.len() < MOST_FACTS && known.insert(id) {
            ids.push(id);
        }
    }
    let mut groups = gathered(&copies(&ids)?, &sames, &parted(person)?);
    groups.sort_by_key(|group| {
        let taken = group.pictures.first().map_or(0, |first| first.taken);
        (!group.exact, Reverse(taken))
    });
    Ok(groups)
}

fn with_common_first(sames: &[(i64, i64)]) -> Vec<(i64, i64)> {
    let mut all = sames.to_vec();
    let mut others: HashMap<i64, Vec<i64>> = HashMap::new();
    for (first, other) in sames {
        let known = others.entry(*first).or_default();
        if known.len() < MOST_IN_GROUP {
            all.extend(known.iter().map(|one| (*one, *other)));
            known.push(*other);
        }
    }
    all
}

fn waiting(person: &str) -> Result<i64> {
    let count: Option<(i64,)> = statement(
        r#"SELECT count(*) FROM "photo" WHERE "person" = $1 AND "gone" IS NULL
           AND ("state" = 'new' OR ("state" = 'read' AND NOT "compared"))"#,
    )
    .bind(person.to_owned())
    .one()?;
    Ok(count.unwrap_or_default().0)
}

pub fn screen() -> Result<Answer> {
    let person = me()?.id;
    let (all, reach) = sources::checked(|reach| {
        let all = groups(&person, &reach.lost)?;
        let shown = all.iter().take(MOST_GROUPS);
        let files = shown.flat_map(|group| group.pictures.iter().map(|one| one.file.clone()));
        let files = files.collect();
        Ok((all, files))
    })?;
    let spare = |group: &Twins| i64::try_from(group.pictures.len() - 1).unwrap_or_default();
    let answer = show(&Duplicates {
        total: i64::try_from(all.len()).unwrap_or(i64::MAX),
        copies: all.iter().filter(|group| group.exact).map(spare).sum(),
        groups: all.into_iter().take(MOST_GROUPS).collect(),
        waiting: if reach.open.is_empty() {
            0
        } else {
            waiting(&person)?
        },
        sources: reach.open,
        albums: albums::all()?,
        faces: ruling::has_faces()?,
    })?;
    Ok(answer.watch(sources::subject(&person), &[]))
}

pub fn tidy() -> Result<Tidied> {
    let groups = groups(&me()?.id, &sources::reach()?.lost)?;
    let exact = groups.iter().filter(|group| group.exact);
    let ids: Vec<i64> = exact
        .flat_map(|group| group.pictures.iter().skip(1).map(|twin| twin.id))
        .take(MOST_FACTS / 2)
        .collect();
    marks::archive(ids.clone(), true)?;
    Ok(Tidied { ids })
}

pub fn part(mut ids: Vec<i64>, on: bool) -> Result<()> {
    let person = me()?.id;
    ids.sort_unstable();
    ids.dedup();
    if ids.len() > MOST_IN_GROUP {
        return Err(Error::invalid("choose 50 pictures at most"));
    }
    let own: Option<(i64,)> = statement(
        r#"SELECT count(*) FROM "photo" WHERE "person" = $1
           AND "id" IN (SELECT cast(jsonb_array_elements_text($2) AS bigint))"#,
    )
    .bind(person.clone())
    .bind(Json(ids.clone()))
    .one()?;
    if usize::try_from(own.unwrap_or_default().0) != Ok(ids.len()) {
        return Err(Error::not_found());
    }
    let sql = if on {
        r#"INSERT INTO "parted" ("one", "other")
           SELECT "a"."id", "b"."id" FROM "photo" AS "a" JOIN "photo" AS "b" ON "a"."id" < "b"."id"
           WHERE "a"."id" IN (SELECT cast(jsonb_array_elements_text($1) AS bigint))
           AND "b"."id" IN (SELECT cast(jsonb_array_elements_text($1) AS bigint))
           ON CONFLICT ("one", "other") DO NOTHING"#
    } else {
        r#"DELETE FROM "parted"
           WHERE "one" IN (SELECT cast(jsonb_array_elements_text($1) AS bigint))
           AND "other" IN (SELECT cast(jsonb_array_elements_text($1) AS bigint))"#
    };
    statement(sql).bind(Json(ids)).execute()?;
    acloud::live::changed(sources::subject(&person))
}

#[acloud::pages(part)]
pub mod handlers {
    use acloud::pages::{Answer, data, done};
    use acloud::prelude::*;

    #[data]
    struct Kept {
        ids: Vec<i64>,
        on: bool,
    }

    #[get("/duplicates", read_only)]
    fn duplicates() -> Result<Answer> {
        super::screen()
    }

    #[post("/duplicates/tidy")]
    fn tidy() -> Result<Answer> {
        data(&super::tidy()?)
    }

    #[post("/duplicates/part")]
    fn part(kept: Json<Kept>) -> Result<Answer> {
        let Kept { ids, on } = kept.0;
        super::part(ids, on)?;
        Ok(done())
    }
}
