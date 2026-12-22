#![expect(clippy::expect_used)]

use std::fs;
use std::path::Path;

use acloud_office::{
    Limits, OfficeError, OfficeKind, OfficeModel, Package, blank_file, open, save,
};

fn corpus(name: &str) -> Vec<u8> {
    fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/corpus")
            .join(name),
    )
    .expect("read")
}

fn patched(bytes: Vec<u8>, part: &str, change: impl Fn(String) -> String) -> Vec<u8> {
    let mut package = Package::open(bytes, Limits::STANDARD).expect("package");
    let text = package.read_text(part).expect("part");
    package.set(part, change(text).into_bytes()).expect("set");
    package.write().expect("write")
}

#[test]
fn a_document_with_enforced_editing_restrictions_opens_read_only() {
    let plain = corpus("docx/doc-default.docx");
    assert!(
        open(OfficeKind::Document, plain.clone(), &Limits::STANDARD)
            .expect("open")
            .read_only
            .is_none()
    );
    let protected = patched(plain, "word/settings.xml", |xml| {
        xml.replacen(
            "<w:zoom",
            "<w:documentProtection w:edit=\"readOnly\" w:enforcement=\"1\"/><w:zoom",
            1,
        )
    });
    let opened = open(OfficeKind::Document, protected, &Limits::STANDARD).expect("open");
    assert!(
        opened
            .read_only
            .as_deref()
            .is_some_and(|m| m.contains("protected")),
        "{:?}",
        opened.read_only
    );
}

#[test]
fn a_protected_sheet_or_workbook_opens_read_only() {
    let plain = corpus("xlsx/format01.xlsx");
    assert!(
        open(OfficeKind::Spreadsheet, plain.clone(), &Limits::STANDARD)
            .expect("open")
            .read_only
            .is_none()
    );
    let sheet = patched(plain.clone(), "xl/worksheets/sheet1.xml", |xml| {
        xml.replacen(
            "</sheetData>",
            "</sheetData><sheetProtection sheet=\"1\" objects=\"1\"/>",
            1,
        )
    });
    assert!(
        open(OfficeKind::Spreadsheet, sheet, &Limits::STANDARD)
            .expect("open")
            .read_only
            .is_some()
    );
    let book = patched(plain, "xl/workbook.xml", |xml| {
        xml.replacen(
            "<sheets>",
            "<workbookProtection lockStructure=\"1\"/><sheets>",
            1,
        )
    });
    assert!(
        open(OfficeKind::Spreadsheet, book, &Limits::STANDARD)
            .expect("open")
            .read_only
            .is_some()
    );
}

#[test]
fn a_sheet_with_rows_out_of_order_cannot_be_kept_and_is_refused_instead_of_rewritten() {
    let broken = patched(
        corpus("xlsx/format01.xlsx"),
        "xl/worksheets/sheet1.xml",
        |xml| xml.replacen("<row r=\"1\"", "<row r=\"9\"", 1),
    );
    let result = open(OfficeKind::Spreadsheet, broken, &Limits::STANDARD);
    assert!(matches!(result, Err(OfficeError::Package(_))), "{result:?}");
}

#[test]
fn blank_files_open_edit_and_save() {
    let kind = OfficeKind::Document;
    let bytes = blank_file(kind).expect("blank");
    let opened = open(kind, bytes.clone(), &Limits::STANDARD).expect("open");
    assert!(opened.read_only.is_none());
    let saved = save(kind, bytes, &opened.model, &Limits::STANDARD).expect("save");
    assert!(open(kind, saved, &Limits::STANDARD).is_ok());
    let bytes = blank_file(OfficeKind::Document).expect("blank");
    let mut opened = open(OfficeKind::Document, bytes.clone(), &Limits::STANDARD).expect("open");
    let OfficeModel::Document(document) = &mut opened.model else {
        panic!("kind")
    };
    document.doc.content.as_mut().expect("content")[0].content =
        Some(vec![acloud_office::DocNode {
            kind: "text".into(),
            text: Some("Hello".into()),
            ..Default::default()
        }]);
    let saved = save(
        OfficeKind::Document,
        bytes,
        &opened.model,
        &Limits::STANDARD,
    )
    .expect("save");
    let mut package = Package::open(saved, Limits::STANDARD).expect("package");
    assert!(
        package
            .read_text("word/document.xml")
            .expect("xml")
            .contains("Hello")
    );
}
