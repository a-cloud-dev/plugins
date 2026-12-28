mod copied;
mod drawings;
mod prefix;

use std::collections::BTreeSet;
use std::sync::Arc;

use gridcraft_engine::core::CellRef;
use gridcraft_engine::formula::quote_sheet;
use gridcraft_engine::model::{DefinedName, Shape, Sheet, Workbook};
use serde_json::{Value as Json, json};

use crate::Editor;
pub(crate) use copied::MOVE;
pub(crate) use drawings::{back_in, taken};

pub(crate) const DESCRIBE: &str = "object.altText";
pub(crate) const CHECK: &str = "review.checkAccessibility";
const NAME: &str = "_ac_alt_";
const MERGED: &str = "Merged cells";
const MISSING: &str = "Missing alternative text";
const PROTECTED: &str = "The sheet is protected";
const GONE: &str = "the object is gone";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    Chart,
    Image,
    Shape,
}

impl Kind {
    const fn name(self) -> &'static str {
        match self {
            Self::Chart => "chart",
            Self::Image => "image",
            Self::Shape => "shape",
        }
    }
}

#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub(crate) struct Said {
    pub text: String,
    pub decorative: bool,
}

impl Said {
    fn is_empty(&self) -> bool {
        self.text.is_empty() && !self.decorative
    }

    fn read(formula: &str) -> Option<Self> {
        let told = formula.strip_prefix('"')?.strip_suffix('"')?;
        let decorative = told.starts_with('1');
        let text = told.get(1..)?.replace("\"\"", "\"");
        Some(Self { text, decorative })
    }

    fn written(&self) -> String {
        let text = self.text.replace('"', "\"\"");
        format!("\"{}{text}\"", u8::from(self.decorative))
    }
}

fn is_ours(name: &DefinedName) -> bool {
    name.hidden && name.name.starts_with(NAME)
}

fn id_of(name: &DefinedName) -> Option<u32> {
    let id = name.name.strip_prefix(NAME).filter(|_| name.hidden)?;
    id.parse().ok()
}

fn ids(sheet: &Sheet) -> impl Iterator<Item = (Kind, u32)> {
    let charts = sheet.charts.iter().map(|one| (Kind::Chart, one.id));
    let images = sheet.images.iter().map(|one| (Kind::Image, one.id));
    let shapes = sheet.shapes.iter().map(|one| (Kind::Shape, one.id));
    charts.chain(images).chain(shapes)
}

pub(crate) fn said(book: &Workbook, sheet: &Sheet, kind: Kind, id: u32) -> Said {
    let held = book.names.iter().find(|name| id_of(name) == Some(id));
    let held = held.and_then(|name| Said::read(&name.formula));
    let picture = sheet.images.iter().find(|image| image.id == id);
    match picture.filter(|_| kind == Kind::Image) {
        Some(picture) => Said {
            text: picture.alt.clone(),
            decorative: held.is_some_and(|held| held.decorative),
        },
        None => held.unwrap_or_default(),
    }
}

pub(crate) fn told(book: &Workbook, sheet: &Sheet, kind: Kind, id: u32) -> Json {
    let said = said(book, sheet, kind, id);
    json!({ "text": said.text, "decorative": said.decorative })
}

fn say(book: &mut Workbook, sheet: usize, kind: Kind, id: u32, said: Said) {
    let mut held = said;
    if kind == Kind::Image {
        let sheet = book.sheet_mut(sheet);
        let picture = sheet.and_then(|sheet| sheet.images.iter_mut().find(|one| one.id == id));
        if let Some(picture) = picture {
            picture.alt = std::mem::take(&mut held.text);
        }
    }
    let is_there = book.names.iter().any(|name| id_of(name) == Some(id));
    if !is_there && held.is_empty() {
        return;
    }
    let mut names = book.names_mut();
    names.retain(|name| id_of(name) != Some(id));
    if !held.is_empty() {
        names.push(DefinedName {
            name: format!("{NAME}{id}"),
            scope: None,
            formula: held.written(),
            comment: String::new(),
            hidden: true,
        });
    }
}

pub(crate) fn without(book: &Workbook) -> Option<Workbook> {
    if !book.names.iter().any(is_ours) {
        return None;
    }
    let mut bare = book.clone();
    bare.names_mut().retain(|name| !is_ours(name));
    Some(bare)
}

