#![expect(clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};

use acloud_office::{Limits, OfficeKind, OfficeModel, Package, open, save, semantic_eq};

fn corpus(extension: &str) -> Vec<PathBuf> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/corpus")
        .join(extension);
    let mut files: Vec<PathBuf> = fs::read_dir(directory)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|e| e.to_str()) == Some(extension))
        .collect();
    files.sort();
    files
}

fn kind_of(extension: &str) -> OfficeKind {
    OfficeKind::of_name(&format!("x.{extension}")).expect("kind")
}

fn parts(bytes: Vec<u8>) -> Vec<(String, Vec<u8>)> {
    let mut package = Package::open(bytes, Limits::STANDARD).expect("package");
    let mut names = package.names();
    names.sort();
    names
        .into_iter()
        .map(|name| {
            let bytes = package.read(&name).expect("part");
            (name, bytes)
        })
        .collect()
}

fn differences(before: &[u8], after: &[u8]) -> Vec<String> {
    let (left, right) = (parts(before.to_vec()), parts(after.to_vec()));
    let mut found = Vec::new();
    let names: Vec<&String> = left.iter().map(|(n, _)| n).collect();
    let other: Vec<&String> = right.iter().map(|(n, _)| n).collect();
    if names != other {
        found.push(format!("part list differs: {names:?} vs {other:?}"));
        return found;
    }
    for ((name, a), (_, b)) in left.iter().zip(&right) {
        if a == b {
            continue;
        }
        let same = std::str::from_utf8(a)
            .ok()
            .zip(std::str::from_utf8(b).ok())
            .is_some_and(|(x, y)| semantic_eq(x, y));
        if !same {
            found.push(format!("part {name} changed"));
        }
    }
    found
}

fn unchanged_round_trip(extension: &str) {
    let mut failures = Vec::new();
    let mut opened_count = 0;
    for path in corpus(extension) {
        let bytes = fs::read(&path).expect("read");
        let kind = kind_of(extension);
        let opened = match open(kind, bytes.clone(), &Limits::STANDARD) {
            Ok(opened) => opened,
            Err(error) => {
                failures.push(format!("{}: open failed: {error}", path.display()));
                continue;
            }
        };
        opened_count += 1;
        match save(kind, bytes.clone(), &opened.model, &Limits::STANDARD) {
            Ok(saved) => {
                for difference in differences(&bytes, &saved) {
                    failures.push(format!("{}: {difference}", path.display()));
                }
            }
            Err(error) => failures.push(format!("{}: save failed: {error}", path.display())),
        }
    }
    assert!(opened_count > 0, "no corpus files for {extension}");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn documents_save_unchanged_without_loss() {
    unchanged_round_trip("docx");
}

#[test]
fn saving_unchanged_documents_keeps_every_part_byte_for_byte() {
    for path in corpus("docx") {
        let bytes = fs::read(&path).expect("read");
        let opened = open(OfficeKind::Document, bytes.clone(), &Limits::STANDARD).expect("open");
        let saved = save(
            OfficeKind::Document,
            bytes.clone(),
            &opened.model,
            &Limits::STANDARD,
        )
        .expect("save");
        let (before, after) = (parts(bytes), parts(saved));
        let changed: Vec<&String> = before
            .iter()
            .zip(&after)
            .filter(|(a, b)| a != b)
            .map(|(a, _)| &a.0)
            .collect();
        assert!(
            changed.is_empty() && before.len() == after.len(),
            "{}: {changed:?}",
            path.display()
        );
    }
}

fn first_text(node: &acloud_office::DocNode) -> Option<*const acloud_office::DocNode> {
    if node.kind == "text" && node.text.as_deref().is_some_and(|t| t.len() > 2) {
        return Some(node);
    }
    node.content.iter().flatten().find_map(first_text)
}

fn edit_first_text(model: &mut OfficeModel, marker: &str) -> Option<String> {
    let OfficeModel::Document(document) = model else {
        return None;
    };
    let pointer = first_text(&document.doc)? as *mut acloud_office::DocNode;
    let _ = pointer;
    fn walk(node: &mut acloud_office::DocNode, marker: &str) -> Option<String> {
        if node.kind == "text" && node.text.as_deref().is_some_and(|t| t.len() > 2) {
            let old = node.text.clone()?;
            node.text = Some(format!("{old}{marker}"));
            return Some(old);
        }
        node.content
            .iter_mut()
            .flatten()
            .find_map(|child| walk(child, marker))
    }
    walk(&mut document.doc, marker)
}

#[test]
fn changing_one_text_changes_nothing_else() {
    let marker = "QQEDITEDQQ";
    let mut edited = 0;
    for path in corpus("docx") {
        let bytes = fs::read(&path).expect("read");
        let mut opened =
            open(OfficeKind::Document, bytes.clone(), &Limits::STANDARD).expect("open");
        let Some(old) = edit_first_text(&mut opened.model, marker) else {
            continue;
        };
        let saved = save(
            OfficeKind::Document,
            bytes.clone(),
            &opened.model,
            &Limits::STANDARD,
        )
        .expect("save");
        let (before, after) = (parts(bytes), parts(saved));
        assert_eq!(before.len(), after.len(), "{}", path.display());
        for ((name, a), (_, b)) in before.iter().zip(&after) {
            if name.ends_with("document.xml") && !name.contains("header") {
                let text = String::from_utf8(b.clone()).expect("utf8");
                assert!(text.contains(marker), "{}: edit missing", path.display());
                let reverted = text.replace(&format!("{old}{marker}"), &old);
                assert!(
                    semantic_eq(std::str::from_utf8(a).expect("utf8"), &reverted),
                    "{}: more than the text changed",
                    path.display()
                );
            } else {
                assert_eq!(a, b, "{}: {name} changed", path.display());
            }
        }
        edited += 1;
    }
    assert!(edited > 10, "only {edited} files edited");
}

fn count(node: &acloud_office::DocNode, totals: &mut (u64, u64, u64)) {
    match node.kind.as_str() {
        "paragraph" | "heading" | "table" => totals.0 += 1,
        "opaqueBlock" => totals.1 += 1,
        "opaqueInline" => totals.2 += 1,
        _ => {}
    }
    for child in node.content.iter().flatten() {
        count(child, totals);
    }
}

#[test]
fn most_document_content_is_mapped_not_opaque() {
    let mut totals = (0, 0, 0);
    for path in corpus("docx") {
        let bytes = fs::read(&path).expect("read");
        let opened = open(OfficeKind::Document, bytes, &Limits::STANDARD).expect("open");
        let OfficeModel::Document(document) = opened.model else {
            continue;
        };
        let mut local = (0, 0, 0);
        count(&document.doc, &mut local);
        println!(
            "{}: mapped {} opaque blocks {} opaque inlines {}",
            path.display(),
            local.0,
            local.1,
            local.2
        );
        totals = (totals.0 + local.0, totals.1 + local.1, totals.2 + local.2);
    }
    println!(
        "total mapped {} opaque blocks {} opaque inlines {}",
        totals.0, totals.1, totals.2
    );
    assert!(
        totals.1 * 10 <= totals.0,
        "too many blocks fell back to placeholders"
    );
}

fn find_tables<'a>(node: &'a acloud_office::DocNode, out: &mut Vec<&'a acloud_office::DocNode>) {
    if node.kind == "table" {
        out.push(node);
    }
    for child in node.content.iter().flatten() {
        find_tables(child, out);
    }
}

