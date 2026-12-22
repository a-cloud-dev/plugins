use std::path::{Path, PathBuf};
use std::time::Duration;

use acloud_sandbox::{Budget, Job, frames};

use crate::error::{PdfError, Result};
use crate::job::{REPLY, REQUEST, Reply, Request};
use crate::limits::MAX_OUTPUT_BYTES;

pub const CHILD_BINARY: &str = "acloud-pdf";
const BUDGET: Budget = Budget {
    timeout: Duration::from_secs(30),
    max_output_bytes: MAX_OUTPUT_BYTES,
};

pub fn child_program() -> Result<PathBuf> {
    Ok(acloud_sandbox::child_program(CHILD_BINARY)?)
}

pub struct Finished {
    pub reply: Reply,
    pub files: Vec<(String, Vec<u8>)>,
}

impl Finished {
    pub fn file(&self, name: &str) -> Option<&[u8]> {
        self.files
            .iter()
            .find(|(candidate, _)| candidate == name)
            .map(|(_, body)| body.as_slice())
    }
}

fn failure(errors: &str, status: &str) -> PdfError {
    match acloud_sandbox::parse_failure(errors) {
        Some((code, message)) => PdfError::from_code(code, message),
        None => PdfError::Child(format!("{status} {}", acloud_sandbox::first_line(errors))),
    }
}

pub async fn run_job(
    program: &Path,
    request: &Request,
    files: &[(String, Vec<u8>)],
) -> Result<Finished> {
    let json = serde_json::to_vec(request).map_err(|error| PdfError::Child(error.to_string()))?;
    let mut frame_list: Vec<(&str, &[u8])> = vec![(REQUEST, &json)];
    frame_list.extend(
        files
            .iter()
            .map(|(name, body)| (name.as_str(), body.as_slice())),
    );
    let scratch = tempfile::tempdir()?;
    let done = acloud_sandbox::run(
        program,
        Job {
            arguments: vec![scratch.path().to_string_lossy().into_owned()],
            prefix: frames::encode(&frame_list),
            input: None,
        },
        &BUDGET,
    )
    .await?;
    if !done.status.success() {
        return Err(failure(
            &String::from_utf8_lossy(&done.stderr),
            &done.status.to_string(),
        ));
    }
    let mut reply = None;
    let mut out = Vec::new();
    let decoded =
        frames::decode(&done.stdout).map_err(|_| PdfError::Child("the reply is damaged".into()))?;
    for (name, body) in decoded {
        if name == REPLY {
            reply = Some(
                serde_json::from_slice(body).map_err(|error| PdfError::Child(error.to_string()))?,
            );
        } else {
            out.push((name, body.to_vec()));
        }
    }
    Ok(Finished {
        reply: reply.ok_or_else(|| PdfError::Child("no reply".into()))?,
        files: out,
    })
}
