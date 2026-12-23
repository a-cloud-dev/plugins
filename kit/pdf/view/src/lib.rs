use pdf_pages::{Drawer, overview, trouble};
use pdfcraft_render::{DocInfo, RenderConfig, attachment_data, inspect};
use std::sync::Arc;
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen]
pub struct Engine {
    bytes: Arc<Vec<u8>>,
    password: Option<Arc<str>>,
    info: DocInfo,
    drawer: Drawer,
}

#[wasm_bindgen]
impl Engine {
    pub fn open(bytes: Vec<u8>, password: Option<String>) -> Result<Self, String> {
        let bytes = Arc::new(bytes);
        let info = inspect(bytes.clone(), password.as_deref()).map_err(|error| trouble(&error))?;
        let password: Option<Arc<str>> = password.map(Into::into);
        let config = RenderConfig {
            password: password.clone(),
            ..RenderConfig::default()
        };
        let drawer = Drawer::new(bytes.clone(), config);
        Ok(Self {
            bytes,
            password,
            info,
            drawer,
        })
    }

    pub fn overview(&self) -> String {
        overview(&self.info).to_string()
    }

    pub fn picture(&mut self, asked: &str) -> Result<Vec<u8>, String> {
        self.drawer.picture(asked)
    }

    pub fn ask(&mut self, asked: &str) -> Result<String, String> {
        self.drawer.ask(asked)
    }

    pub fn attachment(&self, place: usize) -> Result<Vec<u8>, String> {
        let file = self
            .info
            .attachments
            .get(place)
            .ok_or("no such attachment")?;
        attachment_data(&self.bytes, self.password.as_deref(), file)
    }
}
