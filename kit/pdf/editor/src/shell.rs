use crate::clock;
use crate::desk::Desk;
use crate::exports::Joined;
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen]
pub struct Engine {
    desk: Desk,
}

#[wasm_bindgen]
pub fn tick(now: f64, ahead: f64) {
    clock::set(now as i64, ahead as i64);
}

#[wasm_bindgen]
impl Engine {
    pub fn open(
        name: &str,
        bytes: Vec<u8>,
        password: Option<String>,
        person: &str,
    ) -> Result<Self, String> {
        Ok(Self {
            desk: Desk::open(name, bytes, password.as_deref(), person)?,
        })
    }

    pub fn overview(&self) -> Result<String, String> {
        Ok(self.desk.view()?.to_string())
    }

    pub fn picture(&mut self, asked: &str) -> Result<Vec<u8>, String> {
        self.desk.picture(asked)
    }

    pub fn ask(&mut self, asked: &str) -> Result<String, String> {
        self.desk.ask(asked)
    }

    pub fn act(&mut self, order: &str, payload: Option<Vec<u8>>) -> Result<String, String> {
        Ok(self.desk.act(order, payload)?.to_string())
    }

    pub fn undo(&mut self) -> Result<String, String> {
        Ok(self.desk.undo()?.to_string())
    }

    pub fn redo(&mut self) -> Result<String, String> {
        Ok(self.desk.redo()?.to_string())
    }

    pub fn prepare(&mut self) -> Result<String, String> {
        Ok(self.desk.prepare()?.to_string())
    }

    pub fn unlock(&mut self, password: &str) -> Result<String, String> {
        Ok(self.desk.unlock(password)?.to_string())
    }

    pub fn merge(&mut self, bytes: Vec<u8>) -> Result<String, String> {
        Ok(self.desk.merge(bytes)?.to_string())
    }

    pub fn save(&mut self, whole: bool) -> Result<js_sys::Array, String> {
        let sent = self.desk.send(whole)?;
        Ok(js_sys::Array::of3(
            &(sent.stamp as f64).into(),
            &(sent.kept as f64).into(),
            &js_sys::Uint8Array::from(sent.bytes.as_slice()),
        ))
    }

    pub fn kept(&mut self, stamp: f64) {
        self.desk.kept(stamp as u64);
    }

    pub fn export(&mut self, asked: &str) -> Result<Vec<u8>, String> {
        self.desk.export(asked)
    }

    pub fn split(&self, asked: &str) -> Result<Vec<js_sys::Uint8Array>, String> {
        let parts = self.desk.split(asked)?;
        Ok(parts
            .iter()
            .map(|(_, _, bytes)| js_sys::Uint8Array::from(bytes.as_slice()))
            .collect())
    }

    pub fn compare(&mut self, name: &str, bytes: Vec<u8>) -> Result<String, String> {
        Ok(self.desk.compare(name, bytes)?.to_string())
    }

    pub fn attachment(&self, place: usize) -> Result<Vec<u8>, String> {
        self.desk.attachment(place)
    }
}

#[wasm_bindgen]
#[derive(Default)]
pub struct Joiner {
    joined: Joined,
}

#[wasm_bindgen]
impl Joiner {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(
        &mut self,
        name: &str,
        bytes: Vec<u8>,
        password: Option<String>,
    ) -> Result<usize, String> {
        self.joined.add(name, bytes, password.as_deref())
    }

    pub fn join(&self) -> Result<Vec<u8>, String> {
        self.joined.join()
    }
}
