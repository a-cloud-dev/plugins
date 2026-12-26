use gridcraft_engine::core::{CellRef, Value};
use gridcraft_engine::model::{Sheet, Table, Workbook};
use serde_json::{Value as Json, json};

use crate::editor::Editor;

pub(crate) const MAKES_TABLES: &[&str] = &["insert.table", "home.formatAsTable"];

const TABLE: &str = "Tabelle";
const HEADING: &str = "Column";
const OWN_HEADING: &str = "Spalte";

fn free(wb: &Workbook) -> Option<String> {
    let taken = |name: &str| {
        wb.table(name).is_some()
            || wb
                .names
                .iter()
                .any(|held| held.name.eq_ignore_ascii_case(name))
    };
    (1..)
        .map(|number| format!("{TABLE}{number}"))
        .find(|name| !taken(name))
}

fn headings(sheet: &Sheet, table: &Table) -> Vec<(CellRef, usize)> {
    let made = |(at, column): (usize, &gridcraft_engine::model::TableColumn)| {
        let number = at + 1;
        (column.name == format!("{HEADING}{number}")).then_some(number)
    };
    let first = table.range.start;
    let row = (first.col..).map(|col| CellRef::new(first.row, col));
    row.zip(table.columns.iter().enumerate().map(made))
        .filter_map(|(at, number)| Some((at, number?)))
        .filter(|(at, _)| matches!(sheet.value(*at), Value::Text(_)))
        .collect()
}

impl Editor {
    pub(crate) fn tabled(&mut self, id: &str, mut params: Json) -> Result<Json, String> {
        let wb = &self.document()?.wb;
        let written = wb.active().is_some_and(|sheet| {
            let typed =
                |value: &Value| matches!(value, Value::Text(text) if text.starts_with(HEADING));
            sheet.cells.iter().any(|(_, cell)| typed(&cell.value))
        });
        let name = params["name"].as_str().map(str::to_string);
        let Some(name) = name.or_else(|| free(wb)) else {
            return self.session.run(id, params);
        };
        if params.is_null() {
            params = json!({});
        }
        params["name"] = json!(name);
        let group = self.begin(id)?;
        let done = self.session.run(id, params).and_then(|value| {
            let sheet = self.sheet().ok_or("no such sheet")?;
            let table = sheet.tables.iter().find(|table| table.name == name);
            let made = table.map(|table| headings(sheet, table));
            for (at, number) in made.filter(|_| !written).unwrap_or_default() {
                let input = format!("{OWN_HEADING}{number}");
                self.session
                    .run("cell.set", json!({ "cell": at.a1(), "input": input }))?;
            }
            Ok(value)
        });
        self.end(group, done)
    }
}
