use deckcraft_engine::Session;
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen]
pub fn probe(command: &str) -> String {
    let mut session = Session::new();
    let outcome = session.execute(command, &serde_json::Value::Null);
    format!("{outcome:?} {}", deckcraft_engine::command_specs().len())
}
