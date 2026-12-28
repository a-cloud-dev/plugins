use std::mem::take;

use gridcraft_engine::cf::CfCache;
use gridcraft_engine::core::Value;
use gridcraft_engine::io::save_bytes;
use gridcraft_engine::model::{CalcMode, Sheet, ValidationKind, Workbook};
use gridcraft_engine::{DocState, Session, Trust, UiRequest, command_specs};
use office_bridge::Speller;
use office_bridge::together::Room;
use office_bridge::{Theme, fits, reserved};
use serde_json::{Value as Json, json};

use crate::breaks::BREAK;
use crate::charts::opened;
use crate::clock;
use crate::kept::{Source, fitted, written};
use crate::language::{Language, lists};
use crate::live::PLACES;
use crate::objects;
use crate::paper::Paper;
use crate::plain::{Plain, is_plain};
use crate::proof::MEND;
use crate::reason::WHY;
use crate::remark::{HELD, HOLD, Kept, REMARK};
use crate::steps::{ABOVE, HOME, Row, STEP};
use crate::together::Grid;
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
    clock::set(session);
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
    pub(crate) copied: Option<(String, String)>,
    warnings: Vec<String>,
    pub(crate) row: Option<Row>,
    theme: Option<Theme>,
    pub(crate) paper: Option<Paper>,
    source: Option<Source>,
    pub(crate) room: Option<Room<Grid>>,
    pub(crate) trimmed: u64,
    pub(crate) password: Option<String>,
    pub(crate) speller: Speller,
    pub(crate) remark: Option<Kept>,
}

impl Editor {
    pub fn open(name: &str, bytes: &[u8], password: Option<&str>) -> Result<Self, String> {
        fits(bytes)?;
        let plain = Plain::read(name, bytes)?;
        let given = plain.as_ref().map(Plain::for_the_engine).transpose()?;
        let (mut workbook, warnings) = opened(name, given.as_deref().unwrap_or(bytes), password)?;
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
            room: None,
            trimmed: 0,
            password: password.map(String::from),
            speller: Speller::with_english(),
            remark: None,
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
        let done = self.shared(id, params).unwrap_or_else(|| {
            let before = self.written();
            let done = self.run_alone(id, params);
            self.wrote(before);
            done
        });
        self.follow_remark();
        done
    }

    fn run_alone(&mut self, id: &str, params: &Json) -> Result<Json, String> {
        clock::set(&mut self.session);
        self.at_hand();
        if id == PLACES {
            return self.places(params);
        }
        if id == BREAK {
            return self.pull_break(params);
        }
        if id == WHY {
            return Ok(json!({ "value": self.why()?, "requests": [] }));
        }
        if [HOLD, HELD, REMARK].contains(&id) {
            let value = match id {
                HOLD => self.hold(params),
                HELD => self.held(),
                _ => self.remark(params),
            }?;
            return Ok(json!({ "value": value, "requests": [] }));
        }
        if id == ABOVE {
            let value = self.above(params["value"].as_bool().unwrap_or_default())?;
            return Ok(json!({ "value": value, "requests": [] }));
        }
        if let Some(value) = self.proofed(id, params) {
            return Ok(json!({ "value": value?, "requests": [] }));
        }
        if id == MEND {
            return self.mend(params);
        }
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
            HOME => self.home(&params)?,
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
        let answer = self.run_alone(id, params);
        let document = self.session.doc_mut().map_err(|error| error.to_string())?;
        (document.wb, document.revision) = (book, revision);
        (document.undo, document.redo) = (undo, redo);
        answer
    }

    pub(crate) fn apply(&mut self, id: &str, params: Json) -> Result<Json, String> {
        if let Some(value) = self.hidden_step(id, &params) {
            return Ok(json!({ "value": value, "requests": [] }));
        }
        let mut value = self.named(id, params)?;
        self.hide_formulas(id, &mut value);
        self.count_filled(id, &mut value);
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
        self.save_of(&self.document()?.wb, name)
    }

    pub(crate) fn save_of(&self, book: &Workbook, name: &str) -> Result<Vec<u8>, String> {
        let saved = save_bytes(book, name).map_err(|error| error.to_string())?;
        Ok(match &self.theme {
            Some(theme) => theme.back_in(saved),
            None => saved,
        })
    }
}
