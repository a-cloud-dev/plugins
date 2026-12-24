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

pub fn has_written(person: &str, address: &str) -> Result<bool> {
    let found = statement(
        "SELECT l.recipients || ', ' || l.copies
        FROM shelf f JOIN slot p ON p.folder = f.id JOIN letter l ON l.id = p.letter
        WHERE f.person = $1 AND f.kind = 'sent'
            AND (l.recipients ILIKE $2 ESCAPE '!' OR l.copies ILIKE $2 ESCAPE '!')
        ORDER BY p.uid DESC LIMIT 100",
    )
    .bind(person.to_owned())
    .bind(pattern(address))
    .rows::<(String,)>()?;
    let mut people = found.iter().flat_map(|(line,)| people::read(line));
    Ok(people.any(|one| one.address.eq_ignore_ascii_case(address)))
}