pub(crate) fn renamed(book: &mut Workbook, new: impl Fn(u32) -> Option<u32>) {
    if !book.names.iter().any(is_ours) {
        return;
    }
    for name in book.names_mut().iter_mut() {
        if let Some(id) = id_of(name).and_then(&new) {
            name.name = format!("{NAME}{id}");
        }
    }
}

impl Editor {
    pub(crate) fn describe(&mut self, params: &Json) -> Result<Json, String> {
        let group = self.begin(DESCRIBE)?;
        let done = self.described(params);
        self.end(group, done.map(|()| Json::Null))
    }

    fn described(&mut self, params: &Json) -> Result<(), String> {
        let document = self.session.doc_mut().map_err(|error| error.to_string())?;
        let at = document.sheet_index();
        let book = Arc::make_mut(&mut document.wb);
        let sheet = book.sheet(at).ok_or(GONE)?;
        if sheet.is_protected() {
            return Err(PROTECTED.into());
        }
        let id = params["id"].as_u64().and_then(|id| u32::try_from(id).ok());
        let mut all = ids(sheet).filter(|(kind, _)| params["kind"] == kind.name());
        let (kind, id) = all.find(|(_, own)| Some(*own) == id).ok_or(GONE)?;
        drop(all);
        let mut now = said(book, sheet, kind, id);
        if let Some(text) = params["text"].as_str() {
            text.trim().clone_into(&mut now.text);
        }
        if let Some(decorative) = params["decorative"].as_bool() {
            now.decorative = decorative;
            if decorative {
                now.text.clear();
            }
        }
        say(book, at, kind, id, now);
        Ok(())
    }

    pub(crate) fn forget_gone(&mut self) {
        let Some(document) = self.session.active_mut() else {
            return;
        };
        if !document.wb.names.iter().any(is_ours) {
            return;
        }
        let all: BTreeSet<u32> = document
            .wb
            .sheets
            .iter()
            .flat_map(|sheet| ids(sheet))
            .map(|(_, id)| id)
            .collect();
        let is_gone =
            |name: &DefinedName| is_ours(name) && id_of(name).is_none_or(|id| !all.contains(&id));
        if document.wb.names.iter().any(is_gone) {
            Arc::make_mut(&mut document.wb)
                .names_mut()
                .retain(|name| !is_gone(name));
        }
    }

    pub(crate) fn checked(&mut self) -> Result<Json, String> {
        let found = self.session.run(CHECK, json!({}))?;
        let found = found.as_array().cloned().unwrap_or_default();
        let others = found.into_iter().filter(|one| one["issue"] != MISSING);
        let book = &self.document()?.wb;
        let missing = book
            .sheets
            .iter()
            .flat_map(|sheet| undescribed(book, sheet));
        let others = others.map(|mut one| {
            let sheet = one["sheet"]
                .as_str()
                .and_then(|name| book.sheet_index(name));
            let sheet = sheet.and_then(|at| book.sheet(at));
            let merge = sheet.and_then(|sheet| sheet.merges.first());
            let is_merge = one["issue"] == MERGED;
            let cell = merge.filter(|_| is_merge).map(|area| area.start);
            one["place"] = sheet
                .map(|sheet| place(sheet, cell.unwrap_or(CellRef::new(0, 0))))
                .into();
            one
        });
        Ok(missing.chain(others).collect())
    }
}

fn place(sheet: &Sheet, cell: CellRef) -> String {
    format!("{}!{}", quote_sheet(&sheet.name), cell.a1())
}

fn undescribed<'a>(book: &'a Workbook, sheet: &'a Sheet) -> impl Iterator<Item = Json> + 'a {
    let is_silent = |shape: &&Shape| shape.text.is_empty();
    let charts = sheet.charts.iter();
    let charts = charts.map(|one| (Kind::Chart, one.id, one.anchor.cell));
    let images = sheet.images.iter();
    let images = images.map(|one| (Kind::Image, one.id, one.anchor.cell));
    let shapes = sheet.shapes.iter().filter(is_silent);
    let shapes = shapes.map(|one| (Kind::Shape, one.id, one.anchor.cell));
    let all = charts.chain(images).chain(shapes);
    let all = all.filter(|(kind, id, _)| said(book, sheet, *kind, *id).is_empty());
    all.map(|(kind, id, cell)| {
        json!({ "sheet": sheet.name, "issue": MISSING, "kind": kind.name(), "id": id, "place": place(sheet, cell) })
    })
}
