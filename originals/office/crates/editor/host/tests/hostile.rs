use acloud_editor::{DocumentEditor, Editor};
use serde_json::json;
use std::io::{Cursor, Write};

const TYPES: &str = r#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#;
const ROOT: &str = r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;

fn try_zip(parts: &[(String, Vec<u8>)]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, data) in parts {
        writer.start_file(name.as_str(), options)?;
        writer.write_all(data)?;
    }
    Ok(writer.finish()?.into_inner())
}

fn zip(parts: &[(String, Vec<u8>)]) -> Vec<u8> {
    try_zip(parts).unwrap_or_default()
}

fn docx(body: &str) -> Vec<u8> {
    let document = format!(
        r#"<?xml version="1.0"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{body}</w:body></w:document>"#
    );
    zip(&[
        ("[Content_Types].xml".into(), TYPES.as_bytes().to_vec()),
        ("_rels/.rels".into(), ROOT.as_bytes().to_vec()),
        ("word/document.xml".into(), document.into_bytes()),
    ])
}

fn outcome(bytes: &[u8]) -> bool {
    DocumentEditor::open("hostile.docx", bytes).is_ok()
}

#[test]
fn a_zip_bomb_is_refused_or_bounded() {
    let big = vec![b' '; 400 * 1024 * 1024];
    let mut document = br#"<?xml version="1.0"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p/>"#.to_vec();
    document.extend_from_slice(&big);
    document.extend_from_slice(b"</w:body></w:document>");
    let bytes = zip(&[
        ("[Content_Types].xml".into(), TYPES.as_bytes().to_vec()),
        ("_rels/.rels".into(), ROOT.as_bytes().to_vec()),
        ("word/document.xml".into(), document),
    ]);
    assert!(bytes.len() < 4 * 1024 * 1024);
    outcome(&bytes);
}

#[test]
fn too_many_parts_do_not_hang() {
    let mut parts = vec![
        ("[Content_Types].xml".to_string(), TYPES.as_bytes().to_vec()),
        ("_rels/.rels".to_string(), ROOT.as_bytes().to_vec()),
        ("word/document.xml".to_string(), br#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p/></w:body></w:document>"#.to_vec()),
    ];
    parts.extend((0..60_000).map(|i| (format!("junk/{i}.bin"), vec![1])));
    outcome(&zip(&parts));
}

#[test]
fn entity_expansion_is_not_followed() {
    let lol = r#"<?xml version="1.0"?><!DOCTYPE d [<!ENTITY a "aaaaaaaaaa"><!ENTITY b "&a;&a;&a;&a;&a;&a;&a;&a;&a;&a;"><!ENTITY c "&b;&b;&b;&b;&b;&b;&b;&b;&b;&b;"><!ENTITY d "&c;&c;&c;&c;&c;&c;&c;&c;&c;&c;"><!ENTITY e "&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;">]><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>&e;&e;&e;&e;&e;&e;&e;&e;&e;&e;</w:t></w:r></w:p></w:body></w:document>"#;
    let bytes = zip(&[
        ("[Content_Types].xml".into(), TYPES.as_bytes().to_vec()),
        ("_rels/.rels".into(), ROOT.as_bytes().to_vec()),
        ("word/document.xml".into(), lol.as_bytes().to_vec()),
    ]);
    if let Ok(editor) = DocumentEditor::open("lol.docx", &bytes) {
        let total: usize = editor.outline().iter().map(String::len).sum();
        assert!(total < 1_000_000, "entities were expanded");
    }
}

#[test]
fn deep_nesting_does_not_overflow_the_stack() {
    let depth = 20_000;
    let body = format!(
        "{}<w:p/>{}",
        "<w:tbl><w:tr><w:tc>".repeat(depth),
        "</w:tc></w:tr></w:tbl>".repeat(depth)
    );
    let bytes = docx(&body);
    let handle = std::thread::Builder::new()
        .stack_size(2 * 1024 * 1024)
        .spawn(move || outcome(&bytes));
    assert!(handle.expect("thread").join().is_ok());
}

#[test]
fn part_names_that_escape_the_package_are_not_written_out() {
    let bytes = zip(&[
        ("[Content_Types].xml".into(), TYPES.as_bytes().to_vec()),
        ("_rels/.rels".into(), ROOT.as_bytes().to_vec()),
        ("word/document.xml".into(), br#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>x</w:t></w:r></w:p></w:body></w:document>"#.to_vec()),
        ("../../evil.txt".into(), b"evil".to_vec()),
        ("/abs/evil.txt".into(), b"evil".to_vec()),
    ]);
    assert!(
        !outcome(&bytes),
        "a package with escaping part names is refused"
    );
}

#[test]
fn a_document_with_enforced_editing_restrictions_is_not_editable() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../office/tests/corpus/docx/blk-paras-and-tables.docx"
    ))
    .expect("corpus");
    let mut zipped = zip::ZipArchive::new(Cursor::new(bytes)).expect("zip");
    let mut parts = Vec::new();
    for i in 0..zipped.len() {
        let mut file = zipped.by_index(i).expect("entry");
        let name = file.name().expect("name").into_owned();
        let mut data = Vec::new();
        std::io::Read::read_to_end(&mut file, &mut data).expect("read");
        if name == "word/settings.xml" {
            let text = String::from_utf8_lossy(&data).replace(
                "</w:settings>",
                r#"<w:documentProtection w:edit="readOnly" w:enforcement="1"/></w:settings>"#,
            );
            data = text.into_bytes();
        }
        parts.push((name, data));
    }
    let protected = zip(&parts);
    let mut editor = DocumentEditor::open("protected.docx", &protected).expect("open");
    editor
        .run(
            "caret.set",
            json!({"pos": {"story": "body", "path": [1], "off": 0}}),
        )
        .expect("caret");
    let attempt = editor.run("text.insert", json!({"text": "Z"}));
    assert!(attempt.is_err() || !attempt.is_ok_and(|o| o.changed));
}
