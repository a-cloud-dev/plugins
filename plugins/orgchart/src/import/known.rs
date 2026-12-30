use std::collections::{HashMap, HashSet};

use super::heads::Row;
use crate::state::Looks;
use crate::text::key;

pub enum Whom {
    One(i64),
    Several,
    Nobody,
}

struct Held {
    seat: i64,
    person: Option<String>,
}

#[derive(Default)]
pub struct Known {
    people: HashMap<String, i64>,
    addresses: HashMap<String, Held>,
    names: HashMap<String, Vec<i64>>,
    nameless: HashMap<String, Vec<i64>>,
    open: HashMap<(String, String), Vec<i64>>,
    numbers: HashMap<String, i64>,
}

fn note(names: &mut HashMap<String, Vec<i64>>, name: &str, seat: i64) {
    let seats = names.entry(key(name)).or_default();
    if !seats.contains(&seat) {
        seats.push(seat);
    }
}

fn only(seats: Option<&Vec<i64>>, number: &str) -> Option<i64> {
    match seats.map(Vec::as_slice) {
        Some([seat]) => Some(*seat),
        found => of_number(found?, number),
    }
}

fn of_number(seats: &[i64], number: &str) -> Option<i64> {
    let number: i64 = number.trim().parse().ok()?;
    seats.contains(&number).then_some(number)
}

impl Known {
    pub fn of(current: &Looks) -> Self {
        let mut known = Self::default();
        for (seat, look) in current {
            if look.holders.is_empty() {
                let place = (key(&look.title), key(&look.department));
                known.open.entry(place).or_default().push(*seat);
                note(&mut known.names, &look.title, *seat);
            }
            for one in &look.holders {
                note(&mut known.names, &one.name, *seat);
                if let Some(person) = &one.person {
                    known.people.insert(person.clone(), *seat);
                }
                if !one.address.is_empty() {
                    let held = Held {
                        seat: *seat,
                        person: one.person.clone(),
                    };
                    known.addresses.insert(key(&one.address), held);
                } else if one.person.is_none() {
                    note(&mut known.nameless, &one.name, *seat);
                }
            }
        }
        known
    }

    pub fn of_row(&self, row: &Row, person: Option<&str>) -> Option<i64> {
        if row.name.is_empty() {
            let place = (key(&row.title), key(&row.department));
            let seats = self.open.get(&place)?;
            return of_number(seats, &row.number);
        }
        if let Some(seat) = person.and_then(|person| self.people.get(person)) {
            return Some(*seat);
        }
        if row.address.is_empty() {
            return only(self.names.get(&key(&row.name)), &row.number);
        }
        let by_address = self.addresses.get(&key(&row.address));
        let is_theirs = |held: &&Held| person.is_none() || held.person.as_deref() == person;
        let by_address = by_address.filter(|held| held.person.is_none() || is_theirs(held));
        by_address
            .map(|held| held.seat)
            .or_else(|| only(self.nameless.get(&key(&row.name)), &row.number))
    }

    pub fn open_ones(
        &self,
        rows: &[Row],
        person: impl Fn(&Row) -> Option<String>,
    ) -> HashMap<i32, i64> {
        let found = |row: &Row| self.of_row(row, person(row).as_deref());
        let (known, fresh): (Vec<_>, Vec<_>) = rows.iter().partition(|row| found(row).is_some());
        let taken: HashSet<i64> = known.into_iter().filter_map(found).collect();
        let mut open: HashMap<&(String, String), Vec<i64>> = HashMap::new();
        for (place, seats) in &self.open {
            let free = seats.iter().rev().filter(|seat| !taken.contains(seat));
            open.insert(place, free.copied().collect());
        }
        let (vacant, named): (Vec<_>, Vec<_>) =
            fresh.into_iter().partition(|row| row.name.is_empty());
        let mut claimed = HashMap::new();
        for row in vacant.into_iter().chain(named) {
            let place = (key(&row.title), key(&row.department));
            let free = open.get_mut(&place).filter(|_| !row.title.is_empty());
            if let Some(seat) = free.and_then(Vec::pop) {
                claimed.insert(row.line, seat);
            }
        }
        claimed
    }

    pub fn beside(&self, row: &Row) -> Option<i64> {
        let is_person = !row.name.is_empty() && !row.number.is_empty();
        let seat = self.numbers.get(&key(&row.number))?;
        is_person.then_some(*seat)
    }

    pub fn add(&mut self, row: &Row, person: Option<String>, seat: i64) {
        if row.name.is_empty() {
            note(&mut self.names, &row.title, seat);
        } else {
            note(&mut self.names, &row.name, seat);
        }
        if !row.address.is_empty() {
            self.addresses
                .insert(key(&row.address), Held { seat, person });
        }
        if !row.number.is_empty() {
            self.numbers.insert(key(&row.number), seat);
        }
    }

    pub fn whom(&self, wanted: &str) -> Whom {
        let wanted = key(wanted);
        let exact = self.numbers.get(&wanted).copied();
        let of_address = || self.addresses.get(&wanted).map(|held| held.seat);
        if let Some(seat) = exact.or_else(of_address) {
            return Whom::One(seat);
        }
        match self.names.get(&wanted).map(Vec::as_slice) {
            Some([seat]) => Whom::One(*seat),
            Some(_) => Whom::Several,
            None => Whom::Nobody,
        }
    }
}
