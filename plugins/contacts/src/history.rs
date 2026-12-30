use std::collections::BTreeMap;
use std::time::Duration;

use acloud::db::statement;
use acloud::prelude::*;

use crate::books::{Book, Books};
use crate::change::{self, Plan};
use crate::inputs::Place;
use crate::journal::Step;
use crate::language::refuse;
use crate::shelf;
use crate::shelf::Held;
use crate::tables::Change;
use crate::text::id_list;
use crate::vcard::{self, Node};

pub const KEPT: Duration = Duration::from_secs(30 * 86_400);
const UNDO_FOR: Duration = Duration::from_secs(180);
const AT_ONCE: i64 = 50;
const FOUND_AT_ONCE: i64 = 1_000;

#[acloud::data]
pub struct Undo {
    pub step: String,
    pub action: String,
    pub count: i64,
    pub name: String,
}

#[acloud::data]
pub struct Outcome {
    pub restored: usize,
    pub skipped: usize,
    pub left: Vec<Id>,
    pub after: Option<Id>,
}

impl Outcome {
    fn then(self, after: Option<Id>) -> Self {
        Self { after, ..self }
    }
}

pub fn version(scope: i64, uid: &str, etag: &str) -> Result<Option<Node>> {
    let row: Option<(Option<String>,)> = statement(
        "SELECT before FROM change WHERE scope = $1 AND uid = $2 AND before_etag = $3
         ORDER BY id DESC LIMIT 1",
    )
    .bind(scope)
    .bind(uid.to_owned())
    .bind(etag.to_owned())
    .one()?;
    Ok(row
        .and_then(|(text,)| text)
        .and_then(|text| vcard::parse(&text).ok()))
}

pub fn latest(books: &Books, person: &str) -> Result<Option<Undo>> {
    let since = Timestamp::now().minus(UNDO_FOR);
    let row: Option<(String, String, bool)> = statement(
        "SELECT step, action, undone FROM change
         WHERE person = $1 AND at > $2 AND step <> '' ORDER BY id DESC LIMIT 1",
    )
    .bind(person.to_owned())
    .bind(since)
    .one()?;
    let Some((step, action, false)) = row else {
        return Ok(None);
    };
    if action == "undone" {
        return Ok(None);
    }
    let row: Option<(i64, Option<String>)> = statement(
        "SELECT count(DISTINCT uid), min(name) FROM change
         WHERE step = $1 AND scope = ANY(cast(cast($2 AS text) AS bigint[]))",
    )
    .bind(step.clone())
    .bind(id_list(&books.scopes()))
    .one()?;
    let (count, name) = row.unwrap_or_default();
    Ok((count > 0).then(|| Undo {
        step,
        action,
        count,
        name: name.unwrap_or_default(),
    }))
}

type PastRow = (
    Id,
    i64,
    String,
    String,
    Option<String>,
    Option<Id>,
    String,
    bool,
);

struct Past {
    id: Id,
    scope: i64,
    uid: String,
    kind: String,
    before: Option<String>,
    photo: Option<Id>,
    etag: String,
    is_deleted_since: bool,
}

fn past(ids: &[Id]) -> Result<Vec<Past>> {
    let mut found = Vec::new();
    for some in ids.chunks(20) {
        let rows: Vec<PastRow> = statement(
            "SELECT id, scope, uid, kind, before, photo, etag,
               EXISTS (SELECT 1 FROM change n WHERE n.scope = ANY(ARRAY(
                   SELECT unnest(ARRAY[s.scope, -s.scope]) FROM change s
                   WHERE s.id = h.id
                     OR (s.step = h.step AND s.step <> '' AND s.uid = h.uid AND s.kind = 'created')))
                 AND n.uid = h.uid AND n.id > h.id AND n.kind = 'removed' AND n.step <> h.step)
             FROM change h
             WHERE id = ANY(cast(cast($1 AS text) AS bigint[])) ORDER BY id",
        )
        .bind(id_list(some))
        .rows()?;
        found.extend(rows.into_iter().map(
            |(id, scope, uid, kind, before, photo, etag, is_deleted_since)| Past {
                id,
                scope,
                uid,
                kind,
                before,
                photo,
                etag,
                is_deleted_since,
            },
        ));
    }
    Ok(found)
}

