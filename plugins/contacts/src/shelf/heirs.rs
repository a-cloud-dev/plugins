use acloud::db::statement;
use acloud::live;
use acloud::prelude::*;

use super::subject;

const WITHOUT_AN_OWNER: [&str; 6] = [
    "DELETE FROM private_side WHERE book IN (SELECT id FROM address_book WHERE owner = $1)",
    "DELETE FROM change WHERE scope < 0
       AND book IN (SELECT id FROM address_book WHERE owner = $1)",
    "DELETE FROM tally WHERE scope < 0
       AND book IN (SELECT id FROM address_book WHERE owner = $1)",
    "UPDATE address_book SET sheets = sheets - (SELECT count(*) FROM card
       WHERE card.book = address_book.id AND card.scope < 0) WHERE owner = $1",
    "DELETE FROM card WHERE scope < 0
       AND book IN (SELECT id FROM address_book WHERE owner = $1)",
    "UPDATE address_book SET owner = '', usual = false, uri = gen_random_uuid()::text
     WHERE owner = $1",
];

pub fn orphan(person: &str) -> Result<()> {
    for text in WITHOUT_AN_OWNER {
        statement(text).bind(person.to_owned()).execute()?;
    }
    Ok(())
}

pub fn adopt(book: Id, person: &str) -> Result<()> {
    statement("UPDATE address_book SET owner = $2 WHERE id = $1 AND owner = ''")
        .bind(book)
        .bind(person.to_owned())
        .execute()?;
    live::changed(subject(book))
}
