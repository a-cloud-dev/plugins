mod cells;
mod clips;
mod clock;
mod compress;
mod dressed;
mod editor;
mod faithful;
mod frames;
mod gallery;
pub mod language;
mod live;
mod near;
mod outline;
mod paint;
mod points;
mod proof;
mod quotes;
mod remark;
mod scene;
mod show;
mod status;
mod together;
mod tones;
mod touch;
mod twins;
mod typing;
mod view;

use std::sync::Once;

use office_bridge::{answer, parse};
use wasm_bindgen::prelude::{JsError, wasm_bindgen};

pub use editor::Editor;
pub use touch::{KEY, POINT, SIGN, TOGETHER, TOOL, TYPE};

#[wasm_bindgen]
pub struct Engine {
    editor: Editor,
}

fn load_fonts() {
    static LOADED: Once = Once::new();
    LOADED.call_once(|| {
        for font in wordcraft_fonts::bundled() {
            deckcraft_fonts::FontDb::global().add_font(font.to_vec());
        }
    });
}

#[wasm_bindgen]
impl Engine {
    pub fn shapes(&self) -> String {
        gallery::shapes().to_string()
    }

    pub fn fonts(&self) -> String {
        serde_json::json!(deckcraft_fonts::FontDb::global().families()).to_string()
    }

    pub fn sample(&self, kind: &str) -> Vec<u8> {
        gallery::sample(kind)
    }

    pub fn tried(&mut self, id: &str, params: &str, area: &[f64], width: u32) -> Option<Vec<u8>> {
        let params = parse(params).ok()?;
        let area = <[f64; 4]>::try_from(area).unwrap_or_default();
        self.editor.tried(id, &params, area, width)
    }

    pub fn open(name: &str, bytes: &[u8], password: Option<String>) -> Result<Engine, JsError> {
        load_fonts();
        let editor =
            Editor::open(name, bytes, password.as_deref()).map_err(|error| JsError::new(&error))?;
        Ok(Engine { editor })
    }

    pub fn speak(&mut self, tag: &str) {
        self.editor.speak(tag);
    }

    pub fn lacks(&self) -> String {
        serde_json::json!(self.editor.lacks()).to_string()
    }

    pub fn dress(&mut self, font: &[u8]) -> Result<(), JsError> {
        self.editor
            .dress(font)
            .map_err(|error| JsError::new(&error))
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

    pub fn status(&mut self) -> String {
        self.editor.status().to_string()
    }

    pub fn commands(&self) -> String {
        self.editor.commands().to_string()
    }

    pub fn disabled(&self) -> String {
        self.editor.disabled().to_string()
    }

    pub fn prepared(&mut self, slides: bool) -> String {
        self.editor.prepared(slides).to_string()
    }

    pub fn under(&self, x: f64, y: f64, tolerance: f64) -> String {
        self.editor.under(x, y, tolerance).to_string()
    }

    pub fn outline(&self) -> String {
        self.editor.outline().to_string()
    }

    pub fn stage(&self, scale: f64, x: f64, y: f64, width: u32, height: u32) -> Option<Vec<u8>> {
        self.editor.stage(scale, [x, y], [width, height])
    }

    pub fn small(&self, slide: usize, width: u32) -> Option<Vec<u8>> {
        self.editor.small(slide, width)
    }

    pub fn pattern(&self, master: usize, layout: Option<usize>, width: u32) -> Option<Vec<u8>> {
        self.editor.pattern(master, layout, width)
    }

    pub fn present(&mut self, from: Option<usize>, by_hand: Option<bool>) -> String {
        let by_hand = by_hand.unwrap_or_default();
        self.editor.present(from, by_hand).to_string()
    }

    pub fn advance(&mut self, step: &str, value: f64, now: f64) -> String {
        self.editor.advance(step, value, now).to_string()
    }

    pub fn touched(&mut self, x: f64, y: f64, now: f64) -> String {
        self.editor.touched(x, y, now).to_string()
    }

    pub fn links(&self, x: f64, y: f64) -> bool {
        self.editor.links(x, y)
    }

    pub fn clips(&self, slide: usize) -> String {
        self.editor.clips(slide).to_string()
    }

    pub fn clip(&self, id: u32) -> Option<Vec<u8>> {
        self.editor.clip(id)
    }

    pub fn frame(&mut self, now: f64, width: u32, height: u32) -> Option<Vec<u8>> {
        self.editor.frame(now, [width, height])
    }

    pub fn losses(&self, name: &str, before: &[u8]) -> Result<String, JsError> {
        let losses = self.editor.losses(name, before);
        losses
            .map(|losses| losses.to_string())
            .map_err(|error| JsError::new(&error))
    }

    pub fn lock(&mut self, password: Option<String>) -> Result<(), JsError> {
        let done = self.editor.lock(password.as_deref());
        done.map_err(|error| JsError::new(&error))
    }

    pub fn save(&self, name: &str) -> Result<Vec<u8>, JsError> {
        self.editor.save(name).map_err(|error| JsError::new(&error))
    }

    pub fn agreed(&mut self, name: &str, sent: bool) -> Result<Vec<u8>, JsError> {
        let done = self.editor.agreed(name, sent);
        done.map_err(|error| JsError::new(&error))
    }

    pub fn renew(&mut self, name: &str, bytes: &[u8], alone: bool) -> Result<(), JsError> {
        let done = self.editor.renew(name, bytes, alone);
        done.map_err(|error| JsError::new(&error))
    }

    pub fn pdf(&self, options: &str) -> Result<Vec<u8>, JsError> {
        parse(options)
            .and_then(|options| self.editor.pdf(&options))
            .map_err(|error| JsError::new(&error))
    }
}

#[cfg(test)]
mod round;
