use std::rc::Rc;

use deckcraft_engine::model::TextBody;
use office_bridge::together::Merged;
use office_bridge::together::line::{cuts, moved, newest, same_letter};
use office_bridge::together::tree::{Special, merge_as_by};
use office_bridge::together::weave::{Woven, merged, woven};
use serde_json::{Value, json};

const RUNS: &str = "runs";
const PARAGRAPHS: &str = "paragraphs";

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

fn paragraphs(all: [&[Value]; 3]) -> Merged<Vec<Value>> {
    let mut clash = None;
    let nothing = [blank()];
    let all = all.map(|one| if one.is_empty() { &nothing } else { one });
    let out = merged(all, Value::eq, |base, theirs, mine| {
        let [base, theirs, mine] = [base, theirs, mine].map(flat);
        let mut out = Builder::default();
        woven([&base, &theirs, &mine], same, apart, |step| match step {
            Woven::Added(item) => out.put(item),
            Woven::Kept(items) => match all_three(items) {
                Ok(item) => out.put(&item),
                Err(found) => clash = Some(found),
            },
        });
        out.done()
    });
    clash.map_or(Ok(out), Err)
}

fn words(row: &Value) -> Vec<String> {
    let cells = row["cells"].as_array().into_iter().flatten();
    let of = |cell: &Value| {
        let paragraphs = cell["text"][PARAGRAPHS].as_array().into_iter().flatten();
        let runs = paragraphs.flat_map(|one| one[RUNS].as_array().into_iter().flatten());
        runs.filter_map(|run| run["text"].as_str()).collect()
    };
    cells.map(of).collect()
}

fn same_row(a: &(Vec<String>, Value), b: &(Vec<String>, Value)) -> bool {
    let filled = |row: &[String]| row.iter().filter(|text| !text.is_empty()).count();
    let least = filled(&a.0).min(filled(&b.0));
    let alike =
        a.0.iter()
            .filter(|text| !text.is_empty() && b.0.contains(text));
    alike.count() * 2 >= least
}

fn rows(all: [&[Value]; 3]) -> Merged<Vec<Value>> {
    let [base, theirs, mine] = all.map(|rows| {
        let named = rows.iter().map(|row| (words(row), row.clone()));
        named.collect::<Vec<_>>()
    });
    let mut out = Ok(Vec::new());
    woven(
        [&base, &theirs, &mine],
        same_row,
        |_| true,
        |step| {
            let row = match step {
                Woven::Added(row) => Ok(row.1.clone()),
                Woven::Kept([a, b, c]) => merge_as_by(&a.1, &b.1, &c.1, SPECIAL),
            };
            match (&mut out, row) {
                (Ok(done), Ok(row)) => done.push(row),
                (Ok(_), Err(clash)) => out = Err(clash),
                _ => {}
            }
        },
    );
    out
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
        "rows" if all[1].len() != all[0].len() || all[2].len() != all[0].len() => rows(all),
        _ => return None,
    };
    Some(done.map(Value::Array))
}

pub const SPECIAL: Special = special;

fn letters(body: &TextBody) -> Vec<char> {
    let each = body.paragraphs.iter().flat_map(|paragraph| {
        let runs = paragraph.runs.iter().flat_map(|run| run.content().chars());
        runs.chain(['\n'])
    });
    each.collect()
}

type Place = (usize, usize);

pub fn follow(old: &TextBody, new: &TextBody, places: [Place; 2]) -> [Place; 2] {
    let (before, after) = (letters(old), letters(new));
    let steps = cuts(&before, &after, |a, b| same_letter(*a, *b));
    places.map(|(paragraph, at)| {
        let lines = before.split_inclusive(|letter| *letter == '\n');
        let start: usize = lines.take(paragraph).map(<[char]>::len).sum();
        let place = moved(&steps, (start + at).min(before.len()));
        let upto = &after[..place.min(after.len().saturating_sub(1))];
        let line = upto.iter().filter(|letter| **letter == '\n').count();
        let begin = upto.iter().rposition(|letter| *letter == '\n');
        (line, upto.len() - begin.map_or(0, |begin| begin + 1))
    })
}
