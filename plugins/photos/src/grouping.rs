use std::collections::HashSet;

use acloud::db::statement;
use acloud::prelude::*;

use crate::eyes::{Group, Traits};
use crate::looking::{Seen, Task};
use crate::{consent, ruling};

const AT_ONCE: i64 = 500;
const HALF: f64 = 0.5;

pub struct Crowd {
    person: String,
    groups: Vec<Group>,
    named: HashSet<i64>,
    apart: HashSet<(i64, i64)>,
}

fn pair(one: i64, other: i64) -> (i64, i64) {
    (one.min(other), one.max(other))
}

fn parted(person: &str) -> Result<HashSet<(i64, i64)>> {
    let mut found = HashSet::new();
    let mut last = 0;
    loop {
        let rows: Vec<(i64, i64, i64)> = statement(
            r#"SELECT "apart"."id", "one", "other" FROM "apart"
               JOIN "someone" ON "someone"."id" = "apart"."one"
               WHERE "someone"."owner" = $1 AND "apart"."id" > $2
               ORDER BY "apart"."id" LIMIT $3"#,
        )
        .bind(person.to_owned())
        .bind(last)
        .bind(AT_ONCE)
        .rows()?;
        let Some((newest, ..)) = rows.last() else {
            return Ok(found);
        };
        last = *newest;
        found.extend(rows.into_iter().map(|(_, one, other)| (one, other)));
    }
}

impl Crowd {
    pub fn of(person: &str) -> Result<Self> {
        let mut crowd = Self {
            person: person.to_owned(),
            groups: Vec::new(),
            named: HashSet::new(),
            apart: HashSet::new(),
        };
        let mut last = 0;
        loop {
            let rows: Vec<(i64, i64, Vec<u8>, bool)> = statement(
                r#"SELECT "id", "count", "middle", "name" <> '' FROM "someone"
                   WHERE "owner" = $1 AND "id" > $2 ORDER BY "id" LIMIT $3"#,
            )
            .bind(crowd.person.clone())
            .bind(last)
            .bind(AT_ONCE)
            .rows()?;
            let Some((newest, ..)) = rows.last() else {
                break;
            };
            last = *newest;
            for (id, count, middle, is_named) in rows {
                if let Some(middle) = Traits::from_bytes(&middle) {
                    crowd.groups.push(Group { id, count, middle });
                }
                if is_named {
                    crowd.named.insert(id);
                }
            }
        }
        crowd.apart = parted(person)?;
        Ok(crowd)
    }

    pub fn groups(&self) -> &[Group] {
        &self.groups
    }

    pub fn is_apart(&self, one: i64, other: i64) -> bool {
        self.apart.contains(&pair(one, other))
    }

