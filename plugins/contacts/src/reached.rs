use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::books::Books;
use crate::lookup;
use crate::signature;
use crate::text::fold;
use crate::vcard::Labeled;

const MOST_AT_ONCE: usize = 500;
const MOST_ADDRESS: usize = 254;
const MOST_NAME: usize = 200;
const MOST_TEXT: usize = 64 * 1024;
const MOST_KEPT: i64 = 2000;
const MOST_NUMBERS: usize = 8;

pub struct Contacted {
    pub address: String,
    pub name: String,
    pub count: i64,
    pub last: Timestamp,
}

fn address_of(written: &str) -> Option<String> {
    let address = written.trim().to_lowercase();
    let is_odd = |sign: char| sign.is_whitespace() || sign.is_control() || "<>,;\"".contains(sign);
    let (name, place) = address.rsplit_once('@')?;
    let is_whole = !name.is_empty() && !place.is_empty() && address.len() <= MOST_ADDRESS;
    (is_whole && !address.contains(is_odd)).then_some(address)
}

fn name_of(written: &str, address: &str) -> String {
    let name = written.replace(char::is_control, " ");
    let name = name.trim().trim_matches('"').trim();
    if fold(name) == fold(address) {
        return String::new();
    }
    name.chars().take(MOST_NAME).collect()
}

pub fn wrote(person: &str, to: &[(String, String)]) -> Result<()> {
    if to.len() > MOST_AT_ONCE {
        return Err(Error::invalid("name at most 500 people at once"));
    }
    let mut people: BTreeMap<String, String> = BTreeMap::new();
    for (name, address) in to {
        if let Some(address) = address_of(address) {
            let name = name_of(name, &address);
            people.entry(address).or_insert(name);
        }
    }
    if people.is_empty() {
        return Ok(());
    }
    let people: Vec<(String, String)> = people.into_iter().collect();
    statement(
        "INSERT INTO reached (person, address, name, count, last)
         SELECT $1, one ->> 0, one ->> 1, 1, $3 FROM jsonb_array_elements($2) one
         ON CONFLICT (person, address) DO UPDATE SET count = reached.count + 1, last = excluded.last,
           name = CASE WHEN excluded.name = '' THEN reached.name ELSE excluded.name END",
    )
    .bind(person.to_owned())
    .bind(Json(json!(people)))
    .bind(Timestamp::now())
    .execute()?;
    Ok(())
}

pub fn heard(books: &Books, person: &str, from: &str, text: &str) -> Result<()> {
    let Some(address) = address_of(from) else {
        return Ok(());
    };
    let end = (0..=text.len().min(MOST_TEXT)).rev();
    let end = end.into_iter().find(|at| text.is_char_boundary(*at));
    let mut found = signature::numbers(&text[..end.unwrap_or_default()], &[]);
    if found.is_empty() || lookup::known(books, vec![address.clone()])?.is_empty() {
        return Ok(());
    }
    found.truncate(MOST_NUMBERS);
    let numbers: Vec<(String, String)> = found
        .into_iter()
        .map(|one| (one.label, one.value))
        .collect();
    statement(
        "INSERT INTO heard (person, address, numbers) VALUES ($1, $2, $3)
         ON CONFLICT (person, address) DO UPDATE SET numbers = excluded.numbers",
    )
    .bind(person.to_owned())
    .bind(address)
    .bind(Json(json!(numbers)))
    .execute()?;
    Ok(())
}

type Numbers = Json<Vec<(String, String)>>;

pub fn numbers(person: &str, addresses: &[String]) -> Result<Vec<Labeled>> {
    let asked: Vec<String> = addresses.iter().filter_map(|one| address_of(one)).collect();
    let rows: Vec<(Numbers,)> = statement(
        "SELECT numbers FROM heard WHERE person = $1
           AND address = ANY(ARRAY(SELECT jsonb_array_elements_text($2)))
         ORDER BY address LIMIT 100",
    )
    .bind(person.to_owned())
    .bind(Json(json!(asked)))
    .rows()?;
    let found = rows.into_iter().flat_map(|(Json(numbers),)| numbers);
    Ok(found
        .map(|(label, value)| Labeled::new(&label, &value))
        .collect())
}

pub fn contacted(person: &str) -> Result<Vec<Contacted>> {
    let rows: Vec<(String, String, i64, Timestamp)> = statement(
        "SELECT address, name, count, last FROM reached WHERE person = $1
         ORDER BY count DESC, last DESC, address LIMIT $2",
    )
    .bind(person.to_owned())
    .bind(MOST_KEPT)
    .rows()?;
    let found = rows
        .into_iter()
        .map(|(address, name, count, last)| Contacted {
            address,
            name,
            count,
            last,
        });
    Ok(found.collect())
}

pub fn has_any(person: &str) -> Result<bool> {
    let found: Vec<(i32,)> = statement("SELECT 1 FROM reached WHERE person = $1 LIMIT 1")
        .bind(person.to_owned())
        .rows()?;
    Ok(!found.is_empty())
}

pub fn forget_old() -> Result<()> {
    statement(
        "DELETE FROM reached WHERE id IN (SELECT id FROM (
           SELECT id, row_number() OVER (PARTITION BY person ORDER BY count DESC, last DESC) AS place
           FROM reached) ranked WHERE place > $1)",
    )
    .bind(MOST_KEPT)
    .execute()?;
    Ok(())
}

pub fn forget(person: &str) -> Result<()> {
    for text in [
        "DELETE FROM reached WHERE person = $1",
        "DELETE FROM heard WHERE person = $1",
    ] {
        statement(text).bind(person.to_owned()).execute()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{address_of, name_of};

    #[test]
    fn only_a_whole_address_counts() {
        assert_eq!(
            address_of(" Tom@Example.com ").as_deref(),
            Some("tom@example.com")
        );
        for odd in ["", "tom", "@example.com", "tom@", "a b@c.de", "<a@b.de>"] {
            assert_eq!(address_of(odd), None, "{odd}");
        }
        assert_eq!(name_of(" \"Berg, Tom\" ", "tom@example.com"), "Berg, Tom");
        assert_eq!(name_of("TOM@example.com", "tom@example.com"), "");
    }
}
