use acloud::pages::{Answer, data, done};
use acloud::prelude::*;
use acloud::serde_json::{Value, json};
use serde::Serialize;

use crate::history::Outcome;

pub fn reached(rest: Option<impl Serialize>) -> Result<Answer> {
    match rest {
        Some(rest) => data(&json!({ "rest": rest })),
        None => Ok(done()),
    }
}

pub fn restored(found: &Outcome, rest: impl FnOnce(&[Id]) -> Value) -> Result<Answer> {
    let mut told = json!({"restored": found.restored, "skipped": found.skipped});
    if !found.left.is_empty() || found.after.is_some() {
        told["rest"] = rest(&found.left);
    }
    data(&told)
}
