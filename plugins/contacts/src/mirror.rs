use std::collections::BTreeSet;

use acloud::ErrorKind;
use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::books::Book;
use crate::budget::Budget;
use crate::record::{self, Place, Record};
use crate::shelf::{self, News, Written};
use crate::{store, tally};

const AT_ONCE: u32 = 500;

pub struct Cause {
    pub step: String,
    pub action: String,
    pub person: String,
    pub written: Written,
}

pub struct Origin<'a> {
    pub collection: &'a str,
    pub cause: Option<&'a Cause>,
    pub at: Timestamp,
}

struct Locked {
    token: String,
    complete: bool,
    round: i32,
}

fn lock(mirror: Id) -> Result<Locked> {
    let row: Option<(String, bool, i32)> = statement(
        "UPDATE mirror SET seen_at = now() WHERE id = $1 RETURNING token, complete, round",
    )
    .bind(mirror)
    .one()?;
    let (token, complete, round) = row.ok_or_else(Error::not_found)?;
    Ok(Locked {
        token,
        complete,
        round,
    })
}

fn fetch(collection: &str, held: &mut Locked) -> Result<News> {
    let token = Some(held.token.as_str()).filter(|token| !token.is_empty());
    let has_token = token.is_some();
    match shelf::news(collection, token, AT_ONCE) {
        Err(error) if has_token && error.kind() == ErrorKind::Invalid => {
            held.round += 1;
            held.complete = false;
            shelf::news(collection, None, AT_ONCE)
        }
        other => other,
    }
}

pub fn pull(book: &Book, cause: Option<&Cause>, budget: &mut Budget) -> Result<bool> {
    loop {
        let mut held = lock(book.mirror)?;
        let delta = fetch(&book.held.id, &mut held)?;
        let is_first = held.round == 0 && !held.complete;
        let origin = Origin {
            collection: &book.held.id,
            cause,
            at: Timestamp::now(),
        };
        let changed = delta.changed.iter().map(|one| one.uid.as_str());
        let uids: Vec<&str> = changed
            .chain(delta.removed.iter().map(String::as_str))
            .collect();
        let before = tally::traits(book.mirror, &uids)?;
        take(book, &held, &delta, (!is_first).then_some(&origin))?;
        name_others(&origin, book.mirror)?;
        claim(&origin)?;
        let bytes = delta.changed.iter().map(|one| one.data.len()).sum();
        budget.spend(delta.changed.len() + delta.removed.len(), bytes);
        let is_done = !delta.more;
        if is_done && !held.complete && held.round > 0 {
            let gone = store::left_over(book.mirror, held.round)?;
            store::remove(book.mirror, &gone, Some(&origin))?;
            tally::recount(book.mirror)?;
        } else {
            tally::shift(book.mirror, &before, &tally::traits(book.mirror, &uids)?)?;
        }
        statement("UPDATE mirror SET token = $2, complete = $3, round = $4 WHERE id = $1")
            .bind(book.mirror)
            .bind(delta.token.as_str().to_owned())
            .bind(held.complete || is_done)
            .bind(held.round)
            .execute()?;
        acloud::db::save()?;
        if is_done {
            return Ok(true);
        }
        if budget.is_spent() {
            return Ok(held.complete);
        }
    }
}

fn name_others(origin: &Origin<'_>, mirror: Id) -> Result<()> {
    statement(
        "UPDATE change c SET step = o.step, action = o.action, person = o.person
         FROM change o JOIN mirror m ON m.id = o.mirror
         WHERE c.mirror = $1 AND c.at = $2 AND c.step = '' AND o.step <> ''
           AND m.collection = $3 AND o.mirror <> $1 AND o.uid = c.uid AND o.kind = c.kind
           AND o.etag = c.etag AND (c.kind <> 'removed' OR o.before_etag = c.before_etag)",
    )
    .bind(mirror)
    .bind(origin.at)
    .bind(origin.collection.to_owned())
    .execute()?;
    Ok(())
}

