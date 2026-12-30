use std::collections::HashMap;

use super::heads::Row;
use crate::state::Looks;
use crate::text::key;

pub enum Whom {
    One(i64),
    Several,
    Nobody,
}

#[derive(Default)]
pub struct Known {
    people: HashMap<String, i64>,
    addresses: HashMap<String, i64>,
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
                if one.address.is_empty() {
                    note(&mut known.nameless, &one.name, *seat);
                } else {
                    known.addresses.insert(key(&one.address), *seat);
                }
            }
        }
        known
    }

    pub fn of_row(&self, row: &Row, person: Option<&str>) -> Option<i64> {
        if row.name.is_empty() {
            let place = (key(&row.title), key(&row.department));
            let seats = self.open.get(&place)?;
            return of_number(seats, &row.number).or_else(|| seats.first().copied());
        }
        let of_person = person.and_then(|person| self.people.get(person));
        if row.address.is_empty() {
            return only(self.names.get(&key(&row.name)), &row.number);
        }
        of_person
            .or_else(|| self.addresses.get(&key(&row.address)))
            .copied()
            .or_else(|| only(self.nameless.get(&key(&row.name)), &row.number))
    }

    pub fn beside(&self, row: &Row) -> Option<i64> {
        let is_person = !row.name.is_empty() && !row.number.is_empty();
        let seat = self.numbers.get(&key(&row.number))?;
        is_person.then_some(*seat)
    }

    pub fn add(&mut self, row: &Row, seat: i64) {
        if row.name.is_empty() {
            note(&mut self.names, &row.title, seat);
        } else {
            note(&mut self.names, &row.name, seat);
        }
        if !row.address.is_empty() {
            self.addresses.insert(key(&row.address), seat);
        }
        if !row.number.is_empty() {
            self.numbers.insert(key(&row.number), seat);
        }
    }

    pub fn whom(&self, wanted: &str) -> Whom {
        let wanted = key(wanted);
        let exact = self.numbers.get(&wanted);
        if let Some(seat) = exact.or_else(|| self.addresses.get(&wanted)) {
            return Whom::One(*seat);
        }
        match self.names.get(&wanted).map(Vec::as_slice) {
            Some([seat]) => Whom::One(*seat),
            Some(_) => Whom::Several,
            None => Whom::Nobody,
        }
    }
}
