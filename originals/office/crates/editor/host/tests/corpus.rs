use acloud_editor::{DocumentEditor, Editor, EditorError, merge_package};
use serde_json::json;
use std::collections::BTreeMap;
use std::io::{Cursor, Read};
use std::path::PathBuf;

const MARKER: &str = "QQEDITEDQQ";

fn corpus() -> Vec<PathBuf> {
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../office/tests/corpus/docx");
    let mut files: Vec<PathBuf> = std::fs::read_dir(root)
        .map(|dir| dir.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    files.retain(|p| p.extension().is_some_and(|e| e == "docx"));
    files.sort();
    files
}

fn parts(bytes: &[u8]) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let mut found = BTreeMap::new();
    for i in 0..zip.len() {
        let mut file = zip.by_index(i).map_err(|e| e.to_string())?;
        let entry = file.name().map_err(|e| e.to_string())?.into_owned();
        let mut data = Vec::new();
        file.read_to_end(&mut data).map_err(|e| e.to_string())?;
        found.insert(entry, data);
    }
    Ok(found)
}

fn count(parts: &BTreeMap<String, Vec<u8>>, name: &str, needle: &str) -> usize {
    parts
        .get(name)
        .map_or(0, |b| String::from_utf8_lossy(b).matches(needle).count())
}

fn media(parts: &BTreeMap<String, Vec<u8>>) -> usize {
    parts
        .keys()
        .filter(|n| n.starts_with("word/media/"))
        .count()
}

fn texts(parts: &BTreeMap<String, Vec<u8>>, name: &str) -> String {
    let xml = parts
        .get(name)
        .map(|b| String::from_utf8_lossy(b).into_owned())
        .unwrap_or_default();
    let mut out = String::new();
    let mut rest = xml.as_str();
    while let Some(start) = rest.find("<w:t") {
        rest = &rest[start + 4..];
        let Some(open_end) = rest.find('>') else {
            break;
        };
        let tag_rest = &rest[..open_end];
        if !(tag_rest.is_empty() || tag_rest.starts_with(' ')) {
            continue;
        }
        let body = &rest[open_end + 1..];
        let Some(close) = body.find("</w:t>") else {
            break;
        };
        out.push_str(&body[..close]);
        rest = &body[close..];
    }
    out
}

fn attrs(parts: &BTreeMap<String, Vec<u8>>, name: &str, tag: &str) -> Vec<Vec<String>> {
    let xml = parts
        .get(name)
        .map(|b| String::from_utf8_lossy(b).into_owned())
        .unwrap_or_default();
    let mut found = Vec::new();
    let mut rest = xml.as_str();
    while let Some(start) = rest.find(tag) {
        rest = &rest[start + tag.len()..];
        let Some(end) = rest.find('>') else { break };
        let mut each: Vec<String> = rest[..end]
            .split_whitespace()
            .filter(|a| a.contains('='))
            .map(|a| a.trim_end_matches('/').to_string())
            .collect();
        each.sort();
        found.push(each);
    }
    found
}

fn semantic(
    before: &BTreeMap<String, Vec<u8>>,
    after: &BTreeMap<String, Vec<u8>>,
    edited: bool,
) -> Vec<String> {
    let mut problems = Vec::new();
    let lost: Vec<&String> = before.keys().filter(|k| !after.contains_key(*k)).collect();
    if !lost.is_empty() {
        problems.push(format!("parts lost: {lost:?}"));
    }
    if media(before) != media(after) {
        problems.push(format!("media {} -> {}", media(before), media(after)));
    }
    for (name, data) in before.iter().filter(|(n, _)| n.starts_with("word/media/")) {
        if after.get(name) != Some(data) {
            problems.push(format!("{name} bytes changed"));
        }
    }
    for needle in [
        "<w:tbl>",
        "<w:drawing",
        "<w:sectPr",
        "<w:headerReference",
        "<w:footerReference",
        "<w:commentRangeStart",
        "<w:hyperlink",
        "<w:bookmarkStart",
    ] {
        let (a, b) = (
            count(before, "word/document.xml", needle),
            count(after, "word/document.xml", needle),
        );
        if a != b {
            problems.push(format!("{needle}: {a} -> {b}"));
        }
    }
    for tag in ["<w:pgSz", "<w:pgMar"] {
        if attrs(before, "word/document.xml", tag) != attrs(after, "word/document.xml", tag) {
            problems.push(format!("page setup {tag} differs"));
        }
    }
    let marker = if edited { MARKER } else { "" };
    let body = texts(after, "word/document.xml");
    let original = texts(before, "word/document.xml");
    if body.replacen(marker, "", 1) != original {
        problems.push("body text differs".into());
    }
    problems.extend(story_problems(before, after));
    problems
}

