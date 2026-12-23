use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use acloud::db::statement;
use acloud::prelude::*;

use crate::books::{Book, Books};
use crate::change::{self, Held, Plan, Step};
use crate::language::refuse;
use crate::mirror::ids_json;
use crate::tables::Change;
use crate::vcard::{self, Node};
use crate::{people, store};

pub const KEPT: Duration = Duration::from_secs(30 * 86_400);
const UNDO_FOR: Duration = Duration::from_secs(180);
const PER_PAGE: i64 = 50;
const AT_ONCE: i64 = 50;

#[acloud::data]
pub struct Undo {
    pub step: String,
    pub action: String,
    pub count: i64,
    pub name: String,
}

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

#[acloud::data]
pub struct Outcome {
    pub restored: usize,
    pub skipped: usize,
    pub left: Vec<Id>,
}

pub fn version(mirror: Id, uid: &str, etag: &str) -> Result<Option<Node>> {
    let row: Option<(Option<String>,)> = statement(
        "SELECT before FROM change WHERE mirror = $1 AND uid = $2 AND before_etag = $3
         ORDER BY id DESC LIMIT 1",
    )
    .bind(mirror)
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
         WHERE step = $1 AND mirror = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($2)))",
    )
    .bind(step.clone())
    .bind(ids_json(&books.mirrors()))
    .one()?;
    let (count, name) = row.unwrap_or_default();
    Ok((count > 0).then(|| Undo {
        step,
        action,
        count,
        name: name.unwrap_or_default(),
    }))
}

type Raw = (
    Id,
    Id,
    Option<Id>,
    String,
    String,
    String,
    String,
    Timestamp,
    bool,
    i64,
);

const EVENTS: &str = "SELECT h.id, h.mirror, c.id, h.name, h.kind, h.action, h.person, h.at,
        h.before IS NOT NULL AND h.before <> '', count(*) OVER ()
    FROM change h LEFT JOIN card c ON c.mirror = h.mirror AND c.uid = h.uid
    WHERE h.mirror = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))
      AND ($2 = '' OR h.uid = $2)
      AND (NOT $3 OR (h.kind = 'removed' AND c.id IS NULL AND h.action <> 'merged' AND NOT EXISTS
           (SELECT 1 FROM change n WHERE n.mirror = h.mirror AND n.uid = h.uid AND n.id > h.id)))
    ORDER BY h.id DESC LIMIT $4 OFFSET $5";

fn events(books: &Books, uid: &str, bin: bool, page: i64) -> Result<Events> {
    let page = page.max(0);
    let rows: Vec<Raw> = statement(EVENTS)
        .bind(ids_json(&books.mirrors()))
        .bind(uid.to_owned())
        .bind(bin)
        .bind(PER_PAGE)
        .bind(page * PER_PAGE)
        .rows()?;
    let mine = me()?.id;
    let names = people::names(rows.iter().map(|row| row.6.as_str()))?;
    let total = rows.first().map_or(0, |row| row.9);
    let shown = rows.into_iter().map(|row| {
        let book = books.by_mirror(row.1)?;
        Ok(Event {
            id: row.0,
            card: row.2,
            name: row.3,
            kind: row.4,
            action: row.5,
            mine: row.6 == mine,
            who: names.get(&row.6).cloned(),
            at: row.7,
            book: book.held.name.clone(),
            restorable: row.8 && book.can_write(),
        })
    });
    Ok(Events {
        rows: shown.collect::<Result<_>>()?,
        page,
        pages: total.div_euclid(PER_PAGE) + i64::from(total % PER_PAGE > 0),
        total,
    })
}

pub fn bin(books: &Books, page: i64) -> Result<Events> {
    events(books, "", true, page)
}

pub fn of_card(books: &Books, id: Id) -> Result<Events> {
    let card = change::card(books, id)?;
    let own = Books {
        all: vec![books.by_mirror(card.mirror)?.clone()],
    };
    events(&own, &card.uid, false, 0)
}

type PastRow = (Id, Id, String, String, Option<String>, Option<Id>, String);

struct Past {
    id: Id,
    mirror: Id,
    uid: String,
    kind: String,
    before: Option<String>,
    photo: Option<Id>,
    etag: String,
}

