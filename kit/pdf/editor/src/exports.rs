use crate::answers::trouble;
use crate::clock;
use crate::desk::Desk;
use crate::measures::shown;
use crate::steps::What;
use pdf_pages::{page_of, question};
use pdfcraft_engine::compare::OfficeFormat;
use pdfcraft_engine::optimize::Preset;
use pdfcraft_engine::print::{Content, Settings};
use pdfcraft_engine::{CombineSource, DataFormat, DocId, Edit, HIDDEN, Hidden, Session, SplitBy};
use serde_json::{Value, json};
use std::sync::Arc;

pub struct Joined {
    session: Session,
    sources: Vec<CombineSource>,
}

impl Joined {
    pub fn new() -> Self {
        let mut session = Session::new().with_wall_clock(clock::now, clock::ahead);
        session.set_javascript(false);
        Self {
            session,
            sources: Vec::new(),
        }
    }

    pub fn add(
        &mut self,
        name: &str,
        bytes: Vec<u8>,
        password: Option<&str>,
    ) -> Result<usize, String> {
        let bytes = self
            .session
            .as_pdf_inline(name, &Arc::new(bytes))
            .map_err(|error| trouble(&error))?;
        let info = pdfcraft_render::inspect(bytes.clone(), password)
            .map_err(|error| pdf_pages::trouble(&error))?;
        self.sources.push((name.into(), bytes, None));
        Ok(info.pages.len())
    }

    pub fn join(&self) -> Result<Vec<u8>, String> {
        let bytes = self
            .session
            .combine_ranges(&self.sources)
            .map_err(|error| trouble(&error))?;
        Ok(bytes.to_vec())
    }
}

impl Default for Joined {
    fn default() -> Self {
        Self::new()
    }
}

fn numbers(asked: &Value, key: &str) -> Vec<usize> {
    asked[key]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_u64)
        .map(|page| page as usize)
        .collect()
}

impl Desk {
    pub fn ask(&mut self, asked: &str) -> Result<String, String> {
        let parsed = question(asked)?;
        let answer = match parsed["ask"].as_str().unwrap_or_default() {
            "scans" => self.scans()?,
            "content" => self.content(page_of(&parsed))?,
            "replacing" => self.gather(page_of(&parsed), parsed)?,
            "pattern" => self.patterned(
                page_of(&parsed),
                parsed["pattern"].as_str().unwrap_or_default(),
            )?,
            "traces" => self.traces()?,
            "snap" => self.snapped(&parsed)?,
            "gauge" => self.gauged(page_of(&parsed))?,
            "access" => self.access()?,
            "press" => self.press()?,
            _ => return self.drawer.ask(asked),
        };
        Ok(answer.to_string())
    }

    fn traces(&self) -> Result<Value, String> {
        let found: Vec<Value> = self
            .document()?
            .hidden_info_of(&HIDDEN)
            .into_iter()
            .filter(|(_, count)| *count > 0)
            .map(|(kind, count)| json!({ "kind": trace(kind), "count": count }))
            .collect();
        Ok(json!(found))
    }

    pub fn export(&mut self, asked: &str) -> Result<Vec<u8>, String> {
        let asked = question(asked)?;
        let pages = numbers(&asked, "pages");
        let kind = asked["as"].as_str().unwrap_or_default();
        if let Some(format) = OfficeFormat::from_extension(kind) {
            return Ok(self.document()?.export_office(format));
        }
        let out = match kind {
            "pages" => self
                .session
                .extract(self.doc, &pages)
                .map(Arc::unwrap_or_clone),
            "small" => self.smaller(Preset::Standard),
            "smallest" => self.smaller(Preset::Mobile),
            "print" => {
                let content = if asked["comments"].as_bool().unwrap_or(true) {
                    Content::DocumentAndMarkups
                } else {
                    Content::Document
                };
                self.session.print_pdf(
                    self.doc,
                    &Settings {
                        pages,
                        content,
                        ..Settings::default()
                    },
                )
            }
            "xfdf" => self
                .session
                .export_data(self.doc, DataFormat::Xfdf, true, true),
            "csv" => self
                .session
                .export_data(self.doc, DataFormat::Csv, false, true),
            "txt" => return self.words(),
            "archive" => return self.archived(),
            "press" => return self.for_press(asked["bleed"].as_bool().unwrap_or(false)),
            "black" => return self.blacked(asked["clean"].as_bool().unwrap_or(true)),
            _ => return Err("the format is not known".into()),
        };
        out.map_err(|error| trouble(&error))
    }

    fn smaller(&self, preset: Preset) -> Result<Vec<u8>, pdfcraft_engine::EditError> {
        let (bytes, _) = self
            .session
            .optimized_bytes(self.doc, &preset.settings(), &[])?;
        Ok(Arc::unwrap_or_clone(bytes))
    }

    fn blacked(&mut self, clean: bool) -> Result<Vec<u8>, String> {
        let mut edits = vec![Edit::ApplyRedactions { pages: None }];
        if clean {
            edits.push(Edit::Sanitize);
        }
        self.copied(edits)
    }

