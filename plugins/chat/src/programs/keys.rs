use std::collections::BTreeMap;

use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use super::giving::{self, MOST_SPARE};
use super::keeping::{Counter, bump, rings};
use super::{Desk, Told, keeping};
use crate::matrix::house::{Counts, Keys, OneTime, Posted, Ring, Signature, Waiting};
use crate::matrix::wire::{Answered, Refusal};
use crate::messenger::reach;

const LARGEST: usize = 65_536;

type Kept = (String, String, Json<Value>);

fn small(value: &Value) -> Answered<()> {
    if value.to_string().len() > LARGEST {
        return Err(Refusal::new(413, "M_TOO_LARGE", "This is too large"));
    }
    Ok(())
}

fn of_people(statement: &'static str, people: &[String]) -> Result<Vec<Kept>> {
    acloud::db::statement(statement)
        .bind(Json(people.to_vec()))
        .rows()
}

fn all_rings(me: &str, people: &[String]) -> Result<Vec<Ring>> {
    let mut found: BTreeMap<String, Ring> = BTreeMap::new();
    let mut ring = |person: String, fill: &mut dyn FnMut(&mut Ring)| {
        let one = found.entry(person.clone()).or_default();
        one.person = person;
        fill(one);
    };
    for (person, device, keys) in of_people(
        r#"SELECT "person", "device", "keys" FROM "lock"
            WHERE "person" = ANY(ARRAY(SELECT jsonb_array_elements_text($1::jsonb)))"#,
        people,
    )? {
        ring(person, &mut |one| {
            one.devices.insert(device.clone(), keys.0.clone());
        });
    }
    for (person, kind, keys) in of_people(
        r#"SELECT "person", "kind", "keys" FROM "signet"
            WHERE "person" = ANY(ARRAY(SELECT jsonb_array_elements_text($1::jsonb)))"#,
        people,
    )? {
        ring(person, &mut |one| {
            one.crossing.insert(kind.clone(), keys.0.clone());
        });
    }
    let signed: Vec<(String, String, String, String, String)> = acloud::db::statement(
        r#"SELECT "person", "target", "signer", "key", "value" FROM "signed"
            WHERE "person" = ANY(ARRAY(SELECT jsonb_array_elements_text($1::jsonb)))
                AND "signer" IN ("person", $2)"#,
    )
    .bind(Json(people.to_vec()))
    .bind(me.to_owned())
    .rows()?;
    for (person, target, signer, key, value) in signed {
        ring(person.clone(), &mut |one| {
            one.signatures.push(Signature {
                person: person.clone(),
                target: target.clone(),
                signer: signer.clone(),
                key: key.clone(),
                value: value.clone(),
            });
        });
    }
    Ok(found.into_values().collect())
}

