use std::collections::BTreeMap;

use acloud::db;
use acloud::prelude::*;

use crate::profile;

const AT_ONCE: i64 = 1000;
const SEATS: &str = r#"SELECT "id", "title", "department", "place", "lead", "second", "deputy", "roles"
    FROM "seat" WHERE "chart" = $1 AND "gone" = false AND "id" > $2 ORDER BY "id" LIMIT $3"#;
const HOLDERS: &str = r#"SELECT "id", "seat", "person", "name", "address", "phone", "place", "since"
    FROM "holder" WHERE "chart" = $1 AND "id" > $2 ORDER BY "id" LIMIT $3"#;
const SOME_SEATS: &str = r#"SELECT "id", "title", "department", "place", "lead", "second", "deputy",
    "roles", "gone" FROM "seat" WHERE "chart" = $1
    AND "id" IN (SELECT jsonb_array_elements_text($2)::bigint)"#;
const SOME_HOLDERS: &str = r#"SELECT "id", "seat", "person", "name", "address", "phone", "place",
    "since" FROM "holder" WHERE "chart" = $1
    AND "seat" IN (SELECT jsonb_array_elements_text($2)::bigint) ORDER BY "rank", "id""#;

type SeatRow = (
    Id,
    String,
    String,
    String,
    Option<Id>,
    Option<Id>,
    Option<Id>,
    Json<Vec<String>>,
);
type SomeSeat = (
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

fn with_profiles(looks: &mut Looks) -> Result<()> {
    let people: Vec<String> = looks
        .values()
        .flat_map(|look| &look.holders)
        .filter_map(|one| one.person.clone())
        .collect();
    if people.is_empty() {
        return Ok(());
    }
    let known = profile::of(&people)?;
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
    key: impl Fn(&Row) -> Id,
) -> Result<Vec<Row>> {
    let mut found: Vec<Row> = Vec::new();
    loop {
        let after = found.last().map_or(0, |row| key(row).get());
        let rows: Vec<Row> = db::statement(text)
            .bind(chart)
            .bind(after)
            .bind(AT_ONCE)
            .rows()?;
        let is_last = (rows.len() as i64) < AT_ONCE;
        found.extend(rows);
        if is_last {
            return Ok(found);
        }
    }
}

pub fn all(chart: Id) -> Result<Looks> {
    let seats = every::<SeatRow>(SEATS, chart, |row| row.0)?.into_iter();
    let mut looks: Looks = seats
        .map(
            |(id, title, department, place, lead, second, deputy, roles)| {
                let look = Look {
                    title,
                    department,
                    place,
                    lead: plain(lead),
                    second: plain(second),
                    deputy: plain(deputy),
                    roles: roles.0,
                    gone: false,
                    holders: Vec::new(),
                };
                (id.get(), look)
            },
        )
        .collect();
    seated(&mut looks, every::<HolderRow>(HOLDERS, chart, |row| row.0)?);
    with_profiles(&mut looks)?;
    Ok(looks)
}

pub fn some(chart: Id, ids: &[i64]) -> Result<Looks> {
    let mut looks = Looks::new();
    for part in ids.chunks(500) {
        let ids = Json(part.to_vec());
        let rows: Vec<SomeSeat> = db::statement(SOME_SEATS)
            .bind(chart)
            .bind(Json(part.to_vec()))
            .rows()?;
        for (id, title, department, place, lead, second, deputy, roles, gone) in rows {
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
        let rows = db::statement(SOME_HOLDERS).bind(chart).bind(ids).rows()?;
        seated(&mut looks, rows);
    }
    with_profiles(&mut looks)?;
    Ok(looks)
}

pub fn one(chart: Id, seat: i64) -> Result<Look> {
    some(chart, &[seat])?
        .remove(&seat)
        .filter(|look| !look.gone)
        .ok_or_else(Error::not_found)
}
