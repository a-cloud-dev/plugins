use std::collections::HashMap;

use acloud::prelude::*;

use crate::access::{Part, Reach};
use crate::state::{Look, Looks};

pub const TOP: i32 = -1;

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
}

#[derive(Default)]
struct Words {
    known: HashMap<String, i32>,
    all: Vec<String>,
}

impl Words {
    fn at(&mut self, word: &str) -> i32 {
        if let Some(at) = self.known.get(word) {
            return *at;
        }
        let at = number(self.all.len());
        self.known.insert(word.to_owned(), at);
        self.all.push(word.to_owned());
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

pub fn of(reach: &Reach, looks: &Looks) -> Columns {
    let at: HashMap<i64, i32> = looks
        .keys()
        .enumerate()
        .map(|(at, id)| (*id, number(at)))
        .collect();
    let find = |id: Option<i64>| id.and_then(|id| at.get(&id).copied());
    let mut words = Words::default();
    let mut found = Columns::default();
    words.at("");
    for (id, look) in looks {
        let here = number(found.ids.len());
        let names: Vec<&str> = look.holders.iter().map(|one| one.name.as_str()).collect();
        found.ids.push(*id);
        found.leads.push(find(look.lead).unwrap_or(TOP));
        found.seconds.push(find(look.second).unwrap_or(TOP));
        found.names.push(names.join("\n"));
        found.titles.push(words.at(&look.title));
        found.departments.push(words.at(&look.department));
        found.roles.push(words.at(&look.roles.join("\n")));
        let shown = if reach.may_see("place", *id) {
            place(look)
        } else {
            ""
        };
        found.places.push(words.at(shown));
        if matches!(reach.part, Part::Below { .. }) && reach.may_change(*id) {
            found.mine.push(here);
        }
    }
    found.words = words.all;
    found
}
