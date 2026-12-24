use std::sync::Arc;

use gridcraft_engine::core::Value;
use gridcraft_engine::model::{PivotDateGroup, PivotField, PivotSort, PivotTable, Workbook};
use gridcraft_engine::pivot::read_source;
use serde_json::{Value as Json, json};

use crate::editor::Editor;
use crate::language::Language;

const LISTS: &[&[&str]] = &[
    &[
        "Januar",
        "Jänner",
        "Februar",
        "Feber",
        "März",
        "April",
        "Mai",
        "Juni",
        "Juli",
        "August",
        "September",
        "Oktober",
        "November",
        "Dezember",
    ],
    &[
        "Jan", "Feb", "Mrz", "Mär", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Sept", "Okt", "Nov",
        "Dez",
    ],
    &[
        "Montag",
        "Dienstag",
        "Mittwoch",
        "Donnerstag",
        "Freitag",
        "Samstag",
        "Sonnabend",
        "Sonntag",
    ],
    &["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"],
    &[
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ],
    &[
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Sept", "Oct", "Nov", "Dec",
    ],
    &[
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ],
    &["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"],
];
const GROUPS: &[(&str, &str)] = &[
    ("Mar", "Mrz"),
    ("May", "Mai"),
    ("Oct", "Okt"),
    ("Dec", "Dez"),
    ("Qtr1", "Qrtl1"),
    ("Qtr2", "Qrtl2"),
    ("Qtr3", "Qrtl3"),
    ("Qtr4", "Qrtl4"),
];

fn list_of(labels: &[String]) -> Option<&'static [&'static str]> {
    let whole = |list: &&&[&str]| {
        let known = |label: &String| list.iter().any(|name| name.to_lowercase() == *label);
        labels.iter().all(known)
    };
    LISTS
        .iter()
        .find(whole)
        .copied()
        .filter(|_| !labels.is_empty())
}

fn labels(book: &Workbook, pivot: &PivotTable, sheet: usize, column: &str) -> Vec<String> {
    let Ok(source) = read_source(book, &pivot.source, sheet) else {
        return Vec::new();
    };
    let Some(at) = source.col(column) else {
        return Vec::new();
    };
    let values = source.rows.iter().filter_map(|row| row.get(at));
    let mut found: Vec<String> = values
        .filter(|value| !matches!(value, Value::Empty))
        .map(|value| match value {
            Value::Text(text) => text.trim().to_lowercase(),
            _ => String::new(),
        })
        .collect();
    found.sort_unstable();
    found.dedup();
    found
}

fn direction(field: &PivotField) -> Option<&'static str> {
    let order = &field.item_order;
    let same = |list: &&&[&str]| order.len() == list.len() && order.iter().eq(list.iter());
    let back = |list: &&&[&str]| order.len() == list.len() && order.iter().eq(list.iter().rev());
    match field.sort {
        PivotSort::None if LISTS.iter().any(|list| same(&list)) => Some("asc"),
        PivotSort::None if LISTS.iter().any(|list| back(&list)) => Some("desc"),
        _ => None,
    }
}

fn put_in_order(field: &mut PivotField, labels: &[String]) -> bool {
    let Some(list) = list_of(labels) else {
        return false;
    };
    field.item_order = list.iter().map(|name| (*name).to_string()).collect();
    if field.sort == PivotSort::Desc {
        field.item_order.reverse();
    }
    field.sort = PivotSort::None;
    true
}

fn translated(field: &mut PivotField) -> bool {
    let grouped = matches!(
        field.date_group,
        PivotDateGroup::Months | PivotDateGroup::Quarters
    );
    if !grouped || !field.item_captions.is_empty() {
        return false;
    }
    let pairs = GROUPS.iter();
    field.item_captions = pairs
        .filter(|(from, _)| {
            from.starts_with("Qtr") == (field.date_group == PivotDateGroup::Quarters)
        })
        .map(|(from, to)| ((*from).to_string(), (*to).to_string()))
        .collect();
    true
}

impl Editor {
    pub(crate) fn unordered(&mut self, name: &str) {
        let Ok(document) = self.session.doc_mut() else {
            return;
        };
        let book = Arc::make_mut(&mut document.wb);
        for at in 0..book.sheets.len() {
            let pivots = book.sheet_mut(at).map(|sheet| &mut sheet.pivots);
            for pivot in pivots.into_iter().flatten() {
                for field in pivot.rows.iter_mut().chain(&mut pivot.columns) {
                    if field.source_col == name && direction(field).is_some() {
                        field.item_order.clear();
                    }
                }
            }
        }
    }

    pub(crate) fn told_order(&self, report: &mut Json) {
        let Ok(document) = self.document() else {
            return;
        };
        let id = report["id"].as_u64();
        let mut pivots = document.wb.sheets.iter().flat_map(|sheet| &sheet.pivots);
        let named = |pivot: &&PivotTable| {
            Some(u64::from(pivot.id)) == id && report["name"].as_str() == Some(&pivot.name)
        };
        let Some(pivot) = pivots.find(named) else {
            return;
        };
        for (key, fields) in [("rows", &pivot.rows), ("columns", &pivot.columns)] {
            for (at, field) in fields.iter().enumerate() {
                if let (Some(sort), Some(told)) = (direction(field), report[key].get_mut(at)) {
                    told["sort"] = json!(sort);
                }
            }
        }
    }

    pub(crate) fn calendars(&mut self) -> bool {
        let german = self.language == Language::German;
        let Ok(document) = self.session.doc_mut() else {
            return false;
        };
        if document
            .wb
            .sheets
            .iter()
            .all(|sheet| sheet.pivots.is_empty())
        {
            return false;
        }
        let before = document.wb.clone();
        let book = Arc::make_mut(&mut document.wb);
        let mut changed = false;
        for at in 0..before.sheets.len() {
            let Some(sheet) = book.sheet_mut(at) else {
                continue;
            };
            for pivot in &mut sheet.pivots {
                let whole = pivot.clone();
                for field in pivot.rows.iter_mut().chain(&mut pivot.columns) {
                    let text = field.date_group == PivotDateGroup::None;
                    if text && field.sort != PivotSort::None && field.sort_by.is_none() {
                        let labels = labels(&before, &whole, at, &field.source_col);
                        changed |= put_in_order(field, &labels);
                    }
                    changed |= german && translated(field);
                }
            }
        }
        changed
    }
}