fn claim(origin: &Origin<'_>) -> Result<()> {
    let Some(cause) = origin.cause else {
        return Ok(());
    };
    let mine = cause.written.iter();
    let mine: Vec<_> = mine
        .filter(|((collection, _), _)| collection == origin.collection)
        .map(|((_, uid), etag)| json!({"uid": uid, "etag": etag}))
        .collect();
    statement(
        "UPDATE change c SET step = $1, action = $2, person = $3
         FROM mirror m, jsonb_array_elements($4) AS w(one)
         WHERE m.id = c.mirror AND m.collection = $5 AND c.uid = w.one ->> 'uid' AND c.step = ''
           AND c.at > now() - interval '10 minutes'
           AND CASE WHEN w.one ->> 'etag' IS NULL THEN c.kind = 'removed'
                    ELSE c.kind <> 'removed' AND c.etag = w.one ->> 'etag' END",
    )
    .bind(cause.step.clone())
    .bind(cause.action.clone())
    .bind(cause.person.clone())
    .bind(Json(json!(mine)))
    .bind(origin.collection.to_owned())
    .execute()?;
    Ok(())
}

fn take(book: &Book, held: &Locked, delta: &News, origin: Option<&Origin<'_>>) -> Result<()> {
    let mirror = book.mirror;
    store::remove(mirror, &delta.removed, origin)?;
    let uids: Vec<&str> = delta.changed.iter().map(|one| one.uid.as_str()).collect();
    let known = store::etags(mirror, &uids)?;
    let place = Place {
        mirror,
        round: held.round,
        is_own: book.is_own(),
        now: Timestamp::now(),
    };
    let (mut fresh, mut changed, mut same, mut hidden) = (vec![], vec![], vec![], vec![]);
    let mut seen = BTreeSet::new();
    for object in delta.changed.iter().rev() {
        if !seen.insert(&object.uid) {
            continue;
        }
        let before = known.get(&object.uid);
        if before.is_some_and(|(_, etag)| *etag == object.etag) {
            same.push(object.uid.clone());
            continue;
        }
        let Some(read) = record::read(&place, object)? else {
            hidden.push(object.uid.clone());
            continue;
        };
        match before {
            Some((id, _)) => changed.push((*id, read)),
            None => fresh.push(read),
        }
    }
    store::remove(mirror, &hidden, None)?;
    if held.round > 0 && !held.complete {
        store::keep(mirror, &same, held.round)?;
    }
    write(changed, fresh, origin)
}

fn write(
    changed: Vec<(Id, Record)>,
    mut fresh: Vec<Record>,
    origin: Option<&Origin<'_>>,
) -> Result<()> {
    fresh.reverse();
    store::change(changed, origin)?;
    store::add(fresh, origin)
}

pub fn purge() -> Result<()> {
    statement("DELETE FROM mirror WHERE seen_at < now() - interval '90 days'").execute()?;
    statement("DELETE FROM change WHERE at < now() - interval '30 days'").execute()?;
    Ok(())
}

pub fn id_list(ids: &[Id]) -> String {
    let ids: Vec<String> = ids.iter().map(Id::to_string).collect();
    format!("{{{}}}", ids.join(","))
}

#[cfg(test)]
mod tests {
    use acloud::db::statement;
    use acloud::prelude::*;
    use acloud::testing::TestApp;

    use super::{Cause, pull};
    use crate::books::Books;
    use crate::change;
    use crate::shelf::Changes;

    const CARD: &str =
        "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:a1\r\nN:Lund;Ida;;;\r\nFN:Ida Lund\r\nEND:VCARD\r\n";

    #[test]
    fn a_change_another_call_read_first_keeps_its_step() -> Result<()> {
        let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
        app.sign_in("1", "Ada Berg");
        let written = app.run(|| {
            let books = Books::load()?;
            let book = &books.all[0];
            pull(book, None, &mut change::call_budget())?;
            let mut changes = Changes::default();
            changes.add(&book.held.id, "a1", CARD.to_owned());
            changes.apply()
        })?;
        let mine = Cause {
            step: "s1".to_owned(),
            action: "created".to_owned(),
            person: "1".to_owned(),
            written,
        };
        let told: Vec<(String, String, String)> = app.run(|| {
            let books = Books::load()?;
            pull(&books.all[0], None, &mut change::call_budget())?;
            pull(&books.all[0], Some(&mine), &mut change::call_budget())?;
            statement("SELECT step, action, person FROM change WHERE uid = 'a1'").rows()
        })?;
        let expected = ("s1".to_owned(), "created".to_owned(), "1".to_owned());
        assert_eq!(told, [expected]);
        Ok(())
    }
}