    fn put(&mut self, group: Group) -> Result<()> {
        statement(r#"UPDATE "someone" SET "count" = $1, "middle" = $2 WHERE "id" = $3"#)
            .bind(group.count)
            .bind(group.middle.to_bytes())
            .bind(group.id)
            .execute()?;
        self.groups.retain(|other| other.id != group.id);
        self.groups.push(group);
        Ok(())
    }

    pub fn begin(&mut self, count: i64, middle: Traits) -> Result<i64> {
        let made: Option<(i64,)> = statement(
            r#"INSERT INTO "someone" ("owner", "name", "hidden", "count", "middle")
               VALUES ($1, '', false, $2, $3) RETURNING "id""#,
        )
        .bind(self.person.clone())
        .bind(count)
        .bind(middle.to_bytes())
        .one()?;
        let (id,) = made.ok_or_else(|| Error::internal("nobody was made"))?;
        self.groups.push(Group { id, count, middle });
        Ok(id)
    }

    pub fn join(&mut self, into: i64, from: i64) -> Result<()> {
        let find = |id: i64| self.groups.iter().find(|group| group.id == id);
        let (Some(one), Some(other)) = (find(into), find(from)) else {
            return Err(Error::not_found());
        };
        let joined = one
            .joined(other)
            .ok_or_else(|| Error::internal("these faces cannot be joined"))?;
        statement(r#"UPDATE "face" SET "someone" = $1 WHERE "someone" = $2"#)
            .bind(into)
            .bind(from)
            .execute()?;
        let others: Vec<i64> = self
            .apart
            .iter()
            .filter_map(|&(one, other)| match (one == from, other == from) {
                (true, _) => Some(other),
                (_, true) => Some(one),
                _ => None,
            })
            .collect();
        for other in others {
            self.part(into, other)?;
        }
        statement(r#"DELETE FROM "someone" WHERE "id" = $1"#)
            .bind(from)
            .execute()?;
        self.groups.retain(|group| group.id != from);
        self.named.remove(&from);
        self.apart
            .retain(|(one, other)| *one != from && *other != from);
        self.put(joined)
    }

    pub fn part(&mut self, one: i64, other: i64) -> Result<()> {
        if one == other {
            return Ok(());
        }
        let (one, other) = pair(one, other);
        statement(r#"INSERT INTO "apart" ("one", "other") VALUES ($1, $2) ON CONFLICT DO NOTHING"#)
            .bind(one)
            .bind(other)
            .execute()?;
        self.apart.insert((one, other));
        Ok(())
    }

    fn beside(&self, id: i64) -> Result<HashSet<i64>> {
        let rows: Vec<(i64,)> = statement(
            r#"SELECT DISTINCT "near"."someone" FROM "face"
               JOIN "face" AS "near" ON "near"."photo" = "face"."photo"
               WHERE "face"."someone" = $1 AND "near"."someone" <> $1"#,
        )
        .bind(id)
        .rows()?;
        Ok(rows.into_iter().map(|(id,)| id).collect())
    }

    fn settle(&mut self, id: i64) -> Result<()> {
        let mut id = id;
        loop {
            let beside = self.beside(id)?;
            let Some(group) = self.groups.iter().find(|group| group.id == id) else {
                return Ok(());
            };
            let is_named = self.named.contains(&id);
            let free = self.groups.iter().filter(|other| {
                !beside.contains(&other.id)
                    && !self.is_apart(id, other.id)
                    && !(is_named && self.named.contains(&other.id))
            });
            let Some(found) = group.nearest(free).map(|found| found.id) else {
                return Ok(());
            };
            let (into, from) = if is_named { (id, found) } else { (found, id) };
            self.join(into, from)?;
            id = into;
        }
    }
}

struct Known {
    someone: i64,
    place: [f64; 4],
    traits: Traits,
}

type KnownRow = (i64, f64, f64, f64, f64, Vec<u8>);

fn known_in(photo: i64) -> Result<Vec<Known>> {
    let rows: Vec<KnownRow> = statement(
        r#"DELETE FROM "face" WHERE "photo" = $1
           RETURNING "someone", "left", "top", "width", "height", "traits""#,
    )
    .bind(photo)
    .rows()?;
    let known = rows.into_iter().filter_map(|row| {
        let (someone, left, top, width, height, traits) = row;
        Some(Known {
            someone,
            place: [left, top, width, height],
            traits: Traits::from_bytes(&traits)?,
        })
    });
    Ok(known.collect())
}

fn overlap(one: [f64; 4], other: [f64; 4]) -> f64 {
    let shared = |start: usize| {
        let side = start + 2;
        let end = (one[start] + one[side]).min(other[start] + other[side]);
        (end - one[start].max(other[start])).max(0.0)
    };
    let both = shared(0) * shared(1);
    let all = one[2] * one[3] + other[2] * other[3] - both;
    if all > 0.0 { both / all } else { 0.0 }
}

fn carried(known: &[Known], faces: &[(Seen, Traits)]) -> Vec<Option<i64>> {
    let mut pairs = Vec::new();
    for (from, old) in known.iter().enumerate() {
        for (to, (seen, traits)) in faces.iter().enumerate() {
            let place = overlap(old.place, [seen.left, seen.top, seen.width, seen.height]);
            if old.traits.is_same_in_one_picture(traits, place > HALF) {
                let likeness = f64::from(old.traits.likeness(traits));
                pairs.push((likeness + place, from, to));
            }
        }
    }
    pairs.sort_by(|(one, ..), (other, ..)| other.total_cmp(one));
    let mut found = vec![None; faces.len()];
    let mut used = HashSet::new();
    for (_, from, to) in pairs {
        if found[to].is_none() && used.insert(from) {
            found[to] = Some(known[from].someone);
        }
    }
    found
}

pub fn forget_empty() -> Result<()> {
    statement(
        r#"DELETE FROM "someone" WHERE NOT EXISTS (
               SELECT 1 FROM "face" WHERE "face"."someone" = "someone"."id")"#,
    )
    .execute()?;
    Ok(())
}

pub fn count_some_again() -> Result<bool> {
    if !ruling::has_faces()? {
        return Ok(false);
    }
    let wrong: Option<(i64, String)> = statement(
        r#"SELECT "id", "owner" FROM "someone" WHERE "count" <> (
               SELECT count(*) FROM "face" WHERE "face"."someone" = "someone"."id") LIMIT 1"#,
    )
    .one()?;
    let Some((id, owner)) = wrong else {
        return Ok(false);
    };
    if consent::holds(&owner)? {
        count_again(id)?;
    } else {
        consent::take_back(&owner)?;
    }
    Ok(true)
}

pub fn take_out(person: &str, someone: i64, photos: &[i64]) -> Result<()> {
    let faces: Vec<(i64, Vec<u8>)> = statement(
        r#"SELECT "id", "traits" FROM "face" WHERE "someone" = $1
           AND "photo" IN (SELECT cast(jsonb_array_elements_text($2) AS bigint)) LIMIT 100"#,
    )
    .bind(someone)
    .bind(Json(photos.to_vec()))
    .rows()?;
    let mut crowd = Crowd::of(person)?;
    let mut made = Vec::new();
    for (face, traits) in faces {
        let Some(traits) = Traits::from_bytes(&traits) else {
            continue;
        };
        let other = crowd.begin(1, traits)?;
        statement(r#"UPDATE "face" SET "someone" = $1 WHERE "id" = $2"#)
            .bind(other)
            .bind(face)
            .execute()?;
        crowd.part(someone, other)?;
        made.push(other);
    }
    count_again(someone)?;
    made.into_iter().try_for_each(|id| crowd.settle(id))
}

fn count_again(someone: i64) -> Result<()> {
    let mut parts: Vec<(Traits, i64)> = Vec::new();
    let mut last = 0;
    loop {
        let rows: Vec<(i64, Vec<u8>)> = statement(
            r#"SELECT "id", "traits" FROM "face" WHERE "someone" = $1 AND "id" > $2
               ORDER BY "id" LIMIT $3"#,
        )
        .bind(someone)
        .bind(last)
        .bind(AT_ONCE)
        .rows()?;
        let Some((newest, _)) = rows.last() else {
            break;
        };
        last = *newest;
        let all: Vec<Traits> = rows
            .iter()
            .filter_map(|(_, traits)| Traits::from_bytes(traits))
            .collect();
        let count = i64::try_from(all.len()).unwrap_or(i64::MAX);
        parts.extend(Traits::middle(all.iter().map(|one| (one, 1))).map(|middle| (middle, count)));
    }
    let count: i64 = parts.iter().map(|(_, count)| count).sum();
    let middle = Traits::middle(parts.iter().map(|(middle, count)| (middle, *count)));
    let Some(middle) = middle.filter(|_| count > 0) else {
        return statement(r#"DELETE FROM "someone" WHERE "id" = $1"#)
            .bind(someone)
            .execute()
            .map(|_| ());
    };
    statement(r#"UPDATE "someone" SET "count" = $1, "middle" = $2 WHERE "id" = $3"#)
        .bind(count)
        .bind(middle.to_bytes())
        .bind(someone)
        .execute()
        .map(|_| ())
}

fn put_face(photo: i64, someone: i64, (face, traits): &(Seen, Traits)) -> Result<()> {
    statement(
        r#"INSERT INTO "face" ("photo", "someone", "left", "top", "width", "height", "traits")
           VALUES ($1, $2, $3, $4, $5, $6, $7)"#,
    )
    .bind(photo)
    .bind(someone)
    .bind(face.left)
    .bind(face.top)
    .bind(face.width)
    .bind(face.height)
    .bind(traits.to_bytes())
    .execute()?;
    Ok(())
}

pub fn take_in(task: &Task, faces: Vec<Seen>) -> Result<()> {
    let faces: Vec<(Seen, Traits)> = faces
        .into_iter()
        .filter_map(|face| Traits::new(face.traits.clone()).map(|traits| (face, traits)))
        .collect();
    let known = known_in(task.photo)?;
    let mut new = Vec::new();
    for (face, someone) in faces.iter().zip(carried(&known, &faces)) {
        match someone {
            Some(someone) => put_face(task.photo, someone, face)?,
            None => new.push(face),
        }
    }
    let touched: HashSet<i64> = known.iter().map(|known| known.someone).collect();
    touched.into_iter().try_for_each(count_again)?;
    if new.is_empty() {
        return Ok(());
    }
    let mut crowd = Crowd::of(&task.person)?;
    let mut made = Vec::new();
    for face in new {
        let someone = crowd.begin(1, face.1.clone())?;
        put_face(task.photo, someone, face)?;
        made.push(someone);
    }
    made.into_iter().try_for_each(|id| crowd.settle(id))
}
