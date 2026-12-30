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

pub fn retire() -> Result<()> {
    let known = all()?;
    let [newest, old @ ..] = known.as_slice() else {
        return Ok(());
    };
    let zones = super::zones::all()?;
    let long_ago = Timestamp::now().unix_seconds() - OVERLAP;
    let is_over = |zone: &Zone| {
        zone.key == newest.name
            && zone
                .since
                .is_some_and(|since| since.unix_seconds() <= long_ago)
    };
    if zones.is_empty() || !zones.iter().all(is_over) {
        return Ok(());
    }
    for key in old {
        statement("DELETE FROM signer WHERE name = $1")
            .bind(key.name.clone())
            .execute()?;
        statement("UPDATE zone SET key = '', since = NULL WHERE key = $1")
            .bind(key.name.clone())
            .execute()?;
        secrets::remove(&key.name)?;
    }
    Ok(())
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
    let key = zone.map(|zone| zone.key).filter(|key| !key.is_empty());
    Ok(key.map(|key| (mark.domain, key)))
}
