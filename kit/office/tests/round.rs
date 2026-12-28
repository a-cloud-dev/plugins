use std::collections::BTreeSet;
use std::thread;

use serde_json::{Value, json};

pub type Done<T = ()> = Result<T, String>;

pub trait Tried: Sized {
    fn made(kind: &str) -> Done<Self>;
    fn again(kind: &str) -> Done<Self>;
    fn reopened(&self) -> Done<Self>;
    fn content(&self) -> Done<Value>;
    fn seen(&mut self, kind: &str) -> Done<Value>;
    fn press(&mut self, kind: &str, id: &str, params: &Value) -> Done;
}

type Found = BTreeSet<(String, String, String)>;

const PIXEL: f64 = 0.7;
const LEAST: f64 = 0.001;
const PART: f64 = 0.002;
const SEEN: &str = ".seen";
const SHORT: usize = 160;
const ANY: &str = "*";

fn near(one: &Value, other: &Value, at: &str) -> bool {
    let both = one.as_f64().zip(other.as_f64());
    let most = |one: f64| match at.starts_with(SEEN) && one.abs() > 1.0 {
        true => PIXEL,
        false => LEAST + PART * one.abs(),
    };
    one == other || both.is_some_and(|(one, other)| (one - other).abs() < most(one))
}

fn differ(one: &Value, other: &Value, at: &str, found: &mut Found) {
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
        _ if !near(one, other, at) => {
            found.insert((at.to_owned(), one.to_string(), other.to_string()));
        }
        _ => {}
    }
}

fn differences(one: &Value, other: &Value) -> Found {
    let mut found = Found::new();
    differ(one, other, "", &mut found);
    found
}

fn fits(value: &str, known: &Value) -> bool {
    let text = known.to_string();
    text == value || known.as_str() == Some(ANY) && value != "null"
}

fn known<'a>(found: &(String, String, String), list: &'a Value) -> Option<&'a Value> {
    let (place, one, other) = found;
    let mut list = list.as_array().into_iter().flatten();
    list.find(|known| {
        known[0].as_str().is_some_and(|part| place.ends_with(part))
            && fits(one, &known[1])
            && fits(other, &known[2])
    })
}

fn open(found: Found, own: &Value, derived: &Value) -> Vec<String> {
    let used: Vec<_> = found.iter().filter_map(|one| known(one, own)).collect();
    let gone = own.as_array().into_iter().flatten();
    let gone = gone.filter(|known| !used.contains(known));
    let gone: Vec<_> = gone.map(|known| format!("no longer so: {known}")).collect();
    let left = found.iter().filter(|one| {
        let by_all = known(one, derived);
        by_all.or_else(|| known(one, own)).is_none()
    });
    let short = |text: &str| text.chars().take(SHORT).collect::<String>();
    let told = |(place, one, other): &(String, String, String)| {
        format!("{place}: {} became {}", short(one), short(other))
    };
    left.map(told).chain(gone).collect()
}

fn pressed_later() -> Value {
    json!([["slides.comments.date", "*", "*"]])
}

fn both<File: Tried>(file: &mut File, kind: &str) -> Done<Value> {
    Ok(json!({ "file": file.content()?, "seen": file.seen(kind)? }))
}

fn faults<File: Tried>(kind: &str, command: &Value, derived: &Value) -> Done<Vec<String>> {
    let (id, params) = (command[0].as_str().unwrap_or_default(), &command[1]);
    let named = |error| format!("{kind} {id} {params}: {error}");
    let mut file = File::made(kind)?;
    let before = file.content()?;
    file.press(kind, id, params).map_err(named)?;
    let after = both(&mut file, kind)?;
    let kept = both(&mut file.reopened()?, kind)?;
    let mut later = File::again(kind)?;
    later.press(kind, id, params).map_err(named)?;
    let later = both(&mut later.reopened()?, kind)?;
    let lost = open(differences(&after, &kept), &command[2], derived);
    let other = open(differences(&kept, &later), &command[3], &pressed_later());
    let mut faults = Vec::new();
    if before == after["file"] {
        faults.push(format!("{kind} {id} {params} does nothing"));
    }
    if !lost.is_empty() {
        let lost = lost.join("\n    ");
        faults.push(format!(
            "{kind} {id} {params} is not in the file:\n    {lost}"
        ));
    }
    if !other.is_empty() {
        let other = other.join("\n    ");
        faults.push(format!(
            "{kind} {id} {params} differs in a file opened again:\n    {other}"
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
