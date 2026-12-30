use acloud::prelude::*;

use crate::access::{self, Reach};
use crate::card::veiled;
use crate::columns;
use crate::state::{self, Look, Looks};
use crate::tables::Chart;
use crate::text::key;

const MOST_CHARTS: usize = 20;

pub enum Belonging<'a> {
    Department(&'a str),
    Team(i64),
    Position(i64),
    Role(&'a str),
}

impl Belonging<'_> {
    fn holds(&self, seat: i64, look: &Look) -> bool {
        match self {
            Self::Department(name) => key(&look.department) == key(name),
            Self::Team(lead) => look.lead == Some(*lead),
            Self::Position(wanted) => seat == *wanted,
            Self::Role(name) => look.roles.iter().any(|role| key(role) == key(name)),
        }
    }
}

#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    pub person: Option<String>,
    pub name: String,
    pub title: String,
    pub department: String,
    pub place: String,
}

pub struct Shown {
    pub reach: Reach,
    pub looks: Looks,
}

pub fn charts() -> Result<Vec<Shown>> {
    shown(access::visible()?)
}

pub fn charts_of(person: &str) -> Result<Vec<Shown>> {
    let mut held = Vec::new();
    for chart in access::visible()? {
        if access::own_seat(chart.id, person)?.is_some() {
            held.push(chart);
        }
    }
    shown(held)
}

fn shown(charts: Vec<Chart>) -> Result<Vec<Shown>> {
    let shown = charts.into_iter().take(MOST_CHARTS).map(|chart| {
        let reach = access::open(chart.id)?;
        let looks = state::all(chart.id)?.into_iter();
        let looks = looks.map(|(seat, look)| (seat, veiled(&reach, seat, look)));
        Ok(Shown {
            looks: looks.collect(),
            reach,
        })
    });
    shown.collect()
}

impl Shown {
    pub fn seats(&self, wanted: &Belonging<'_>) -> Vec<i64> {
        let all = self.looks.iter();
        all.filter(|(seat, look)| wanted.holds(**seat, look))
            .map(|(seat, _)| *seat)
            .collect()
    }

    pub fn members(&self, wanted: &Belonging<'_>) -> Vec<Member> {
        let seats = self.seats(wanted).into_iter();
        let looks = seats.filter_map(|seat| self.looks.get(&seat));
        looks.flat_map(sitting).collect()
    }

    pub fn holding(&self, seat: Option<i64>) -> Vec<Member> {
        seat.map_or_else(Vec::new, |seat| self.members(&Belonging::Position(seat)))
    }
}

fn sitting(look: &Look) -> impl Iterator<Item = Member> + '_ {
    look.holders.iter().map(|one| Member {
        person: one.person.clone(),
        name: one.name.clone(),
        title: look.title.clone(),
        department: look.department.clone(),
        place: if one.place.is_empty() {
            columns::place(look).to_owned()
        } else {
            one.place.clone()
        },
    })
}