    pub(crate) fn aside(&mut self, bytes: Vec<u8>) -> Result<DocId, String> {
        let password = self.document()?.password.clone();
        let bytes = Arc::new(bytes);
        match password.as_deref() {
            Some(password) => self.session.open("copy.pdf", None, bytes, Some(password)),
            None => self.session.open_new("copy.pdf", bytes),
        }
        .map_err(|error| pdf_pages::trouble(&error))
    }

    pub(crate) fn copied(&mut self, edits: Vec<Edit>) -> Result<Vec<u8>, String> {
        let bytes = self.save()?;
        self.changed(bytes, edits)
    }

    pub(crate) fn changed(&mut self, bytes: Vec<u8>, edits: Vec<Edit>) -> Result<Vec<u8>, String> {
        let copy = self.aside(bytes)?;
        let done = edits
            .into_iter()
            .try_for_each(|edit| self.session.apply(copy, edit))
            .and_then(|()| self.session.save_bytes(copy))
            .map(|bytes| bytes.to_vec())
            .map_err(|error| trouble(&error));
        self.session.close(copy);
        done
    }

    fn words(&mut self) -> Result<Vec<u8>, String> {
        let count = self.document()?.info.pages.len();
        let pages: Result<Vec<String>, String> =
            (0..count).map(|page| self.drawer.read(page)).collect();
        Ok(pages?.join("\n\n").into_bytes())
    }

    pub fn split(&self, asked: &str) -> Result<Vec<(usize, usize, Vec<u8>)>, String> {
        let asked = question(asked)?;
        let parts = match (asked["every"].as_u64(), asked["bytes"].as_u64()) {
            (Some(every), _) => self
                .session
                .split(self.doc, &SplitBy::PageCount((every as usize).max(1))),
            (_, Some(bytes)) => self.session.split_by_size(self.doc, bytes as usize),
            _ => self
                .session
                .split(self.doc, &SplitBy::Before(numbers(&asked, "before"))),
        };
        let parts = parts.map_err(|error| trouble(&error))?;
        Ok(parts
            .into_iter()
            .map(|(from, to, bytes)| (from, to, Arc::unwrap_or_clone(bytes)))
            .collect())
    }

    pub fn compare(&mut self, name: &str, bytes: Vec<u8>) -> Result<Value, String> {
        let other = self
            .session
            .open_new(name, Arc::new(bytes))
            .map_err(|error| pdf_pages::trouble(&error))?;
        let found = self
            .session
            .compare(other, self.doc)
            .map_err(|error| trouble(&error));
        let answer = found.map(|found| {
            let sheets = &self
                .document()
                .map(|document| document.info.pages.clone())
                .unwrap_or_default();
            let changes: Vec<Value> = found
                .changes
                .iter()
                .map(|change| {
                    let sheet = sheets.get(change.new.page);
                    let near = change.new.near.into_iter();
                    let boxes: Vec<_> = change
                        .new
                        .rects
                        .iter()
                        .copied()
                        .chain(near)
                        .filter_map(|rect| Some(shown(sheet?, rect)))
                        .collect();
                    json!({
                        "kind": change.kind.label().to_lowercase(),
                        "before": change.old.text,
                        "after": change.new.text,
                        "page": change.new.page,
                        "oldPage": change.old.page,
                        "boxes": boxes,
                    })
                })
                .collect();
            json!({ "changes": changes, "oldWords": found.old_words, "newWords": found.new_words })
        });
        self.session.close(other);
        answer
    }

    pub fn prepare(&mut self) -> Result<Value, String> {
        let before = self.stamp()?;
        self.session
            .auto_detect_fields(self.doc, &[])
            .map_err(|error| trouble(&error))?;
        self.noted(What::Prepare, None, before)?;
        self.settled(before, crate::orders::Reach::Every)
    }

    pub fn unlock(&mut self, password: &str) -> Result<Value, String> {
        self.session
            .unlock(self.doc, password)
            .map_err(|error| trouble(&error))?;
        self.password = Some(password.into());
        self.view()
    }

    pub fn attachment(&self, place: usize) -> Result<Vec<u8>, String> {
        let document = self.document()?;
        let file = document
            .info
            .attachments
            .get(place)
            .ok_or("no such attachment")?;
        pdfcraft_render::attachment_data(&document.bytes, document.password.as_deref(), file)
    }
}

fn trace(kind: Hidden) -> &'static str {
    match kind {
        Hidden::Metadata => "metadata",
        Hidden::Attachments => "attachments",
        Hidden::Comments => "comments",
        Hidden::FormFields => "fields",
        Hidden::HiddenText => "hiddenText",
        Hidden::HiddenLayers => "hiddenLayers",
        Hidden::Bookmarks => "bookmarks",
        Hidden::LinksActionsScripts => "actions",
        Hidden::PrivateData => "private",
    }
}
