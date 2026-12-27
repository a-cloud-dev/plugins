use serde_json::{Value, json};
use wordcraft_engine::layout::ViewMode;

use crate::Editor;

pub const FLOW: &str = "surface.flow";
const NARROWEST: f64 = 120.0;
const WIDEST: f64 = 4000.0;

impl Editor {
    pub(crate) fn flows(&self) -> bool {
        self.session.view.mode != ViewMode::Print
    }

    pub(crate) fn flow(&mut self, params: &Value) -> Value {
        let width = params["width"].as_f64();
        let view = &mut self.session.view;
        view.read_mode = false;
        view.mode = if width.is_some() {
            ViewMode::Web
        } else {
            ViewMode::Print
        };
        if let Some(width) = width {
            view.web_width = width.clamp(NARROWEST, WIDEST) as f32;
        }
        self.repaint = true;
        json!({ "value": null, "requests": [] })
    }
}
