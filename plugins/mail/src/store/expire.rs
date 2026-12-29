use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;

use super::folders::{JUNK, TRASH};
use super::reach::NOBODY;
use super::shift;
use super::turn::Turn;

const AT_ONCE: i64 = 500;

pub fn expire(before: Timestamp) -> Result<(Vec<i64>, bool)> {
    let old = statement(
        "SELECT f.person, f.id, p.uid FROM shelf f JOIN slot p ON p.folder = f.id
         WHERE f.kind = ANY(ARRAY[$1, $2]) AND p.since <= $3
           AND NOT EXISTS (SELECT 1 FROM inherited i WHERE i.owner = f.person AND i.person = $5)
         ORDER BY f.person, f.id, p.uid LIMIT $4",
    )
    .bind(JUNK.to_owned())
    .bind(TRASH.to_owned())
    .bind(before)
    .bind(AT_ONCE)
    .bind(NOBODY.to_owned())
    .rows::<(String, i64, i64)>()?;
    let more = i64::try_from(old.len()) == Ok(AT_ONCE);
    let mut people: BTreeMap<String, BTreeMap<i64, Vec<i64>>> = BTreeMap::new();
    for (person, folder, uid) in old {
        let folders = people.entry(person).or_default();
        folders.entry(folder).or_default().push(uid);
    }
    let mut gone = Vec::new();
    for (person, folders) in people {
        let turn = Turn::take(&person)?;
        for (folder, uids) in folders {
            gone.extend(shift::expire(&turn, folder, &uids)?);
        }
    }
    Ok((gone, more))
}
