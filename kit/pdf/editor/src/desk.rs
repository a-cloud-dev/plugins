use crate::flow::Frames;
use crate::links::marked;
use crate::orders::{Order, Reach};
use crate::spread::together;
use crate::{answers, clock};
use pdf_pages::Drawer;
use pdfcraft_engine::{DocId, Document, Edit, Session};
use pdfcraft_render::{PageInfo, RenderConfig};
use serde_json::{Value, json};
use std::sync::Arc;

pub struct Desk {
    pub(crate) session: Session,
    pub(crate) doc: DocId,
    pub(crate) person: String,
    pub(crate) drawer: Drawer,
    pub(crate) frames: Frames,
    pub(crate) first: Option<Edit>,
    pub(crate) under: Vec<bool>,
    pub(crate) starts: Vec<(usize, Vec<(f64, f64)>)>,
    pub(crate) last: Option<Edit>,
    saved: u64,
}

impl Desk {
    pub fn open(
        name: &str,
        bytes: Vec<u8>,
        password: Option<&str>,
        person: &str,
    ) -> Result<Self, String> {
        let mut session = Session::new().with_wall_clock(clock::now, clock::ahead);
        session.set_javascript(false);
        let bytes = Arc::new(bytes);
        let doc = match password {
            Some(password) => session.open(name, None, bytes.clone(), Some(password)),
            None => session.open_new(name, bytes.clone()),
        }
        .map_err(|error| pdf_pages::trouble(&error))?;
        let drawer = Drawer::new(bytes, RenderConfig::default());
        let mut desk = Self {
            session,
            doc,
            person: person.into(),
            drawer,
            frames: Frames::default(),
            first: None,
            under: Vec::new(),
            starts: Vec::new(),
            last: None,
            saved: 0,
        };
        desk.saved = desk.document()?.edit_generation();
        desk.redrawn()?;
        Ok(desk)
    }

    pub(crate) fn document(&self) -> Result<&Document, String> {
        self.session
            .get(self.doc)
            .ok_or_else(|| "no file is open".to_string())
    }

    pub(crate) fn sheet(&self, page: usize) -> Result<&PageInfo, String> {
        self.document()?
            .info
            .pages
            .get(page)
            .ok_or_else(|| format!("page {} does not exist", page + 1))
    }

    pub(crate) fn redrawn(&mut self) -> Result<(), String> {
        let config = self.session.render_config(self.doc).unwrap_or_default();
        self.drawer = Drawer::new(self.document()?.display.clone(), config);
        Ok(())
    }

    pub(crate) fn apply(&mut self, edit: Edit) -> Result<(), String> {
        let edit = match self.first.clone() {
            Some(first) => together(vec![first, marked(edit, &self.under)]),
            None => edit,
        };
        self.last = Some(edit.clone());
        self.session
            .apply(self.doc, edit)
            .map_err(|error| answers::trouble(&error))
    }

    pub fn act(&mut self, order: &str, payload: Option<Vec<u8>>) -> Result<Value, String> {
        let order = Order::read(order)?;
        let before = self.document()?.edit_generation();
        let reach = order.reach();
        let edit = order.edit(self, payload.map(Arc::new))?;
        if let Edit::EditTextBlock { page, .. } = &edit {
            self.remember_starts(*page)?;
        }
        self.written(edit)?;
        self.settled(before, reach)
    }

    pub fn undo(&mut self) -> Result<Value, String> {
        let before = self.document()?.edit_generation();
        self.session
            .undo(self.doc)
            .map_err(|error| answers::trouble(&error))?;
        self.settled(before, Reach::Every)
    }

    pub fn redo(&mut self) -> Result<Value, String> {
        let before = self.document()?.edit_generation();
        self.session
            .redo(self.doc)
            .map_err(|error| answers::trouble(&error))?;
        self.settled(before, Reach::Every)
    }

    pub(crate) fn settled(&mut self, before: u64, reach: Reach) -> Result<Value, String> {
        let document = self.document()?;
        let changed = document.edit_generation() != before;
        let notices = answers::notices(document);
        if changed {
            self.redrawn()?;
        }
        let pages = match reach {
            _ if !changed => json!([]),
            Reach::Every => Value::Null,
            Reach::Pages(pages) => json!(pages),
        };
        Ok(json!({ "changed": changed, "redraw": pages, "notices": notices, "view": self.view()? }))
    }

    pub fn view(&self) -> Result<Value, String> {
        let document = self.document()?;
        let mut view = pdf_pages::overview(&document.info);
        view["fields"] = answers::fields(document);
        view["state"] = answers::state(document, document.edit_generation() != self.saved);
        Ok(view)
    }

    pub fn save(&self) -> Result<Vec<u8>, String> {
        let bytes = self
            .session
            .save_bytes(self.doc)
            .map_err(|error| answers::trouble(&error))?;
        Ok(bytes.to_vec())
    }

    pub fn stamp(&self) -> Result<u64, String> {
        Ok(self.document()?.edit_generation())
    }

    pub fn kept(&mut self, stamp: u64) {
        self.saved = stamp;
    }

    pub fn picture(&mut self, asked: &str) -> Result<Vec<u8>, String> {
        self.drawer.picture(asked)
    }
}
