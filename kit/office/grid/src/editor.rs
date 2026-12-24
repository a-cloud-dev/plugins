use std::mem::take;

use gridcraft_engine::cf::CfCache;
use gridcraft_engine::core::Value;
use gridcraft_engine::io::{open_bytes_with_password, save_bytes};
use gridcraft_engine::model::{CalcMode, Sheet, ValidationKind};
use gridcraft_engine::{DocState, Session, Trust, UiRequest, command_specs};
use office_bridge::{Theme, fits, reserved};
use serde_json::{Value as Json, json};

use crate::kept::{Source, fitted, written};
use crate::language::{Language, lists};
use crate::objects;
use crate::paper::Paper;
use crate::plain::{Plain, is_plain};
use crate::steps::{Row, STEP};
use crate::window::Place;

pub const ENTER: &str = "surface.enter";
const CHOOSE: &str = "surface.choose";
const TEXT: &str = "data.fromTextCsv";
const FILL: &str = "all";

#[derive(PartialEq, Clone, Copy)]
pub(crate) struct Sent {
    revision: u64,
    sheet: usize,
    book: usize,
    place: Place,
}

const MOVING: &[&str] = &["TODAY(", "NOW("];

fn waits(sheet: &Sheet) -> bool {
    sheet.cells.iter().any(|(_, cell)| {
        cell.formula.as_ref().is_some_and(|formula| {
            matches!(cell.value, Value::Empty)
                || MOVING.iter().any(|name| formula.text.contains(name))
        })
    })
}

fn calculated(session: &mut Session) -> Result<(), String> {
    let document = session.doc_mut().map_err(|error| error.to_string())?;
    if document.wb.calc.mode == CalcMode::Manual
        || !document.wb.sheets.iter().any(|sheet| waits(sheet))
    {
        return Ok(());
    }
    session.run("formulas.calculateNow", Json::Null)?;
    let document = session.doc_mut().map_err(|error| error.to_string())?;
    document.saved = document.wb.clone();
    Ok(())
}

impl Sent {
    pub fn same_book(self, other: Self) -> bool {
        Self {
            place: other.place,
            ..self
        } == other
    }
}

pub struct Editor {
    pub(crate) session: Session,
    pub(crate) language: Language,
    pub(crate) place: Place,
    pub(crate) sent: Option<Sent>,
    pub(crate) rules: CfCache,
    copied: Option<(String, String)>,
    warnings: Vec<String>,
    pub(crate) row: Option<Row>,
    theme: Option<Theme>,
    pub(crate) paper: Option<Paper>,
    source: Option<Source>,
}

impl Editor {
    pub fn open(name: &str, bytes: &[u8], password: Option<&str>) -> Result<Self, String> {
        fits(bytes)?;
        let plain = Plain::read(name, bytes)?;
        let given = plain.as_ref().map(Plain::for_the_engine).transpose()?;
        let (mut workbook, warnings) =
            open_bytes_with_password(name, given.as_deref().unwrap_or(bytes), password)
                .map_err(|error| error.to_string())?;
        let source = plain.map(|plain| Source::new(name, plain, &mut workbook));
        let mut session = Session::new();
        session.add_document(DocState::from_saved(
            workbook,
            Some(name.to_string()),
            name.to_string(),
            Trust::FromFile,
        ));
        calculated(&mut session)?;
        if source.is_some() {
            fitted(&mut session)?;
        }
        Ok(Self {
            session,
            language: Language::default(),
            place: Place::default(),
            sent: None,
            rules: CfCache::new(),
            copied: None,
            warnings,
            row: None,
            theme: Theme::of(bytes),
            paper: None,
            source,
        })
    }

    pub fn speak(&mut self, tag: &str) {
        self.language = Language::from_tag(tag);
        self.sent = None;
        if let (Language::German, Some(document)) = (self.language, self.session.active_mut()) {
            let book = std::sync::Arc::make_mut(&mut document.wb);
            if book.custom_lists.is_empty() {
                book.custom_lists = lists().collect();
            }
        }
    }

