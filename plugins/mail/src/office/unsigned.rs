use std::collections::BTreeSet;

use acloud::blobs;
use acloud::db::statement;
use acloud::prelude::*;

use super::errands::{LIFETIME, note, settle, soon, tell_sender};
use super::returned::{Returned, UNSIGNED};
use crate::abroad::Fate;
use crate::signing;
use crate::store::tables::Errand;

const PAUSE: i64 = 900;
const SENDER_HEARS: i64 = 3600;
const TOLD: &str = "The mail could not be signed for an hour";

pub type Failed = BTreeSet<String>;

fn age(errand: &Errand) -> i64 {
    LIFETIME - (errand.until.unix_seconds() - Timestamp::now().unix_seconds())
}

fn wait(errand: Errand) -> Result<()> {
    let fate = Fate::Later(UNSIGNED.to_owned());
    if Timestamp::now() >= errand.until {
        return settle(errand.id.into(), &vec![fate; errand.people.0.len()]);
    }
    let told: Vec<_> = errand.people.0.iter().map(|one| (one, &fate)).collect();
    note(errand.parcel, &told)?;
    let is_told = errand.said == TOLD;
    let is_late = age(&errand) >= SENDER_HEARS;
    if is_late && !is_told {
        let people = errand.people.0.iter().map(|address| Returned {
            address: address.clone(),
            reason: UNSIGNED.to_owned(),
        });
        tell_sender(&errand, &people.collect::<Vec<_>>(), false)?;
    }
    Errand {
        said: if is_late { TOLD } else { UNSIGNED }.to_owned(),
        attempts: errand.attempts - 1,
        next_at: soon(PAUSE),
        ..errand
    }
    .update()?;
    Ok(())
}

pub fn ready(errand: Errand, failed: &mut Failed) -> Result<Option<Errand>> {
    if errand.seal.is_some() {
        return Ok(Some(errand));
    }
    let blob = blobs::get(&errand.blob);
    let seal = blob.and_then(|blob| signing::seal(&blob, failed));
    let seal = seal.inspect_err(|error| {
        acloud::log::warn!("a mail waits for its signature: {error}");
    });
    let Some(seal) = seal.unwrap_or_default() else {
        wait(errand)?;
        return Ok(None);
    };
    Errand {
        size: errand.size + i64::try_from(seal.len())?,
        seal: Some(seal),
        ..errand
    }
    .update()
    .map(Some)
}

pub fn sign_anew() -> Result<()> {
    statement("UPDATE errand SET size = size - octet_length(seal), seal = NULL WHERE seal <> ''")
        .execute()?;
    Ok(())
}

pub fn is_waiting() -> Result<bool> {
    let found = statement("SELECT count(*) FROM errand WHERE seal IS NULL AND until < $1")
        .bind(soon(LIFETIME - PAUSE))
        .one::<(i64,)>()?;
    Ok(found.is_some_and(|(count,)| count > 0))
}
