use acloud::db::statement;
use acloud::prelude::*;

use crate::books::Books;
use crate::text::id_list;
use crate::{change, people};

const PER_PAGE: i64 = 50;

#[acloud::data]
pub struct Event {
    pub id: Id,
    pub card: Option<Id>,
    pub name: String,
    pub kind: String,
    pub action: String,
    pub who: Option<String>,
    pub mine: bool,
    pub at: Timestamp,
    pub book: String,
    pub restorable: bool,
}

#[acloud::data]
pub struct Events {
    pub rows: Vec<Event>,
    pub page: i64,
    pub pages: i64,
    pub total: i64,
}

type Raw = (
    Id,
    i64,
    Option<Id>,
    String,
    String,
    String,
    String,
    Timestamp,
    bool,
    i64,
);

const OF_CARD: &str = "SELECT h.id, h.scope, c.id, h.name, h.kind, h.action, h.person, h.at,
        h.before IS NOT NULL AND h.before <> '', count(*) OVER ()
    FROM change h LEFT JOIN card c ON c.book = h.book AND c.uid = h.uid
    WHERE h.scope = ANY(cast(cast($1 AS text) AS bigint[])) AND h.uid = $2
    ORDER BY h.id DESC LIMIT $3";

const IN_BIN: &str = "SELECT h.id, h.scope, cast(NULL AS bigint), h.name, h.kind, h.action, h.person, h.at,
        h.before IS NOT NULL AND h.before <> '', count(*) OVER ()
    FROM change h
    WHERE h.scope = ANY(cast(cast($1 AS text) AS bigint[])) AND h.kind = 'removed' AND h.action <> 'merged'
      AND NOT EXISTS (SELECT 1 FROM card c WHERE c.book = h.book AND c.uid = h.uid)
      AND NOT EXISTS (SELECT 1 FROM change n
          WHERE n.scope = ANY(cast(cast($4 AS text) AS bigint[]))
            AND n.uid = h.uid AND n.book = h.book AND n.id > h.id)
    ORDER BY h.id DESC LIMIT $2 OFFSET $3";

fn shown(books: &Books, rows: Vec<Raw>, page: i64) -> Result<Events> {
    let mine = me()?.id;
    let names = people::names(rows.iter().map(|row| row.6.as_str()))?;
    let total = rows.first().map_or(0, |row| row.9);
    let rows = rows.into_iter().map(|row| {
        let book = books.by_scope(row.1)?;
        let has_step = !row.5.is_empty();
        Ok(Event {
            id: row.0,
            card: row.2,
            name: row.3,
            kind: row.4,
            mine: row.6 == mine && has_step,
            action: row.5,
            who: names
                .get(&row.6)
                .filter(|_| row.6 != mine || has_step)
                .cloned(),
            at: row.7,
            book: book.held.name.clone(),
            restorable: row.8 && book.can_write(),
        })
    });
    Ok(Events {
        rows: rows.collect::<Result<_>>()?,
        page,
        pages: total.div_euclid(PER_PAGE) + i64::from(total % PER_PAGE > 0),
        total,
    })
}

pub fn bin(books: &Books, page: i64) -> Result<Events> {
    let page = page.max(0);
    let scopes = books.scopes();
    let open_or_private = scopes.iter().flat_map(|one| [one.abs(), -one.abs()]);
    let rows = statement(IN_BIN)
        .bind(id_list(&scopes))
        .bind(PER_PAGE)
        .bind(page * PER_PAGE)
        .bind(id_list(&open_or_private.collect::<Vec<i64>>()))
        .rows()?;
    shown(books, rows, page)
}

pub fn of_card(books: &Books, id: Id) -> Result<Events> {
    let card = change::card(books, id)?;
    let own = Books {
        all: vec![books.by_scope(card.scope)?.clone()],
    };
    let rows = statement(OF_CARD)
        .bind(id_list(&own.scopes()))
        .bind(card.uid)
        .bind(PER_PAGE)
        .rows()?;
    shown(&own, rows, 0)
}