#[test]
fn vertically_merged_cells_map_to_rowspan_and_survive_edits() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus/docx/lo-report.docx");
    let bytes = fs::read(path).expect("read");
    let mut opened = open(OfficeKind::Document, bytes.clone(), &Limits::STANDARD).expect("open");
    let OfficeModel::Document(document) = &mut opened.model else {
        panic!("kind")
    };
    let id = merged_table_id(&document.doc);
    let mut found = false;
    edit(&mut document.doc, &id, &mut found);
    assert!(found);
    let saved = save(
        OfficeKind::Document,
        bytes.clone(),
        &opened.model,
        &Limits::STANDARD,
    )
    .expect("save");
    let mut package = Package::open(saved.clone(), Limits::STANDARD).expect("package");
    let xml = package.read_text("word/document.xml").expect("xml");
    assert_eq!(
        xml.matches("w:val=\"continue\"").count() + xml.matches("<w:vMerge/>").count(),
        1,
        "only the second merge remains"
    );
    let reopened = open(OfficeKind::Document, saved, &Limits::STANDARD).expect("reopen");
    let OfficeModel::Document(reopened) = reopened.model else {
        panic!("kind")
    };
    let mut again = Vec::new();
    find_tables(&reopened.doc, &mut again);
    assert!(
        again
            .iter()
            .any(|t| format!("{t:?}").contains("Now one row"))
    );
}

fn merged_table_id(doc: &acloud_office::DocNode) -> String {
    let mut tables = Vec::new();
    find_tables(doc, &mut tables);
    let spanning: Vec<_> = tables
        .iter()
        .filter(|t| {
            t.content
                .iter()
                .flatten()
                .flat_map(|r| r.content.iter().flatten())
                .any(|c| {
                    c.attrs
                        .as_ref()
                        .and_then(|a| a.get("rowspan"))
                        .and_then(|v| v.as_u64())
                        == Some(2)
                })
        })
        .collect();
    assert_eq!(
        spanning.len(),
        1,
        "the merged table must be mapped, not a placeholder"
    );
    spanning[0].attrs.as_ref().expect("attrs")["id"]
        .as_str()
        .expect("id")
        .to_owned()
}

fn edit(node: &mut acloud_office::DocNode, id: &str, found: &mut bool) {
    if node.kind == "table" && node.attrs.as_ref().and_then(|a| a["id"].as_str()) == Some(id) {
        let cell = &mut node.content.as_mut().expect("rows")[0]
            .content
            .as_mut()
            .expect("cells")[0];
        cell.attrs
            .as_mut()
            .expect("attrs")
            .insert("rowspan".into(), serde_json::json!(1));
        let text = &mut cell.content.as_mut().expect("blocks")[0]
            .content
            .as_mut()
            .expect("inlines")[0];
        text.text = Some("Now one row".into());
        *found = true;
    }
    for child in node.content.iter_mut().flatten() {
        edit(child, id, found);
    }
}
