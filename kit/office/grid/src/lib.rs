use gridcraft_engine::Session;
use gridcraft_engine::io::open_bytes;
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen]
pub fn probe(name: &str, bytes: &[u8], command: &str) -> String {
    let opened =
        open_bytes(name, bytes).map(|(workbook, warnings)| (workbook.sheets.len(), warnings.len()));
    let mut session = Session::new();
    let outcome = session.run(command, serde_json::Value::Null);
    format!(
        "{opened:?} {outcome:?} {}",
        gridcraft_engine::command_specs().len()
    )
}
