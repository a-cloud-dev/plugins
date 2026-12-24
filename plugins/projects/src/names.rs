use std::cell::Cell;
use std::collections::HashMap;

use acloud::directory::{self, Party, PartyKind};
use acloud::prelude::*;

use crate::tables::KnownName;
use crate::{access, once};

const AT_ONCE: usize = 100;

fn key(id: &str) -> String {
    format!("name:{id}")
}

pub fn known(id: &str, name: &str) {
    once::put(key(id), Some(name.to_owned()));
}

fn looked_up(ids: &[String]) -> Result<Vec<(String, String)>> {
    let mut found = Vec::new();
    for chunk in ids.chunks(AT_ONCE) {
        let people = acloud::people(chunk)?.into_iter();
        found.extend(people.map(|person| (person.id, person.name)));
    }
    Ok(found)
}

fn remembered(ids: &[String]) -> Result<Vec<(String, String)>> {
    let found = KnownName::query()
        .filter(KnownName::USER_ID.is_in(ids.to_vec()))
        .all()?;
    Ok(pairs(found))
}

fn pairs(found: Vec<KnownName>) -> Vec<(String, String)> {
    found
        .into_iter()
        .map(|one| (one.user_id, one.name))
        .collect()
}

const ALIKE: &str = r#"SELECT "user_id", "name" FROM "known_name"
  WHERE strpos(lower("name"), $1) > 0 ORDER BY "id" LIMIT 50"#;

pub fn alike(text: &str) -> Result<Vec<(String, String)>> {
    acloud::db::statement(ALIKE)
        .bind(text.to_lowercase())
        .rows()
}

const REMEMBER: &str = r#"INSERT INTO "known_name" ("user_id", "name") VALUES ($1, $2)
  ON CONFLICT ("user_id") DO UPDATE SET "name" = excluded."name"
  WHERE "known_name"."name" <> excluded."name""#;

pub fn remember(id: &str, name: &str) -> Result<()> {
    acloud::db::statement(REMEMBER)
        .bind(id.to_owned())
        .bind(name.to_owned())
        .execute()
        .map(drop)
}

pub fn remember_all(ids: impl IntoIterator<Item = String>) -> Result<()> {
    let names = Names::load(ids)?;
    names.0.iter().try_for_each(|(id, name)| remember(id, name))
}

thread_local! {
    static LEARNING: Cell<bool> = const { Cell::new(false) };
}

pub fn learning<T>(work: impl FnOnce() -> T) -> T {
    LEARNING.set(true);
    let done = work();
    LEARNING.set(false);
    done
}

pub fn at_address(text: &str) -> Result<Option<Party>> {
    if !text.contains('@') {
        return Ok(None);
    }
    let found = directory::by_address(&[text.trim()])?.into_iter().next();
    Ok(found
        .flatten()
        .filter(|party| party.kind == PartyKind::User))
}

pub fn must_be_written_out() -> bool {
    LEARNING.get() || access::is_acting()
}

pub fn met(id: &str, name: &str) -> Result<()> {
    match LEARNING.get() {
        true => remember(id, name),
        false => Ok(()),
    }
}

pub struct Names(HashMap<String, String>);

impl Names {
    pub fn load(ids: impl IntoIterator<Item = String>) -> Result<Self> {
        let mut wanted: Vec<String> = ids.into_iter().filter(|id| !id.is_empty()).collect();
        wanted.sort();
        wanted.dedup();
        let mut found = HashMap::new();
        wanted.retain(|id| match once::get::<Option<String>>(&key(id)) {
            Some(name) => {
                found.extend(name.map(|name| (id.clone(), name)));
                false
            }
            None => true,
        });
        found.extend(match access::is_acting() {
            true => remembered(&wanted)?,
            false => looked_up(&wanted)?,
        });
        for id in wanted {
            once::put(key(&id), found.get(&id).cloned());
        }
        Ok(Self(found))
    }

    pub fn get(&self, id: &str) -> Option<String> {
        self.0.get(id).cloned()
    }

    pub fn of(&self, id: Option<&str>) -> Option<String> {
        id.and_then(|id| self.get(id))
    }
}