    pub fn look_at(&mut self, place: Place) {
        self.place = place;
    }

    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    pub(crate) fn document(&self) -> Result<&DocState, String> {
        self.session
            .active()
            .ok_or_else(|| "no file is open".into())
    }

    pub(crate) fn now(&self) -> Option<Sent> {
        let document = self.session.active()?;
        Some(Sent {
            revision: document.revision,
            sheet: document.sheet_index(),
            book: std::sync::Arc::as_ptr(&document.wb) as usize,
            place: self.place,
        })
    }

    pub fn run(&mut self, id: &str, params: &Json) -> Result<Json, String> {
        if reserved(id) {
            return Err(format!("{id} is not available here"));
        }
        let mut params = self.language.params(params);
        if id == TEXT {
            Plain::pasted(&mut params)?;
        }
        let mut value = match id {
            ENTER => self.enter(&params)?,
            CHOOSE => self.choose(&params)?,
            STEP => self.step(params["then"].as_str().unwrap_or_default())?,
            "edit.paste" => self.paste(params)?,
            _ => return self.apply(id, params),
        };
        self.language.answer(&mut value);
        Ok(json!({ "value": value, "requests": self.requests() }))
    }

    pub fn ask(&mut self, id: &str, params: &Json) -> Result<Json, String> {
        let document = self.session.doc_mut().map_err(|error| error.to_string())?;
        let (book, revision) = (document.wb.clone(), document.revision);
        let (undo, redo) = (take(&mut document.undo), take(&mut document.redo));
        let answer = self.run(id, params);
        let document = self.session.doc_mut().map_err(|error| error.to_string())?;
        (document.wb, document.revision) = (book, revision);
        (document.undo, document.redo) = (undo, redo);
        answer
    }

    pub(crate) fn apply(&mut self, id: &str, params: Json) -> Result<Json, String> {
        let mut value = self.named(id, params)?;
        if id == "pivot.fields" {
            self.told_order(&mut value);
        }
        self.language.answer(&mut value);
        if id == "formulas.functions" {
            self.language.functions(&mut value);
        }
        Ok(json!({ "value": value, "requests": self.requests() }))
    }

    fn requests(&mut self) -> Vec<Json> {
        let said = |request| match request {
            UiRequest::Dialog(name, params) => json!({ "open": name, "params": params }),
            UiRequest::Message(text) => json!({ "open": "message", "text": text }),
            UiRequest::EditCell(text) => json!({ "open": "edit", "text": text }),
            UiRequest::InsertName(name) => json!({ "open": "insertName", "name": name }),
            UiRequest::OpenUrl(address) => json!({ "open": "address", "address": address }),
        };
        self.session
            .take_ui_requests()
            .into_iter()
            .map(said)
            .collect()
    }

    fn enter(&mut self, params: &Json) -> Result<Json, String> {
        let text = |key: &str| params[key].as_str().unwrap_or_default().to_string();
        let (input, then) = (text("text"), text("then"));
        if params["check"] == true && !input.starts_with('=') {
            let checked = self.session.run(
                "data.validate",
                json!({ "input": self.language.typed(&input) }),
            )?;
            if checked["ok"] == false {
                return Ok(checked);
            }
        }
        let group = self
            .session
            .group_begin("Typing")
            .map_err(|error| error.to_string())?;
        match self.write(&input, &then).and_then(|()| self.widened()) {
            Ok(()) => self.session.group_end(group).map(|_| ()),
            Err(reason) => {
                let _ = self.session.group_rollback(group);
                return Err(reason);
            }
        }
        .map_err(|error| error.to_string())?;
        self.step(&then)?;
        Ok(Json::Null)
    }

    fn write(&mut self, input: &str, then: &str) -> Result<(), String> {
        let money = self.language.currency(input);
        let typed = match &money {
            Some((number, _)) => number.clone(),
            None => self.language.typed(input),
        };
        if then == FILL {
            self.session.run("range.fill", json!({ "input": typed }))?;
        } else {
            let array = then == "array";
            self.session
                .run("cell.set", json!({ "input": typed, "array": array }))?;
        }
        if let Some((_, code)) = money {
            self.session
                .run("home.numberFormat", json!({ "code": code }))?;
        }
        Ok(())
    }

