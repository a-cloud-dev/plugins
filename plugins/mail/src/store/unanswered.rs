use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use super::folders::JUNK;
use super::names::addresses;

const MOST: i64 = 3;

pub fn unanswered(person: &str, sent: i64, word: &str) -> Result<Vec<i64>> {
    let found = statement(
        "SELECT l.id FROM parcel p
         JOIN letter l ON l.id = p.letter AND l.person = p.person
         JOIN slot s ON s.letter = l.id AND s.folder = $2
         WHERE p.person = $1 AND p.state = 'sent'
         AND p.send_at BETWEEN now() - interval '14 days' AND now() - interval '3 days'
         AND s.keywords @> jsonb_build_array(cast($3 AS text))
         AND l.recipients || l.copies <> ''
         AND NOT EXISTS (SELECT 1 FROM letter n JOIN slot o ON o.letter = n.id
             JOIN shelf f ON f.id = o.folder
             WHERE n.person = $1 AND n.talk = l.talk AND n.id <> l.id
             AND n.arrived_at > p.send_at AND NOT o.draft AND f.kind <> $5
             AND (o.folder = $2 OR NOT (lower(n.address) = ANY(ARRAY(SELECT jsonb_array_elements_text($6)))
               OR (coalesce(n.shape -> 'envelope' -> 'is_automatic' = 'true', false)
                 AND coalesce(n.shape -> 'envelope' ->> 'way_out',
                   n.shape -> 'envelope' ->> 'mail_out') IS NULL))))
         ORDER BY p.send_at DESC LIMIT $4",
    )
    .bind(person.to_owned())
    .bind(sent)
    .bind(word.to_owned())
    .bind(MOST)
    .bind(JUNK.to_owned())
    .bind(Json(json!(addresses(person)?)))
    .rows::<(i64,)>()?;
    Ok(found.into_iter().map(|(id,)| id).collect())
}
