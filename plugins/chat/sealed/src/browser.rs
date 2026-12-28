use std::sync::Arc;

use async_trait::async_trait;
use js_sys::{Array, Uint8Array};
use serde::Serialize;
use serde_json::Value;
use wasm_bindgen::prelude::*;

use crate::desk::Desk;
use crate::engine::EngineError;
use crate::files;
use crate::letters::Kind;
use crate::shelf::{Change, Shelf, ShelfError};

#[wasm_bindgen]
extern "C" {
    pub type DeviceShelf;

    #[wasm_bindgen(method, catch)]
    async fn names(this: &DeviceShelf) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(method, catch)]
    async fn read(this: &DeviceShelf, names: Vec<String>) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(method, catch)]
    async fn change(this: &DeviceShelf, put: Array, drop: Vec<String>) -> Result<JsValue, JsValue>;
}

impl std::fmt::Debug for DeviceShelf {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DeviceShelf")
    }
}

fn failed(error: JsValue) -> ShelfError {
    let code = js_sys::Reflect::get(&error, &JsValue::from_str("code"));
    let code = code.ok().and_then(|code| code.as_string());
    ShelfError(code.unwrap_or_else(|| "refused".to_owned()))
}

#[async_trait(?Send)]
impl Shelf for DeviceShelf {
    async fn names(&self) -> Result<Vec<String>, ShelfError> {
        let names = Array::from(&self.names().await.map_err(failed)?);
        Ok(names.iter().filter_map(|name| name.as_string()).collect())
    }

    async fn read(&self, names: &[String]) -> Result<Vec<Option<Vec<u8>>>, ShelfError> {
        let found = Array::from(&self.read(names.to_vec()).await.map_err(failed)?);
        let bytes = |one: JsValue| one.dyn_into::<Uint8Array>().ok().map(|one| one.to_vec());
        Ok(found.iter().map(bytes).collect())
    }

    async fn change(&self, change: Change) -> Result<(), ShelfError> {
        let put = change.put.iter().map(|(name, bytes)| {
            let bytes = Uint8Array::from(bytes.as_slice());
            Array::of2(&JsValue::from_str(name), &bytes)
        });
        let changed = self.change(put.collect(), change.drop).await;
        changed.map(drop).map_err(failed)
    }
}

fn code(error: &EngineError) -> JsValue {
    js_sys::Error::new(error.code()).into()
}

fn told(value: Result<impl Serialize, EngineError>) -> Result<String, JsValue> {
    let value = value.map_err(|error| code(&error))?;
    serde_json::to_string(&value).map_err(|error| code(&EngineError::of(error)))
}

fn heard(text: &str) -> Result<Value, JsValue> {
    serde_json::from_str(text).map_err(|error| code(&EngineError::of(error)))
}

#[wasm_bindgen]
pub struct Keys(Desk);

#[wasm_bindgen]
impl Keys {
    pub async fn open(shelf: DeviceShelf, person: String, device: String) -> Result<Keys, JsValue> {
        let desk = Desk::open(Arc::new(shelf), &person, &device).await;
        desk.map(Self).map_err(|error| code(&error))
    }

    pub async fn letters(&self) -> Result<String, JsValue> {
        told(self.0.letters().await)
    }

    pub async fn told(&self, id: String, kind: String, answer: String) -> Result<(), JsValue> {
        let kind: Result<Kind, _> = serde_json::from_value(Value::String(kind));
        let kind = kind.map_err(|error| code(&EngineError::of(error)))?;
        let done = self.0.told(&id, kind, &heard(&answer)?).await;
        done.map_err(|error| code(&error))
    }

    pub async fn knows(&self, people: Vec<String>) -> Result<(), JsValue> {
        self.0.knows(&people).await.map_err(|error| code(&error))
    }

    pub async fn prepares(&self, room: String, people: Vec<String>) -> Result<String, JsValue> {
        told(self.0.prepares(&room, &people).await)
    }

    pub async fn seals(
        &self,
        room: String,
        people: Vec<String>,
        kind: String,
        content: String,
    ) -> Result<String, JsValue> {
        told(
            self.0
                .seals((&room, &people), &kind, &heard(&content)?)
                .await,
        )
    }

