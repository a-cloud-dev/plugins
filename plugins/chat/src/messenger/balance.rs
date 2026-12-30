use std::collections::HashSet;

use acloud::prelude::*;

use super::circles::{Kind, Place};
use super::granting::{self, Begun, Held};

pub struct Work<'a> {
    pub me: &'a str,
    pub room: &'a str,
    pub away: HashSet<String>,
    pub takes: bool,
    pub may_renew: bool,
    pub upto: i64,
    pub is_behind: bool,
    pub is_whole: bool,
    pub is_exposed: bool,
}

impl Work<'_> {
    fn behind(&mut self, place: &Place) {
        self.upto = self.upto.min(place.begins - 1).max(0);
        self.is_behind = true;
    }

    fn renew(&mut self, place: &mut Place) -> Result<()> {
        self.behind(place);
        self.is_exposed |= self.takes && place.kind == Kind::Gate && place.is_open;
        place.renew(self.room)
    }

    pub fn take(&mut self, place: &mut Place) -> Result<Option<HashSet<String>>> {
        if place.people.is_empty() {
            self.behind(place);
            if granting::end(&place.thing)? {
                place.set_open(false)?;
            } else {
                self.renew(place)?;
            }
            return Ok(None);
        }
        let wanted = place.people.iter().map(String::as_str).collect();
        match granting::trim(&place.thing, &wanted, self.me)? {
            Held::Here(held) => return Ok(Some(held)),
            Held::Gone => place.set_open(false)?,
            Held::Refused if self.may_renew => self.renew(place)?,
            Held::Refused => self.is_whole = false,
        }
        Ok(None)
    }

    fn missing<'p>(&self, place: &'p Place, held: &HashSet<String>) -> Vec<&'p String> {
        let is_missing = |person: &&String| !held.contains(*person) && !self.away.contains(*person);
        place.people.iter().filter(is_missing).collect()
    }

    pub fn give(&mut self, place: &mut Place, held: Option<HashSet<String>>) -> Result<()> {
        if place.is_open {
            let Some(held) = held else {
                return Ok(());
            };
            let missing = self.missing(place, &held);
            let given = granting::extend(&place.thing, missing.into_iter())?;
            self.is_whole &= given.is_whole;
            return self.stay_away(given.away);
        }
        if place.people.is_empty() {
            return Ok(());
        }
        let mut begun = self.begin(place)?;
        if matches!(begun, Begun::Taken) {
            self.renew(place)?;
            begun = self.begin(place)?;
        }
        match begun {
            Begun::Here(given) => {
                self.behind(place);
                self.is_whole &= given.is_whole;
                place.set_open(true)?;
                self.stay_away(given.away)
            }
            Begun::Nobody(away) => self.stay_away(away),
            Begun::Taken => {
                self.is_whole = false;
                Ok(())
            }
        }
    }

    fn begin(&self, place: &Place) -> Result<Begun> {
        let people = self.missing(place, &HashSet::new());
        if people.is_empty() {
            return Ok(Begun::Nobody(Vec::new()));
        }
        granting::begin(&place.thing, &people, self.me)
    }

    fn stay_away(&mut self, people: Vec<String>) -> Result<()> {
        for person in people {
            acloud::db::statement(
                r#"INSERT INTO "away" ("room", "person") VALUES ($1, $2) ON CONFLICT DO NOTHING"#,
            )
            .bind(self.room.to_owned())
            .bind(person.clone())
            .execute()?;
            self.away.insert(person);
        }
        Ok(())
    }
}
