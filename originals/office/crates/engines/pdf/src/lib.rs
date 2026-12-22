use pdfcraft_engine::Session;
use pdfcraft_engine::commands::command;
use std::sync::Arc;
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen]
pub fn probe(name: &str, bytes: &[u8], id: &str) -> String {
    let mut session = Session::new();
    match session.open_new(name, Arc::new(bytes.to_vec())) {
        Ok(doc) => {
            let saved = session.save_bytes(doc).map(|b| b.len());
            format!("{doc:?} {saved:?} {}", command(id).is_some())
        }
        Err(error) => format!("{error:?}"),
    }
}
