use std::collections::{BTreeMap, BTreeSet};

use acloud::prelude::*;
use acloud::serde_json::{Map, Value, from_value, to_value};

use crate::paper::{Head, Item, Line, Retired};

#[data]
#[derive(Clone, Debug, Default)]
#[serde(default)]
pub struct Change {
    pub head: Option<BTreeMap<String, Value>>,
    pub put: Vec<Item>,
    pub gone: Vec<String>,
    pub order: Option<Vec<String>>,
}

pub fn merged(head: &Head, part: &BTreeMap<String, Value>) -> Result<Head> {
    let mut whole: Map<String, Value> = from_value(to_value(head)?)?;
    whole.extend(part.clone());
    from_value(Value::Object(whole)).map_err(|why| Error::invalid(why.to_string()))
}

fn placed(mut order: Vec<String>, before: &[String]) -> Vec<String> {
    let mut place = 0;
    for id in before {
        match order.iter().position(|one| one == id) {
            Some(at) => place = at + 1,
            None => {
                order.insert(place, id.clone());
                place += 1;
            }
        }
    }
    order
}

pub fn apply(items: Vec<Item>, change: &Change) -> Vec<Item> {
    let before: Vec<String> = items.iter().map(|item| item.id.clone()).collect();
    let mut held: BTreeMap<String, Item> = items
        .into_iter()
        .map(|item| (item.id.clone(), item))
        .collect();
    let ordered: BTreeSet<&String> = change.order.iter().flatten().collect();
    for item in &change.put {
        if held.contains_key(&item.id) || ordered.contains(&item.id) {
            held.insert(item.id.clone(), item.clone());
        }
    }
    for id in &change.gone {
        held.remove(id);
    }
    let mut seen = BTreeSet::new();
    let wanted = change.order.clone().unwrap_or_else(|| before.clone());
    let wanted = wanted
        .into_iter()
        .filter(|id| held.contains_key(id) && seen.insert(id.clone()))
        .collect();
    let left: Vec<String> = before
        .into_iter()
        .filter(|id| held.contains_key(id))
        .collect();
    placed(wanted, &left)
        .into_iter()
        .filter_map(|id| held.remove(&id))
        .collect()
}

pub fn retire(retired: &mut Retired, before: &[Item], after: &[Item]) {
    for old in before.iter().filter(|item| item.kind.is_asked()) {
        let Some(new) = after.iter().find(|item| item.id == old.id) else {
            retired.items.retain(|item| item.id != old.id);
            retired.items.push(old.clone());
            continue;
        };
        let lost = old
            .options
            .iter()
            .filter(|option| new.option_text(&option.id).is_none());
        for option in lost {
            let key = format!("{}.{}", old.id, option.id);
            retired.options.insert(key, option.text.clone());
        }
        let is_lost = |row: &&Line| new.rows.iter().all(|one| one.id != row.id);
        for row in old.rows.iter().filter(is_lost) {
            let key = format!("{}.{}", old.id, row.id);
            retired.rows.insert(key, row.text.clone());
        }
    }
    retired
        .items
        .retain(|old| after.iter().all(|item| item.id != old.id));
}
