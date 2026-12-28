use gridcraft_engine::io::save_bytes;
use gridcraft_engine::model::Workbook;
use office_bridge::{Lock, losses};
use serde_json::Value as Json;

use crate::Editor;
use crate::described;
use crate::kept::written;
use crate::plain::is_plain;

impl Editor {
    pub fn lock(&mut self, password: Option<&str>) -> Result<(), String> {
        self.lock = password.map(Lock::new).transpose()?;
        Ok(())
    }

    pub fn save(&self, name: &str) -> Result<Vec<u8>, String> {
        if name.ends_with(".pdf") {
            return self.printed(name.trim_end_matches(".pdf"));
        }
        if is_plain(name) {
            let workbook = &self.document()?.wb;
            return written(name, workbook, self.source.as_ref(), self.language);
        }
        self.save_of(&self.document()?.wb, name)
    }

    pub fn losses(&self, name: &str, before: &[u8]) -> Result<Json, String> {
        let after = self.save(name)?;
        Ok(losses(before, &after, self.lock.as_ref()))
    }

    pub(crate) fn save_of(&self, book: &Workbook, name: &str) -> Result<Vec<u8>, String> {
        let bare = described::without(book);
        let saved = save_bytes(bare.as_ref().unwrap_or(book), name);
        let mut saved = saved.map_err(|error| error.to_string())?;
        if bare.is_some() {
            saved = described::back_in(book, saved);
        }
        let saved = self.looks.back_in(self.cropped.back_in(saved), book);
        let saved = match &self.theme {
            Some(theme) => theme.back_in(saved),
            None => saved,
        };
        Lock::on(self.lock.as_ref(), name, saved)
    }
}
