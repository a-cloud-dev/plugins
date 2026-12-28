use gridcraft_engine::io::save_bytes;
use gridcraft_engine::model::Workbook;

use crate::Editor;
use crate::kept::written;
use crate::plain::is_plain;

impl Editor {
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

    pub(crate) fn save_of(&self, book: &Workbook, name: &str) -> Result<Vec<u8>, String> {
        let saved = save_bytes(book, name).map_err(|error| error.to_string())?;
        let saved = self.looks.back_in(self.cropped.back_in(saved), book);
        Ok(match &self.theme {
            Some(theme) => theme.back_in(saved),
            None => saved,
        })
    }
}
