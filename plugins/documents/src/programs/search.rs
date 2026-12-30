use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use super::answer;
use super::asked::Asked;
use crate::folded::folded;
use crate::source::fresh;

pub fn words(person: &str, query: &str) -> Result<Response> {
    let asked = Asked::of(query);
    let term = folded(asked.get("term").unwrap_or_default().trim());
    if term.chars().count() < 2 || !term.chars().all(char::is_alphanumeric) {
        return Ok(answer(200, &json!([])));
    }
    let many = asked.number("limit").unwrap_or(10).clamp(1, 50) as usize;
    let rows: Vec<(i64, String)> = statement(
        r#"SELECT DISTINCT f."id", split_part(substr(f."text", f."at" + 1, 60), ' ', 1) FROM (
               SELECT t."id", t."text", strpos(t."text", concat(' ', $3::text)) AS "at" FROM (
                   SELECT d."id", concat(' ', replace(replace(s."folded", $4, ' '), $5, ' ')) AS "text"
                   FROM "document" d JOIN "place" p ON p."id" = d."place"
                   JOIN "sheet" s ON s."paper" = d."paper"
                   WHERE d."person" = $1 AND p."person" = $1 AND (NOT p."mixed" OR p."checked" > $2)
                     AND strpos(s."folded", $3) > 0) t) f
           WHERE f."at" > 0 LIMIT 5000"#,
    )
    .bind(person.to_owned())
    .bind(fresh())
    .bind(term)
    .bind("\n".to_owned())
    .bind("\t".to_owned())
    .rows()?;
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for (_, word) in rows {
        let word = word.trim_end_matches(|one: char| !one.is_alphanumeric());
        *counts.entry(word.to_owned()).or_default() += 1;
    }
    let mut words: Vec<(String, usize)> = counts.into_iter().collect();
    words.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    let words: Vec<String> = words.into_iter().take(many).map(|(word, _)| word).collect();
    Ok(answer(200, &json!(words)))
}
