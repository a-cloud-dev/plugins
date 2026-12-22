use acloud_editor::{CommittedOp, EditorError, Kind, merge_package, open};
use acloud_editor_protocol::{CHECKPOINT, CONVERT, PROBE, Probe, decode_checkpoint_input};
use acloud_sandbox::{Failure, Limits, read_limited, serve};
use std::process::ExitCode;

const SANDBOX: Limits = Limits {
    cpu_seconds: 25,
    address_space_bytes: 3 * 1024 * 1024 * 1024,
};
const MAX_INPUT: u64 = 256 * 1024 * 1024;

fn fail(code: &'static str, message: impl std::fmt::Display) -> Failure {
    Failure {
        code,
        message: message.to_string(),
    }
}

fn editor_failure(error: &EditorError) -> Failure {
    match error {
        EditorError::Open(m) => fail("package", m),
        EditorError::Refused(m)
        | EditorError::Command(m)
        | EditorError::Query(m)
        | EditorError::Unsupported(m) => fail("model", m),
        EditorError::Save(m) => fail("package", m),
    }
}

fn input() -> Result<Vec<u8>, Failure> {
    read_limited(MAX_INPUT)
        .map_err(|e| fail("io", e))?
        .ok_or_else(|| fail("limit", "the input is too large"))
}

fn kind_of(name: &str) -> Result<Kind, Failure> {
    Kind::parse(name).ok_or_else(|| fail("model", format!("unknown kind {name}")))
}

fn extension(kind: Kind) -> &'static str {
    match kind {
        Kind::Spreadsheet => "xlsx",
        Kind::Presentation => "pptx",
        Kind::Pdf => "pdf",
        Kind::Document => "docx",
    }
}

fn checkpoint(kind: Kind) -> Result<Vec<u8>, Failure> {
    let bytes = input()?;
    let (ops, original) = decode_checkpoint_input(&bytes).map_err(|e| fail("model", e))?;
    let mut editor = open(kind, &format!("document.{}", extension(kind)), original)
        .map_err(|e| editor_failure(&e))?;
    for op in ops {
        let op = CommittedOp {
            seq: op.seq,
            base_seq: op.base_seq,
            author: op.author,
            name: op.name,
            command: op.command,
            params: op.params,
        };
        editor
            .apply_committed(&op)
            .map_err(|e| editor_failure(&e))?;
    }
    let produced = editor
        .save(extension(kind))
        .map_err(|e| editor_failure(&e))?;
    if kind == Kind::Pdf {
        return Ok(produced);
    }
    merge_package(original, &produced).map_err(|e| editor_failure(&e))
}

fn convert(kind: Kind, format: &str) -> Result<Vec<u8>, Failure> {
    let bytes = input()?;
    let mut editor =
        open(kind, &format!("input.{format}"), &bytes).map_err(|e| editor_failure(&e))?;
    editor.save(format).map_err(|e| editor_failure(&e))
}

fn probe(kind: Kind, tag: &str) -> Result<Vec<u8>, Failure> {
    let bytes = input()?;
    let mut editor = open(kind, &format!("input.{}", extension(kind)), &bytes)
        .map_err(|e| editor_failure(&e))?;
    let view = editor
        .view(&serde_json::json!({}))
        .map_err(|e| editor_failure(&e))?;
    let report = Probe {
        kind: tag.to_string(),
        pages: view["pages"].as_array().map_or(0, Vec::len),
        words: editor.state()["words"].as_u64().unwrap_or(0),
        commands: editor.commands().len(),
    };
    serde_json::to_vec(&report).map_err(|e| fail("model", e))
}

fn run(arguments: &[String]) -> Result<Vec<u8>, Failure> {
    match arguments {
        [command, kind] if command == CHECKPOINT => checkpoint(kind_of(kind)?),
        [command, kind] if command == PROBE => probe(kind_of(kind)?, kind),
        [command, kind, format] if command == CONVERT => convert(kind_of(kind)?, format),
        _ => Err(fail(
            "model",
            "usage: acloud-editor <checkpoint|probe> <kind> | convert <kind> <format>",
        )),
    }
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    serve(SANDBOX, &[], || run(&arguments))
}
