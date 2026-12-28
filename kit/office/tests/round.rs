use std::collections::BTreeSet;
use std::thread;

use serde_json::Value;

pub type Done<T = ()> = Result<T, String>;

pub trait Tried: Sized {
    fn made(kind: &str) -> Done<Self>;
    fn again(kind: &str) -> Done<Self>;
    fn reopened(&self) -> Done<Self>;
    fn content(&self) -> Done<Value>;
    fn press(&mut self, kind: &str, id: &str, params: &Value) -> Done;
}

const PIXEL: f64 = 0.6;

fn near(one: &Value, other: &Value) -> bool {
    let both = one.as_f64().zip(other.as_f64());
    one == other || both.is_some_and(|(one, other)| (one - other).abs() < PIXEL)
}

fn differ(one: &Value, other: &Value, at: &str, found: &mut BTreeSet<String>) {
    match (one, other) {
        (Value::Object(first), Value::Object(second)) => {
            let added = second.keys().filter(|key| !first.contains_key(*key));
            for key in first.keys().chain(added) {
                differ(&one[key], &other[key], &format!("{at}.{key}"), found);
            }
        }
        (Value::Array(first), Value::Array(second)) if first.len() == second.len() => {
            for (one, other) in first.iter().zip(second) {
                differ(one, other, at, found);
            }
        }
        _ if !near(one, other) => {
            found.insert(at.to_owned());
        }
        _ => {}
    }
}

fn differences(one: &Value, other: &Value) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    differ(one, other, "", &mut found);
    found
}

fn is_known(place: &str, known: &Value) -> bool {
    let known = known.as_array().into_iter().flatten();
    known
        .filter_map(Value::as_str)
        .any(|part| format!("{place}.").contains(&format!(".{part}")))
}

fn faults<File: Tried>(kind: &str, command: &Value, derived: &Value) -> Done<Vec<String>> {
    let (id, params) = (command[0].as_str().unwrap_or_default(), &command[1]);
    let named = |error| format!("{kind} {id} {params}: {error}");
    let mut file = File::made(kind)?;
    let before = file.content()?;
    file.press(kind, id, params).map_err(named)?;
    let after = file.content()?;
    let kept = file.reopened()?.content()?;
    let mut later = File::again(kind)?;
    later.press(kind, id, params).map_err(named)?;
    let later = later.reopened()?.content()?;
    let is_open = |place: &String| !is_known(place, derived) && !is_known(place, &command[2]);
    let lost = differences(&after, &kept).into_iter().filter(is_open);
    let lost: Vec<_> = lost.collect();
    let other = differences(&kept, &later).into_iter();
    let other: Vec<_> = other
        .filter(|place| !is_known(place, &command[3]))
        .collect();
    let mut faults = Vec::new();
    if before == after {
        faults.push(format!("{kind} {id} {params} does nothing"));
    }
    if !lost.is_empty() {
        faults.push(format!("{kind} {id} {params} is not in the file: {lost:?}"));
    }
    if !other.is_empty() {
        faults.push(format!(
            "{kind} {id} {params} differs in a file opened again: {other:?}"
        ));
    }
    Ok(faults)
}

pub fn everything<File: Tried>(commands: &str) -> Done {
    let mut all: Value = serde_json::from_str(commands).map_err(|error| error.to_string())?;
    let derived = all["derived"].take();
    let tried = |(kind, commands): (&String, &Value)| {
        let commands = commands.as_array().into_iter().flatten();
        let faults = |command| faults::<File>(kind, command, &derived[kind]);
        let found =
            commands.flat_map(|command| faults(command).unwrap_or_else(|error| vec![error]));
        found.collect::<Vec<_>>()
    };
    let kinds = all.as_object().ok_or("the list names no kind")?;
    let found: Vec<String> = thread::scope(|scope| {
        let tried = &tried;
        let running: Vec<_> = kinds
            .iter()
            .map(|one| scope.spawn(move || tried(one)))
            .collect();
        let joined = running
            .into_iter()
            .map(|run| run.join().unwrap_or_else(|_| vec!["panicked".into()]));
        joined.flatten().collect()
    });
    if found.is_empty() {
        return Ok(());
    }
    Err(found.join("\n"))
}
