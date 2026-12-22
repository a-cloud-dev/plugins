use std::path::{Path, PathBuf};

use acloud_editor_protocol::{CHECKPOINT, CHILD_BINARY, Op, checkpoint_prefix};
use acloud_sandbox::Job;

use crate::OfficeKind;
use crate::child::run;
use crate::error::{OfficeError, Result};

pub const EDITOR_BINARY: &str = CHILD_BINARY;

pub fn editor_program() -> Result<PathBuf> {
    Ok(acloud_sandbox::child_program(EDITOR_BINARY)?)
}

fn tag(kind: OfficeKind) -> &'static str {
    match kind {
        OfficeKind::Document => "document",
        OfficeKind::Spreadsheet => "spreadsheet",
        OfficeKind::Presentation => "presentation",
        OfficeKind::Pdf => "pdf",
    }
}

pub async fn checkpoint_in_child(
    program: &Path,
    kind: OfficeKind,
    original: &Path,
    ops: &[Op],
) -> Result<Vec<u8>> {
    let prefix = checkpoint_prefix(ops).map_err(|e| OfficeError::Model(e.to_string()))?;
    run(
        program,
        Job {
            arguments: vec![CHECKPOINT.to_owned(), tag(kind).to_owned()],
            prefix,
            input: Some(original),
        },
    )
    .await
}
