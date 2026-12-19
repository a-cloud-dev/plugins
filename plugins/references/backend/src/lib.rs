use serde_json::{Value, json};

fn handle(action: &str, _: Value) -> Result<Value, String> {
    match action {
        "status" => Ok(json!({ "ok": true, "engine": "references", "runtime": "rust-wasm" })),
        _ => Err(format!("unknown action `{action}`")),
    }
}

acloud_plugin_sdk::export_plugin!(handle);
