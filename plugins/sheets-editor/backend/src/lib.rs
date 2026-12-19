use acloud_plugin_sdk::kv;
use serde_json::{Value, json};

fn handle(action: &str, payload: Value) -> Result<Value, String> {
    match action {
        "prefs.get" => Ok(json!({
            "ok": true,
            "prefs": kv::get("sheets", "prefs")?.unwrap_or_else(|| json!({ "gridlines": true }))
        })),
        "prefs.set" => {
            kv::set("sheets", "prefs", &payload)?;
            Ok(json!({ "ok": true }))
        }
        _ => Err(format!("unknown action `{action}`")),
    }
}

acloud_plugin_sdk::export_plugin!(handle);
