#![expect(clippy::expect_used)]

use std::io::Write;
use std::process::{Command, Stdio};

use acloud_office::{
    Limits, OfficeKind, blank_file, frame_open, frame_saved, open, split_open, split_saved,
};

fn run_save(kind: OfficeKind, original: &[u8], model: &[u8]) -> Vec<u8> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_acloud-office"))
        .args(["save", kind.argument()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn");
    let mut input = (model.len() as u64).to_be_bytes().to_vec();
    input.extend_from_slice(model);
    input.extend_from_slice(original);
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(&input)
        .expect("write");
    let done = child.wait_with_output().expect("output");
    assert!(done.status.success());
    done.stdout
}

fn reading(framed: &[u8]) -> (String, serde_json::Value) {
    let (meta, model) = split_open(framed).expect("split");
    let meta = serde_json::to_string(&meta).expect("meta");
    (meta, serde_json::from_slice(model).expect("model json"))
}

#[test]
fn the_frame_of_a_saved_file_splits_back_into_the_file_and_its_reading() {
    let framed = frame_saved(b"file bytes", Some(b"meta\nmodel"));
    let (file, opened) = split_saved(&framed).expect("split");
    assert_eq!(file, b"file bytes");
    assert_eq!(opened, Some(&b"meta\nmodel"[..]));

    let bare = frame_saved(b"file bytes", None);
    assert_eq!(split_saved(&bare).expect("split").1, None);
    assert!(split_saved(&bare[..4]).is_err());
    assert!(split_saved(&bare[..12]).is_err());
}

#[test]
fn the_converter_returns_the_saved_file_together_with_its_reading() {
    let limits = Limits::STANDARD;
    let kind = OfficeKind::Document;
    let original = blank_file(kind).expect("blank");
    let model = frame_open(open(kind, original.clone(), &limits).expect("open")).expect("frame");
    let (_, model_json) = split_open(&model).expect("split");

    let output = run_save(kind, &original, model_json);
    let (file, opened) = split_saved(&output).expect("saved frame");
    let again = frame_open(open(kind, file.to_vec(), &limits).expect("reopen")).expect("frame");
    assert_eq!(
        reading(opened.expect("the converter read its own result")),
        reading(&again),
        "the reading handed back equals opening the saved file afresh"
    );
}
