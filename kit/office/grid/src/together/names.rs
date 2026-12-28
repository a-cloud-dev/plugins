use std::collections::BTreeMap;
use std::sync::Arc;

use gridcraft_engine::model::{Sheet, Workbook};
use gridcraft_engine::{DocState, Session, Trust};
use serde_json::json;

use super::book::pairs;
use crate::described;

type Renamed = Vec<(String, String)>;

pub struct Names {
    sheets: Renamed,
    tables: Renamed,
    objects: BTreeMap<u32, u32>,
}

fn ids(sheet: &mut Sheet) -> impl Iterator<Item = &mut u32> {
    let charts = sheet.charts.iter_mut().map(|one| &mut one.id);
    let images = sheet.images.iter_mut().map(|one| &mut one.id);
    let shapes = sheet.shapes.iter_mut().map(|one| &mut one.id);
    let tables = sheet.tables.iter_mut().map(|one| &mut one.id);
    let slicers = sheet.slicers.iter_mut().map(|one| &mut one.id);
    let controls = sheet.controls.iter_mut().map(|one| &mut one.id);
    let pivots = sheet.pivots.iter_mut().map(|one| &mut one.id);
    charts
        .chain(images)
        .chain(shapes)
        .chain(tables)
        .chain(slicers)
        .chain(controls)
        .chain(pivots)
}

fn objects(book: &Workbook) -> Vec<u32> {
    let one = |sheet: &Arc<Sheet>| {
        let mut bare = Sheet::clone(sheet);
        ids(&mut bare).map(|id| *id).collect::<Vec<_>>()
    };
    book.sheets.iter().flat_map(one).collect()
}

fn tables(book: &Workbook) -> Vec<String> {
    let all = book.sheets.iter().flat_map(|sheet| &sheet.tables);
    all.map(|table| table.name.clone()).collect()
}

fn other_names(new: &[String], theirs: &[String], taken: &[String]) -> Renamed {
    let same = |a: &String, b: &String| a.to_lowercase() == b.to_lowercase();
    let mut taken = taken.to_vec();
    let mut out = Vec::new();
    for name in new {
        if !theirs.iter().any(|other| same(other, name)) {
            continue;
        }
        let stem = name.trim_end_matches(|letter: char| letter.is_ascii_digit());
        let free = (2..).map(|number| format!("{stem}{number}"));
        let mut free = free.filter(|free| !taken.iter().any(|one| same(one, free)));
        if let Some(free) = free.next() {
            taken.push(free.clone());
            out.push((name.clone(), free));
        }
    }
    out
}

fn added(base: &Workbook, book: &Workbook) -> Vec<Arc<Sheet>> {
    let known = pairs(base, book);
    let new = book.sheets.iter().zip(known);
    new.filter(|(_, known)| known.is_none())
        .map(|(sheet, _)| sheet.clone())
        .collect()
}

impl Names {
    pub fn of(base: &Workbook, theirs: &Workbook, mine: &Workbook) -> Option<Self> {
        let (them, me) = (added(base, theirs), added(base, mine));
        let me: Vec<String> = me
            .iter()
            .filter(|sheet| !them.iter().any(|other| other.uid.get() == sheet.uid.get()))
            .map(|sheet| sheet.name.clone())
            .collect();
        let them: Vec<String> = them.iter().map(|sheet| sheet.name.clone()).collect();
        let every = |book: &Workbook| {
            book.sheets
                .iter()
                .map(|one| one.name.clone())
                .collect::<Vec<_>>()
        };
        let sheets = other_names(&me, &them, &[every(theirs), every(mine)].concat());
        let [known, new, own] = [base, theirs, mine].map(tables);
        let fresh = |all: &[String]| -> Vec<String> {
            all.iter()
                .filter(|name| !known.contains(name))
                .cloned()
                .collect()
        };
        let tables = other_names(
            &fresh(&own),
            &fresh(&new),
            &[new.clone(), own.clone()].concat(),
        );
        let [known, new, own] = [base, theirs, mine].map(objects);
        let mut free = new.iter().chain(&own).max().copied().unwrap_or(0);
        let objects = own
            .iter()
            .filter(|id| !known.contains(id) && new.contains(id))
            .map(|id| {
                free += 1;
                (*id, free)
            })
            .collect::<BTreeMap<_, _>>();
        let names = Self {
            sheets,
            tables,
            objects,
        };
        let none = names.sheets.is_empty() && names.tables.is_empty() && names.objects.is_empty();
        (!none).then_some(names)
    }

    pub fn moved(&self, book: &Arc<Workbook>) -> Result<Arc<Workbook>, String> {
        let mut out = book.clone();
        if !self.sheets.is_empty() || !self.tables.is_empty() {
            out = self.renamed(book)?;
        }
        if self.objects.is_empty() {
            return Ok(out);
        }
        for sheet in &mut Arc::make_mut(&mut out).sheets {
            for id in ids(Arc::make_mut(sheet)) {
                *id = self.objects.get(id).copied().unwrap_or(*id);
            }
        }
        described::renamed(Arc::make_mut(&mut out), |id| self.objects.get(&id).copied());
        Ok(out)
    }

    fn renamed(&self, book: &Arc<Workbook>) -> Result<Arc<Workbook>, String> {
        let mut session = Session::new();
        let free = Workbook::clone(book);
        session.add_document(DocState::from_saved(
            free,
            None,
            String::new(),
            Trust::Local,
        ));
        for (old, new) in &self.sheets {
            if book.sheet_index(old).is_some() {
                session.run("sheet.rename", json!({ "sheet": old, "name": new }))?;
            }
        }
        let known = tables(book);
        for (old, new) in &self.tables {
            if known.contains(old) {
                session.run("table.rename", json!({ "table": old, "name": new }))?;
            }
        }
        let document = session.doc().map_err(|error| error.to_string())?;
        Ok(document.wb.clone())
    }
}
