use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json;

use crate::farewell;
use crate::mime::Envelope;
use crate::proof::Proof;

const AT_ONCE: i64 = 500;

pub fn way_out(envelope: &Envelope, proof: Option<&Proof>) -> String {
    let press = envelope.way_out.clone().filter(|_| envelope.leaves_at_once);
    farewell::at_once(press, envelope.mail_out.clone(), proof).unwrap_or_default()
}

pub fn learn_ways() -> Result<bool> {
    let old = statement(
        "SELECT id, shape -> 'envelope', proof FROM letter WHERE way_out IS NULL
         ORDER BY id LIMIT $1",
    )
    .bind(AT_ONCE)
    .rows::<(i64, Option<Json<Envelope>>, Option<Json<Proof>>)>()?;
    let count = i64::try_from(old.len())?;
    let ways = old.into_iter().map(|(id, envelope, proof)| {
        let envelope = envelope.map(|envelope| envelope.0).unwrap_or_default();
        (id, way_out(&envelope, proof.as_ref().map(|proof| &proof.0)))
    });
    let ways: Vec<(i64, String)> = ways.collect();
    statement(
        "UPDATE letter SET way_out = one ->> 1
         FROM jsonb_array_elements(cast($1 AS jsonb)) one
         WHERE letter.id = cast(one ->> 0 AS bigint) AND letter.way_out IS NULL",
    )
    .bind(serde_json::to_string(&ways).map_err(Error::internal)?)
    .execute()?;
    Ok(count == AT_ONCE)
}

pub fn forget_ways(person: &str, address: &str) -> Result<()> {
    statement(
        "UPDATE letter SET way_out = '' WHERE person = $1 AND lower(address) = $2
         AND way_out <> ''",
    )
    .bind(person.to_owned())
    .bind(address.to_lowercase())
    .execute()?;
    Ok(())
}
