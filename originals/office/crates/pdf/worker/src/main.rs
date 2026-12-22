use std::path::PathBuf;
use std::process::ExitCode;

use acloud_pdf::{MAX_INPUT_BYTES, PdfError};
use acloud_sandbox::{Failure, serve};

const SANDBOX: acloud_sandbox::Limits = acloud_sandbox::Limits {
    cpu_seconds: 25,
    address_space_bytes: 4 * 1024 * 1024 * 1024,
};

mod engine;

fn failure(error: &PdfError) -> Failure {
    Failure {
        code: error.code(),
        message: error.to_string(),
    }
}

fn main() -> ExitCode {
    let Some(scratch) = std::env::args_os().nth(1).map(PathBuf::from) else {
        return serve(SANDBOX, &[], || {
            Err(failure(&PdfError::Child(
                "usage: acloud-pdf <folder>".into(),
            )))
        });
    };
    serve(SANDBOX, &[&scratch], || {
        let input = acloud_sandbox::read_limited(MAX_INPUT_BYTES * 2)
            .map_err(|error| failure(&error.into()))?
            .ok_or_else(|| failure(&PdfError::Limit("the input is too large".into())))?;
        engine::execute(&input, &scratch).map_err(|error| failure(&error))
    })
}
