mod axis;
mod breaks;
mod calendar;
mod charts;
mod clip;
mod clock;
mod compress;
mod counted;
mod cropped;
mod described;
mod editor;
pub mod equation;
mod filters;
mod hidden;
mod kept;
pub mod language;
mod lists;
mod live;
mod look;
mod margins;
mod naming;
mod objects;
mod paper;
mod pivoted;
mod plain;
mod print;
mod proof;
mod reason;
mod remark;
mod saving;
mod sources;
mod sparks;
mod steps;
mod tables;
mod together;
mod view;
mod widen;
mod window;

use office_bridge::{answer, parse};
use wasm_bindgen::prelude::{JsError, wasm_bindgen};

pub use editor::{ENTER, Editor};
pub use window::Place;

#[wasm_bindgen]
pub struct Engine {
    editor: Editor,
}

#[wasm_bindgen]
impl Engine {
    pub fn open(name: &str, bytes: &[u8], password: Option<String>) -> Result<Engine, JsError> {
        let editor =
            Editor::open(name, bytes, password.as_deref()).map_err(|error| JsError::new(&error))?;
        Ok(Engine { editor })
    }

    pub fn speak(&mut self, tag: &str) {
        self.editor.speak(tag);
    }

    pub fn wanted(&self) -> String {
        serde_json::json!(self.editor.wanted()).to_string()
    }

    pub fn teach(&mut self, name: &str, list: &[u8]) -> Result<(), JsError> {
        self.editor
            .teach(name, list)
            .map_err(|error| JsError::new(&error))
    }

    pub fn run(&mut self, id: &str, params: &str) -> String {
        answer(parse(params).and_then(|params| self.editor.run(id, &params))).to_string()
    }

    pub fn ask(&mut self, id: &str, params: &str) -> String {
        answer(parse(params).and_then(|params| self.editor.ask(id, &params))).to_string()
    }

    pub fn view(&mut self) -> String {
        self.editor.view().to_string()
    }

    pub fn window(&mut self, x: f64, y: f64, width: f64, height: f64) -> String {
        self.editor.look_at(Place {
            x,
            y,
            width,
            height,
        });
        self.editor.window().to_string()
    }

    pub fn status(&self) -> String {
        self.editor.status().to_string()
    }

    pub fn commands(&self) -> String {
        self.editor.commands().to_string()
    }

    pub fn disabled(&self) -> String {
        self.editor.disabled().to_string()
    }

    pub fn copied(&mut self, cut: bool) -> String {
        self.editor.copied(cut).to_string()
    }

    pub fn prepared(&mut self) -> String {
        self.editor.prepared().to_string()
    }

    pub fn choices(&self, column: u32) -> String {
        self.editor.choices(column).to_string()
    }

    pub fn region(&self) -> String {
        self.editor.region().to_string()
    }

    pub fn remarks(&self) -> String {
        self.editor.remarks().to_string()
    }

    pub fn pages(&self, name: &str, all: bool) -> String {
        self.editor.pages(name, all).to_string()
    }

    pub fn part(&self, sheet: usize, rows: &[u32], cols: &[u32]) -> String {
        let four = |lines: &[u32]| <[u32; 4]>::try_from(lines).unwrap_or_default();
        self.editor.part(sheet, four(rows), four(cols)).to_string()
    }

    pub fn drawing(&self, id: u32, width: f32, height: f32) -> String {
        self.editor.drawing(id, [width, height]).to_string()
    }

    pub fn picture(&self, id: u32) -> Vec<u8> {
        self.editor.picture(id)
    }

    pub fn equation(&self, latex: &str) -> String {
        equation::tried(latex).to_string()
    }

    pub fn losses(&self, name: &str, before: &[u8]) -> Result<String, JsError> {
        let losses = self.editor.losses(name, before);
        losses
            .map(|losses| losses.to_string())
            .map_err(|error| JsError::new(&error))
    }

    pub fn agreed(&mut self, name: &str, sent: bool) -> Result<Vec<u8>, JsError> {
        self.editor
            .agreed(name, sent)
            .map_err(|error| JsError::new(&error))
    }

    pub fn renew(&mut self, name: &str, bytes: &[u8], alone: bool) -> Result<(), JsError> {
        self.editor
            .renew(name, bytes, alone)
            .map_err(|error| JsError::new(&error))
    }

    pub fn lock(&mut self, password: Option<String>) -> Result<(), JsError> {
        let done = self.editor.lock(password.as_deref());
        done.map_err(|error| JsError::new(&error))
    }

    pub fn save(&self, name: &str) -> Result<Vec<u8>, JsError> {
        self.editor.save(name).map_err(|error| JsError::new(&error))
    }
}

#[cfg(test)]
mod round;
