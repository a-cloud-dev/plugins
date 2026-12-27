use serde_json::Value;
use wordcraft_engine::doc::{CharProps, Path, Pos};

use crate::Editor;

type Heads = (&'static [&'static str], &'static [&'static str]);

fn heads(kind: &str) -> Heads {
    match kind {
        "calendar" => (&["M", "D", "M", "D", "F", "S", "S"], &[]),
        "matrix" => (
            &["", "Spalte A", "Spalte B", "Spalte C"],
            &["Zeile 1", "Zeile 2", "Zeile 3"],
        ),
        _ => (
            &["Artikel", "Bedarf"],
            &[
                "Bücher",
                "Zeitschriften",
                "Notizbücher",
                "Papierblöcke",
                "Stifte",
                "Bleistifte",
            ],
        ),
    }
}

impl Editor {
    pub(crate) fn german_table(&mut self, params: &Value) {
        let Pos { story, path, .. } = self.session.sel.focus.clone();
        let Some((table, 0, 0)) = path.cell() else {
            return;
        };
        let (across, down) = heads(params["kind"].as_str().unwrap_or_default());
        let first = (0..).zip(across).map(|(column, text)| (0, column, *text));
        let left = (1..).zip(down).map(|(row, text)| (row, 0, *text));
        for (row, column, text) in first.chain(left) {
            let mut cell = table.0.clone();
            cell.extend([row, column, 0]);
            let Ok(paragraph) = self.session.doc.para_mut(story, &Path(cell)) else {
                continue;
            };
            let look = CharProps::default();
            if paragraph.delete(0, paragraph.len()).is_ok() {
                let _ = paragraph.insert_text(0, text, &look);
            }
        }
    }
}
