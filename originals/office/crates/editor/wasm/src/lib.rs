use acloud_editor::{Editor, EditorError, Kind, Raster, open};
use serde_json::Value;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Tile {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

#[wasm_bindgen]
impl Tile {
    #[wasm_bindgen(getter)]
    pub fn width(&self) -> u32 {
        self.width
    }

    #[wasm_bindgen(getter)]
    pub fn height(&self) -> u32 {
        self.height
    }

    #[wasm_bindgen(getter)]
    pub fn rgba(&self) -> Vec<u8> {
        self.rgba.clone()
    }
}

impl From<Raster> for Tile {
    fn from(r: Raster) -> Self {
        Tile {
            width: r.width,
            height: r.height,
            rgba: r.rgba,
        }
    }
}

#[wasm_bindgen]
pub struct Session {
    editor: Box<dyn Editor>,
}

fn fail(e: EditorError) -> JsError {
    JsError::new(&e.to_string())
}

fn json(value: &impl serde::Serialize) -> Result<String, JsError> {
    serde_json::to_string(value).map_err(|e| JsError::new(&e.to_string()))
}

fn parse(text: &str) -> Result<Value, JsError> {
    serde_json::from_str(text).map_err(|e| JsError::new(&e.to_string()))
}

#[wasm_bindgen]
impl Session {
    #[wasm_bindgen(js_name = open)]
    pub fn open(kind: &str, name: &str, bytes: &[u8]) -> Result<Session, JsError> {
        let kind = Kind::parse(kind).ok_or_else(|| JsError::new("unknown kind"))?;
        Ok(Session {
            editor: open(kind, name, bytes).map_err(fail)?,
        })
    }

    pub fn run(&mut self, id: &str, params: &str) -> Result<String, JsError> {
        let outcome = self.editor.run(id, parse(params)?).map_err(fail)?;
        json(&outcome)
    }

    #[wasm_bindgen(js_name = runRemote)]
    pub fn run_remote(&mut self, id: &str, params: &str) -> Result<String, JsError> {
        let outcome = self.editor.run_remote(id, parse(params)?).map_err(fail)?;
        json(&outcome)
    }

    #[wasm_bindgen(js_name = setHistoryMode)]
    pub fn set_history_mode(&mut self, mode: &str) {
        self.editor.set_per_run_history(mode == "perRun");
    }

    #[wasm_bindgen(js_name = setAuthor)]
    pub fn set_author(&mut self, author: &str) {
        self.editor.set_author(author);
    }

    #[wasm_bindgen(js_name = setAuthorName)]
    pub fn set_author_name(&mut self, name: &str) {
        self.editor.set_author_name(name);
    }

    #[wasm_bindgen(js_name = setAutocorrect)]
    pub fn set_autocorrect(&mut self, on: bool) {
        self.editor.set_autocorrect(on);
    }

    #[wasm_bindgen(js_name = anchoredParams)]
    pub fn anchored_params(&self, params: &str) -> Result<String, JsError> {
        json(&self.editor.anchored_params(parse(params)?))
    }

    #[wasm_bindgen(js_name = applyCommitted)]
    pub fn apply_committed(&mut self, op: &str) -> Result<String, JsError> {
        let op: acloud_editor::CommittedOp =
            serde_json::from_str(op).map_err(|e| JsError::new(&e.to_string()))?;
        json(&self.editor.apply_committed(&op).map_err(fail)?)
    }

    #[wasm_bindgen(js_name = applyPending)]
    pub fn apply_pending(&mut self, op: &str) -> Result<String, JsError> {
        let op: acloud_editor::PendingOp =
            serde_json::from_str(op).map_err(|e| JsError::new(&e.to_string()))?;
        json(&self.editor.apply_pending(&op).map_err(fail)?)
    }

    #[wasm_bindgen(js_name = rewindPending)]
    pub fn rewind_pending(&mut self) -> Result<String, JsError> {
        json(&self.editor.rewind_pending().map_err(fail)?)
    }

    pub fn commands(&self) -> Result<String, JsError> {
        json(&self.editor.commands())
    }

    pub fn view(&mut self, query: &str) -> Result<String, JsError> {
        json(&self.editor.view(&parse(query)?).map_err(fail)?)
    }

    pub fn tile(&mut self, query: &str) -> Result<Tile, JsError> {
        Ok(self.editor.tile(&parse(query)?).map_err(fail)?.into())
    }

    pub fn state(&self) -> Result<String, JsError> {
        json(&self.editor.state())
    }

    pub fn save(&mut self, format: &str) -> Result<Vec<u8>, JsError> {
        self.editor.save(format).map_err(fail)
    }

    pub fn undo(&mut self) -> Result<String, JsError> {
        json(&self.editor.undo().map_err(fail)?)
    }

    pub fn redo(&mut self) -> Result<String, JsError> {
        json(&self.editor.redo().map_err(fail)?)
    }
}

#[cfg(any(feature = "document", feature = "presentation"))]
#[wasm_bindgen(js_name = addFont)]
pub fn add_font(bytes: Vec<u8>) -> usize {
    acloud_editor::add_font(bytes)
}
