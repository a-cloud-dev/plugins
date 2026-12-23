use std::collections::{BTreeMap, BTreeSet};

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, json, to_value};
use serde::{Deserialize, Serialize};

use crate::books::Books;
use crate::change::{self, Held, Plan, Step};
use crate::language::refuse;
use crate::mirror::ids_json;
use crate::union::{choose, union};
use crate::vcard::{self, Fields, Labeled, Node};

const MOST_MERGED: usize = 20;
const MOST_WITH_KEY: usize = 6;
type Shared = (String, Vec<Id>);

const PER_PAGE: usize = 10;
const AT_ONCE: usize = 40;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Choice {
    pub ids: Vec<Id>,
    pub keep: Option<Id>,
    pub choose: BTreeMap<String, Id>,
}

#[acloud::data]
pub struct Member {
    pub id: Id,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub company: String,
    pub book: String,
    pub fields: Value,
    pub photo: bool,
}

#[acloud::data]
pub struct Group {
    pub reason: String,
    pub shared: String,
    pub members: Vec<Member>,
    pub result: Value,
}

#[acloud::data]
pub struct Groups {
    pub groups: Vec<Group>,
    pub total: usize,
    pub page: usize,
    pub pages: usize,
}

struct Found {
    ids: Vec<Id>,
    reason: String,
    shared: String,
}

fn root(parents: &mut BTreeMap<Id, Id>, id: Id) -> Id {
    let mut at = id;
    while let Some(next) = parents.get(&at).copied().filter(|next| *next != at) {
        at = next;
    }
    parents.insert(id, at);
    at
}

fn writable(books: &Books) -> Vec<Id> {
    let own = books.all.iter().filter(|book| book.can_write());
    own.map(|book| book.mirror).collect()
}

fn dismissed(person: &str) -> Result<BTreeSet<String>> {
    let rows: Vec<(String,)> = statement("SELECT pair FROM dismissed WHERE person = $1 LIMIT 5000")
        .bind(person.to_owned())
        .rows()?;
    Ok(rows.into_iter().map(|(pair,)| pair).collect())
}

fn pair(a: Id, b: Id) -> String {
    format!("{}-{}", a.min(b), a.max(b))
}

fn shared_by_more(mirrors: &[Id], keys: &[&str]) -> Result<Vec<Shared>> {
    if keys.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<(String, Json<Vec<Id>>)> = statement(
        "SELECT key, jsonb_agg(card) FROM card_key
         WHERE mirror = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))
           AND key = ANY(ARRAY(SELECT jsonb_array_elements_text($2))) GROUP BY key LIMIT 5000",
    )
    .bind(ids_json(mirrors))
    .bind(Json(json!(keys)))
    .rows()?;
    Ok(rows.into_iter().map(|(key, ids)| (key, ids.0)).collect())
}

fn shared(mirrors: &[Id]) -> Result<Vec<Shared>> {
    let rows: Vec<(String, Id, Id, i64)> = statement(
        "SELECT key COLLATE \"C\", min(card), max(card), count(*) FROM card_key
         WHERE mirror = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))
         GROUP BY 1 HAVING count(*) BETWEEN 2 AND $2 ORDER BY 1 LIMIT 5000",
    )
    .bind(ids_json(mirrors))
    .bind(i64::try_from(MOST_WITH_KEY)?)
    .rows()?;
    let more: Vec<&str> = rows
        .iter()
        .filter(|row| row.3 > 2)
        .map(|row| row.0.as_str())
        .collect();
    let mut found = shared_by_more(mirrors, &more)?;
    let pairs = rows.into_iter().filter(|row| row.3 == 2);
    found.extend(pairs.map(|(key, a, b, _)| (key, vec![a, b])));
    found.sort();
    Ok(found)
}

