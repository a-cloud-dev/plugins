use std::collections::{BTreeMap, BTreeSet};

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, to_value};
use serde::{Deserialize, Serialize};

use crate::alike::{Likely, find};
use crate::apart::dismissed;
use crate::books::Books;
use crate::change::{self, Plan};
use crate::journal::Step;
use crate::language::refuse;
use crate::shelf::Held;
use crate::text::id_list;
use crate::union::{choose, union};
use crate::vcard::{self, Fields, Labeled, Node};

pub const MOST_MERGED: usize = 20;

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
    pub sure: bool,
    pub reason: String,
    pub shared: String,
    pub members: Vec<Member>,
    pub result: Value,
}

#[acloud::data]
pub struct Groups {
    pub groups: Vec<Group>,
    pub total: usize,
    pub sure: usize,
    pub page: usize,
    pub pages: usize,
    pub dismissed: bool,
}

struct Found {
    ids: Vec<Id>,
    reason: String,
    shared: String,
    sure: bool,
}

fn keys_of(ids: &[Id]) -> Result<Vec<(String, BTreeSet<Id>)>> {
    let rows: Vec<(String, Json<BTreeSet<Id>>)> = statement(
        "SELECT key COLLATE \"C\", jsonb_agg(card) FROM card_key
         WHERE card = ANY(cast(cast($1 AS text) AS bigint[]))
         GROUP BY 1 HAVING count(*) > 1 ORDER BY 1 LIMIT 5000",
    )
    .bind(id_list(ids))
    .rows()?;
    Ok(rows.into_iter().map(|(key, ids)| (key, ids.0)).collect())
}

fn ids_of(groups: &[Likely]) -> Vec<Id> {
    groups.iter().flat_map(|one| one.ids.clone()).collect()
}

fn explain(groups: &[Likely]) -> Result<Vec<Found>> {
    let keys = keys_of(&ids_of(groups))?;
    let found = groups.iter().map(|Likely { ids, sure }| {
        let shared = |held: &BTreeSet<Id>| ids.iter().filter(|id| held.contains(id)).count() > 1;
        let key = keys.iter().find(|(_, held)| shared(held));
        let (reason, shared) = key
            .and_then(|(key, _)| key.split_once(':'))
            .unwrap_or_default();
        Found {
            reason: reason.to_owned(),
            shared: shared.to_owned(),
            ids: ids.clone(),
            sure: *sure,
        }
    });
    Ok(found.collect())
}

fn member(books: &Books, held: &Held, fields: &Fields) -> Result<Member> {
    let first = |list: &[Labeled]| {
        list.first()
            .map(|one| one.value.clone())
            .unwrap_or_default()
    };
    Ok(Member {
        id: held.id,
        name: held.name.clone(),
        email: first(&fields.emails),
        phone: first(&fields.phones),
        company: fields.company.clone(),
        book: books.by_scope(held.scope)?.held.name.clone(),
        photo: held.photo.is_some(),
        fields: to_value(fields)?,
    })
}

fn weight(held: &Held) -> (bool, usize) {
    (held.photo.is_some(), held.data.len())
}

fn richest(held: &[Held]) -> Option<Id> {
    let best = held
        .iter()
        .max_by_key(|one| (weight(one), std::cmp::Reverse(one.id)));
    best.map(|one| one.id)
}