    pub fn copied(&mut self, cut: bool) -> Json {
        let id = if cut { "edit.cut" } else { "edit.copy" };
        let Ok(copied) = self.session.run(id, json!({ "html": true })) else {
            return Json::Null;
        };
        let original = copied["text"].as_str().unwrap_or_default().to_string();
        let shown = fields(&original, |field| self.language.edited(field));
        self.copied = Some((shown.clone(), original));
        json!({ "text": shown, "html": copied["html"] })
    }

    pub fn prepared(&mut self) -> Json {
        let held = self.session.clipboard.clone();
        let copied = self.copied(false);
        self.session.clipboard = held;
        copied
    }

    fn paste(&mut self, mut params: Json) -> Result<Json, String> {
        let text = params["text"]
            .as_str()
            .map(|text| text.replace("\r\n", "\n"));
        if let Some(text) = text {
            let trimmed = text.trim_end_matches('\n');
            let own = self
                .copied
                .as_ref()
                .filter(|(shown, _)| shown.trim_end_matches('\n') == trimmed);
            let text = match own {
                Some((_, original)) => original.clone(),
                None => fields(&text, |field| self.language.typed(field)),
            };
            params["text"] = Json::from(text);
        }
        self.session.run("edit.paste", params)
    }

    pub fn commands(&self) -> Json {
        command_specs()
            .iter()
            .filter(|command| !reserved(command.id))
            .map(|command| {
                let info = command.info(&self.session);
                json!({
                    "id": command.id,
                    "label": command.label,
                    "location": command.menu,
                    "shortcut": info.shortcut_for_platform(false).map(|keys| keys.replace("Ctrl", "Mod")),
                    "changes": command.undoable,
                })
            })
            .collect()
    }

    pub fn disabled(&self) -> Json {
        command_specs()
            .iter()
            .filter(|command| !reserved(command.id))
            .filter(|command| (command.enabled)(&self.session).is_err())
            .map(|command| command.id)
            .collect()
    }

    pub fn drawing(&self, id: u32, size: [f32; 2]) -> Json {
        let Ok(document) = self.document() else {
            return Json::Null;
        };
        let at = document.sheet_index();
        let sheet = document.wb.sheet(at);
        let chart = sheet.and_then(|sheet| sheet.charts.iter().find(|chart| chart.id == id));
        chart.map_or(Json::Null, |chart| {
            objects::chart(&document.wb, at, chart, size, self.language)
        })
    }

    pub fn picture(&self, id: u32) -> Vec<u8> {
        self.document()
            .ok()
            .and_then(|document| document.wb.sheet(document.sheet_index()))
            .and_then(|sheet| objects::picture(sheet, id))
            .unwrap_or_default()
    }

    pub(crate) fn has_list(&self) -> bool {
        let Ok(document) = self.document() else {
            return false;
        };
        let active = document.selection.active;
        document
            .wb
            .sheet(document.sheet_index())
            .is_some_and(|sheet| {
                sheet.validations.iter().any(|rule| {
                    rule.kind == ValidationKind::List
                        && rule.in_cell_dropdown
                        && rule.ranges.iter().any(|range| range.contains(active))
                })
            })
    }

    pub fn save(&self, name: &str) -> Result<Vec<u8>, String> {
        if name.ends_with(".pdf") {
            return self.printed(name.trim_end_matches(".pdf"));
        }
        if is_plain(name) {
            let workbook = &self.document()?.wb;
            return written(name, workbook, self.source.as_ref(), self.language);
        }
        let saved = save_bytes(&self.document()?.wb, name).map_err(|error| error.to_string())?;
        Ok(match &self.theme {
            Some(theme) => theme.back_in(saved),
            None => saved,
        })
    }
}

fn fields(text: &str, change: impl Fn(&str) -> String) -> String {
    text.split('\n')
        .map(|line| line.split('\t').map(&change).collect::<Vec<_>>().join("\t"))
        .collect::<Vec<_>>()
        .join("\n")
}
