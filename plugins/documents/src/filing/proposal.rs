use std::collections::{BTreeMap, BTreeSet};

use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;

use super::pattern::{Known, Pattern, Target};
use super::plan::Plan;
use crate::facts::Class;
use crate::shelf::{About, Field, about};
use crate::source::{fresh, is_missing};

const MOST_TRIED: usize = 5;

#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Standing {
    Ready,
    There,
    Missing,
    Locked,
}

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposal {
    pub standing: Standing,
    pub folders: Vec<String>,
    pub name: String,
    pub missing: Vec<Field>,
    pub open: Vec<Field>,
}

struct Lying {
    id: i64,
    name: String,
    spot: Spot,
    sender: Option<String>,
    kind: Option<String>,
    code: Option<String>,
    day: Option<String>,
}

type Spot = (i64, String);
type Row = (
    i64,
    String,
    i64,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

fn lying(person: &str, ids: &[i64]) -> Result<Vec<Lying>> {
    let rows: Vec<Row> = statement(
        r#"SELECT d."id", w."name", p."source", p."name", s."name", k."name", k."code",
                  CASE WHEN strpos(d."settled", 'd') > 0 THEN d."date" ELSE w."day" END
           FROM jsonb_array_elements_text($2) WITH ORDINALITY AS e(id, at)
           JOIN "document" d ON d."id" = e.id::bigint JOIN "place" p ON p."id" = d."place"
           JOIN "paper" w ON w."id" = d."paper"
           LEFT JOIN "label" s ON s."id" = CASE WHEN strpos(d."settled", 's') > 0
               THEN d."sender" ELSE d."guessed_sender" END
           LEFT JOIN "label" k ON k."id" = CASE WHEN strpos(d."settled", 'k') > 0
               THEN d."kind" ELSE d."guessed_kind" END
           WHERE d."person" = $1 AND p."person" = $1 ORDER BY e.at"#,
    )
    .bind(person.to_owned())
    .bind(Json(ids.to_vec()))
    .rows()?;
    let of = |(id, name, source, place, sender, kind, code, day): Row| Lying {
        id,
        name,
        spot: (source, place),
        sender,
        kind,
        code,
        day,
    };
    Ok(rows.into_iter().map(of).collect())
}

fn parted(name: &str) -> (&str, &str) {
    match name.rfind('.') {
        Some(at) if at > 0 && name.len() - at <= 5 => name.split_at(at),
        _ => (name, ".pdf"),
    }
}

fn known(one: &Lying, about: &About, plan: &Plan) -> Known {
    let own = one.kind.clone().filter(|name| !name.is_empty());
    let class = one.code.as_deref().and_then(Class::coded).or(about.class);
    let kind = own.or_else(|| class.map(|class| plan.language.word(class).to_owned()));
    let sender = one.sender.clone().or_else(|| about.named.clone());
    Known {
        sender: sender.unwrap_or_default(),
        kind: kind.unwrap_or_default(),
        day: one.day.clone().unwrap_or_default(),
        number: about.number.clone().unwrap_or_default(),
        stem: parted(&one.name).0.to_owned(),
    }
}

fn base(person: &str, folder: &str) -> Result<Option<Spot>> {
    statement(r#"SELECT "source", "name" FROM "place" WHERE "person" = $1 AND "folder" = $2"#)
        .bind(person.to_owned())
        .bind(folder.to_owned())
        .one()
}

type Taken = BTreeMap<(Spot, String), i64>;

fn taken(person: &str, spots: &BTreeSet<Spot>) -> Result<Taken> {
    if spots.is_empty() {
        return Ok(Taken::new());
    }
    let rows: Vec<(i64, i64, String, String)> = statement(
        r#"SELECT d."id", p."source", p."name", lower(w."name") FROM "document" d
           JOIN "place" p ON p."id" = d."place" JOIN "paper" w ON w."id" = d."paper"
           WHERE d."person" = $1 AND p."person" = $1 AND (NOT p."mixed" OR p."checked" > $2)
             AND EXISTS (SELECT 1 FROM jsonb_array_elements($3) AS s(spot)
                 WHERE (s.spot->>0)::bigint = p."source" AND s.spot->>1 = p."name")"#,
    )
    .bind(person.to_owned())
    .bind(fresh())
    .bind(Json(spots.iter().cloned().collect::<Vec<Spot>>()))
    .rows()?;
    let names = rows
        .into_iter()
        .map(|(id, source, place, name)| (((source, place), name), id));
    Ok(names.collect())
}

fn numbered((stem, end): (&str, &str), turn: usize) -> String {
    match turn {
        0 => format!("{stem}{end}"),
        _ => format!("{stem} ({}){end}", turn + 1),
    }
}

fn free(taken: &mut Taken, spot: &Spot, id: i64, parts: (&str, &str)) -> String {
    let mut turn = 0;
    loop {
        let name = numbered(parts, turn);
        let held = taken.entry((spot.clone(), name.to_lowercase()));
        if *held.or_insert(id) == id {
            return name;
        }
        turn += 1;
    }
}

pub fn proposals(
    person: &str,
    plan: &Plan,
    writable: &BTreeMap<i64, bool>,
) -> Result<BTreeMap<i64, Proposal>> {
    let pattern = Pattern::read(&plan.text)?;
    let ids: Vec<i64> = writable.keys().copied().collect();
    let told = about(&ids)?;
    let nothing = About::default();
    let (root, place) = base(person, &plan.folder)?.unwrap_or((0, plan.name.clone()));
    let spot = |target: &Target| {
        let names: Vec<&str> = target.folders.iter().map(String::as_str).collect();
        (
            root,
            [&[place.as_str()], names.as_slice()].concat().join(" / "),
        )
    };
    let found: Vec<_> = lying(person, &ids)?
        .into_iter()
        .map(|one| {
            let about = told.get(&one.id).unwrap_or(&nothing);
            let target = pattern.target(&known(&one, about, plan));
            (one, about, target)
        })
        .collect();
    let spots = found
        .iter()
        .filter_map(|(.., target)| target.as_ref().ok().map(spot))
        .collect();
    let mut taken = taken(person, &spots)?;
    let fields = pattern.fields();
    let made = found.into_iter().map(|(one, about, target)| {
        let is_open = |field: &Field| about.proposed.contains(field);
        let mut proposal = Proposal {
            standing: Standing::Missing,
            folders: Vec::new(),
            name: String::new(),
            missing: Vec::new(),
            open: fields.iter().copied().filter(is_open).collect(),
        };
        match target {
            Err(missing) => proposal.missing = missing,
            Ok(target) => {
                let spot = spot(&target);
                let parts = (target.stem.as_str(), parted(&one.name).1);
                proposal.name = free(&mut taken, &spot, one.id, parts);
                let is_there = one.spot == spot && one.name == proposal.name;
                proposal.standing = match writable.get(&one.id) {
                    _ if is_there => Standing::There,
                    Some(true) => Standing::Ready,
                    _ => Standing::Locked,
                };
                proposal.folders = target.folders;
            }
        }
        (one.id, proposal)
    });
    Ok(made.collect())
}

pub fn tried(plan: &Plan, ids: &str) -> Result<Vec<Proposal>> {
    let person = me()?.id;
    let ids = ids.split(',').filter_map(|id| id.parse().ok());
    let wanted: Vec<i64> = ids.take(MOST_TRIED).collect();
    let files: Vec<(i64, String)> = statement(
        r#"SELECT d."id", w."file" FROM "document" d JOIN "paper" w ON w."id" = d."paper"
           WHERE d."person" = $1
             AND d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)"#,
    )
    .bind(person.clone())
    .bind(Json(wanted.clone()))
    .rows()?;
    let mut made = proposals(&person, plan, &writable(files)?)?;
    Ok(wanted.iter().filter_map(|id| made.remove(id)).collect())
}

pub fn writable(files: Vec<(i64, String)>) -> Result<BTreeMap<i64, bool>> {
    let mut writable = BTreeMap::new();
    for (id, file) in files {
        match files::get(&file) {
            Ok(entry) => writable.insert(id, entry.writable),
            Err(error) if is_missing(&error) => None,
            Err(error) => return Err(error),
        };
    }
    Ok(writable)
}
