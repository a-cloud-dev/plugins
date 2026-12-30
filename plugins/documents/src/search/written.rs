use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;

use crate::folded::Folded;
use crate::source::{fresh, still};

const LOOKED: i64 = 40;
const LONGEST: usize = 40;

pub fn written(person: &str, start: &str) -> Result<Vec<String>> {
    if start.chars().count() < 2 || !start.chars().all(char::is_alphanumeric) {
        return Ok(Vec::new());
    }
    let rows: Vec<(String, String)> = statement(
        r#"SELECT f."file", substr(f."text", greatest(1, (f."at" * f."long") / f."short" - 200)::int, 600)
           FROM (SELECT w."file", s."text", d."id",
                        strpos(concat(' ', s."folded"), concat(' ', $3::text))::bigint AS "at",
                        length(s."text")::bigint AS "long",
                        greatest(1, length(s."folded"))::bigint AS "short",
                        row_number() OVER (PARTITION BY d."id" ORDER BY s."number") AS "rank"
                 FROM "document" d JOIN "place" p ON p."id" = d."place"
                 JOIN "paper" w ON w."id" = d."paper" JOIN "sheet" s ON s."paper" = d."paper"
                 WHERE d."person" = $1 AND p."person" = $1 AND (NOT p."mixed" OR p."checked" > $2)
                   AND strpos(concat(' ', s."folded"), concat(' ', $3::text)) > 0) f
           WHERE f."rank" = 1 ORDER BY f."id" DESC LIMIT $4"#,
    )
    .bind(person.to_owned())
    .bind(fresh())
    .bind(start.to_owned())
    .bind(LOOKED)
    .rows()?;
    let files: Vec<String> = rows.iter().map(|(file, _)| file.clone()).collect();
    let open = still(None, &files)?;
    let mut found: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for (_, text) in rows.iter().filter(|(file, _)| open.contains(file)) {
        if let Some((folded, word)) = word(text, start) {
            found.entry(folded).or_insert((0, word)).0 += 1;
        }
    }
    let mut found: Vec<(usize, String)> = found.into_values().collect();
    found.sort_by_key(|(many, _)| std::cmp::Reverse(*many));
    Ok(found.into_iter().map(|(_, word)| word).collect())
}

fn word(text: &str, start: &str) -> Option<(String, String)> {
    let folded = Folded::of(text);
    let mut from = 0;
    let at = loop {
        let at = from + folded.text[from..].find(start)?;
        if at > 0 && folded.text[..at].ends_with(' ') {
            break at;
        }
        from = at + start.len();
    };
    let rest = &folded.text[at..];
    let long = rest
        .find(|one: char| !one.is_alphanumeric())
        .filter(|long| *long <= LONGEST)?;
    let word = text.get(folded.start(at)..folded.start(at + long))?;
    let is_whole = word.chars().all(char::is_alphanumeric);
    let short = rest[..long].to_owned();
    let word = if is_whole {
        word.to_owned()
    } else {
        short.clone()
    };
    Some((short, word))
}

#[cfg(test)]
mod tests {
    use super::word;

    #[test]
    fn a_word_is_offered_as_it_was_written() {
        let text = "Die Unsüßen und Süßmilch, dazu Miet-\nvertrag jetzt";
        let found = |start: &str| word(text, start).map(|(_, word)| word);
        assert_eq!(found("suss"), Some("Süßmilch".to_owned()));
        assert_eq!(found("miet"), Some("mietvertrag".to_owned()));
        assert_eq!(found("milch"), None);
        assert_eq!(found("jetzt"), None);
    }
}
