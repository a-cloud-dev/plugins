use std::rc::Rc;

use deckcraft_engine::model::TextBody;
use office_bridge::together::Merged;
use office_bridge::together::line::{newest, same_letter};
use office_bridge::together::tree::{Special, merge_as_by};
use office_bridge::together::weave::{By, Woven, landed, merged, stretch_of, woven};
use serde_json::{Value, json};

use super::tables;

pub const RUNS: &str = "runs";
pub const PARAGRAPHS: &str = "paragraphs";

#[derive(Clone)]
enum Item {
    Letter(char, Rc<Value>),
    Whole(Rc<Value>),
    End(Rc<Value>),
}

fn is_text(run: &Value) -> bool {
    run.get("kind").is_none_or(|kind| kind["kind"] == "text")
}

fn props(run: &Value) -> Value {
    run.get("props").cloned().unwrap_or_else(|| json!({}))
}

fn blank() -> Value {
    json!({ "level": 0, RUNS: [] })
}

fn joined(runs: &[Value]) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for run in runs {
        let text = run["text"].as_str().unwrap_or_default();
        if is_text(run) && text.is_empty() {
            continue;
        }
        match out.last_mut() {
            Some(last) if is_text(run) && is_text(last) && props(last) == props(run) => {
                last["text"] = json!([last["text"].as_str().unwrap_or_default(), text].concat());
            }
            _ => out.push(run.clone()),
        }
    }
    out
}

pub fn folded(value: &mut Value) {
    match value {
        Value::Object(fields) => {
            for (key, held) in fields {
                if key == PARAGRAPHS && held.as_array().is_some_and(Vec::is_empty) {
                    *held = json!([blank()]);
                }
                match held.as_array() {
                    Some(runs) if key == RUNS => {
                        *held = json!(Value::Array(joined(runs)).to_string());
                    }
                    _ => folded(held),
                }
            }
        }
        Value::Array(all) => all.iter_mut().for_each(folded),
        _ => {}
    }
}

pub fn unfolded(value: &mut Value) -> Result<(), String> {
    match value {
        Value::Object(fields) => fields.iter_mut().try_for_each(|(key, held)| {
            if key == RUNS
                && let Some(runs) = held.as_str()
            {
                *held = serde_json::from_str(runs).map_err(|error| error.to_string())?;
                return Ok(());
            }
            unfolded(held)
        }),
        Value::Array(all) => all.iter_mut().try_for_each(unfolded),
        _ => Ok(()),
    }
}

fn flat(paragraphs: &[Value]) -> Vec<Item> {
    let mut out = Vec::new();
    for paragraph in paragraphs {
        for run in paragraph[RUNS].as_array().into_iter().flatten() {
            if !is_text(run) {
                out.push(Item::Whole(Rc::new(run.clone())));
                continue;
            }
            let look = Rc::new(props(run));
            let text = run["text"].as_str().unwrap_or_default();
            out.extend(
                text.chars()
                    .map(|letter| Item::Letter(letter, look.clone())),
            );
        }
        let mut end = paragraph.clone();
        end[RUNS] = json!([]);
        out.push(Item::End(Rc::new(end)));
    }
    out
}

fn same(a: &Item, b: &Item) -> bool {
    match (a, b) {
        (Item::Letter(a, _), Item::Letter(b, _)) => same_letter(*a, *b),
        (Item::Whole(a), Item::Whole(b)) => a["kind"] == b["kind"],
        (Item::End(_), Item::End(_)) => true,
        _ => false,
    }
}

fn twin(a: &Item, b: &Item) -> bool {
    match (a, b) {
        (Item::Whole(a), Item::Whole(b)) => a == b,
        _ => same(a, b),
    }
}

fn apart(item: &Item) -> bool {
    !matches!(item, Item::Letter(letter, _) if letter.is_alphanumeric())
}

#[derive(Default)]
struct Builder {
    done: Vec<Value>,
    runs: Vec<Value>,
}

impl Builder {
    fn put(&mut self, item: &Item) {
        match item {
            Item::Letter(letter, look) => {
                let last = self.runs.last_mut();
                match last.filter(|last| is_text(last) && last["props"] == **look) {
                    Some(last) => {
                        let mut text = last["text"].as_str().unwrap_or_default().to_string();
                        text.push(*letter);
                        last["text"] = json!(text);
                    }
                    None => self
                        .runs
                        .push(json!({ "text": letter.to_string(), "props": **look })),
                }
            }
            Item::Whole(run) => self.runs.push((**run).clone()),
            Item::End(end) => {
                let mut paragraph = (**end).clone();
                paragraph[RUNS] = Value::Array(std::mem::take(&mut self.runs));
                self.done.push(paragraph);
            }
        }
    }

    fn done(mut self) -> Vec<Value> {
        if !self.runs.is_empty() {
            self.put(&Item::End(Rc::new(blank())));
        }
        self.done
    }
}

