use serde_json::{Map, Value, json};

use super::line::cuts;
use super::weave::merged;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clash(pub String);

pub type Merged<T> = Result<T, Clash>;

const SET: &str = "=";
const GONE: &str = "-";
const INSIDE: &str = "in";
const LINE: &str = "at";

pub fn change(old: &Value, new: &Value) -> Option<Value> {
    if old == new {
        return None;
    }
    Some(match (old, new) {
        (Value::Object(old), Value::Object(new)) => json!({ INSIDE: inside(old, new) }),
        (Value::Array(old), Value::Array(new)) => json!({ LINE: line(old, new) }),
        _ => json!({ SET: new }),
    })
}

fn inside(old: &Map<String, Value>, new: &Map<String, Value>) -> Map<String, Value> {
    let gone = old
        .keys()
        .filter(|key| !new.contains_key(*key))
        .map(|key| (key.clone(), json!({ GONE: true })));
    let changed = new.iter().filter_map(|(key, value)| {
        let step = match old.get(key) {
            Some(before) => change(before, value)?,
            None => json!({ SET: value }),
        };
        Some((key.clone(), step))
    });
    gone.chain(changed).collect()
}

fn line(old: &[Value], new: &[Value]) -> Vec<Value> {
    let mut steps = Vec::new();
    for cut in cuts(old, new, Value::eq) {
        if cut.old.len() == cut.new.len() {
            for (at, after) in cut.old.clone().zip(&new[cut.new]) {
                if let Some(step) = change(&old[at], after) {
                    steps.push(json!([at, step]));
                }
            }
        } else {
            steps.push(json!([cut.old.start, cut.old.len(), &new[cut.new]]));
        }
    }
    steps
}

pub fn changed(old: &Value, step: &Value) -> Result<Value, String> {
    if let Some(value) = step.get(SET) {
        return Ok(value.clone());
    }
    if let (Some(steps), Some(old)) = (step.get(INSIDE).and_then(Value::as_object), old.as_object())
    {
        return changed_inside(old, steps);
    }
    if let (Some(steps), Some(old)) = (step.get(LINE).and_then(Value::as_array), old.as_array()) {
        return changed_line(old, steps);
    }
    Err("the change does not fit".into())
}

fn changed_inside(old: &Map<String, Value>, steps: &Map<String, Value>) -> Result<Value, String> {
    let mut out = old.clone();
    for (key, step) in steps {
        if step.get(GONE).is_some() {
            out.remove(key);
        } else {
            let value = changed(old.get(key).unwrap_or(&Value::Null), step)?;
            out.insert(key.clone(), value);
        }
    }
    Ok(Value::Object(out))
}

fn changed_line(old: &[Value], steps: &[Value]) -> Result<Value, String> {
    let mut out = old.to_vec();
    for step in steps.iter().rev() {
        let place = |slot: usize| step[slot].as_u64().and_then(|at| usize::try_from(at).ok());
        let at = place(0).ok_or("a place is missing")?;
        if let Some(put) = step[2].as_array() {
            let end = at + place(1).ok_or("a length is missing")?;
            if end > out.len() {
                return Err("the change lies outside".into());
            }
            out.splice(at..end, put.iter().cloned());
        } else {
            let held = out.get_mut(at).ok_or("the change lies outside")?;
            *held = changed(held, &step[1])?;
        }
    }
    Ok(Value::Array(out))
}

pub type Special = fn(&str, [&Value; 3]) -> Option<Merged<Value>>;

const NOTHING: Special = |_, _| None;

pub fn merge(base: &Value, theirs: &Value, mine: &Value) -> Merged<Value> {
    merge_by(base, theirs, mine, NOTHING)
}

fn merge_by(base: &Value, theirs: &Value, mine: &Value, special: Special) -> Merged<Value> {
    if mine == base || mine == theirs {
        return Ok(theirs.clone());
    }
    if theirs == base {
        return Ok(mine.clone());
    }
    match (base, theirs, mine) {
        (Value::Object(base), Value::Object(theirs), Value::Object(mine)) => {
            merge_objects([base, theirs, mine], false, special).map(Value::Object)
        }
        (Value::Array(base), Value::Array(theirs), Value::Array(mine)) => {
            merge_lists([base, theirs, mine], special).map(Value::Array)
        }
        _ => Ok(mine.clone()),
    }
}

fn merge_objects(
    [base, theirs, mine]: [&Map<String, Value>; 3],
    numbered: bool,
    special: Special,
) -> Merged<Map<String, Value>> {
    let mut out = Map::new();
    let added = mine.keys().filter(|key| !theirs.contains_key(*key));
    for key in theirs.keys().chain(added) {
        let value = match (base.get(key), theirs.get(key), mine.get(key)) {
            (None, Some(theirs), Some(mine)) if numbered && theirs != mine => {
                return Err(Clash(key.clone()));
            }
            (base, Some(theirs), Some(mine)) => {
                let all = [base.unwrap_or(&Value::Null), theirs, mine];
                let apart = base != Some(theirs) && base != Some(mine) && theirs != mine;
                let own = apart.then(|| special(key, all)).flatten();
                Some(own.unwrap_or_else(|| merge_by(all[0], theirs, mine, special))?)
            }
            (None, one, other) => one.or(other).cloned(),
            (Some(base), one, other) => one.or(other).filter(|value| *value != base).cloned(),
        };
        if let Some(value) = value {
            out.insert(key.clone(), value);
        }
    }
    Ok(out)
}

