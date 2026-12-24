use std::collections::{BTreeMap, HashMap};

use gridcraft_engine::core::CellRef;
use office_bridge::together::Merged;
use office_bridge::together::tree::{change, changed, merge_as};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

pub fn text(value: &impl Serialize) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|error| error.to_string())
}

pub trait Field: Clone + PartialEq + Serialize + DeserializeOwned {}
impl<T: Clone + PartialEq + Serialize + DeserializeOwned> Field for T {}

pub type Keep<T> = fn(T, &[&T]) -> T;

pub fn plain<T>(new: T, _: &[&T]) -> T {
    new
}

pub fn listed<T: Field>(new: Vec<T>, from: &[&Vec<T>]) -> Vec<T> {
    let said = |one: &T| serde_json::to_string(one).ok();
    let known: HashMap<String, &T> = from
        .iter()
        .flat_map(|list| list.iter())
        .filter_map(|one| Some((said(one)?, one)))
        .collect();
    let old = |one: &T| said(one).and_then(|said| known.get(&said).copied());
    new.into_iter()
        .map(|one| old(&one).cloned().unwrap_or(one))
        .collect()
}

pub fn keyed<K: Ord, T: Field>(new: BTreeMap<K, T>, from: &[&BTreeMap<K, T>]) -> BTreeMap<K, T> {
    let said = |one: &T| serde_json::to_string(one).ok();
    let old = |key: &K, one: &T| {
        let mut held = from.iter().filter_map(|map| map.get(key));
        held.find(|old| *old == one || said(old) == said(one))
            .cloned()
    };
    new.into_iter()
        .map(|(key, one)| {
            let one = old(&key, &one).unwrap_or(one);
            (key, one)
        })
        .collect()
}

pub fn step<T: Field>(
    out: &mut Map<String, Value>,
    key: &str,
    old: &T,
    new: &T,
) -> Result<(), String> {
    if old != new {
        let step = change(&text(old)?, &text(new)?);
        out.extend(step.map(|step| (key.to_string(), step)));
    }
    Ok(())
}

pub fn apply<T: Field>(
    steps: &Value,
    key: &str,
    held: &T,
    keep: Keep<T>,
) -> Result<Option<T>, String> {
    let Some(step) = steps.get(key) else {
        return Ok(None);
    };
    let new = changed(&text(held)?, step)?;
    let new: T = serde_json::from_value(new).map_err(|error| error.to_string())?;
    Ok(Some(keep(new, &[held])))
}

pub fn merge<T: Field>([base, theirs, mine]: [&T; 3], keep: Keep<T>) -> Merged<T> {
    if mine == base || mine == theirs {
        return Ok(theirs.clone());
    }
    if theirs == base {
        return Ok(mine.clone());
    }
    Ok(keep(merge_as(base, theirs, mine)?, &[mine, theirs]))
}

pub fn named<T: Clone>(cells: &BTreeMap<CellRef, T>) -> BTreeMap<String, T> {
    let one = |(at, value): (&CellRef, &T)| (at.a1(), value.clone());
    cells.iter().map(one).collect()
}

pub fn placed<T>(cells: BTreeMap<String, T>) -> BTreeMap<CellRef, T> {
    cells
        .into_iter()
        .filter_map(|(name, value)| Some((CellRef::parse(&name)?, value)))
        .collect()
}
