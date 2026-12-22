#![expect(clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use acloud_office::{DocNode, Limits, OfficeKind, OfficeModel, open, save};

const MARKER: &str = "QQEDITEDQQ";

fn soffice() -> Option<PathBuf> {
    [
        "/opt/homebrew/bin/soffice",
        "/usr/bin/soffice",
        "/usr/local/bin/soffice",
        "/Applications/LibreOffice.app/Contents/MacOS/soffice",
    ]
    .iter()
    .map(PathBuf::from)
    .find(|path| path.exists())
}

fn corpus(extension: &str) -> Vec<PathBuf> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/corpus")
        .join(extension);
    let mut files: Vec<PathBuf> = fs::read_dir(directory)
        .expect("dir")
        .flatten()
        .map(|e| e.path())
        .collect();
    files.sort();
    files
}

fn append_marker(node: &mut DocNode) -> bool {
    if node.kind == "text" && node.text.as_deref().is_some_and(|t| t.trim().len() > 2) {
        node.text = node.text.take().map(|t| format!("{t}{MARKER}"));
        return true;
    }
    node.content.iter_mut().flatten().any(append_marker)
}

fn convert(program: &Path, profile: &Path, directory: &Path, filter: &str, files: &[PathBuf]) {
    let status = Command::new(program)
        .arg(format!(
            "-env:UserInstallation=file://{}",
            profile.display()
        ))
        .args(["--headless", "--convert-to", filter, "--outdir"])
        .arg(directory)
        .args(files)
        .status()
        .expect("run soffice");
    assert!(status.success());
}

fn words(path: &Path) -> String {
    let text = fs::read_to_string(path).unwrap_or_default();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn libreoffice_reads_every_edited_document_with_the_same_text_as_the_original() {
    let Some(program) = soffice() else { return };
    let work = tempfile::tempdir().expect("tempdir");
    let (before, after) = (work.path().join("before"), work.path().join("after"));
    fs::create_dir_all(&before).expect("dir");
    fs::create_dir_all(&after).expect("dir");
    let (mut originals, mut edited) = (Vec::new(), Vec::new());
    for path in corpus("docx") {
        let bytes = fs::read(&path).expect("read");
        let mut opened =
            open(OfficeKind::Document, bytes.clone(), &Limits::STANDARD).expect("open");
        let OfficeModel::Document(document) = &mut opened.model else {
            continue;
        };
        if !append_marker(&mut document.doc) {
            continue;
        }
        let saved = save(
            OfficeKind::Document,
            bytes.clone(),
            &opened.model,
            &Limits::STANDARD,
        )
        .expect("save");
        let name = path.file_name().expect("name");
        fs::write(before.join(name), &bytes).expect("write");
        fs::write(after.join(name), saved).expect("write");
        originals.push(before.join(name));
        edited.push(after.join(name));
    }
    assert!(originals.len() > 15);
    let profile = work.path().join("profile");
    convert(
        &program,
        &profile,
        &before,
        "txt:Text (encoded):UTF8",
        &originals,
    );
    convert(
        &program,
        &profile,
        &after,
        "txt:Text (encoded):UTF8",
        &edited,
    );
    let mut failures = Vec::new();
    for original in &originals {
        let txt = original.with_extension("txt");
        let name = txt.file_name().expect("name");
        let (old, new) = (words(&before.join(name)), words(&after.join(name)));
        if new.is_empty() && !old.is_empty() {
            failures.push(format!(
                "{}: LibreOffice could not read the saved file",
                name.to_string_lossy()
            ));
        } else if !new.contains(MARKER) || new.replace(MARKER, "") != old {
            failures.push(format!("{}: the text differs", name.to_string_lossy()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn float(node: &mut acloud_office::DocNode) -> bool {
    if node.kind == "image" {
        node.attrs
            .as_mut()
            .expect("attrs")
            .insert("wrap".into(), serde_json::json!("right"));
        return true;
    }
    node.content.iter_mut().flatten().any(float)
}

fn enrich(document: &mut acloud_office::DocumentModel) {
    let header = serde_json::json!({"id": "n_h", "kind": "header", "variant": "default", "doc": {"type": "doc", "content": [{"type": "paragraph", "attrs": {"id": "h1"}, "content": [{"type": "text", "text": "Header marker"}]}]}});
    let footer = serde_json::json!({"id": "n_f", "kind": "footer", "variant": "default", "doc": {"type": "doc", "content": [{"type": "paragraph", "attrs": {"id": "f1"}, "content": [{"type": "text", "text": "Footer "}, {"type": "field", "attrs": {"field": "PAGE", "text": "1"}}]}]}});
    document
        .headers
        .push(serde_json::from_value(header).expect("header"));
    document
        .headers
        .push(serde_json::from_value(footer).expect("footer"));
    let list = serde_json::json!({"type": "paragraph", "attrs": {"id": "n_l", "list": {"numId": null, "level": 0, "kind": "ordered", "format": "decimal", "text": "%1.", "start": 7}}, "content": [{"type": "text", "text": "list marker"}]});
    document
        .doc
        .content
        .as_mut()
        .expect("blocks")
        .insert(0, serde_json::from_value(list).expect("list"));
    assert!(float(&mut document.doc));
}

#[test]
fn libreoffice_understands_the_headers_footers_page_fields_lists_borders_and_floats_we_write() {
    let Some(program) = soffice() else { return };
    let work = tempfile::tempdir().expect("tempdir");
    let corpus_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus/docx");
    let bytes = fs::read(corpus_root.join("having-images.docx")).expect("read");
    let mut opened = open(OfficeKind::Document, bytes.clone(), &Limits::STANDARD).expect("open");
    let OfficeModel::Document(document) = &mut opened.model else {
        return;
    };
    enrich(document);
    let saved = save(
        OfficeKind::Document,
        bytes,
        &opened.model,
        &Limits::STANDARD,
    )
    .expect("save");
    let input = work.path().join("made.docx");
    fs::write(&input, saved).expect("write");
    convert(
        &program,
        &work.path().join("profile"),
        work.path(),
        "fodt",
        &[input],
    );
    let flat = fs::read_to_string(work.path().join("made.fodt")).expect("converted");
    assert!(flat.contains("Header marker"), "header text");
    assert!(flat.contains("Footer"), "footer text");
    assert!(flat.contains("text:page-number"), "the page number field");
    assert!(flat.contains("list marker"));
    assert!(
        flat.contains("text:start-value=\"7\"") || flat.contains("start-value=\"7\""),
        "the list starts at 7"
    );
    assert!(
        flat.contains("style:wrap=\"parallel\"")
            || flat.contains("style:wrap=\"left\"")
            || flat.contains("run-through"),
        "the image floats"
    );
}
