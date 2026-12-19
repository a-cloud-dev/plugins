use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn acloud_log(ptr: i32, len: i32);
    fn acloud_host_call(op_ptr: i32, op_len: i32, req_ptr: i32, req_len: i32) -> i64;
}

pub fn alloc_guest(len: i32) -> i32 {
    if len <= 0 {
        return 0;
    }
    let mut buf = Vec::<u8>::with_capacity(len as usize);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr as i32
}

pub fn read_guest_bytes(ptr: i32, len: i32) -> &'static [u8] {
    if ptr == 0 || len <= 0 {
        return &[];
    }
    unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }
}

pub fn pack_json(value: &Value) -> i64 {
    let bytes = serde_json::to_vec(value).unwrap_or_else(|_| b"{\"ok\":false}".to_vec());
    let len = bytes.len() as u64;
    let ptr = bytes.as_ptr() as u32 as u64;
    std::mem::forget(bytes);
    ((ptr << 32) | len) as i64
}

pub fn dispatch_call<F>(act_ptr: i32, act_len: i32, pay_ptr: i32, pay_len: i32, handler: F) -> i64
where
    F: FnOnce(&str, Value) -> Result<Value, String>,
{
    let action = std::str::from_utf8(read_guest_bytes(act_ptr, act_len)).unwrap_or("");
    let payload: Value =
        serde_json::from_slice(read_guest_bytes(pay_ptr, pay_len)).unwrap_or(Value::Null);
    let response = match handler(action, payload) {
        Ok(data) => data,
        Err(error) => json!({ "ok": false, "error": error }),
    };
    pack_json(&response)
}

pub fn log(message: &str) {
    let bytes = message.as_bytes();
    unsafe {
        acloud_log(bytes.as_ptr() as i32, bytes.len() as i32);
    }
}

pub fn host_call(op: &str, req: &Value) -> Result<Value, String> {
    let op_bytes = op.as_bytes();
    let req_bytes = serde_json::to_vec(req).map_err(|e| e.to_string())?;
    let packed = unsafe {
        acloud_host_call(
            op_bytes.as_ptr() as i32,
            op_bytes.len() as i32,
            req_bytes.as_ptr() as i32,
            req_bytes.len() as i32,
        )
    };
    let raw = packed as u64;
    let ptr = (raw >> 32) as usize;
    let len = (raw & 0xffff_ffff) as usize;
    if ptr == 0 || len == 0 {
        return Err("host bridge returned empty response".to_owned());
    }
    let slice = unsafe { std::slice::from_raw_parts(ptr as *const u8, len) };
    let val: Value = serde_json::from_slice(slice).map_err(|e| e.to_string())?;
    if val.get("ok").and_then(Value::as_bool) == Some(false) {
        let msg = val
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("host call failed");
        return Err(msg.to_owned());
    }
    Ok(val)
}

pub mod kv {
    use super::*;

    pub fn get(namespace: &str, key: &str) -> Result<Option<Value>, String> {
        let res = host_call("kv.get", &json!({ "namespace": namespace, "key": key }))?;
        match res.get("value") {
            Some(Value::Null) | None => Ok(None),
            Some(other) => Ok(Some(other.clone())),
        }
    }

    pub fn set(namespace: &str, key: &str, value: &Value) -> Result<(), String> {
        host_call(
            "kv.set",
            &json!({ "namespace": namespace, "key": key, "value": value }),
        )?;
        Ok(())
    }

    pub fn delete(namespace: &str, key: &str) -> Result<(), String> {
        host_call("kv.delete", &json!({ "namespace": namespace, "key": key }))?;
        Ok(())
    }
}

pub mod collections {
    use super::*;

    pub fn insert(collection: &str, data: &Value) -> Result<Value, String> {
        host_call(
            "collections.insert",
            &json!({ "collection": collection, "data": data }),
        )
    }

    pub fn get(collection: &str, id: i64) -> Result<Option<Value>, String> {
        let res = host_call(
            "collections.get",
            &json!({ "collection": collection, "id": id }),
        )?;
        match res.get("item") {
            Some(Value::Null) | None => Ok(None),
            Some(other) => Ok(Some(other.clone())),
        }
    }

    pub fn update(collection: &str, id: i64, data: &Value) -> Result<Value, String> {
        host_call(
            "collections.update",
            &json!({ "collection": collection, "id": id, "data": data }),
        )
    }

    pub fn delete(collection: &str, id: i64) -> Result<(), String> {
        host_call(
            "collections.delete",
            &json!({ "collection": collection, "id": id }),
        )?;
        Ok(())
    }

    pub fn list(collection: &str, limit: i64) -> Result<Vec<Value>, String> {
        let res = host_call(
            "collections.list",
            &json!({ "collection": collection, "limit": limit }),
        )?;
        Ok(res
            .get("items")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default())
    }
}

pub mod users {
    use super::*;

    pub fn me() -> Result<Value, String> {
        let res = host_call("users.me", &json!({}))?;
        Ok(res.get("user").cloned().unwrap_or(Value::Null))
    }

    pub fn list() -> Result<Vec<Value>, String> {
        let res = host_call("users.list", &json!({}))?;
        Ok(res
            .get("users")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default())
    }
}

pub mod files {
    use super::*;

    pub fn list(parent_id: Option<i64>) -> Result<Vec<Value>, String> {
        let res = host_call("files.list", &json!({ "parentId": parent_id }))?;
        Ok(res
            .get("files")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default())
    }
}

pub mod links {
    use super::*;

    pub fn upsert(payload: &Value) -> Result<Value, String> {
        host_call("links.upsert", payload)
    }

    pub fn list(target_kind: &str, target_ids: &[String]) -> Result<Vec<Value>, String> {
        let res = host_call(
            "links.list",
            &json!({ "targetKind": target_kind, "targetIds": target_ids }),
        )?;
        Ok(res
            .get("links")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default())
    }

    pub fn delete(id: i64) -> Result<(), String> {
        host_call("links.delete", &json!({ "id": id }))?;
        Ok(())
    }
}

pub fn decode<T: DeserializeOwned>(value: Value) -> Result<T, String> {
    serde_json::from_value(value).map_err(|e| e.to_string())
}

pub fn encode<T: Serialize>(value: &T) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|e| e.to_string())
}

#[macro_export]
macro_rules! export_plugin {
    ($handler:path) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn acloud_health() -> i32 {
            1
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn acloud_alloc(len: i32) -> i32 {
            $crate::alloc_guest(len)
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn acloud_call(
            act_ptr: i32,
            act_len: i32,
            pay_ptr: i32,
            pay_len: i32,
        ) -> i64 {
            $crate::dispatch_call(act_ptr, act_len, pay_ptr, pay_len, $handler)
        }
    };
}
