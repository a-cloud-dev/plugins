use acloud_plugin_sdk::kv;
use serde_json::{Value, json};

fn handle(action: &str, payload: Value) -> Result<Value, String> {
    match action {
        "prefs.get" => {
            let stored = kv::get("editor", "prefs")?;
            Ok(json!({
                "ok": true,
                "prefs": stored.unwrap_or_else(|| json!({ "viewMode": "split", "showOutline": false }))
            }))
        }
        "prefs.set" => {
            kv::set("editor", "prefs", &payload)?;
            Ok(json!({ "ok": true, "prefs": payload }))
        }
        "status" => {
            let _ = kv::set(
                "editor",
                "last_ping",
                &json!({ "engine": "markdown-pro", "ready": true }),
            );
            Ok(json!({ "ok": true, "engine": "markdown-pro", "runtime": "rust-wasm" }))
        }
        _ => Err(format!("unknown action `{action}`")),
    }
}

acloud_plugin_sdk::export_plugin!(handle);
