use deckcraft_engine::model::table::Table;
use deckcraft_engine::model::{Run, TextBody};
use office_bridge::together::Merged;
use office_bridge::together::line::moved;
use office_bridge::together::tree::merge_as_by;
use office_bridge::together::weave::{Woven, lined, woven, woven_lines};
use serde_json::Value;

use super::texts::{PARAGRAPHS, RUNS, SPECIAL};

type Row = (Vec<String>, Value);

fn said(cell: &Value) -> String {
    let paragraphs = cell["text"][PARAGRAPHS].as_array().into_iter().flatten();
    let runs = paragraphs.flat_map(|one| one[RUNS].as_array().into_iter().flatten());
    runs.filter_map(|run| run["text"].as_str()).collect()
}

fn words(row: &Value) -> Vec<String> {
    let cells = row["cells"].as_array().into_iter().flatten();
    cells.map(said).collect()
}

fn alike(a: &[String], b: &[String]) -> bool {
    let filled = |row: &[String]| row.iter().filter(|text| !text.is_empty()).count();
    let least = filled(a).min(filled(b));
    let shared = a.iter().filter(|text| !text.is_empty() && b.contains(text));
    shared.count() * 2 >= least
}

fn gather(out: &mut Merged<Vec<Value>>, line: Merged<Value>) {
    match (&mut *out, line) {
        (Ok(done), Ok(line)) => done.push(line),
        (Ok(_), Err(clash)) => *out = Err(clash),
        _ => {}
    }
}

pub fn rows(all: [&[Value]; 3]) -> Merged<Vec<Value>> {
    let [base, theirs, mine] = all.map(|rows| {
        let named = rows.iter().map(|row| (words(row), row.clone()));
        named.collect::<Vec<Row>>()
    });
    let mut out = Ok(Vec::new());
    let same = |a: &Row, b: &Row| alike(&a.0, &b.0);
    woven(
        [&base, &theirs, &mine],
        (same, |a: &Row, b: &Row| a.1 == b.1),
        |_| true,
        |step| {
            let line = match step {
                Woven::Added(row) => Ok(row.1.clone()),
                Woven::Kept([a, b, c]) => merge_as_by(&a.1, &b.1, &c.1, SPECIAL),
            };
            gather(&mut out, line);
        },
    );
    out
}

pub fn cells(all: [&[Value]; 3]) -> Merged<Vec<Value>> {
    let mut out = Ok(Vec::new());
    let same = |a: &Value, b: &Value| said(a) == said(b);
    woven_lines(all, same, |step| {
        let line = match step {
            Woven::Added(cell) => Ok(cell.clone()),
            Woven::Kept([a, b, c]) => merge_as_by(a, b, c, SPECIAL),
        };
        gather(&mut out, line);
    });
    out
}

fn shown(table: &Table) -> Vec<Vec<String>> {
    let text = |body: &TextBody| {
        let runs = body.paragraphs.iter().flat_map(|one| &one.runs);
        runs.map(Run::content).collect()
    };
    let rows = table.rows.iter();
    rows.map(|row| row.cells.iter().map(|cell| text(&cell.text)).collect())
        .collect()
}

pub fn cell_place(old: &Table, new: &Table, (row, col): (usize, usize)) -> Option<(usize, usize)> {
    let (before, after) = (shown(old), shown(new));
    let steps = lined(&before, &after, |a, b| alike(a, b));
    let to = moved(&steps, row).min(after.len().checked_sub(1)?);
    let (was, now) = (before.get(row)?, after.get(to)?);
    let steps = lined(was, now, String::eq);
    Some((to, moved(&steps, col).min(now.len().checked_sub(1)?)))
}
