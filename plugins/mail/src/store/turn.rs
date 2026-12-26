use acloud::db::statement;
use acloud::prelude::*;

pub struct Turn {
    pub person: String,
    pub seq: i64,
}

impl Turn {
    pub fn take(person: &str) -> Result<Self> {
        let found = statement(
            "INSERT INTO ledger (person, seq) VALUES ($1, 1)
             ON CONFLICT (person) DO UPDATE SET seq = ledger.seq + 1 RETURNING seq",
        )
        .bind(person.to_owned())
        .one::<(i64,)>()?;
        let (seq,) = found.ok_or_else(Error::not_found)?;
        acloud::live::changed(crate::hooks::boxes(person))?;
        crate::gate::tell(person)?;
        Ok(Self {
            person: person.to_owned(),
            seq,
        })
    }
}

pub fn last(person: &str) -> Result<i64> {
    let found = statement("SELECT seq FROM ledger WHERE person = $1")
        .bind(person.to_owned())
        .one::<(i64,)>()?;
    Ok(found.map_or(0, |(seq,)| seq))
}

pub fn numbers(ids: &[i64]) -> String {
    let all: Vec<String> = ids.iter().map(i64::to_string).collect();
    format!("{{{}}}", all.join(","))
}