fn past(ids: &[Id]) -> Result<Vec<Past>> {
    let mut found = Vec::new();
    for some in ids.chunks(20) {
        let rows: Vec<PastRow> = statement(
            "SELECT id, mirror, uid, kind, before, photo, etag FROM change
             WHERE id = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1))) ORDER BY id",
        )
        .bind(ids_json(some))
        .rows()?;
        found.extend(
            rows.into_iter()
                .map(|(id, mirror, uid, kind, before, photo, etag)| Past {
                    id,
                    mirror,
                    uid,
                    kind,
                    before,
                    photo,
                    etag,
                }),
        );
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
        (Some(held), _) if only_unchanged && held.old.etag != past.etag => return Ok(false),
        (Some(held), Some(data)) => plan.replace(book, held, data)?,
        (Some(held), None) if past.kind == "created" => {
            plan.remove(book, held)?;
        }
        (None, Some(data)) => plan.add(book, &past.uid, data)?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn present(books: &Books, found: &[Past]) -> Result<BTreeMap<(Id, String), Held>> {
    let mut uids: BTreeMap<Id, Vec<&str>> = BTreeMap::new();
    for one in found {
        uids.entry(one.mirror).or_default().push(&one.uid);
    }
    let mut ids = Vec::new();
    for (mirror, uids) in uids {
        ids.extend(store::etags(mirror, &uids)?.into_values().map(|(id, _)| id));
    }
    let held = change::held(books, &ids)?.into_iter();
    Ok(held
        .map(|one| ((one.mirror, one.old.uid.clone()), one))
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
            let book = books.by_mirror(one.mirror)?;
            let now = present.get(&(one.mirror, one.uid.clone()));
            if book.can_write() && back(&mut plan, book, one, now, only_unchanged)? {
                done.push(one.id);
            } else {
                skipped += 1;
            }
        }
        restored += done.len();
        budget.spend(seen, plan.weight());
        plan.apply(books, step)?;
        statement(
            "UPDATE change SET undone = true
             WHERE id = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))",
        )
        .bind(ids_json(&done))
        .execute()?;
        acloud::db::save()?;
        left = found[seen..].iter().map(|one| one.id).collect();
        left.extend(later);
    }
    Ok(Outcome {
        restored,
        skipped,
        left,
    })
}

fn only_ids(rows: Vec<(Id,)>) -> Vec<Id> {
    rows.into_iter().map(|(id,)| id).collect()
}

fn within(ids: Vec<Id>, only: Option<&[Id]>) -> Vec<Id> {
    let Some(only) = only else {
        return ids;
    };
    let only: BTreeSet<Id> = only.iter().copied().collect();
    ids.into_iter().filter(|id| only.contains(id)).collect()
}

pub fn undo(books: &Books, by: &Step, step: &str, only: Option<&[Id]>) -> Result<Outcome> {
    let rows: Vec<(Id,)> = statement(
        "SELECT id FROM change WHERE step = $1 AND person = $2 AND NOT undone
           AND mirror = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($3)))
         ORDER BY id DESC LIMIT 5000",
    )
    .bind(step.to_owned())
    .bind(by.person.clone())
    .bind(ids_json(&books.mirrors()))
    .rows()?;
    if step.is_empty() || rows.is_empty() {
        return Err(refuse(
            "This was already undone",
            "Das wurde schon rückgängig gemacht",
        ));
    }
    go_back(books, by, &within(only_ids(rows), only), true)
}

pub fn restore(books: &Books, step: &Step, ids: &[Id]) -> Result<Outcome> {
    for one in past(ids)? {
        books.by_mirror(one.mirror)?.require_write()?;
    }
    go_back(books, step, ids, false)
}

pub fn restore_to(
    books: &Books,
    step: &Step,
    at: Timestamp,
    only: Option<&[Id]>,
) -> Result<Outcome> {
    if at < Timestamp::now().minus(KEPT) {
        return Err(refuse(
            "Choose a time within the last 30 days",
            "Wähle einen Zeitpunkt in den letzten 30 Tagen",
        ));
    }
    let own: Vec<Id> = books
        .all
        .iter()
        .filter(|book| book.is_own())
        .map(|book| book.mirror)
        .collect();
    let rows: Vec<(Id,)> = statement(
        "SELECT min(id) FROM change WHERE at > $1
           AND mirror = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($2)))
         GROUP BY mirror, uid ORDER BY min(id) LIMIT 5000",
    )
    .bind(at)
    .bind(ids_json(&own))
    .rows()?;
    let mut ids: BTreeMap<Id, ()> = BTreeMap::new();
    ids.extend(only_ids(rows).into_iter().map(|id| (id, ())));
    let ids: Vec<Id> = ids.into_keys().collect();
    go_back(books, step, &within(ids, only), false)
}

pub fn forget(books: &Books, ids: Option<&[Id]>) -> Result<()> {
    let own: Vec<Id> = books
        .all
        .iter()
        .filter(|book| book.can_write())
        .map(|book| book.mirror)
        .collect();
    statement(
        "DELETE FROM change h
         WHERE h.mirror = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))
           AND NOT EXISTS (SELECT 1 FROM card c WHERE c.mirror = h.mirror AND c.uid = h.uid)
           AND ($2 OR h.uid IN (SELECT f.uid FROM change f WHERE f.mirror = h.mirror
                AND f.id = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($3)))))",
    )
    .bind(ids_json(&own))
    .bind(ids.is_none())
    .bind(ids_json(ids.unwrap_or_default()))
    .execute()?;
    Ok(())
}

pub fn before(books: &Books, id: Id) -> Result<acloud::serde_json::Value> {
    let row = Change::get(id)?;
    books.by_mirror(row.mirror)?;
    let node = row
        .before
        .and_then(|text| vcard::parse(&text).ok())
        .ok_or_else(Error::not_found)?;
    Ok(acloud::serde_json::to_value(vcard::fields(&node))?)
}
