use crate::EditorError;
use serde::Serialize;
use serde_json::Value;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandDescriptor {
    pub id: String,
    pub label: String,
    pub location: String,
    pub shortcut: String,
    pub params: String,
    pub enabled: bool,
    pub disabled_reason: Option<String>,
    pub replayable: bool,
    pub local_only: bool,
    pub collab: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    pub result: Value,
    pub revision: u64,
    pub changed: bool,
    pub selection_changed: bool,
    pub dirty: bool,
    pub can_undo: bool,
    pub can_redo: bool,
    pub dirty_from_page: Option<usize>,
}

pub use acloud_editor_protocol::Op as CommittedOp;

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingOp {
    pub base_seq: i64,
    pub author: String,
    #[serde(default)]
    pub name: String,
    pub command: String,
    pub params: Value,
}

#[derive(Clone, Debug)]
pub struct Raster {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub trait Editor {
    fn kind(&self) -> &'static str;
    fn run(&mut self, id: &str, params: Value) -> Result<Outcome, EditorError>;
    fn commands(&self) -> Vec<CommandDescriptor>;
    fn view(&mut self, query: &Value) -> Result<Value, EditorError>;
    fn tile(&mut self, query: &Value) -> Result<Raster, EditorError>;
    fn state(&self) -> Value;
    fn save(&mut self, format: &str) -> Result<Vec<u8>, EditorError>;
    fn revision(&self) -> u64;
    fn run_remote(&mut self, id: &str, params: Value) -> Result<Outcome, EditorError>;
    fn set_per_run_history(&mut self, on: bool);
    fn set_author(&mut self, _author: &str) {}
    fn set_author_name(&mut self, _name: &str) {}
    fn set_autocorrect(&mut self, _on: bool) {}
    fn anchored_params(&self, params: Value) -> Value {
        params
    }
    fn apply_committed(&mut self, _op: &CommittedOp) -> Result<Outcome, EditorError> {
        Err(EditorError::Unsupported(
            "this editor has no anchored operations".into(),
        ))
    }
    fn apply_pending(&mut self, _op: &PendingOp) -> Result<Outcome, EditorError> {
        Err(EditorError::Unsupported(
            "this editor has no optimistic operations".into(),
        ))
    }
    fn rewind_pending(&mut self) -> Result<Outcome, EditorError> {
        Err(EditorError::Unsupported(
            "this editor has no optimistic operations".into(),
        ))
    }
    fn undo(&mut self) -> Result<Outcome, EditorError>;
    fn redo(&mut self) -> Result<Outcome, EditorError>;
}
