use acloud::db::statement;
use acloud::prelude::*;

use super::turn::numbers;
use crate::proof::Proof;

pub fn failed(person: &str, letters: &[i64]) -> Result<Vec<i64>> {
    let found = statement(
        "SELECT id, proof FROM letter WHERE person = $1 AND proof IS NOT NULL
         AND id = ANY(cast(cast($2 AS text) AS bigint[]))",
    )
    .bind(person.to_owned())
    .bind(numbers(letters))
    .rows::<(i64, Json<Proof>)>()?;
    let failed = found.into_iter().filter(|(_, proof)| proof.0.has_failed());
    Ok(failed.map(|(id, _)| id).collect())
}