fn find(books: &Books, person: &str) -> Result<Vec<Found>> {
    let mut rows = shared(&writable(books))?;
    let dismissed = dismissed(person)?;
    let mut parents: BTreeMap<Id, Id> = BTreeMap::new();
    let mut why: BTreeMap<Id, usize> = BTreeMap::new();
    for (index, (_, ids)) in rows.iter_mut().enumerate() {
        ids.sort_unstable();
        let near = if dismissed.is_empty() { 1 } else { ids.len() };
        for (at, a) in ids.iter().enumerate() {
            for b in ids[at + 1..].iter().take(near) {
                if !dismissed.is_empty() && dismissed.contains(&pair(*a, *b)) {
                    continue;
                }
                let (from, to) = (root(&mut parents, *b), root(&mut parents, *a));
                parents.insert(from, to);
                parents.entry(to).or_insert(to);
                why.entry(*a).or_insert(index);
                why.entry(*b).or_insert(index);
            }
        }
    }
    let ids: Vec<Id> = parents.keys().copied().collect();
    let mut groups: BTreeMap<Id, Vec<Id>> = BTreeMap::new();
    for id in ids {
        let root = root(&mut parents, id);
        groups.entry(root).or_default().push(id);
    }
    let shown = groups.into_values().filter(|ids| ids.len() > 1).map(|ids| {
        let key = ids.iter().filter_map(|id| why.get(id)).min();
        let key = key.and_then(|index| rows.get(*index));
        let (reason, shared) = key
            .and_then(|(key, _)| key.split_once(':'))
            .unwrap_or_default();
        Found {
            reason: reason.to_owned(),
            shared: shared.to_owned(),
            ids: ids.into_iter().take(MOST_MERGED).collect(),
        }
    });
    Ok(shown.collect())
}

fn member(books: &Books, held: &Held) -> Result<Member> {
    let fields = vcard::fields(&held.node()?);
    let first = |list: &[Labeled]| {
        list.first()
            .map(|one| one.value.clone())
            .unwrap_or_default()
    };
    Ok(Member {
        id: held.old.id,
        name: held.old.name.clone(),
        email: first(&fields.emails),
        phone: first(&fields.phones),
        company: fields.company.clone(),
        book: books.by_mirror(held.mirror)?.held.name.clone(),
        photo: held.old.photo.is_some(),
        fields: to_value(fields)?,
    })
}

fn weight(held: &Held) -> (bool, usize) {
    (held.old.photo.is_some(), held.old.data.len())
}

fn richest(held: &[Held]) -> Option<Id> {
    let best = held
        .iter()
        .max_by_key(|one| (weight(one), std::cmp::Reverse(one.old.id)));
    best.map(|one| one.old.id)
}

fn group(books: &Books, found: &Found, held: Vec<Held>) -> Result<Option<Group>> {
    let mut held: Vec<Held> = held.into_iter().filter(|one| one.node().is_ok()).collect();
    if held.len() < 2 {
        return Ok(None);
    }
    let keep = richest(&held);
    held.sort_by_key(|one| Some(one.old.id) != keep);
    let all: Vec<Fields> = held
        .iter()
        .map(|one| Ok(vcard::fields(&one.node()?)))
        .collect::<Result<_>>()?;
    let members = held.iter().map(|one| member(books, one));
    Ok(Some(Group {
        reason: found.reason.clone(),
        shared: found.shared.clone(),
        members: members.collect::<Result<_>>()?,
        result: to_value(union(&all))?,
    }))
}

fn grouped(books: &Books, found: &[Found]) -> Result<Vec<Group>> {
    let ids: Vec<Id> = found.iter().flat_map(|one| one.ids.clone()).collect();
    let mut held: BTreeMap<Id, Held> = change::held(books, &ids)?
        .into_iter()
        .map(|one| (one.old.id, one))
        .collect();
    let mut groups = Vec::new();
    for one in found {
        let members = one.ids.iter().filter_map(|id| held.remove(id)).collect();
        groups.extend(group(books, one, members)?);
    }
    Ok(groups)
}

pub fn suggestions(books: &Books, person: &str, page: usize) -> Result<Groups> {
    let found = find(books, person)?;
    let pages = found.len().div_ceil(PER_PAGE);
    let page = page.min(pages.saturating_sub(1));
    let shown = found.iter().skip(page * PER_PAGE).take(PER_PAGE);
    let shown: Vec<Found> = shown
        .map(|one| Found {
            ids: one.ids.clone(),
            reason: one.reason.clone(),
            shared: one.shared.clone(),
        })
        .collect();
    Ok(Groups {
        groups: grouped(books, &shown)?,
        total: found.len(),
        page,
        pages,
    })
}

pub fn chosen(books: &Books, ids: &[Id]) -> Result<Group> {
    let found = Found {
        ids: ids.to_vec(),
        reason: "chosen".to_owned(),
        shared: String::new(),
    };
    if ids.len() > MOST_MERGED {
        return Err(refuse(
            "Merge at most 20 contacts at once",
            "Führe höchstens 20 Kontakte auf einmal zusammen",
        ));
    }
    grouped(books, &[found])?.pop().ok_or_else(|| {
        refuse(
            "Choose at least two contacts",
            "Wähle mindestens zwei Kontakte",
        )
    })
}

