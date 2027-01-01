use acloud::db::statement;
use acloud::prelude::*;

use super::lists::pattern;
use crate::people;

pub struct Line {
    pub is_own: bool,
    pub text: String,
}

pub fn recent(person: &str, text: &str) -> Result<Vec<Line>> {
    let found = statement(
        "SELECT x.own, x.line FROM (
            (SELECT true AS own, l.recipients || ', ' || l.copies AS line, l.arrived_at AS at
            FROM shelf f JOIN slot p ON p.folder = f.id JOIN letter l ON l.id = p.letter
            WHERE f.person = $1 AND f.kind = 'sent' ORDER BY p.uid DESC LIMIT 2000)
            UNION ALL
            (SELECT false, l.sender, l.arrived_at FROM letter l
            WHERE l.person = $1 ORDER BY l.arrived_at DESC LIMIT 2000)
        ) x WHERE $2 = '' OR x.line ILIKE $2 ESCAPE '!'
        ORDER BY x.own DESC, x.at DESC LIMIT 300",
    )
    .bind(person.to_owned())
    .bind(pattern(text))
    .rows::<(bool, String)>()?;
    let lines = found
        .into_iter()
        .map(|(is_own, text)| Line { is_own, text });
    Ok(lines.collect())
}

const ASKED_AT_ONCE: usize = 40;

fn named(person: &str, addresses: &[String]) -> Result<Vec<String>> {
    let found = statement(
        "WITH sent AS (SELECT DISTINCT lower(l.recipients || ', ' || l.copies) AS line
            FROM shelf f JOIN slot p ON p.folder = f.id JOIN letter l ON l.id = p.letter
            WHERE f.person = $1 AND f.kind = 'sent'
        ), named AS (SELECT DISTINCT wanted AS address, s.line FROM sent s
            CROSS JOIN LATERAL jsonb_array_elements_text(cast(
                '[' || replace(cast(to_jsonb(s.line) AS text), ', ', '\",\"') || ']' AS jsonb)) part
            JOIN jsonb_array_elements_text($2) wanted
                ON wanted = rtrim(split_part(part, '<', -1), '>')
        ), ranked AS (SELECT address, line, row_number() OVER
            (PARTITION BY address ORDER BY length(line)) AS place FROM named)
        SELECT address, line FROM ranked WHERE place <= 3",
    )
    .bind(person.to_owned())
    .bind(Json(addresses.to_vec()))
    .rows::<(String, String)>()?;
    let is_meant = |(address, line): &(String, String)| {
        let mut people = people::read(line).into_iter();
        people.any(|one| one.address == *address)
    };
    let meant = found.into_iter().filter(is_meant);
    Ok(meant.map(|(address, _)| address).collect())
}

pub fn written_to(person: &str, addresses: &[String]) -> Result<Vec<String>> {
    let mut all = Vec::new();
    for some in addresses.chunks(ASKED_AT_ONCE) {
        all.extend(named(person, some)?);
    }
    Ok(all)
}

pub fn has_written(person: &str, address: &str) -> Result<bool> {
    Ok(!written_to(person, &[address.to_lowercase()])?.is_empty())
}