pub fn has_identity(person: &str) -> Result<bool> {
    let found: Option<(bool,)> =
        acloud::db::statement(r#"SELECT true FROM "signet" WHERE "person" = $1 LIMIT 1"#)
            .bind(person.to_owned())
            .one()?;
    Ok(found.is_some())
}

impl Desk {
    fn place(&self) -> (String, String) {
        (self.caller.id.clone(), self.device.clone())
    }

    fn turned(&self) -> Answered<()> {
        bump(std::slice::from_ref(&self.caller.id), Counter::Ring).told()
    }
}

impl Keys for Desk {
    fn rings(&self, people: &[String]) -> Answered<Vec<Ring>> {
        let known = reach::reachable(&self.caller, people).told()?;
        all_rings(&self.caller.id, &known).told()
    }

    fn near(&self) -> Answered<BTreeMap<String, i64>> {
        let mut people = reach::near(&self.caller).told()?;
        if !people.contains(&self.caller.id) {
            people.push(self.caller.id.clone());
        }
        Ok(rings(&people).told()?.into_iter().collect())
    }

    fn set_device(&self, keys: &Value) -> Answered<()> {
        small(keys)?;
        let (person, device) = self.place();
        let changed = acloud::db::statement(
            r#"INSERT INTO "lock" ("person", "device", "keys") VALUES ($1, $2, $3)
                ON CONFLICT ("person", "device") DO UPDATE SET "keys" = excluded."keys"
                WHERE "lock"."keys" <> excluded."keys""#,
        )
        .bind(person)
        .bind(device)
        .bind(Json(keys.clone()))
        .execute()
        .told()?;
        if changed == 0 {
            return Ok(());
        }
        self.turned()
    }

    fn set_crossing(&self, kind: &str, key: &Value) -> Answered<()> {
        small(key)?;
        acloud::db::statement(
            r#"INSERT INTO "signet" ("person", "kind", "keys") VALUES ($1, $2, $3)
                ON CONFLICT ("person", "kind") DO UPDATE SET "keys" = excluded."keys""#,
        )
        .bind(self.caller.id.clone())
        .bind(kind.to_owned())
        .bind(Json(key.clone()))
        .execute()
        .told()?;
        self.turned()
    }

    fn confirm(&self, _password: &str) -> Answered<bool> {
        Ok(false)
    }

    fn sign(&self, signatures: &[Signature]) -> Answered<()> {
        let rows: Vec<Value> = signatures
            .iter()
            .map(|one| json!({ "person": one.person, "target": one.target, "key": one.key, "value": one.value }))
            .collect();
        small(&json!(rows))?;
        acloud::db::statement(
            r#"INSERT INTO "signed" ("person", "target", "signer", "key", "value")
                SELECT DISTINCT ON (s.one->>'person', s.one->>'target', s.one->>'key')
                    s.one->>'person', s.one->>'target', $2, s.one->>'key', s.one->>'value'
                    FROM jsonb_array_elements($1::jsonb) AS s(one)
                ON CONFLICT ("person", "target", "signer", "key")
                DO UPDATE SET "value" = excluded."value""#,
        )
        .bind(Json(rows))
        .bind(self.caller.id.clone())
        .execute()
        .told()?;
        let people: Vec<String> = signatures.iter().map(|one| one.person.clone()).collect();
        bump(&people, Counter::Ring).told()
    }

    fn bring_keys(&self, keys: &[OneTime], spare: bool) -> Answered<()> {
        let (person, device) = self.place();
        let rows: Vec<Value> = keys
            .iter()
            .map(|one| json!({ "algorithm": one.algorithm, "id": one.id, "value": one.value }))
            .collect();
        small(&json!(rows))?;
        if spare {
            let algorithms: Vec<String> = keys.iter().map(|one| one.algorithm.clone()).collect();
            acloud::db::statement(
                r#"DELETE FROM "spare" WHERE "person" = $1 AND "device" = $2 AND "lasting"
                    AND "algorithm" = ANY(ARRAY(SELECT jsonb_array_elements_text($3::jsonb)))"#,
            )
            .bind(person.clone())
            .bind(device.clone())
            .bind(Json(algorithms))
            .execute()
            .told()?;
        } else if self.key_counts()?.0.values().sum::<i64>() >= MOST_SPARE {
            return Err(Refusal::new(
                429,
                "M_LIMIT_EXCEEDED",
                "There are enough keys",
            ));
        }
        giving::bring((person, device), rows, spare).told()
    }

    fn key_counts(&self) -> Answered<Counts> {
        let (person, device) = self.place();
        let rows: Vec<(String, i64, bool)> = acloud::db::statement(
            r#"SELECT "algorithm", count(*) FILTER (WHERE NOT "lasting"),
                bool_or("lasting" AND NOT "used") FROM "spare"
                WHERE "person" = $1 AND "device" = $2 GROUP BY "algorithm" ORDER BY "algorithm""#,
        )
        .bind(person)
        .bind(device)
        .rows()
        .told()?;
        let unused = rows.iter().filter(|(_, _, is_unused)| *is_unused);
        let unused = unused.map(|(algorithm, ..)| algorithm.clone()).collect();
        let mut counts: BTreeMap<String, i64> = rows
            .into_iter()
            .map(|(algorithm, count, _)| (algorithm, count))
            .collect();
        counts.entry("signed_curve25519".to_owned()).or_default();
        Ok((counts, unused))
    }

    fn claim(&self, person: &str, device: &str, algorithm: &str) -> Answered<Option<OneTime>> {
        let known = reach::reachable(&self.caller, &[person.to_owned()]).told()?;
        if known.is_empty() {
            return Ok(None);
        }
        giving::claim(&self.caller.id, (person, device), algorithm).told()
    }

    fn post(&self, kind: &str, posted: &[Posted]) -> Answered<()> {
        for one in posted {
            small(&one.content)?;
        }
        let people: Vec<String> = posted.iter().map(|one| one.person.clone()).collect();
        let people = reach::reachable(&self.caller, &people).told()?;
        let posted: Vec<&Posted> = posted
            .iter()
            .filter(|one| people.contains(&one.person))
            .collect();
        if posted.is_empty() {
            return Ok(());
        }
        bump(&people, Counter::Post).told()?;
        giving::post(&self.caller.id, kind, &posted).told()?;
        crate::live::inboxes_changed(&people).told()
    }

    fn waiting(&self) -> Answered<Vec<Waiting>> {
        let (person, device) = self.place();
        giving::waiting(person, device).told()
    }

    fn taken(&self, number: i64) -> Answered<()> {
        let (person, device) = self.place();
        keeping::taken(&person, &device, number).told()
    }
}
