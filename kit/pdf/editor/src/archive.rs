use crate::answers::trouble;
use crate::desk::Desk;
use crate::standins::with_stand_ins;
use pdfcraft_engine::Edit;
use pdfcraft_engine::pdfa::{Issue, Level};
use serde_json::{Value, json};

const LEVEL: Level = Level::A2b;
const MOST: usize = 50;

fn told(issue: &Issue) -> Value {
    json!({
        "clause": issue.clause,
        "page": issue.page,
        "name": issue.value,
        "text": issue.message,
    })
}

impl Desk {
    pub(crate) fn archived(&mut self) -> Result<Vec<u8>, String> {
        let bytes = self.save().map(with_stand_ins)?;
        let bytes = self.changed(bytes, vec![Edit::ConvertPdfA { level: LEVEL }])?;
        let left = self.against(bytes.clone())?;
        if left.is_empty() {
            return Ok(bytes);
        }
        let left: Vec<Value> = left.iter().take(MOST).map(told).collect();
        Err(format!("archive: {}", json!(left)))
    }

    fn against(&mut self, bytes: Vec<u8>) -> Result<Vec<Issue>, String> {
        let copy = self.aside(bytes)?;
        let left = self
            .session
            .get(copy)
            .ok_or_else(|| "no file is open".to_string())
            .and_then(|made| made.pdfa_verify(LEVEL).map_err(|error| trouble(&error)));
        self.session.close(copy);
        left
    }
}
