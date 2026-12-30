use std::collections::BTreeMap;

use acloud::db;
use acloud::prelude::*;

use crate::profile;

const AT_ONCE: usize = 500;
const SEATS: &str = r#"SELECT "id", "title", "department", "place", "lead", "second", "deputy",
    "roles", "gone" FROM
    (SELECT *, sum(200 + octet_length("title") + octet_length("department")
       + octet_length("place") + octet_length("roles"::text)) OVER (ORDER BY "id") AS "size"
     FROM (SELECT * FROM "seat" WHERE "chart" = $1 AND "id" > $2
       AND (CASE WHEN $3::jsonb IS NULL THEN "gone" = false
         ELSE "id" IN (SELECT jsonb_array_elements_text($3)::bigint) END)
       ORDER BY "id" LIMIT 1000) AS "next") AS "sized"
    WHERE "size" <= 400000 ORDER BY "id""#;
const HOLDERS: &str = r#"SELECT "id", "seat", "person", "name", "address", "phone", "place", "since"
    FROM (SELECT *, sum(200 + octet_length("name") + octet_length("address")
       + octet_length("phone") + octet_length("place")) OVER (ORDER BY "id") AS "size"
     FROM (SELECT * FROM "holder" WHERE "chart" = $1 AND "id" > $2
       AND ($3::jsonb IS NULL OR "seat" IN (SELECT jsonb_array_elements_text($3)::bigint))
       ORDER BY "id" LIMIT 1000) AS "next") AS "sized"
    WHERE "size" <= 400000 ORDER BY "id""#;

type SeatRow = (
    Id,
    String,
    String,
    String,
    Option<Id>,
    Option<Id>,
    Option<Id>,
    Json<Vec<String>>,
    bool,
);
type HolderRow = (
    Id,
    Id,
    Option<String>,
    String,
    String,
    String,
    String,
    String,
);

#[data]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sitting {
    pub person: Option<String>,
    pub name: String,
    pub address: String,
    pub phone: String,
    pub place: String,
    pub since: String,
}

#[data]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Look {
    pub title: String,
    pub department: String,
    pub place: String,
    pub lead: Option<i64>,
    pub second: Option<i64>,
    pub deputy: Option<i64>,
    #[serde(default)]
    pub roles: Vec<String>,
    pub gone: bool,
    pub holders: Vec<Sitting>,
}

pub type Looks = BTreeMap<i64, Look>;

impl Look {
    pub fn size(&self) -> usize {
        let of_people = self
            .holders
            .iter()
            .map(|one| one.name.len() + one.address.len() + one.phone.len() + one.place.len());
        let of_roles = self.roles.iter().map(String::len);
        let words = self.title.len() + self.department.len() + self.place.len();
        words + of_people.chain(of_roles).sum::<usize>()
    }

    pub fn label(&self) -> String {
        match self.holders.as_slice() {
            [] => self.title.clone(),
            all => {
                let names: Vec<&str> = all.iter().map(|one| one.name.as_str()).collect();
                names.join(", ")
            }
        }
    }
}

fn plain(id: Option<Id>) -> Option<i64> {
    id.map(Id::get)
}

fn seated(looks: &mut Looks, rows: Vec<HolderRow>) {
    for (_, seat, person, name, address, phone, place, since) in rows {
        if let Some(look) = looks.get_mut(&seat.get()) {
            look.holders.push(Sitting {
                person,
                name,
                address,
                phone,
                place,
                since,
            });
        }
    }
}

fn with_profiles(chart: Id, looks: &mut Looks) -> Result<()> {
    let people: Vec<String> = looks
        .values()
        .flat_map(|look| &look.holders)
        .filter_map(|one| one.person.clone())
        .collect();
    if people.is_empty() {
        return Ok(());
    }
    let known = profile::of(chart, &people)?;
    for look in looks.values_mut() {
        let found = look
            .holders
            .iter()
            .filter_map(|one| one.person.as_ref())
            .find_map(|person| known.get(person));
        if let Some(position) = found {
            look.title.clone_from(&position.title);
            look.department.clone_from(&position.department);
        }
    }
    Ok(())
}

fn every<Row: acloud::db::FromRow>(
    text: &'static str,
    chart: Id,
    seats: Option<&[i64]>,
    key: impl Fn(&Row) -> Id,
) -> Result<Vec<Row>> {
    let mut found: Vec<Row> = Vec::new();
    loop {
        let after = found.last().map_or(0, |row| key(row).get());
        let rows: Vec<Row> = db::statement(text)
            .bind(chart)
            .bind(after)
            .bind(seats.map(|seats| Json(seats.to_vec())))
            .rows()?;
        if rows.is_empty() {
            return Ok(found);
        }
        found.extend(rows);
    }
}

fn read(chart: Id, asked: Option<&[i64]>, looks: &mut Looks) -> Result<()> {
    for row in every::<SeatRow>(SEATS, chart, asked, |row| row.0)? {
        let (id, title, department, place, lead, second, deputy, roles, gone) = row;
        let look = Look {
            title,
            department,
            place,
            lead: plain(lead),
            second: plain(second),
            deputy: plain(deputy),
            roles: roles.0,
            gone,
            holders: Vec::new(),
        };
        looks.insert(id.get(), look);
    }
    seated(
        looks,
        every(HOLDERS, chart, asked, |row: &HolderRow| row.0)?,
    );
    Ok(())
}

pub fn all(chart: Id) -> Result<Looks> {
    let mut looks = Looks::new();
    read(chart, None, &mut looks)?;
    with_profiles(chart, &mut looks)?;
    Ok(looks)
}

pub fn some(chart: Id, ids: &[i64]) -> Result<Looks> {
    let mut looks = Looks::new();
    for part in ids.chunks(AT_ONCE) {
        read(chart, Some(part), &mut looks)?;
    }
    with_profiles(chart, &mut looks)?;
    Ok(looks)
}

pub fn one(chart: Id, seat: i64) -> Result<Look> {
    some(chart, &[seat])?
        .remove(&seat)
        .filter(|look| !look.gone)
        .ok_or_else(Error::not_found)
}