fn met(a: &Rc<Value>, b: &Rc<Value>, c: &Rc<Value>) -> Merged<Rc<Value>> {
    if Rc::ptr_eq(b, c) || b == c {
        return Ok(b.clone());
    }
    merge_as_by(&**a, &**b, &**c, SPECIAL).map(Rc::new)
}

fn all_three(items: [&Item; 3]) -> Merged<Item> {
    Ok(match items {
        [Item::Letter(x, a), Item::Letter(y, b), Item::Letter(z, c)] => {
            Item::Letter(newest(*x, *y, *z), met(a, b, c)?)
        }
        [Item::Whole(a), Item::Whole(b), Item::Whole(c)] => Item::Whole(met(a, b, c)?),
        [Item::End(a), Item::End(b), Item::End(c)] => Item::End(met(a, b, c)?),
        [_, _, mine] => mine.clone(),
    })
}

fn region(all: [&[Value]; 3]) -> Merged<Vec<Value>> {
    let [base, theirs, mine] = all.map(flat);
    let mut clash = None;
    let mut out = Builder::default();
    woven(
        [&base, &theirs, &mine],
        (same, twin),
        apart,
        |step| match step {
            Woven::Added(item) => out.put(item),
            Woven::Kept(items) => match all_three(items) {
                Ok(item) => out.put(&item),
                Err(found) => clash = Some(found),
            },
        },
    );
    clash.map_or_else(|| Ok(out.done()), Err)
}

fn paragraphs(all: [&[Value]; 3]) -> Merged<Vec<Value>> {
    let mut clash = None;
    let nothing = [blank()];
    let all = all.map(|one| if one.is_empty() { &nothing } else { one });
    let out = merged(all, Value::eq, |base, theirs, mine| {
        region([base, theirs, mine]).unwrap_or_else(|found| {
            clash = Some(found);
            Vec::new()
        })
    });
    clash.map_or(Ok(out), Err)
}

fn uneven([base, theirs, mine]: &[&[Value]; 3]) -> bool {
    theirs.len() != base.len() || mine.len() != base.len()
}

fn special(key: &str, [base, theirs, mine]: [&Value; 3]) -> Option<Merged<Value>> {
    let empty = Vec::new();
    let all = [
        base.as_array().unwrap_or(&empty).as_slice(),
        theirs.as_array()?,
        mine.as_array()?,
    ];
    let done = match key {
        PARAGRAPHS => paragraphs(all),
        "rows" if uneven(&all) => tables::rows(all),
        "cells" if uneven(&all) => tables::cells(all),
        _ => return None,
    };
    Some(done.map(Value::Array))
}

pub const SPECIAL: Special = special;

type Place = (usize, usize);

fn lines(body: &TextBody) -> Option<Vec<Value>> {
    let mut value = serde_json::to_value(body).ok()?;
    folded(&mut value);
    unfolded(&mut value).ok()?;
    value[PARAGRAPHS].as_array().cloned()
}

fn many(all: [&[Value]; 3]) -> usize {
    region(all).map_or(all[2].len(), |lines| lines.len())
}

fn wide(item: &Item) -> Option<usize> {
    match item {
        Item::Letter(..) => Some(1),
        Item::Whole(run) if run["kind"]["kind"] == "break" => Some(1),
        Item::Whole(run) => Some(run["text"].as_str().map_or(0, |text| text.chars().count())),
        Item::End(_) => None,
    }
}

fn reached(items: &[Item], off: usize) -> usize {
    let mut left = off;
    let passed = |item: &&Item| {
        let more = left > 0 && wide(item).is_some();
        left = left.saturating_sub(wide(item).unwrap_or(0));
        more
    };
    items.iter().take_while(passed).count()
}

fn landing(all: [&[Value]; 3], (line, off): Place) -> Option<Place> {
    let (part, before) = stretch_of(all, Value::eq, many, line)?;
    let within = line - part.mine.start;
    if matches!(part.by, By::Nobody | By::Me) {
        return Some((before + within, off));
    }
    let [base, theirs, mine] = [&all[0][part.base], &all[1][part.theirs], &all[2][part.mine]];
    let start = flat(&mine[..within]).len();
    let [base, theirs, mine] = [base, theirs, mine].map(flat);
    let mut upto = Vec::new();
    let at = start + reached(&mine[start..], off);
    let at = landed([&base, &theirs, &mine], (same, twin), apart, at);
    woven([&base, &theirs, &mine], (same, twin), apart, |step| {
        upto.push(match step {
            Woven::Added(item) => wide(item),
            Woven::Kept([_, _, item]) => wide(item),
        });
    });
    let upto = &upto[..at];
    let begin = upto.iter().rposition(Option::is_none);
    let lines = upto.iter().filter(|wide| wide.is_none()).count();
    let line = &upto[begin.map_or(0, |begin| begin + 1)..];
    Some((before + lines, line.iter().flatten().sum()))
}

pub fn follow(sides: [&TextBody; 3], places: [Place; 2]) -> [Place; 2] {
    let [Some(base), Some(theirs), Some(mine)] = sides.map(lines) else {
        return places;
    };
    places.map(|place| landing([&base, &theirs, &mine], place).unwrap_or(place))
}
