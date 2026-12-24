use std::sync::Arc;

use gridcraft_engine::GroupToken;
use gridcraft_engine::model::PivotValue;
use serde_json::{Value as Json, json};

use crate::editor::Editor;
use crate::language::Language;
use crate::tables::MAKES_TABLES;

const SHEET: &str = "Sheet";
const OWN_SHEET: &str = "Tabelle";
const PIVOT: &str = "insert.pivotTable";
const CHART: &str = "Chart Title";
const OWN_CHART: &str = "Diagrammtitel";
const MAKES_SHEETS: &[&str] = &[
    "home.insertSheet",
    PIVOT,
    "table.summarizePivot",
    "data.fromTableRange",
    "data.fromTextCsv",
    "data.getData",
    "pivot.showDetails",
    "data.forecastSheet",
    "data.scenarioSummary",
];
const SUMS: &[(&str, &str)] = &[
    ("Sum of ", "Summe von "),
    ("Count of ", "Anzahl von "),
    ("Average of ", "Mittelwert von "),
    ("Max of ", "Maximum von "),
    ("Min of ", "Minimum von "),
    ("Product of ", "Produkt von "),
];

fn numbered(name: &str) -> bool {
    name.strip_prefix(SHEET)
        .is_some_and(|rest| !rest.is_empty() && rest.chars().all(|letter| letter.is_ascii_digit()))
}

fn renamed(value: &mut PivotValue) {
    let found = SUMS.iter().find_map(|(from, to)| {
        value
            .name
            .strip_prefix(from)
            .map(|rest| format!("{to}{rest}"))
    });
    if let Some(name) = found {
        value.name = name;
    }
}

impl Editor {
    pub(crate) fn named(&mut self, id: &str, params: Json) -> Result<Json, String> {
        let pivots = id.starts_with("pivot.") || id == PIVOT || id == "table.summarizePivot";
        let orders = pivots || id.starts_with("data.refresh");
        if self.language == Language::English && !orders {
            return self.session.run(id, params);
        }
        if id.starts_with("insert.") && id.ends_with("hart") || id == "insert.recommendedCharts" {
            return self.charted(id, params);
        }
        if MAKES_TABLES.contains(&id) {
            return self.tabled(id, params);
        }
        if !(orders || MAKES_SHEETS.contains(&id)) {
            return self.session.run(id, params);
        }
        let source = (id == "pivot.sort" && params["order"] == "none")
            .then(|| params["field"].as_str().unwrap_or_default().to_string());
        let before = self.names();
        let group = self.begin(id)?;
        let done = self.session.run(id, params).and_then(|value| {
            let german = self.language == Language::German;
            if german {
                self.rename(&before)?;
            }
            if let Some(name) = &source {
                self.unordered(name);
            }
            let ordered = source.is_some() || orders && self.calendars();
            if pivots && german && self.caption() || ordered {
                self.session.run("data.refreshAll", json!({}))?;
            }
            Ok(value)
        });
        self.end(group, done)
    }

    fn charted(&mut self, id: &str, params: Json) -> Result<Json, String> {
        let group = self.begin(id)?;
        let done = self.session.run(id, params).and_then(|value| {
            let plain = self
                .sheet()
                .and_then(|sheet| sheet.charts.last())
                .filter(|chart| chart.title.as_deref() == Some(CHART))
                .map(|chart| json!({ "chart": chart.id, "title": OWN_CHART }));
            if let Some(named) = plain {
                self.session.run("chart.set", named)?;
            }
            Ok(value)
        });
        self.end(group, done)
    }

    pub(crate) fn begin(&mut self, id: &str) -> Result<GroupToken, String> {
        self.session
            .group_begin(id)
            .map_err(|error| error.to_string())
    }

    pub(crate) fn end(
        &mut self,
        group: GroupToken,
        done: Result<Json, String>,
    ) -> Result<Json, String> {
        let closed = match done {
            Ok(_) => self.session.group_end(group).map(|_| ()),
            Err(_) => self.session.group_rollback(group),
        };
        let value = done?;
        closed.map(|()| value).map_err(|error| error.to_string())
    }

    fn names(&self) -> Vec<String> {
        self.document().map_or_else(
            |_| Vec::new(),
            |document| {
                let sheets = document.wb.sheets.iter();
                sheets.map(|sheet| sheet.name.clone()).collect()
            },
        )
    }

    fn rename(&mut self, before: &[String]) -> Result<(), String> {
        let now = self.names();
        for (at, name) in now.iter().enumerate() {
            if before.contains(name) || !numbered(name) {
                continue;
            }
            let free = (1..)
                .map(|number| format!("{OWN_SHEET}{number}"))
                .find(|wanted| !now.contains(wanted));
            if let Some(free) = free {
                self.session
                    .run("sheet.rename", json!({ "sheet": at, "name": free }))?;
            }
        }
        Ok(())
    }

    fn caption(&mut self) -> bool {
        let Ok(document) = self.session.doc_mut() else {
            return false;
        };
        let open = |pivot: &gridcraft_engine::model::PivotTable| {
            pivot.grand_total_caption.is_none()
                || pivot
                    .values
                    .iter()
                    .any(|value| SUMS.iter().any(|(from, _)| value.name.starts_with(from)))
        };
        if !document
            .wb
            .sheets
            .iter()
            .any(|sheet| sheet.pivots.iter().any(open))
        {
            return false;
        }
        let wb = Arc::make_mut(&mut document.wb);
        for at in 0..wb.sheets.len() {
            let Some(sheet) = wb.sheet_mut(at) else {
                continue;
            };
            for pivot in &mut sheet.pivots {
                let told = |held: &mut Option<String>, text: &str| {
                    held.get_or_insert_with(|| text.to_string());
                };
                told(&mut pivot.row_header_caption, "Zeilenbeschriftungen");
                told(&mut pivot.col_header_caption, "Spaltenbeschriftungen");
                told(&mut pivot.grand_total_caption, "Gesamtergebnis");
                pivot.values.iter_mut().for_each(renamed);
            }
        }
        true
    }
}
