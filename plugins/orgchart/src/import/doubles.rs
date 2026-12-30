use std::collections::{HashMap, HashSet};

use acloud::prelude::*;

use super::heads::Row;
use super::plan::{Accounts, Plan};
use crate::state::{Look, Looks, Sitting};
use crate::tables::Joined;
use crate::text::key;

#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct Double {
    pub line: i32,
    pub name: String,
    pub address: String,
    pub seat: i64,
    pub title: String,
    pub held: String,
    pub joined: bool,
}

fn namesake<'a>(look: &'a Look, row: &Row) -> Option<&'a Sitting> {
    let mut people = look.holders.iter();
    people.find(|one| one.person.is_some() && key(&one.name) == key(&row.name))
}

pub fn join(rows: &[Row], current: &Looks, joined: &[Joined], accounts: &mut Accounts) {
    let seats: HashMap<i32, i64> = joined.iter().map(|one| (one.line, one.seat)).collect();
    for row in rows {
        let look = seats.get(&row.line).and_then(|seat| current.get(seat));
        let Some(one) = look.and_then(|look| namesake(look, row)) else {
            continue;
        };
        if let Some(person) = &one.person {
            let account = || (person.clone(), one.name.clone());
            accounts.entry(row.line).or_insert_with(account);
        }
    }
}

pub fn of(
    rows: &[Row],
    current: &Looks,
    plan: &Plan,
    accounts: &Accounts,
    joined: &[Joined],
) -> Vec<Double> {
    let mut held: HashMap<String, Vec<(i64, &Sitting)>> = HashMap::new();
    for (seat, look) in current {
        for one in look.holders.iter().filter(|one| one.person.is_some()) {
            held.entry(key(&one.name)).or_default().push((*seat, one));
        }
    }
    let is_joined = |line: i32| joined.iter().any(|one| one.line == line);
    let found: HashSet<&str> = rows
        .iter()
        .filter(|row| !is_joined(row.line))
        .filter_map(|row| accounts.get(&row.line))
        .map(|(person, _)| person.as_str())
        .collect();
    let lines: HashMap<i32, i64> = plan
        .lines
        .iter()
        .map(|(seat, line)| (*line, *seat))
        .collect();
    let mut doubles = Vec::new();
    for row in rows.iter().filter(|row| !row.name.is_empty()) {
        let joins = joined.iter().find(|one| one.line == row.line);
        if joins.is_none() && accounts.contains_key(&row.line) {
            continue;
        }
        let Some(same) = held.get(&key(&row.name)) else {
            continue;
        };
        let here = lines.get(&row.line);
        if joins.is_none() && same.iter().any(|(seat, _)| Some(seat) == here) {
            continue;
        }
        let is_free = |one: &Sitting| one.person.as_deref().is_some_and(|id| !found.contains(id));
        let wanted = same.iter().find(|(seat, one)| match joins {
            Some(joins) => joins.seat == *seat,
            None => is_free(one),
        });
        let Some((seat, one)) = wanted else {
            continue;
        };
        doubles.push(Double {
            line: row.line,
            name: one.name.clone(),
            address: row.address.clone(),
            seat: *seat,
            title: current
                .get(seat)
                .map(|look| look.title.clone())
                .unwrap_or_default(),
            held: one.address.clone(),
            joined: joins.is_some(),
        });
    }
    doubles
}
