use std::collections::{HashMap, HashSet};

use acloud::prelude::*;

use super::heads::Row;
use super::known::{Known, Whom};
use crate::day;
use crate::state::{Look, Looks, Sitting};
use crate::text::{self, LINE, NAME, PHONE};
use crate::tree;

#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    pub line: i32,
    pub kind: String,
    pub value: String,
}

#[derive(Default)]
pub struct Plan {
    pub looks: Looks,
    pub problems: Vec<Problem>,
    pub lines: HashMap<i64, i32>,
}

struct Placed<'a> {
    row: &'a Row,
    seat: i64,
}

fn put(field: &mut String, wanted: &str, most: usize) {
    if !wanted.is_empty() {
        text::within(wanted, most).clone_into(field);
    }
}

type Accounts = HashMap<String, (String, String)>;

struct Before<'a> {
    current: &'a Looks,
    accounts: &'a Accounts,
    open: HashMap<i32, i64>,
}

pub fn make(rows: &[Row], current: &Looks, accounts: &Accounts) -> Plan {
    let mut plan = Plan::default();
    let mut known = Known::of(current);
    let person = |row: &Row| {
        let found = accounts.get(&text::key(&row.address));
        found.map(|(person, _)| person.clone())
    };
    let before = Before {
        current,
        accounts,
        open: known.open_ones(rows, person),
    };
    let mut placed = Vec::with_capacity(rows.len());
    let first = -i64::try_from(rows.len()).unwrap_or(i64::MAX);
    for (row, fresh) in rows.iter().zip(first..) {
        match place(&mut plan, &known, row, fresh, &before) {
            Ok(seat) => {
                known.add(row, person(row), seat);
                plan.lines.insert(seat, row.line);
                placed.push(Placed { row, seat });
            }
            Err(kind) => plan.problem(row, kind, &row.name),
        }
    }
    for one in &placed {
        link(&mut plan, &known, one);
    }
    without_circles(&mut plan, current, &placed);
    plan
}

impl Plan {
    fn problem(&mut self, row: &Row, kind: &str, value: &str) {
        self.problems.push(Problem {
            line: row.line,
            kind: kind.to_owned(),
            value: value.to_owned(),
        });
    }
}

fn place(
    plan: &mut Plan,
    known: &Known,
    row: &Row,
    fresh: i64,
    before: &Before<'_>,
) -> Result<i64, &'static str> {
    if row.name.is_empty() && row.title.is_empty() {
        return Err("empty");
    }
    let current = before.current;
    let account = before.accounts.get(&text::key(&row.address));
    let found = known.of_row(row, account.map(|(person, _)| person.as_str()));
    let beside = known.beside(row);
    let is_taken = |seat: &i64| plan.looks.contains_key(seat) && beside != Some(*seat);
    let found = found.filter(|seat| !(is_namesake(row) && is_taken(seat)));
    let open = before.open.get(&row.line).copied();
    let open = open.filter(|seat| !plan.looks.contains_key(seat));
    let seat = found.or(beside).or(open).unwrap_or(fresh);
    let is_shared = beside == Some(seat) || shares(current, seat, row);
    if plan.looks.contains_key(&seat) && !is_shared {
        return Err("twice");
    }
    let mut look = match plan.looks.remove(&seat) {
        Some(look) => look,
        None => current.get(&seat).cloned().unwrap_or_default(),
    };
    put(&mut look.title, &row.title, LINE);
    put(&mut look.department, &row.department, LINE);
    if !row.roles.is_empty() {
        match text::roles(row.roles.split([',', ';', '\n'])) {
            Ok(roles) => look.roles = roles,
            Err(_) => plan.problem(row, "roles", &row.roles),
        }
    }
    if row.name.is_empty() {
        put(&mut look.place, &row.place, LINE);
    } else {
        sit(&mut look, row, account);
    }
    plan.looks.insert(seat, look);
    if !row.since.is_empty() && !day::is_day(&row.since) {
        plan.problem(row, "day", &row.since);
    }
    Ok(seat)
}

fn is_namesake(row: &Row) -> bool {
    row.address.is_empty() && !row.number.is_empty()
}

fn shares(current: &Looks, seat: i64, row: &Row) -> bool {
    let others = current.get(&seat).map_or(0, |look| look.holders.len());
    others > 1 && !row.address.is_empty()
}

fn sit(look: &mut Look, row: &Row, account: Option<&(String, String)>) {
    let address = text::key(&row.address);
    let name = text::key(&row.name);
    let is_same = |one: &mut Sitting| match (&one.person, account) {
        (Some(held), Some((person, _))) => held == person,
        (Some(_), None) if !address.is_empty() => text::key(&one.address) == address,
        _ if !address.is_empty() && !one.address.is_empty() => text::key(&one.address) == address,
        _ => text::key(&one.name) == name,
    };
    let at = look.holders.iter_mut().position(is_same);
    let mut one = match at {
        Some(at) => look.holders.remove(at),
        None => Sitting::default(),
    };
    match account {
        Some((person, name)) => {
            one.person = Some(person.clone());
            one.name.clone_from(name);
        }
        None if one.person.is_none() => one.name = text::within(&row.name, NAME).to_owned(),
        None => {}
    }
    put(&mut one.address, &row.address, NAME * 2);
    put(&mut one.phone, &row.phone, PHONE);
    put(&mut one.place, &row.place, LINE);
    if day::is_day(&row.since) {
        one.since.clone_from(&row.since);
    }
    look.holders.insert(at.unwrap_or(look.holders.len()), one);
}

fn link(plan: &mut Plan, known: &Known, one: &Placed<'_>) {
    let Placed { row, seat } = one;
    let mut found = [None; 3];
    for (at, wanted) in [&row.lead, &row.second, &row.deputy]
        .into_iter()
        .enumerate()
    {
        if wanted.is_empty() {
            continue;
        }
        match known.whom(wanted) {
            Whom::One(id) if id == *seat => plan.problem(row, "self", wanted),
            Whom::One(id) => found[at] = Some(id),
            Whom::Nobody => plan.problem(row, "unknown", wanted),
            Whom::Several => plan.problem(row, "several", wanted),
        }
    }
    if let Some(look) = plan.looks.get_mut(seat) {
        look.lead = found[0].or(look.lead);
        look.second = found[1].or(look.second);
        look.deputy = found[2].or(look.deputy);
    }
}

fn without_circles(plan: &mut Plan, current: &Looks, placed: &[Placed<'_>]) {
    let rows: HashMap<i64, &Row> = placed.iter().map(|one| (one.seat, one.row)).collect();
    loop {
        let mut leads: tree::Leads = current.iter().map(|(id, look)| (*id, look.lead)).collect();
        leads.extend(plan.looks.iter().map(|(id, look)| (*id, look.lead)));
        let circles: HashSet<i64> = tree::in_circles(&leads, plan.looks.keys().copied());
        let mut is_changed = false;
        for seat in circles {
            let before = current.get(&seat).and_then(|look| look.lead);
            let Some(look) = plan.looks.get_mut(&seat).filter(|look| look.lead != before) else {
                continue;
            };
            look.lead = before;
            is_changed = true;
            if let Some(row) = rows.get(&seat) {
                plan.problem(row, "circle", &row.lead);
            }
        }
        if !is_changed {
            return;
        }
    }
}
