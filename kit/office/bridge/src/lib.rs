mod clock;
mod lock;
mod losses;
mod notes;
mod package;
mod quotes;
mod spell;
mod theme;
pub mod together;
mod twins;

use serde_json::{Value, json};

pub use clock::now;
pub use lock::Lock;
pub use losses::losses;
pub use notes::Numbered;
pub use package::Package;
pub use quotes::{german, german_quote};
pub use spell::{LEARN, NEAR, SLIPS, Speller, Tongue, WAVES, list_of, words};
pub use theme::Theme;
pub use twins::twin;

#[cfg(target_family = "wasm")]
#[global_allocator]
static MEMORY: talc::wasm::WasmDynamicTalc = talc::wasm::new_wasm_dynamic_allocator();

pub const MAX_FILE: usize = 96 * 1024 * 1024;
pub const MAX_SIDE: u32 = 6000;

const NOT_HERE: &[&str] = &[
    "file.open",
    "file.save",
    "file.export",
    "file.print",
    "file.recover",
    "file.close",
    "file.new",
    "file.recent",
    "macro.",
    "automate.",
    "app.",
    "window.",
    "python.",
    "packs.",
    "slicer.",
    "table.insertSlicer",
];

pub fn reserved(id: &str) -> bool {
    NOT_HERE.iter().any(|prefix| id.starts_with(prefix))
}

pub fn parse(text: &str) -> Result<Value, String> {
    if text.is_empty() {
        return Ok(json!({}));
    }
    serde_json::from_str(text).map_err(|error| error.to_string())
}

pub fn answer(result: Result<Value, String>) -> Value {
    match result {
        Ok(value) => json!({ "ok": value }),
        Err(reason) => json!({ "error": reason }),
    }
}

pub fn fits(bytes: &[u8]) -> Result<(), String> {
    if bytes.len() > MAX_FILE {
        return Err(format!("the file has more than {MAX_FILE} bytes"));
    }
    Ok(())
}

pub fn read<T: serde::de::DeserializeOwned>(value: &Value) -> Result<T, String> {
    serde_json::from_value(value.clone()).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_that_need_a_computer_are_reserved() {
        assert!(reserved("file.saveAs"));
        assert!(reserved("macro.run"));
        assert!(!reserved("file.setAuthor"));
        assert!(!reserved("format.bold"));
    }

    #[test]
    fn no_parameters_are_an_empty_object() {
        assert_eq!(parse(""), Ok(json!({})));
        assert!(parse("{").is_err());
    }
}