fn group(books: &Books, found: &Found, held: Vec<Held>) -> Result<Option<Group>> {
    let read = |one: Held| {
        let fields = vcard::fields(&one.node().ok()?);
        Some((one, fields))
    };
    let (mut held, mut all): (Vec<Held>, Vec<Fields>) = held.into_iter().filter_map(read).unzip();
    if held.len() < 2 {
        return Ok(None);
    }
    let keep = richest(&held);
    let first = held.iter().position(|one| Some(one.id) == keep);
    if let Some(first) = first {
        held[..=first].rotate_right(1);
        all[..=first].rotate_right(1);
    }
    let members = held.iter().zip(&all);
    let members = members.map(|(one, fields)| member(books, one, fields));
    Ok(Some(Group {
        sure: found.sure,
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
        .map(|one| (one.id, one))
        .collect();
    let mut groups = Vec::new();
    for one in found {
        let members = one.ids.iter().filter_map(|id| held.remove(id)).collect();
        groups.extend(group(books, one, members)?);
    }
    Ok(groups)
}

pub fn pictured(groups: &[Group]) -> Vec<Id> {
    let members = groups.iter().flat_map(|group| &group.members);
    members.filter(|one| one.photo).map(|one| one.id).collect()
}

fn within(books: &Books, step: &str) -> Result<BTreeSet<Id>> {
    let row: Option<(Json<BTreeSet<Id>>,)> = statement(
        "SELECT coalesce(jsonb_agg(DISTINCT c.id), '[]')
         FROM change h JOIN card c ON c.book = h.book AND c.uid = h.uid
         WHERE h.step = $1 AND h.scope = ANY(cast(cast($2 AS text) AS bigint[]))",
    )
    .bind(step.to_owned())
    .bind(id_list(&books.scopes()))
    .one()?;
    Ok(row.map(|(ids,)| ids.0).unwrap_or_default())
}

fn find_with(books: &Books, person: &str, step: &str) -> Result<Vec<Likely>> {
    let mut found = find(books, person)?;
    if !step.is_empty() && !found.is_empty() {
        let new = within(books, step)?;
        found.retain(|one| one.ids.iter().any(|id| new.contains(id)));
    }
    Ok(found)
}

pub fn count_with(books: &Books, person: &str, step: &str) -> Result<usize> {
    Ok(find_with(books, person, step)?.len())
}

pub fn suggestions(books: &Books, person: &str, page: usize, step: &str) -> Result<Groups> {
    let found = find_with(books, person, step)?;
    let pages = found.len().div_ceil(PER_PAGE);
    let page = page.min(pages.saturating_sub(1));
    let end = found.len().min((page + 1) * PER_PAGE);
    let shown = &found[(page * PER_PAGE).min(end)..end];
    Ok(Groups {
        groups: grouped(books, &explain(shown)?)?,
        total: found.len(),
        sure: found.iter().filter(|one| one.sure).count(),
        dismissed: found.is_empty() && !dismissed(person)?.is_empty(),
        page,
        pages,
    })
}

pub fn chosen(books: &Books, ids: &[Id]) -> Result<Group> {
    let found = Found {
        ids: ids.to_vec(),
        reason: "chosen".to_owned(),
        shared: String::new(),
        sure: true,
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
    held.sort_by_key(|one| Some(one.id) != keep);
    let nodes: Vec<Node> = held.iter().map(Held::node).collect::<Result<_>>()?;
    let all: Vec<Fields> = nodes.iter().map(vcard::fields).collect();
    let mut fields = union(&all);
    for (name, id) in &choice.choose {
        if let Some(at) = held.iter().position(|one| one.id == *id) {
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
        .find(|one| Some(&one.id) == wanted)
        .and_then(|one| one.photo)
        .or_else(|| held.iter().find_map(|one| one.photo));
    plan.replace(
        books.by_scope(first.scope)?,
        first,
        change::whole(&node, photo)?,
    )?;
    held[1..]
        .iter()
        .try_for_each(|one| plan.remove(books.by_scope(one.scope)?, one))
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
    plan.apply(&Step::new("merged")?)?;
    Ok(kept)
}

pub fn merge_all(books: &Books, step: &Step, of: &str) -> Result<bool> {
    let mut found = find_with(books, &step.person, of)?;
    found.retain(|one| one.sure);
    let (mut merged, mut seen, mut budget) = (0, 0, change::call_budget());
    for some in found.chunks(AT_ONCE) {
        if budget.is_spent() {
            break;
        }
        let mut held: BTreeMap<Id, Held> = change::held(books, &ids_of(some))?
            .into_iter()
            .map(|one| (one.id, one))
            .collect();
        let mut plan = Plan::new();
        for one in some {
            if plan.is_heavy() || !plan.has_room(MOST_MERGED) {
                budget.spend(0, plan.weight());
                std::mem::replace(&mut plan, Plan::new()).apply(step)?;
                acloud::db::save()?;
            }
            if budget.is_spent() {
                break;
            }
            seen += 1;
            budget.spend(one.ids.len(), 0);
            let members: Vec<Held> = one.ids.iter().filter_map(|id| held.remove(id)).collect();
            if members.len() < 2 || members.iter().any(|one| one.node().is_err()) {
                continue;
            }
            plan_one(books, &mut plan, members, &Choice::default())?;
            merged += 1;
        }
        budget.spend(0, plan.weight());
        plan.apply(step)?;
        acloud::db::save()?;
    }
    Ok(seen == found.len() || merged == 0)
}
