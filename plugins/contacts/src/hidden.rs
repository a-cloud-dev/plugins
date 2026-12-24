use acloud::db::statement;
use acloud::prelude::*;

use crate::books::Books;
use crate::mirror::id_list;
use crate::tally::Counted;

pub fn set(books: &Books, person: &str, ids: &[Id], on: bool) -> Result<()> {
    let text = if on {
        "INSERT INTO hidden (person, card) SELECT $1, id FROM card
         WHERE id = ANY(cast(cast($2 AS text) AS bigint[]))
           AND mirror = ANY(cast(cast($3 AS text) AS bigint[]))
         ON CONFLICT DO NOTHING"
    } else {
        "DELETE FROM hidden WHERE person = $1
           AND card = ANY(cast(cast($2 AS text) AS bigint[]))
           AND card IN (SELECT id FROM card WHERE mirror = ANY(cast(cast($3 AS text) AS bigint[])))"
    };
    statement(text)
        .bind(person.to_owned())
        .bind(id_list(ids))
        .bind(id_list(&books.mirrors()))
        .execute()?;
    Ok(())
}

pub fn is_hidden(person: &str, card: Id) -> Result<bool> {
    let found: Option<(Id,)> = statement("SELECT card FROM hidden WHERE person = $1 AND card = $2")
        .bind(person.to_owned())
        .bind(card)
        .one()?;
    Ok(found.is_some())
}

pub fn counted(person: &str, mirrors: &[Id], by_last: bool) -> Result<Vec<Counted>> {
    let rows: Vec<(Id, bool, String, i64)> = statement(
        "SELECT mirror, starred,
                CASE WHEN starred THEN '' WHEN $3 THEN letter_last ELSE letter_first END, count(*)
         FROM card WHERE id IN (SELECT card FROM hidden WHERE person = $1)
           AND mirror = ANY(cast(cast($2 AS text) AS bigint[]))
         GROUP BY 1, 2, 3 LIMIT 5000",
    )
    .bind(person.to_owned())
    .bind(id_list(mirrors))
    .bind(by_last)
    .rows()?;
    let counted = rows
        .into_iter()
        .map(|(mirror, starred, name, count)| Counted {
            mirror,
            kind: if starred { "starred" } else { "letter" }.to_owned(),
            name,
            count,
        });
    Ok(counted.collect())
}
