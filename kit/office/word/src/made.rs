use office_bridge::Lock;
use serde_json::Value;
use wordcraft_engine::io::{ExportOptions, save_bytes_with};

use crate::Editor;

const LABELS: &str = "mailings.labels";
const FINISH: &str = "mailings.finish";
const MAKERS: &[&str] = &[FINISH, "mailings.envelopes", LABELS];

fn joined(row: &[String], columns: &[usize]) -> String {
    let parts: Vec<&str> = columns
        .iter()
        .filter_map(|column| row.get(*column))
        .map(|cell| cell.trim())
        .filter(|cell| !cell.is_empty())
        .collect();
    parts.join(" ")
}

impl Editor {
    fn address(&mut self, wanted: &Value) {
        let Some(wanted) = wanted.as_object() else {
            return;
        };
        let merge = &mut self.session.merge;
        let columns: Vec<Vec<usize>> = wanted
            .values()
            .map(|fields| {
                let names = fields.as_array().into_iter().flatten();
                names
                    .filter_map(|name| merge.headers.iter().position(|header| name == header))
                    .collect()
            })
            .collect();
        merge.rows = merge
            .rows
            .iter()
            .map(|row| columns.iter().map(|column| joined(row, column)).collect())
            .collect();
        merge.headers = wanted.keys().cloned().collect();
    }

    pub fn made(&mut self, id: &str, params: &Value, name: &str) -> Result<Vec<u8>, String> {
        if !MAKERS.contains(&id) {
            return Err(format!("{id} makes no document"));
        }
        self.repaint = true;
        let merge = self.session.merge.clone();
        if id == LABELS {
            self.address(&params["address"]);
        }
        let made = self.made_aside(id, params, name);
        self.session.merge = merge;
        let made = match self.theme() {
            Some(theme) if id == FINISH => made.map(|bytes| theme.back_in(bytes)),
            _ => made,
        };
        Lock::on(self.lock.as_ref(), name, made?)
    }

    fn made_aside(&mut self, id: &str, params: &Value, name: &str) -> Result<Vec<u8>, String> {
        let home = self.session.document_id();
        self.session
            .run(id, params)
            .map_err(|error| error.to_string())?;
        let made = self.session.document_id();
        if made == home {
            return Err(format!("{id} made no document"));
        }
        let saved = save_bytes_with(name, &self.session.doc, None, &ExportOptions::default());
        self.session
            .close_document(made)
            .map_err(|error| error.to_string())?;
        saved
    }
}