fn name_of(value: &Value) -> Option<String> {
    match value.get("id")? {
        Value::String(name) => Some(name.clone()),
        Value::Number(name) => Some(name.to_string()),
        _ => None,
    }
}

fn by_name(list: &[Value]) -> Option<Map<String, Value>> {
    let named: Map<String, Value> = list
        .iter()
        .map(|value| Some((name_of(value)?, value.clone())))
        .collect::<Option<_>>()?;
    (named.len() == list.len()).then_some(named)
}

fn merge_lists([base, theirs, mine]: [&[Value]; 3], special: Special) -> Merged<Vec<Value>> {
    if let (Some(a), Some(b), Some(c)) = (by_name(base), by_name(theirs), by_name(mine)) {
        let mut found = merge_objects([&a, &b, &c], true, special)?;
        let order = merged(
            [&names(base), &names(theirs), &names(mine)],
            String::eq,
            |_, b, c| [b, c].concat(),
        );
        let mut out: Vec<Value> = order.iter().filter_map(|name| found.remove(name)).collect();
        out.extend(found.into_iter().map(|(_, value)| value));
        return Ok(out);
    }
    let mut clash = None;
    let out = merged([base, theirs, mine], Value::eq, |base, theirs, mine| {
        if base.len() != theirs.len() || base.len() != mine.len() {
            return if base.is_empty() {
                [theirs, mine].concat()
            } else {
                mine.to_vec()
            };
        }
        let one = |((base, theirs), mine)| merge_by(base, theirs, mine, special);
        base.iter()
            .zip(theirs)
            .zip(mine)
            .map(one)
            .collect::<Merged<Vec<_>>>()
            .unwrap_or_else(|found| {
                clash = Some(found);
                Vec::new()
            })
    });
    clash.map_or(Ok(out), Err)
}

fn names(list: &[Value]) -> Vec<String> {
    list.iter().filter_map(name_of).collect()
}

pub fn merge_numbered(base: &Value, theirs: &Value, mine: &Value) -> Merged<Value> {
    match (base.as_object(), theirs.as_object(), mine.as_object()) {
        (Some(base), Some(theirs), Some(mine)) => {
            merge_objects([base, theirs, mine], true, NOTHING).map(Value::Object)
        }
        _ => merge(base, theirs, mine),
    }
}

pub fn merge_as<T>(base: &T, theirs: &T, mine: &T) -> Merged<T>
where
    T: Clone + PartialEq + serde::Serialize + serde::de::DeserializeOwned,
{
    merge_as_by(base, theirs, mine, NOTHING)
}

pub fn merge_as_by<T>(base: &T, theirs: &T, mine: &T, special: Special) -> Merged<T>
where
    T: Clone + PartialEq + serde::Serialize + serde::de::DeserializeOwned,
{
    if mine == base || mine == theirs {
        return Ok(theirs.clone());
    }
    if theirs == base {
        return Ok(mine.clone());
    }
    let read = |value: &T| serde_json::to_value(value).map_err(|error| Clash(error.to_string()));
    let value = merge_by(&read(base)?, &read(theirs)?, &read(mine)?, special)?;
    serde_json::from_value(value).map_err(|error| Clash(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn samples() -> Vec<Value> {
        vec![
            json!({ "a": 1, "b": [1, 2, 3], "c": { "d": "x" } }),
            json!({ "a": 2, "b": [1, 3], "c": { "d": "x", "e": null } }),
            json!({ "b": [0, 1, 2, 3, 4], "c": { "d": "y" }, "f": [] }),
            json!({ "a": 1, "b": [1, { "deep": [1] }, 3], "c": 7 }),
        ]
    }

    #[test]
    fn a_change_leads_from_the_old_value_to_the_new_one() -> Result<(), String> {
        for old in samples() {
            for new in samples() {
                let now = match change(&old, &new) {
                    Some(step) => changed(&old, &step)?,
                    None => old.clone(),
                };
                assert_eq!(now, new);
            }
        }
        Ok(())
    }

    #[test]
    fn a_change_that_does_not_fit_is_refused() {
        assert!(changed(&json!([1]), &json!({ "at": [[4, 1, []]] })).is_err());
        assert!(changed(&json!(1), &json!({ "in": {} })).is_err());
    }

    #[test]
    fn both_sides_keep_what_only_they_changed() -> Merged<()> {
        let base = json!({ "size": 10, "bold": false, "names": [{ "id": 1, "n": "a" }] });
        let theirs = json!({ "size": 12, "bold": false, "names": [{ "id": 1, "n": "b" }, { "id": 2, "n": "c" }] });
        let mine = json!({ "size": 10, "bold": true, "names": [{ "id": 3, "n": "d" }, { "id": 1, "n": "a" }] });
        let merged = merge(&base, &theirs, &mine)?;
        assert_eq!(
            merged,
            json!({ "size": 12, "bold": true, "names": [{ "id": 3, "n": "d" }, { "id": 1, "n": "b" }, { "id": 2, "n": "c" }] })
        );
        Ok(())
    }

    #[test]
    fn one_number_for_two_things_is_told() {
        let one = json!([{ "id": 1, "n": "a" }]);
        let other = json!([{ "id": 1, "n": "b" }]);
        assert_eq!(merge(&json!([]), &one, &other), Err(Clash("1".into())));
    }
}
