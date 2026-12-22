use std::process::ExitCode;

use acloud_office::{Limits, OfficeError, OfficeKind, frame_open, frame_saved, open, save};
use acloud_sandbox::{Failure, serve};

const SANDBOX: acloud_sandbox::Limits = acloud_sandbox::Limits {
    cpu_seconds: 25,
    address_space_bytes: 3 * 1024 * 1024 * 1024,
};

fn failure(error: &OfficeError) -> Failure {
    Failure {
        code: error.code(),
        message: error.to_string(),
    }
}

fn read_all(limit: u64) -> Result<Vec<u8>, OfficeError> {
    acloud_sandbox::read_limited(limit)?
        .ok_or_else(|| OfficeError::Limit("the input is too large".into()))
}

fn reopen(kind: OfficeKind, file: &[u8], limits: &Limits) -> Option<Vec<u8>> {
    let framed = frame_open(open(kind, file.to_vec(), limits).ok()?).ok()?;
    (framed.len() as u64 <= limits.max_model_bytes).then_some(framed)
}

fn run(arguments: &[String]) -> Result<Vec<u8>, OfficeError> {
    let limits = Limits::STANDARD;
    let [command, kind] = arguments else {
        return Err(OfficeError::Model(
            "usage: acloud-office <open|save|blank> <kind>".into(),
        ));
    };
    let kind =
        OfficeKind::from_argument(kind).ok_or_else(|| OfficeError::Model("unknown kind".into()))?;
    match command.as_str() {
        "open" => {
            let opened = open(kind, read_all(limits.max_source_bytes)?, &limits)?;
            let framed = frame_open(opened)?;
            if framed.len() as u64 > limits.max_model_bytes {
                return Err(OfficeError::Limit("the model is too large".into()));
            }
            Ok(framed)
        }
        "save" => {
            let input = read_all(limits.max_source_bytes + limits.max_model_bytes + 8)?;
            let (head, body) = input
                .split_at_checked(8)
                .ok_or_else(|| OfficeError::Model("no header".into()))?;
            let length = u64::from_be_bytes(
                head.try_into()
                    .map_err(|_| OfficeError::Model("header".into()))?,
            ) as usize;
            let (model, original) = body
                .split_at_checked(length)
                .ok_or_else(|| OfficeError::Model("short input".into()))?;
            let model =
                serde_json::from_slice(model).map_err(|e| OfficeError::Model(e.to_string()))?;
            let file = save(kind, original.to_vec(), &model, &limits)?;
            let opened = reopen(kind, &file, &limits);
            Ok(frame_saved(&file, opened.as_deref()))
        }
        "blank" => acloud_office::blank_file(kind),
        _ => Err(OfficeError::Model("unknown command".into())),
    }
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    serve(SANDBOX, &[], || {
        run(&arguments).map_err(|error| failure(&error))
    })
}
