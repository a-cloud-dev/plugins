use gridcraft_engine::core::{CellRef, Value};
use gridcraft_engine::model::{Cell, CellStore, Formula, Style, StyleId, StyleTable};
use office_bridge::read;
use serde_json::{Value as Json, json};

use super::fields::text;

pub fn holds_same(a: Option<&Cell>, b: Option<&Cell>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => same_content(a, b) && a.style == b.style,
        (None, None) => true,
        (Some(one), None) | (None, Some(one)) => one.is_blank(),
    }
}

fn same_content(a: &Cell, b: &Cell) -> bool {
    match (&a.formula, &b.formula) {
        (Some(a), Some(b)) => a.text == b.text && a.array == b.array,
        (None, None) => match (&a.py, &b.py) {
            (Some(a), Some(b)) => a.code == b.code && a.object == b.object,
            (None, None) => a.value == b.value,
            _ => false,
        },
        _ => false,
    }
}

pub fn differing(old: &CellStore, new: &CellStore) -> Vec<CellRef> {
    let mut found = old.diff(new);
    found.retain(|at| !holds_same(old.get(*at), new.get(*at)));
    found.sort_unstable_by_key(|at| (at.row, at.col));
    found
}

#[derive(Default)]
pub struct Palette {
    known: Vec<StyleId>,
    pub styles: Vec<Json>,
}

impl Palette {
    pub fn place(&mut self, id: StyleId, table: &StyleTable) -> Result<usize, String> {
        if let Some(at) = self.known.iter().position(|known| *known == id) {
            return Ok(at);
        }
        self.known.push(id);
        self.styles.push(text(table.get(id))?);
        Ok(self.known.len() - 1)
    }
}

pub fn painted(styles: &Json, table: &mut StyleTable) -> Result<Vec<StyleId>, String> {
    let styles = styles.as_array().ok_or("the formats are missing")?;
    let one = |style: &Json| Ok(table.intern(read::<Style>(style)?));
    styles.iter().map(one).collect()
}

pub fn written(
    old: &CellStore,
    new: &CellStore,
    table: &StyleTable,
    palette: &mut Palette,
) -> Result<Vec<Json>, String> {
    let one = |at: CellRef| {
        let Some(cell) = new.get(at) else {
            return Ok(json!([at.row, at.col]));
        };
        let style = palette.place(cell.style, table)?;
        let mut out = vec![json!(at.row), json!(at.col), json!(style)];
        if let Some(formula) = &cell.formula {
            out.extend([Json::Null, json!(formula.text)]);
            if formula.array.is_some() || formula.dynamic {
                out.push(text(&(formula.array, formula.dynamic))?);
            }
        } else if let Some(code) = &cell.py {
            out.push(json!({ "py": text(&**code)? }));
        } else if !cell.value.is_empty() {
            out.push(said(&cell.value)?);
        }
        Ok(Json::Array(out))
    };
    differing(old, new).into_iter().map(one).collect()
}

fn said(value: &Value) -> Result<Json, String> {
    Ok(match value {
        Value::Number(number) => json!({ "number": number.to_string() }),
        Value::Text(words) => json!(&**words),
        Value::Bool(yes) => json!(yes),
        other => json!({ "other": text(other)? }),
    })
}

fn heard(value: &Json) -> Result<Value, String> {
    Ok(match value {
        Json::String(words) => Value::Text(words.as_str().into()),
        Json::Bool(yes) => Value::Bool(*yes),
        Json::Null => Value::Empty,
        other => match other["number"].as_str() {
            Some(number) => Value::Number(number.parse().map_err(|_| "a number is missing")?),
            None => read(&other["other"])?,
        },
    })
}

fn line(value: &Json) -> Result<u32, String> {
    let line = value.as_u64().ok_or("a place is missing")?;
    u32::try_from(line).map_err(|error| error.to_string())
}

pub fn write(store: &mut CellStore, steps: &Json, styles: &[StyleId]) -> Result<(), String> {
    for step in steps.as_array().ok_or("the cells are missing")? {
        let at = CellRef::new(line(&step[0])?, line(&step[1])?);
        let Some(style) = step[2].as_u64() else {
            store.remove(at);
            continue;
        };
        let style = usize::try_from(style).ok().and_then(|at| styles.get(at));
        let mut cell = Cell {
            style: *style.ok_or("a format is missing")?,
            ..Cell::default()
        };
        if let Some(body) = step[4].as_str() {
            let mut formula = Formula::new(body);
            if !step[5].is_null() {
                (formula.array, formula.dynamic) = read(&step[5])?;
            }
            cell.formula = Some(formula.into());
        } else if step[3].get("py").is_some() {
            cell.py = Some(read::<gridcraft_engine::model::PyCode>(&step[3]["py"])?.into());
        } else {
            cell.value = heard(&step[3])?;
        }
        store.set(at, cell);
    }
    Ok(())
}

pub fn merge([base, theirs, mine]: [&CellStore; 3]) -> CellStore {
    let mut out = mine.clone();
    let empty = Cell::default();
    for at in differing(base, theirs) {
        let new = theirs.get(at).unwrap_or(&empty);
        let old = base.get(at).unwrap_or(&empty);
        let own = mine.get(at).unwrap_or(&empty);
        let mut cell = if same_content(old, own) { new } else { own }.clone();
        cell.style = if old.style == own.style {
            new.style
        } else {
            own.style
        };
        out.set(at, cell);
    }
    out
}