fn back(
    plan: &mut Plan,
    book: &Book,
    past: &Past,
    now: Option<&Held>,
    only_unchanged: bool,
) -> Result<bool> {
    let node = past
        .before
        .as_deref()
        .and_then(|text| vcard::parse(text).ok());
    let data = node
        .map(|node| change::whole(&node, past.photo))
        .transpose()?;
    match (now, data) {
        (Some(held), _) if only_unchanged && held.etag != past.etag => return Ok(false),
        (None, _) if only_unchanged && (past.kind != "removed" || past.is_deleted_since) => {
            return Ok(false);
        }
        (Some(held), Some(data)) => plan.replace(book, held, data)?,
        (Some(held), None) if past.kind == "created" => {
            plan.remove(book, held)?;
        }
        (None, Some(data)) => plan.add(book, &past.uid, data)?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn present(books: &Books, found: &[Past]) -> Result<BTreeMap<(i64, String), Held>> {
    let mut uids: BTreeMap<i64, Vec<&str>> = BTreeMap::new();
    for one in found {
        uids.entry(one.scope).or_default().push(&one.uid);
    }
    let mut ids = Vec::new();
    for (scope, uids) in uids {
        ids.extend(shelf::ids(&books.by_scope(scope)?.held, &uids)?.into_values());
    }
    let held = change::held(books, &ids)?.into_iter();
    Ok(held
        .map(|one| ((one.scope.abs(), one.uid.clone()), one))
        .collect())
}

fn go_back(books: &Books, step: &Step, ids: &[Id], only_unchanged: bool) -> Result<Outcome> {
    let (mut restored, mut skipped, mut budget) = (0, 0, change::call_budget());
    let mut left = ids.to_vec();
    while !left.is_empty() && !budget.is_spent() {
        let later = left.split_off(left.len().min(usize::try_from(AT_ONCE)?));
        let mut found = past(&left)?;
        found.sort_by_key(|one| one.kind != "created");
        let present = present(books, &found)?;
        let (mut plan, mut done, mut seen) = (Plan::new(), Vec::new(), 0);
        for one in &found {
            if plan.is_heavy() {
                break;
            }
            seen += 1;
            let book = books.by_scope(one.scope)?;
            let now = present.get(&(one.scope.abs(), one.uid.clone()));
            if book.can_write() && back(&mut plan, book, one, now, only_unchanged)? {
                done.push(one.id);
            } else {
                skipped += 1;
            }
        }
        restored += done.len();
        budget.spend(seen, plan.weight());
        plan.apply(step)?;
        statement(
            "UPDATE change SET undone = true
             WHERE id = ANY(cast(cast($1 AS text) AS bigint[]))",
        )
        .bind(id_list(&done))
        .execute()?;
        acloud::db::save()?;
        left = found[seen..].iter().map(|one| one.id).collect();
        left.extend(later);
    }
    Ok(Outcome {
        restored,
        skipped,
        left,
        after: None,
    })
}

fn only_ids(rows: Vec<(Id,)>) -> Vec<Id> {
    rows.into_iter().map(|(id,)| id).collect()
}

fn next(place: &Place, found: &[Id]) -> Option<Id> {
    if !place.ids.is_empty() {
        return place.after;
    }
    let is_full = i64::try_from(found.len()).is_ok_and(|count| count == FOUND_AT_ONCE);
    found.last().filter(|_| is_full).copied()
}

pub fn undo(books: &Books, by: &Step, step: &str, place: &Place) -> Result<Outcome> {
    let rows: Vec<(Id,)> = statement(
        "SELECT id FROM change WHERE step = $1 AND person = $2 AND NOT undone
           AND scope = ANY(cast(cast($3 AS text) AS bigint[]))
           AND CASE WHEN $4 = '{}' THEN $5 = 0 OR id < $5
             ELSE id = ANY(cast(cast($4 AS text) AS bigint[])) END
         ORDER BY id DESC LIMIT $6",
    )
    .bind(step.to_owned())
    .bind(by.person.clone())
    .bind(id_list(&books.scopes()))
    .bind(id_list(&place.ids))
    .bind(place.after.map_or(0, |id| id.get()))
    .bind(FOUND_AT_ONCE)
    .rows()?;
    let is_first = place.ids.is_empty() && place.after.is_none();
    if step.is_empty() || (is_first && rows.is_empty()) {
        return Err(refuse(
            "This was already undone",
            "Das wurde schon rückgängig gemacht",
        ));
    }
    let ids = only_ids(rows);
    Ok(go_back(books, by, &ids, true)?.then(next(place, &ids)))
}

pub fn restore(books: &Books, step: &Step, ids: &[Id]) -> Result<Outcome> {
    let mut known = Vec::new();
    for one in past(ids)? {
        if let Ok(book) = books.by_scope(one.scope) {
            book.require_write()?;
            known.push(one.id);
        }
    }
    go_back(books, step, &known, false)
}

pub fn restore_to(books: &Books, step: &Step, at: Timestamp, place: &Place) -> Result<Outcome> {
    if at < Timestamp::now().minus(KEPT) {
        return Err(refuse(
            "Choose a time within the last 30 days",
            "Wähle einen Zeitpunkt in den letzten 30 Tagen",
        ));
    }
    let own: Vec<i64> = books
        .all
        .iter()
        .filter(|book| book.is_own())
        .flat_map(Book::scopes)
        .collect();
    let rows: Vec<(Id,)> = statement(
        "SELECT min(id) FROM change WHERE at > $1
           AND scope = ANY(cast(cast($2 AS text) AS bigint[]))
         GROUP BY book, uid
         HAVING CASE WHEN $3 = '{}' THEN min(id) > $4
           ELSE min(id) = ANY(cast(cast($3 AS text) AS bigint[])) END
         ORDER BY min(id) LIMIT $5",
    )
    .bind(at)
    .bind(id_list(&own))
    .bind(id_list(&place.ids))
    .bind(place.after.map_or(0, |id| id.get()))
    .bind(FOUND_AT_ONCE)
    .rows()?;
    let ids = only_ids(rows);
    Ok(go_back(books, step, &ids, false)?.then(next(place, &ids)))
}

pub fn forget(books: &Books, ids: Option<&[Id]>) -> Result<()> {
    let own: Vec<i64> = books
        .all
        .iter()
        .filter(|book| book.can_write())
        .flat_map(Book::scopes)
        .collect();
    statement(
        "DELETE FROM change h
         WHERE h.scope = ANY(cast(cast($1 AS text) AS bigint[]))
           AND NOT EXISTS (SELECT 1 FROM card c WHERE c.book = h.book AND c.uid = h.uid)
           AND ($2 OR h.uid IN (SELECT f.uid FROM change f WHERE f.book = h.book
                AND f.id = ANY(cast(cast($3 AS text) AS bigint[]))))",
    )
    .bind(id_list(&own))
    .bind(ids.is_none())
    .bind(id_list(ids.unwrap_or_default()))
    .execute()?;
    Ok(())
}

pub fn before(books: &Books, id: Id) -> Result<acloud::serde_json::Value> {
    let row = Change::get(id)?;
    books.by_scope(row.scope)?;
    let node = row
        .before
        .and_then(|text| vcard::parse(&text).ok())
        .ok_or_else(Error::not_found)?;
    Ok(acloud::serde_json::to_value(vcard::fields(&node))?)
}