fn story_problems(
    before: &BTreeMap<String, Vec<u8>>,
    after: &BTreeMap<String, Vec<u8>>,
) -> Vec<String> {
    let mut problems = Vec::new();
    let stories = |p: &BTreeMap<String, Vec<u8>>, prefix: &str| -> Vec<String> {
        let mut all: Vec<String> = p
            .keys()
            .filter(|n| n.starts_with(prefix) && n.ends_with(".xml"))
            .map(|n| texts(p, n))
            .collect();
        all.sort();
        all
    };
    for prefix in [
        "word/header",
        "word/footer",
        "word/comments.xml",
        "word/footnotes.xml",
        "word/endnotes.xml",
    ] {
        let (a, b) = (stories(before, prefix), stories(after, prefix));
        if a != b {
            problems.push(format!("{prefix}: texts {a:?} -> {b:?}"));
        }
    }
    for (name, tag) in [
        ("word/styles.xml", "<w:style "),
        ("word/numbering.xml", "<w:abstractNum "),
        ("word/numbering.xml", "<w:num "),
        ("word/comments.xml", "<w:comment "),
    ] {
        let (a, b) = (count(before, name, tag), count(after, name, tag));
        if a != b {
            problems.push(format!("{name} {tag}: {a} -> {b}"));
        }
    }
    problems
}

fn check(path: &PathBuf) -> Result<Vec<String>, EditorError> {
    let original = std::fs::read(path).map_err(|e| EditorError::Open(e.to_string()))?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let before = parts(&original).map_err(EditorError::Open)?;

    let mut idle = DocumentEditor::open(&name, &original)?;
    let merged = merge_package(&original, &idle.save("docx")?)?;
    let after = parts(&merged).map_err(EditorError::Save)?;
    let mut problems: Vec<String> = semantic(&before, &after, false)
        .into_iter()
        .map(|p| format!("unedited: {p}"))
        .collect();
    problems.extend(edited_problems(&name, &original, &before)?);
    Ok(problems)
}

fn edited_problems(
    name: &str,
    original: &[u8],
    before: &BTreeMap<String, Vec<u8>>,
) -> Result<Vec<String>, EditorError> {
    let mut problems = Vec::new();
    let mut editor = DocumentEditor::open(name, original)?;
    let outline = editor.outline();
    let Some(index) = outline
        .iter()
        .position(|t| !t.starts_with("<table") && !t.is_empty())
    else {
        return Ok(problems);
    };
    let end = outline[index].len();
    editor.run(
        "caret.set",
        json!({"pos": {"story": "body", "path": [index], "off": end}}),
    )?;
    editor.run("text.insert", json!({"text": MARKER}))?;
    let merged = merge_package(original, &editor.save("docx")?)?;
    let edited = parts(&merged).map_err(EditorError::Save)?;
    problems.extend(
        semantic(before, &edited, true)
            .into_iter()
            .map(|p| format!("edited: {p}")),
    );
    let reopened = DocumentEditor::open(name, &merged)?;
    let mut found = reopened.outline();
    let marked = found
        .get(index)
        .is_some_and(|t| t.matches(MARKER).count() == 1);
    if let Some(t) = found.get_mut(index) {
        *t = t.replacen(MARKER, "", 1);
    }
    if found != outline || !marked {
        problems.push("text after reopening differs from the original plus the edit".into());
    }
    Ok(problems)
}

#[test]
fn every_corpus_document_keeps_its_package_through_open_edit_and_merge_save() {
    let files = corpus();
    assert!(files.len() >= 26, "{} corpus files", files.len());
    let mut failures = Vec::new();
    for path in &files {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        match check(path) {
            Ok(problems) if problems.is_empty() => {}
            Ok(problems) => failures.push(format!("{name}: {problems:?}")),
            Err(error) => failures.push(format!("{name}: error {error}")),
        }
    }
    assert!(
        failures.is_empty(),
        "{} files fail: {failures:?}",
        failures.len()
    );
}