    pub async fn opens(&self, room: String, event: String) -> Result<String, JsValue> {
        told(self.0.opens(&room, &heard(&event)?).await)
    }

    pub async fn hears(&self, news: String) -> Result<String, JsValue> {
        told(self.0.hears(heard(&news)?).await)
    }

    #[wasm_bindgen(js_name = isSigned)]
    pub async fn is_signed(&self) -> bool {
        self.0.is_signed().await
    }

    pub async fn signs(&self) -> Result<String, JsValue> {
        told(self.0.signs().await)
    }

    #[wasm_bindgen(js_name = makesRecovery)]
    pub async fn makes_recovery(&self) -> Result<String, JsValue> {
        told(self.0.makes_recovery().await)
    }

    #[wasm_bindgen(js_name = beginsBackup)]
    pub async fn begins_backup(&self, version: String) -> Result<(), JsValue> {
        let done = self.0.begins_backup(&version).await;
        done.map_err(|error| code(&error))
    }

    #[wasm_bindgen(js_name = backsUp)]
    pub async fn backs_up(&self) -> Result<String, JsValue> {
        told(self.0.backs_up().await)
    }

    #[wasm_bindgen(js_name = comesBack)]
    pub async fn comes_back(&self, typed: String, notes: String) -> Result<String, JsValue> {
        told(self.0.comes_back(&typed, heard(&notes)?).await)
    }

    #[wasm_bindgen(js_name = takesBack)]
    pub async fn takes_back(
        &self,
        version: String,
        backup: String,
        kept: String,
    ) -> Result<usize, JsValue> {
        let done = self.0.takes_back(&version, heard(&backup)?, heard(&kept)?);
        done.await.map_err(|error| code(&error))
    }

    pub async fn standing(&self, people: Vec<String>) -> Result<String, JsValue> {
        told(self.0.standing(&people).await)
    }

    pub async fn accepts(&self, person: String) -> Result<(), JsValue> {
        self.0.accepts(&person).await.map_err(|error| code(&error))
    }

    pub fn pairings(&self) -> Result<String, JsValue> {
        told(Ok(self.0.pairings()))
    }

    #[wasm_bindgen(js_name = asksDevice)]
    pub async fn asks_device(&self) -> Result<String, JsValue> {
        told(self.0.asks_device().await)
    }

    pub async fn agrees(&self, id: String) -> Result<String, JsValue> {
        told(self.0.agrees(&id).await)
    }

    pub async fn ends(&self, id: String) -> Result<String, JsValue> {
        told(self.0.ends(&id).await)
    }

    #[wasm_bindgen(js_name = goesOn)]
    pub async fn goes_on(&self) -> Result<String, JsValue> {
        told(self.0.goes_on().await)
    }

    pub async fn matches(&self, id: String) -> Result<String, JsValue> {
        told(self.0.matches(&id).await)
    }

    #[wasm_bindgen(js_name = missesSecrets)]
    pub async fn misses_secrets(&self) -> Result<bool, JsValue> {
        self.0.misses_secrets().await.map_err(|error| code(&error))
    }

    #[wasm_bindgen(js_name = wasGivenBackup)]
    pub async fn was_given_backup(&self) -> Result<bool, JsValue> {
        let given = self.0.was_given_backup().await;
        given.map_err(|error| code(&error))
    }
}

#[wasm_bindgen(js_name = sealsFile)]
pub fn seals_file(bytes: &[u8]) -> Result<Array, JsValue> {
    let sealed = files::seals(bytes).map_err(|error| code(&error))?;
    let opens = JsValue::from_str(&sealed.opens.to_string());
    Ok(Array::of2(
        &Uint8Array::from(sealed.bytes.as_slice()),
        &opens,
    ))
}

#[wasm_bindgen(js_name = opensFile)]
pub fn opens_file(bytes: &[u8], opens: String) -> Result<Vec<u8>, JsValue> {
    files::opens(bytes, heard(&opens)?).map_err(|error| code(&error))
}
