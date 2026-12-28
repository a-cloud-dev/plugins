use std::collections::BTreeSet;
use std::time::Duration;

use acloud::prelude::*;

use crate::access::{Access, Role};
use crate::document::extract;
use crate::letting::missing;
use crate::names::{Names, PersonRef};
use crate::tables::{Comment, WikiPage};
use crate::versions;

const FRESH: Duration = Duration::from_secs(86_400);
const MOST_PEOPLE: usize = 20;

fn named_in_text(access: &Access, page: &WikiPage, since: Timestamp) -> Result<BTreeSet<i64>> {
    let Some(number) = page.published else {
        return Ok(BTreeSet::new());
    };
    let version = versions::find(page.id, number)?;
    let with = versions::co_authors(page.id, Some(number))?;
    let is_mine =
        version.author == access.me() || with.iter().any(|(_, person)| person == access.me());
    if !is_mine || version.created_at < since {
        return Ok(BTreeSet::new());
    }
    Ok(extract(&version.doc).mentions)
}

fn named_in_comments(access: &Access, page: Id, since: Timestamp) -> Result<BTreeSet<i64>> {
    let mine = Comment::query()
        .filter(Comment::PAGE.eq(page))
        .filter(Comment::AUTHOR.eq(access.me()))
        .filter(Comment::RESOLVED_AT.is_null())
        .filter(Comment::DELETED_AT.is_null())
        .filter(Comment::CREATED_AT.gt(since))
        .all()?;
    let named = mine.iter().flat_map(|one| extract(&one.body).mentions);
    Ok(named.collect())
}

pub fn named(access: &Access, id: Id) -> Result<Vec<PersonRef>> {
    let page = access.page(id, Role::View)?.page;
    if page.published.is_none() || page.state != "current" {
        return Ok(Vec::new());
    }
    let since = Timestamp::now().minus(FRESH);
    let mut people = named_in_text(access, &page, since)?;
    people.extend(named_in_comments(access, id, since)?);
    let people: Vec<String> = people.iter().map(i64::to_string).collect();
    let names = Names::of(&people)?;
    let known = people.iter().filter(|person| names.knows(person));
    let mut found = Vec::new();
    for person in known.take(MOST_PEOPLE) {
        if !missing(access, &page, person)?.is_nothing() {
            found.push(names.person(person));
        }
    }
    Ok(found)
}
