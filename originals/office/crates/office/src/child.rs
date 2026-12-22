use std::path::{Path, PathBuf};
use std::time::Duration;

use acloud_sandbox::{Budget, Job};

use crate::engine::split_saved;
use crate::error::{OfficeError, Result};
use crate::model::OfficeKind;

pub const CHILD_BINARY: &str = "acloud-office";
const BUDGET: Budget = Budget {
    timeout: Duration::from_secs(30),
    max_output_bytes: 160 * 1024 * 1024,
};

pub fn child_program() -> Result<PathBuf> {
    Ok(acloud_sandbox::child_program(CHILD_BINARY)?)
}

pub async fn run(program: &Path, job: Job<'_>) -> Result<Vec<u8>> {
    let done = acloud_sandbox::run(program, job, &BUDGET).await?;
    if done.status.success() {
        Ok(done.stdout)
    } else {
        Err(failure(
            &String::from_utf8_lossy(&done.stderr),
            &done.status.to_string(),
        ))
    }
}

fn failure(errors: &str, status: &str) -> OfficeError {
    match acloud_sandbox::parse_failure(errors) {
        Some((code, message)) => OfficeError::from_code(code, message),
        None => OfficeError::Child(format!("{status} {}", acloud_sandbox::first_line(errors))),
    }
}

fn kind_args(command: &str, kind: OfficeKind) -> Vec<String> {
    vec![command.to_owned(), kind.argument().to_owned()]
}

pub async fn open_in_child(program: &Path, kind: OfficeKind, input: &Path) -> Result<Vec<u8>> {
    run(
        program,
        Job {
            arguments: kind_args("open", kind),
            prefix: Vec::new(),
            input: Some(input),
        },
    )
    .await
}

pub struct Saved {
    pub file: Vec<u8>,
    pub opened: Option<Vec<u8>>,
}

pub async fn save_in_child(
    program: &Path,
    kind: OfficeKind,
    original: &Path,
    model_json: &[u8],
) -> Result<Saved> {
    let mut prefix = (model_json.len() as u64).to_be_bytes().to_vec();
    prefix.extend_from_slice(model_json);
    let output = run(
        program,
        Job {
            arguments: kind_args("save", kind),
            prefix,
            input: Some(original),
        },
    )
    .await?;
    let (file, opened) = split_saved(&output)?;
    Ok(Saved {
        file: file.to_vec(),
        opened: opened.map(<[u8]>::to_vec),
    })
}

pub async fn blank_in_child(program: &Path, kind: OfficeKind) -> Result<Vec<u8>> {
    run(
        program,
        Job {
            arguments: kind_args("blank", kind),
            prefix: Vec::new(),
            input: None,
        },
    )
    .await
}
