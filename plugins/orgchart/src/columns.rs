use std::collections::HashMap;

use acloud::db;
use acloud::prelude::*;

use crate::access::{Part, Reach};
use crate::state::{Look, Looks};

pub const TOP: i32 = -1;
const MOST_BYTES: usize = 700_000;
const EACH: usize = 60;
const NEWEST: &str = r#"SELECT coalesce(max("id"), 0)::bigint FROM "change" WHERE "chart" = $1"#;

#[data]
#[derive(Clone, Debug, Default)]
pub struct Columns {
    pub ids: Vec<i64>,
    pub leads: Vec<i32>,
    pub seconds: Vec<i32>,
    pub names: Vec<String>,
    pub titles: Vec<i32>,
    pub departments: Vec<i32>,
    pub places: Vec<i32>,
    pub roles: Vec<i32>,
    pub words: Vec<String>,
    pub mine: Vec<i32>,
    pub total: i32,
    pub stamp: i64,
}

#[derive(Default)]
struct Words {
    known: HashMap<String, i32>,
    all: Vec<String>,
    size: usize,
}

fn written(text: &str) -> usize {
    let twice = |byte: &u8| matches!(byte, b'"' | b'\\' | b'\n');
    text.len() + text.as_bytes().iter().filter(|byte| twice(byte)).count() + 3
}

impl Words {
    fn at(&mut self, word: &str) -> i32 {
        if let Some(at) = self.known.get(word) {
            return *at;
        }
        let at = number(self.all.len());
        self.known.insert(word.to_owned(), at);
        self.all.push(word.to_owned());
        self.size += written(word);
        at
    }
}

fn number(at: usize) -> i32 {
    i32::try_from(at).unwrap_or(i32::MAX)
}

pub fn place(look: &Look) -> &str {
    let of_people = look.holders.iter().map(|one| one.place.as_str());
    of_people
        .chain([look.place.as_str()])
        .find(|place| !place.is_empty())
        .unwrap_or_default()
}

fn stamp(chart: Id) -> Result<i64> {
    let newest: Option<(i64,)> = db::statement(NEWEST).bind(chart).one()?;
    Ok(newest.map_or(0, |(id,)| id))
}

pub fn of(reach: &Reach, looks: &Looks, from: usize) -> Result<Columns> {
    let at: HashMap<i64, i32> = looks
        .keys()
        .enumerate()
        .map(|(at, id)| (*id, number(at)))
        .collect();
    let find = |id: Option<i64>| id.and_then(|id| at.get(&id).copied()).unwrap_or(TOP);
    let is_lead = matches!(reach.part, Part::Below { .. });
    let mut words = Words::default();
    let mut found = Columns {
        total: number(looks.len()),
        stamp: stamp(reach.chart.id)?,
        ..Columns::default()
    };
    words.at("");
    let mut size = 0;
    for (here, (id, look)) in looks.iter().enumerate().skip(from) {
        if size + words.size + found.ids.len() * EACH > MOST_BYTES {
            break;
        }
        let names: Vec<&str> = look.holders.iter().map(|one| one.name.as_str()).collect();
        let names = names.join("\n");
        size += written(&names);
        found.ids.push(*id);
        found.leads.push(find(look.lead));
        found.seconds.push(find(look.second));
        found.names.push(names);
        found.titles.push(words.at(&look.title));
        found.departments.push(words.at(&look.department));
        found.roles.push(words.at(&look.roles.join("\n")));
        let shown = if reach.may_see("place", *id) {
            place(look)
        } else {
            ""
        };
        found.places.push(words.at(shown));
        if is_lead && reach.may_change(*id) {
            found.mine.push(number(here));
        }
    }
    found.words = words.all;
    Ok(found)
}
