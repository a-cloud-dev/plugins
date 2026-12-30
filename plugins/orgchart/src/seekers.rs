use std::collections::HashSet;

use acloud::directory::{self, PartyKind};
use acloud::prelude::*;

use crate::access::{Part, Reach};
use crate::tables::Holder;

#[data]
pub struct Candidate {
    pub id: String,
    pub name: String,
    pub seat: Option<i64>,
}

pub fn find(reach: &Reach, words: &str) -> Result<Vec<Candidate>> {
    if matches!(reach.part, Part::Nothing) {
        return Err(Error::denied());
    }
    let found = directory::find(words, 20)?.into_iter();
    let people: Vec<_> = found.filter(|one| one.kind == PartyKind::User).collect();
    let ids: Vec<Option<String>> = people.iter().map(|one| Some(one.id.clone())).collect();
    let held = Holder::query()
        .filter(Holder::CHART.eq(reach.chart.id))
        .filter(Holder::PERSON.is_in(ids))
        .all()?;
    let mut seen = HashSet::new();
    let shown = people.into_iter().filter(|one| seen.insert(one.id.clone()));
    let shown = shown.map(|one| Candidate {
        seat: held
            .iter()
            .find(|row| row.person.as_ref() == Some(&one.id))
            .map(|row| row.seat.get()),
        id: one.id,
        name: one.name,
    });
    Ok(shown.collect())
}
