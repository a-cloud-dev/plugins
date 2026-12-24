use acloud::db::statement;
use acloud::prelude::*;

use super::tables::{Absence, Manner, NewManner};

const LONGEST: usize = 4000;
const LONGEST_SUBJECT: usize = 200;

fn of(person: &str) -> Result<Option<Manner>> {
    Manner::query()
        .filter(Manner::PERSON.eq(person.to_owned()))
        .first()
}

fn opened(person: &str) -> Result<Manner> {
    if let Some(found) = of(person)? {
        return Ok(found);
    }
    Manner::insert(NewManner {
        person: person.to_owned(),
        absence: Json(Absence::default()),
        signature: String::new(),
    })
}

pub fn absence(person: &str) -> Result<Absence> {
    Ok(of(person)?.map(|found| found.absence.0).unwrap_or_default())
}

pub fn set_absence(person: &str, absence: &Absence) -> Result<()> {
    let mut absence = absence.clone();
    absence.subject = absence
        .subject
        .chars()
        .filter(|c| !c.is_control())
        .take(LONGEST_SUBJECT)
        .collect();
    absence.text = absence.text.chars().take(LONGEST).collect();
    Manner {
        absence: Json(absence),
        ..opened(person)?
    }
    .update()?;
    statement("DELETE FROM replied WHERE person = $1")
        .bind(person.to_owned())
        .execute()?;
    Ok(())
}

pub fn signature(person: &str) -> Result<String> {
    Ok(of(person)?.map(|found| found.signature).unwrap_or_default())
}

pub fn set_signature(person: &str, text: &str) -> Result<()> {
    Manner {
        signature: text.to_owned(),
        ..opened(person)?
    }
    .update()?;
    Ok(())
}
