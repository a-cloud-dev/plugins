mod aloud;
mod cells;
mod changed;
mod compress;
mod cover;
mod crop;
mod dark;
mod drawn;
mod edges;
mod editor;
mod flow;
mod framed;
mod frames;
mod guard;
mod incoming;
mod lent;
mod link;
mod live;
mod local;
mod looks;
mod made;
mod markdown;
mod measures;
mod narrow;
mod numbers;
mod originals;
mod paper;
mod press;
mod proof;
mod quotes;
mod remark;
mod samples;
mod spelling;
mod styles;
mod tables;
mod together;
mod twins;
mod view;

use office_bridge::{answer, parse};
use wasm_bindgen::prelude::{JsError, wasm_bindgen};

pub use editor::Editor;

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

    pub fn view(&mut self) -> String {
        self.editor.view().to_string()
    }

    pub fn status(&self) -> String {
        self.editor.status().to_string()
    }

    pub fn words(&self) -> String {
        self.editor.words().to_string()
    }

    pub fn commands(&self) -> String {
        self.editor.commands().to_string()
    }

    pub fn disabled(&self) -> String {
        self.editor.disabled().to_string()
    }

    pub fn copied(&mut self) -> String {
        self.editor.copied().to_string()
    }

    pub fn paint(&mut self, page: usize, area: &[f32], size: &[u32], dark: bool) -> Vec<u8> {
        let (Ok(area), Ok(size)) = (area.try_into(), size.try_into()) else {
            return Vec::new();
        };
        self.editor
            .paint(page, area, size, dark)
            .unwrap_or_default()
    }

    #[wasm_bindgen(js_name = wholePicture)]
    pub fn whole_picture(&self, width: u32, height: u32) -> Vec<u8> {
        self.editor.whole_picture(width, height).unwrap_or_default()
    }

    pub fn losses(&self, name: &str, before: &[u8]) -> Result<String, JsError> {
        let losses = self.editor.losses(name, before);
        losses
            .map(|losses| losses.to_string())
            .map_err(|error| JsError::new(&error))
    }

    pub fn made(&mut self, id: &str, params: &str, name: &str) -> Result<Vec<u8>, JsError> {
        parse(params)
            .and_then(|params| self.editor.made(id, &params, name))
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
