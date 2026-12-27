use acloud::db::statement;
use acloud::prelude::*;

use crate::books::Books;
use crate::people;
use crate::text::id_list;

const PER_PAGE: i64 = 50;

#[acloud::data]
pub struct Deed {
    pub id: Id,
    pub step: String,
    pub action: String,
    pub kind: String,
    pub count: i64,
    pub name: String,
    pub card: Option<Id>,
    pub who: Option<String>,
    pub mine: bool,
    pub at: Timestamp,
    pub book: String,
    pub undone: bool,
    pub writable: bool,
}

#[acloud::data]
pub struct Deeds {
    pub rows: Vec<Deed>,
    pub page: i64,
    pub pages: i64,
    pub total: i64,
}

type Raw = (
    Id,
    String,
    String,
    String,
    i64,
    String,
    i64,
    String,
    Timestamp,
    bool,
    Option<Id>,
    i64,
);

const DEEDS: &str = "WITH deed AS (
        SELECT max(id) AS id, step, bool_and(undone) AS undone, count(*) OVER () AS total
        FROM change
        WHERE scope = ANY(cast(cast($1 AS text) AS bigint[]))
        GROUP BY step, CASE WHEN step = '' THEN id ELSE 0 END
        ORDER BY max(id) DESC LIMIT $2 OFFSET $3)
    SELECT h.id, h.step, h.action, h.kind,
           CASE WHEN h.step = '' THEN 1 ELSE (SELECT count(DISTINCT n.uid) FROM change n
             WHERE n.step = h.step AND n.scope = ANY(cast(cast($1 AS text) AS bigint[]))) END,
           h.name, h.scope, h.person, h.at, d.undone,
           c.id, d.total
    FROM deed d JOIN change h ON h.id = d.id
    LEFT JOIN card c ON c.book = h.book AND c.uid = h.uid
    ORDER BY h.id DESC";

pub fn all(books: &Books, page: i64) -> Result<Deeds> {
    let page = page.max(0);
    let rows: Vec<Raw> = statement(DEEDS)
        .bind(id_list(&books.scopes()))
        .bind(PER_PAGE)
        .bind(page * PER_PAGE)
        .rows()?;
    let mine = me()?.id;
    let names = people::names(rows.iter().map(|row| row.7.as_str()))?;
    let total = rows.first().map_or(0, |row| row.11);
    let shown = rows.into_iter().map(|row| {
        let book = books.by_scope(row.6)?;
        let has_step = !row.1.is_empty();
        Ok(Deed {
            id: row.0,
            mine: row.7 == mine && has_step,
            step: row.1,
            action: row.2,
            kind: row.3,
            count: row.4,
            name: row.5,
            card: row.10.filter(|_| row.4 == 1),
            who: names
                .get(&row.7)
                .filter(|_| row.7 != mine || has_step)
                .cloned(),
            at: row.8,
            book: book.held.name.clone(),
            undone: row.9,
            writable: book.can_write(),
        })
    });
    Ok(Deeds {
        rows: shown.collect::<Result<_>>()?,
        page,
        pages: total.div_euclid(PER_PAGE) + i64::from(total % PER_PAGE > 0),
        total,
    })
}
