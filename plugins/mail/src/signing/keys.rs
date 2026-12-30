use acloud::ErrorKind;
use acloud::db::statement;
use acloud::prelude::*;
use acloud::secrets;

use super::tables::{NewSigner, Signer, Zone};
use crate::store;

const NAMES: [&str; 2] = ["acloud-a", "acloud-b"];
pub const OVERLAP: i64 = 7 * 86_400;

#[data]
#[derive(Clone, Debug)]
pub struct Key {
    pub name: String,
    pub public: String,
}

pub fn all() -> Result<Vec<Key>> {
    let mut made = Signer::query().all()?;
    made.sort_by_key(|one| std::cmp::Reverse(one.made_at));
    let keys = made.into_iter().map(|one| {
        let public = secrets::public_key(&one.name)?;
        Ok(Key {
            name: one.name,
            public,
        })
    });
    keys.collect()
}

pub fn first() -> Result<Vec<Key>> {
    let known = all()?;
    match known.is_empty() {
        true => {
            make(NAMES[0])?;
            all()
        }
        false => Ok(known),
    }
}

fn make(name: &str) -> Result<()> {
    let made = acloud::db::attempt(|| {
        Signer::insert(NewSigner {
            name: name.to_owned(),
            made_at: Timestamp::now(),
        })
    });
    match made {
        Err(error) if error.kind() == ErrorKind::Conflict => Ok(()),
        made => made.map(|_| ()),
    }
}

pub fn change() -> Result<()> {
    let known = all()?;
    let [old] = known.as_slice() else {
        return Err(Error::conflict("the key is being changed already"));
    };
    let next = NAMES.into_iter().find(|name| *name != old.name);
    make(next.unwrap_or(NAMES[0]))?;
    statement("UPDATE zone SET seen_at = NULL").execute()?;
    super::zones::ask_again()
}

fn end(name: &str) -> Result<()> {
    statement("DELETE FROM signer WHERE name = $1")
        .bind(name.to_owned())
        .execute()?;
    statement("UPDATE zone SET key = '', since = NULL, gone_at = NULL WHERE key = $1")
        .bind(name.to_owned())
        .execute()?;
    secrets::remove(name)
}

pub fn replace_at_once() -> Result<()> {
    let mut known = Signer::query().all()?;
    known.sort_by_key(|one| one.made_at);
    for one in &known {
        end(&one.name)?;
    }
    let last = known.last().map(|one| one.name.as_str());
    let next = NAMES.into_iter().find(|name| Some(*name) != last);
    make(next.unwrap_or(NAMES[0]))?;
    statement("UPDATE zone SET seen_at = NULL, stopped_at = NULL").execute()?;
    crate::office::unsigned::sign_anew()?;
    super::zones::ask_again()
}

pub fn retire() -> Result<()> {
    let mut known = Signer::query().all()?;
    known.sort_by_key(|one| std::cmp::Reverse(one.made_at));
    let [newest, old @ ..] = known.as_slice() else {
        return Ok(());
    };
    let long_ago = Timestamp::now().unix_seconds() - OVERLAP;
    let is_new = |zone: &Zone| {
        let since = zone.since.filter(|_| zone.key == newest.name);
        since.is_some_and(|since| since.unix_seconds() <= long_ago)
    };
    let mut zones = super::zones::all()?;
    zones.retain(|zone| !zone.key.is_empty());
    if newest.made_at.unix_seconds() > long_ago || !zones.iter().all(is_new) {
        return Ok(());
    }
    old.iter().try_for_each(|key| end(&key.name))
}

pub fn in_use(address: &str) -> Result<Option<(String, String)>> {
    let Some(mark) = store::parse_address(address) else {
        return Ok(None);
    };
    if !store::domains()?.contains(&mark.domain) {
        return Ok(None);
    }
    let zone = Zone::query()
        .filter(Zone::DOMAIN.eq(mark.domain.clone()))
        .first()?;
    let zone = zone.filter(|zone| zone.stopped_at.is_none());
    Ok(zone.map(|zone| (mark.domain, zone.key)))
}
