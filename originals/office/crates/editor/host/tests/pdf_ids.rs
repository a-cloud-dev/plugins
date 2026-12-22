#![cfg(feature = "pdf")]

use acloud_editor::{Editor, EditorError, PdfEditor};
use serde_json::{Value, json};

type Check = Result<(), EditorError>;

fn op(seq: i64, author: &str, command: &str, params: Value) -> acloud_editor::CommittedOp {
    acloud_editor::CommittedOp {
        seq,
        base_seq: 0,
        author: author.into(),
        name: String::new(),
        command: command.into(),
        params,
    }
}

fn history() -> Vec<acloud_editor::CommittedOp> {
    vec![
        op(
            1,
            "alice",
            "annot.note",
            json!({"page": 0, "x": 90, "y": 90, "text": "first", "time": 1_700_000_000, "@id": "alice-1"}),
        ),
        op(
            2,
            "alice",
            "annot.rectangle",
            json!({"page": 0, "rect": [60, 200, 200, 240], "time": 1_700_000_100, "@id": "alice-2"}),
        ),
        op(
            3,
            "bob",
            "annot.contents",
            json!({"@ref": "alice-1", "text": "edited by bob", "time": 1_700_000_200}),
        ),
        op(
            4,
            "bob",
            "annot.delete",
            json!({"@ref": "alice-2", "time": 1_700_000_300}),
        ),
        op(
            5,
            "bob",
            "annot.oval",
            json!({"page": 0, "rect": [100, 400, 180, 460], "time": 1_700_000_400, "@id": "bob-1"}),
        ),
    ]
}

fn replayed(source: &[u8]) -> Result<Vec<u8>, EditorError> {
    let mut e = PdfEditor::open("report.pdf", source)?;
    for entry in history() {
        e.apply_committed(&entry)?;
    }
    e.save("pdf")
}

#[test]
fn a_comment_created_edited_and_deleted_by_other_authors_ends_byte_identical_on_every_replica_and_after_a_reopen()
-> Check {
    let session = pdfcraft_engine::Session::new();
    let bytes = session
        .create_from_text(
            "Quarterly",
            "Quarterly report\nAlpha beta gamma delta\nOmega",
        )
        .map_err(|e| EditorError::Open(e.to_string()))?;
    let source = bytes.as_ref();
    let (first, second, third) = (replayed(source)?, replayed(source)?, replayed(source)?);
    assert_eq!(first, second);
    assert_eq!(second, third);
    let mut reopened = PdfEditor::open("report.pdf", &first)?;
    let items = reopened.view(&json!({}))?["annotations"].clone();
    let texts: Vec<&str> = items
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| a["contents"].as_str())
        .collect();
    assert_eq!(texts, ["edited by bob"]);
    assert_eq!(items.as_array().map(Vec::len), Some(2));
    reopened.apply_committed(&op(
        6,
        "carol",
        "annot.delete",
        json!({"@ref": "bob-1", "time": 1_700_000_500}),
    ))?;
    assert_eq!(
        reopened.view(&json!({}))?["annotations"]
            .as_array()
            .map(Vec::len),
        Some(1)
    );
    Ok(())
}
