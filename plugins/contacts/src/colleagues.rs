use acloud::db::statement;
use acloud::directory::{self, Party, PartyKind};
use acloud::prelude::*;

use crate::books::Books;
use crate::details::Suits;
use crate::list::ListQuery;
use crate::shelf::{self, Right};
use crate::text::{fold, id_list};

const MOST_LISTED: u32 = 50;
const MOST_BESIDE: u32 = 5;
const MOST_ASKED: usize = 20;
const LONGEST: usize = 200;

#[data]
pub struct Colleague {
    pub id: String,
    pub name: String,
    pub account: String,
}

#[data]
pub struct Card {
    pub colleague: Colleague,
    pub time_zone: String,
    pub saved: Vec<Suits>,
    pub books: Vec<Together>,
    pub is_me: bool,
}

#[data]
pub struct Together {
    pub id: String,
    pub name: String,
    pub is_theirs: bool,
}

fn with_accounts(people: Vec<Party>) -> Result<Vec<Colleague>> {
    let ids: Vec<&str> = people.iter().map(|one| one.id.as_str()).collect();
    let accounts = directory::accounts(&ids)?;
    let shown = people.into_iter().zip(accounts).map(|(one, account)| {
        let Party { id, name, .. } = one;
        let account = account.unwrap_or_default();
        Colleague { id, name, account }
    });
    Ok(shown.collect())
}

fn people(text: &str, limit: u32) -> Result<Vec<Colleague>> {
    let text: String = text.trim().chars().take(LONGEST).collect();
    let mut found = directory::find(&text, limit)?;
    found.retain(|party| party.kind == PartyKind::User);
    with_accounts(found)
}

pub fn listed(text: &str) -> Result<Vec<Colleague>> {
    people(text, MOST_LISTED)
}

pub fn beside(query: &ListQuery) -> Result<Vec<Colleague>> {
    let is_narrowed = [&query.label, &query.book, &query.view]
        .iter()
        .any(|part| !part.is_empty());
    if query.q.trim().is_empty() || is_narrowed || query.page > 0 {
        return Ok(Vec::new());
    }
    people(&query.q, MOST_BESIDE)
}

pub fn behind(addresses: &[String]) -> Result<Option<Colleague>> {
    if addresses.is_empty() {
        return Ok(None);
    }
    let asked = addresses.iter().take(MOST_ASKED).map(String::as_str);
    let found = directory::by_address(&asked.collect::<Vec<_>>())?;
    let person = found
        .into_iter()
        .flatten()
        .find(|party| party.kind == PartyKind::User);
    Ok(with_accounts(person.into_iter().collect())?.pop())
}

fn saved(books: &Books, colleague: &Colleague) -> Result<Vec<Suits>> {
    let rows: Vec<(Id, String, String)> = statement(
        "SELECT id, name, email FROM card
         WHERE scope = ANY(cast(cast($1 AS text) AS bigint[]))
           AND strpos(haystack, $2) > 0
         ORDER BY id LIMIT 20",
    )
    .bind(id_list(&books.scopes()))
    .bind(fold(&colleague.name))
    .rows()?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let addresses: Vec<&str> = rows.iter().map(|row| row.2.as_str()).collect();
    let owners = directory::by_address(&addresses)?;
    let theirs = rows.into_iter().zip(owners).filter_map(|(row, owner)| {
        let (id, name, email) = row;
        let is_named = email.is_empty() && fold(&name) == fold(&colleague.name);
        let is_theirs = owner.is_some_and(|owner| owner.id == colleague.id);
        (is_named || is_theirs).then_some(Suits { id, name })
    });
    Ok(theirs.collect())
}

fn together(books: &Books, id: &str) -> Result<Vec<Together>> {
    let mut found = Vec::new();
    for book in &books.all {
        let shelf = &book.held;
        let is_theirs = shelf.owner == id;
        let is_shared = is_theirs
            || shelf.right >= Right::Manage
                && shelf::shares(shelf)?
                    .iter()
                    .any(|share| matches!(&share.party, shelf::Party::User(with) if with == id));
        if is_shared {
            found.push(Together {
                id: shelf.id.clone(),
                name: shelf.name.clone(),
                is_theirs,
            });
        }
    }
    Ok(found)
}

pub fn card(books: &Books, id: &str) -> Result<Option<Card>> {
    let found = directory::lookup(&[Grantee::User(id.to_owned())])?;
    let Some(colleague) = with_accounts(found)?.pop() else {
        return Ok(None);
    };
    let zones = directory::time_zones(&[id])?;
    Ok(Some(Card {
        time_zone: zones.into_iter().flatten().next().unwrap_or_default(),
        saved: saved(books, &colleague)?,
        books: together(books, id)?,
        is_me: me()?.id == id,
        colleague,
    }))
}
