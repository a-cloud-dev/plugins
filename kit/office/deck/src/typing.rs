use std::sync::Arc;

use deckcraft_engine::model::Presentation;
use deckcraft_engine::{DocState, TextSel};
use serde_json::{Value, json};

use crate::Editor;
use crate::touch::told;

const TITLES: &[&str] = &["title", "ctrTitle"];

pub struct Typed {
    document: Arc<Presentation>,
    place: Option<TextSel>,
}

impl Typed {
    pub(crate) fn now(state: &DocState) -> Self {
        Self {
            document: state.doc.clone(),
            place: state.selection.text.clone(),
        }
    }

    pub(crate) fn goes_on(&self, state: &DocState) -> bool {
        Arc::ptr_eq(&state.doc, &self.document) && state.selection.text == self.place
    }
}

impl Editor {
    pub(crate) fn is_typing(&self) -> bool {
        let typed = self.typed.as_ref().zip(self.state());
        typed.is_some_and(|(typed, state)| typed.goes_on(state))
    }

    pub(crate) fn write(&mut self, params: &Value) -> Result<Value, String> {
        let goes_on = self.is_typing();
        self.typed = None;
        let steps = self.state().map_or(0, |state| state.history.undo.len());
        let done = self.typed_once(params)?;
        if params["as"].is_string() {
            return Ok(done);
        }
        let Some(state) = self.session.active_mut() else {
            return Ok(done);
        };
        if goes_on && state.history.undo.len() > steps {
            state.history.undo.remove(steps);
        }
        self.typed = Some(Typed::now(state));
        Ok(done)
    }

    fn typed_once(&mut self, params: &Value) -> Result<Value, String> {
        let text = params["text"].as_str().unwrap_or_default();
        self.enter_table()?;
        self.enter_title()?;
        match params["as"].as_str() {
            Some("draft") => told(self.session.compose_text(text, None)),
            Some("final") => told(self.session.commit_text(text)),
            _ => told(self.session.type_text(self.quoted(text).unwrap_or(text))),
        }
    }

    fn enter_title(&mut self) -> Result<(), String> {
        let idle = self.state().is_some_and(|state| {
            let chosen = &state.selection;
            chosen.text.is_none() && chosen.shapes.is_empty() && chosen.cells.is_none()
        });
        if !idle {
            return Ok(());
        }
        let slide = self.run_alone("slide.inspect", &Value::Null)?;
        let shapes = slide["value"]["shapes"].as_array();
        let title = shapes.into_iter().flatten().find(|shape| {
            let place = shape["placeholder"].as_str().unwrap_or_default();
            TITLES.contains(&place) && shape["text"].is_null()
        });
        if let Some(shape) = title {
            self.run_alone("text.edit", &json!({ "id": shape["id"] }))?;
        }
        Ok(())
    }
}