fn plan_one(books: &Books, plan: &mut Plan, held: Vec<Held>, choice: &Choice) -> Result<()> {
    let keep = choice.keep.or_else(|| richest(&held));
    let mut held = held;
    held.sort_by_key(|one| Some(one.old.id) != keep);
    let nodes: Vec<Node> = held.iter().map(Held::node).collect::<Result<_>>()?;
    let all: Vec<Fields> = nodes.iter().map(vcard::fields).collect();
    let mut fields = union(&all);
    for (name, id) in &choice.choose {
        if let Some(at) = held.iter().position(|one| one.old.id == *id) {
            choose(&mut fields, &all[at], name);
        }
    }
    let (Some(first), Some(node)) = (held.first(), nodes.first()) else {
        return Err(Error::not_found());
    };
    let mut node = node.clone();
    nodes[1..]
        .iter()
        .for_each(|other| vcard::adopt(&mut node, other));
    vcard::apply(&mut node, fields.into(), Timestamp::now())?;
    let wanted = choice.choose.get("photo");
    let photo = held
        .iter()
        .find(|one| Some(&one.old.id) == wanted)
        .and_then(|one| one.old.photo)
        .or_else(|| held.iter().find_map(|one| one.old.photo));
    plan.replace(
        books.by_mirror(first.mirror)?,
        first,
        change::whole(&node, photo)?,
    )?;
    held[1..]
        .iter()
        .try_for_each(|one| plan.remove(books.by_mirror(one.mirror)?, one))
}

pub fn merge(books: &Books, choice: &Choice) -> Result<Id> {
    let ids = crate::person::same_people(&choice.ids);
    if ids.len() < 2 || ids.len() > MOST_MERGED {
        return Err(refuse("Choose 2 to 20 contacts", "Wähle 2 bis 20 Kontakte"));
    }
    let held = change::held(books, &ids)?;
    if held.len() != ids.len() {
        return Err(Error::not_found());
    }
    let kept = choice
        .keep
        .or_else(|| richest(&held))
        .ok_or_else(Error::not_found)?;
    let mut plan = Plan::new();
    plan_one(books, &mut plan, held, choice)?;
    plan.apply(books, &Step::new("merged")?)?;
    Ok(kept)
}

pub fn merge_all(books: &Books, person: &str) -> Result<usize> {
    let found = find(books, person)?;
    let step = Step::new("merged")?;
    let mut merged = 0;
    for some in found.chunks(AT_ONCE).take(10) {
        let ids: Vec<Id> = some.iter().flat_map(|one| one.ids.clone()).collect();
        let mut held: BTreeMap<Id, Held> = change::held(books, &ids)?
            .into_iter()
            .map(|one| (one.old.id, one))
            .collect();
        let mut plan = Plan::new();
        for one in some {
            let members: Vec<Held> = one.ids.iter().filter_map(|id| held.remove(id)).collect();
            if members.len() < 2 || members.iter().any(|one| one.node().is_err()) {
                continue;
            }
            if !plan.has_room(members.len()) {
                std::mem::replace(&mut plan, Plan::new()).apply(books, &step)?;
            }
            plan_one(books, &mut plan, members, &Choice::default())?;
            merged += 1;
        }
        plan.apply(books, &step)?;
    }
    Ok(merged)
}

pub fn dismiss(books: &Books, person: &str, ids: &[Id]) -> Result<()> {
    if ids.len() > MOST_MERGED {
        return Err(Error::invalid("at most 20 contacts"));
    }
    change::held(books, ids)?;
    let mut pairs = Vec::new();
    for (at, a) in ids.iter().enumerate() {
        pairs.extend(ids[at + 1..].iter().map(|b| pair(*a, *b)));
    }
    statement(
        "INSERT INTO dismissed (person, pair)
         SELECT $1, value FROM jsonb_array_elements_text($2) ON CONFLICT DO NOTHING",
    )
    .bind(person.to_owned())
    .bind(Json(json!(pairs)))
    .execute()?;
    Ok(())
}

pub fn dismiss_again(person: &str) -> Result<()> {
    statement("DELETE FROM dismissed WHERE person = $1")
        .bind(person.to_owned())
        .execute()?;
    Ok(())
}
