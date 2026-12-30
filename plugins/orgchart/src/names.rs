use std::collections::HashMap;

use acloud::prelude::*;
use acloud::{db, directory};

use crate::language::refuse;
use crate::state::{Look, Sitting};
use crate::tables::Chart;

const PEOPLE: &str = r#"SELECT "person", "name" FROM "holder"
    WHERE "chart" = $1 AND "person" > $2 ORDER BY "person" LIMIT 2000"#;
const RENAME: &str = r#"UPDATE "holder" SET "name" = n."name"
    FROM (SELECT "one"->>'person' AS "person", "one"->>'name' AS "name"
      FROM jsonb_array_elements($2) AS "one") AS n
    WHERE "holder"."chart" = $1 AND "holder"."person" = n."person""#;
const NAMED: &str = r#"UPDATE "chart" SET "named_on" = $2 WHERE "id" = $1"#;

#[data]
struct Renamed {
    person: String,
    name: String,
}

fn of(people: &[String]) -> Result<HashMap<String, String>> {
    let asked: Vec<Grantee> = people.iter().cloned().map(Grantee::User).collect();
    let found = directory::lookup(&asked)?.into_iter();
    Ok(found.map(|party| (party.id, party.name)).collect())
}

pub fn resolve(look: &mut Look, before: &[Sitting]) -> Result<()> {
    let is_held = |one: &Sitting| before.iter().any(|held| held.person == one.person);
    let fresh = look.holders.iter().filter(|one| !is_held(one));
    let asked: Vec<String> = fresh.filter_map(|one| one.person.clone()).collect();
    let known = if asked.is_empty() {
        HashMap::new()
    } else {
        of(&asked)?
    };
    for one in &mut look.holders {
        let Some(person) = &one.person else { continue };
        let kept = before.iter().find(|held| held.person == one.person);
        let name = known.get(person).or(kept.map(|held| &held.name));
        match name {
            Some(name) => one.name.clone_from(name),
            None => {
                return Err(refuse(
                    "This person has no account here any more",
                    "Diese Person hat hier kein Konto mehr",
                ));
            }
        }
    }
    Ok(())
}

pub fn refresh(chart: &Chart, today: &str) -> Result<()> {
    if chart.named_on == today {
        return Ok(());
    }
    let mut after = String::new();
    loop {
        let rows: Vec<(String, String)> = db::statement(PEOPLE)
            .bind(chart.id)
            .bind(after.clone())
            .rows()?;
        let Some((last, _)) = rows.last() else { break };
        after.clone_from(last);
        let asked: Vec<String> = rows.iter().map(|(person, _)| person.clone()).collect();
        let known = of(&asked)?;
        let changed = rows.into_iter().filter_map(|(person, name)| {
            let now = known.get(&person).filter(|now| **now != name)?.clone();
            Some(Renamed { person, name: now })
        });
        let changed: Vec<Renamed> = changed.collect();
        if !changed.is_empty() {
            db::statement(RENAME)
                .bind(chart.id)
                .bind(Json(changed))
                .execute()?;
        }
    }
    db::statement(NAMED)
        .bind(chart.id)
        .bind(today.to_owned())
        .execute()
        .map(drop)
}
