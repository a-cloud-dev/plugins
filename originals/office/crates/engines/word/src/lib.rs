use wasm_bindgen::prelude::wasm_bindgen;
use wordcraft_engine::Session;
use wordcraft_engine::io::open_bytes;

#[wasm_bindgen]
pub fn probe(name: &str, bytes: &[u8], command: &str) -> String {
    match open_bytes(name, bytes) {
        Ok(document) => {
            let mut session = Session::new(document);
            let outcome = session.run(command, &serde_json::Value::Null);
            let pages = session.layout().pages.len();
            format!("{pages} pages, {outcome:?}")
        }
        Err(error) => error,
    }
}
