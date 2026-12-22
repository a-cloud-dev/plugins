use acloud_editor::{Editor, EditorError, Kind, open};
use serde_json::json;

type Check = Result<(), EditorError>;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../office/tests/corpus/docx"
);

fn corpus(name: &str) -> Result<Vec<u8>, EditorError> {
    std::fs::read(format!("{CORPUS}/{name}")).map_err(|e| EditorError::Open(format!("{name}: {e}")))
}

fn editor(name: &str) -> Result<Box<dyn Editor>, EditorError> {
    open(Kind::Document, name, &corpus(name)?)
}

const FIRST: &str = "blk-containing-table.docx";

fn words(e: &dyn Editor) -> u64 {
    e.state()["words"].as_u64().unwrap_or(0)
}

#[test]
fn opens_a_corpus_document_and_lists_commands() -> Check {
    let commands = editor(FIRST)?.commands();
    assert!(
        commands
            .iter()
            .any(|c| c.id == "format.bold" && c.replayable)
    );
    assert!(
        commands
            .iter()
            .any(|c| c.id == "caret.left" && c.local_only)
    );
    assert!(
        commands.iter().all(|c| !c.id.starts_with("file.")),
        "file commands are not offered to the browser"
    );
    Ok(())
}

#[test]
fn refuses_file_and_path_commands() -> Check {
    let mut e = editor(FIRST)?;
    assert!(matches!(
        e.run("file.save", json!({})),
        Err(EditorError::Refused(_))
    ));
    assert!(matches!(
        e.run("text.insert", json!({"path": "/etc/passwd"})),
        Err(EditorError::Refused(_))
    ));
    Ok(())
}

#[test]
fn typing_changes_the_revision_and_undo_restores_it() -> Check {
    let mut e = editor(FIRST)?;
    let before = words(&*e);
    let outcome = e.run("text.insert", json!({"text": "zebra quokka "}))?;
    assert!(outcome.changed && outcome.can_undo && outcome.dirty);
    assert_eq!(words(&*e), before + 2);
    let undone = e.undo()?;
    assert!(undone.changed && !undone.can_undo && undone.can_redo);
    assert_eq!(words(&*e), before);
    Ok(())
}

#[test]
fn view_reports_pages_caret_and_a_raster_tile() -> Check {
    let mut e = editor(FIRST)?;
    let view = e.view(&json!({}))?;
    assert!(view["pages"].as_array().is_some_and(|p| !p.is_empty()));
    assert!(view["caret"].is_object());
    let tile = e.tile(&json!({"page": 0, "x": 0, "y": 0, "w": 100, "h": 100, "scale": 1}))?;
    assert_eq!(tile.rgba.len(), (tile.width * tile.height * 4) as usize);
    assert!(tile.rgba.iter().any(|b| *b != 0));
    Ok(())
}

#[test]
fn the_same_commands_on_the_same_file_give_the_same_document() -> Check {
    let script = [
        ("text.insert", json!({"text": "Determinism "})),
        ("format.bold", json!({})),
        ("text.insert", json!({"text": "holds"})),
        ("caret.left", json!({"extend": true})),
        ("format.italic", json!({})),
    ];
    let mut texts = Vec::new();
    for _ in 0..2 {
        let mut e = editor(FIRST)?;
        for (id, params) in &script {
            e.run(id, params.clone())?;
        }
        let saved = e.save("docx")?;
        let mut reopened = open(Kind::Document, "again.docx", &saved)?;
        reopened.run("select.all", json!({}))?;
        texts.push(reopened.state()["selectedText"].clone());
    }
    assert_eq!(texts[0], texts[1]);
    assert!(
        texts[0]
            .as_str()
            .is_some_and(|t| t.contains("Determinism holds"))
    );
    Ok(())
}

#[test]
fn typing_joins_into_one_history_entry_which_the_rebaser_must_know() -> Check {
    let mut e = editor(FIRST)?;
    let depth = |e: &dyn Editor| e.state()["undoDepth"].as_u64().unwrap_or(0);
    let start = depth(&*e);
    for letter in ["a", "b", "c"] {
        e.run("text.insert", json!({"text": letter}))?;
    }
    assert_eq!(depth(&*e) - start, 1);
    Ok(())
}

#[test]
fn hostile_bytes_are_an_error_not_a_panic() {
    assert!(open(Kind::Document, "x.docx", b"PK\x03\x04 not a package").is_err());
    assert!(open(Kind::Document, "x.docx", &[]).is_err());
}

fn names(bytes: &[u8]) -> Result<std::collections::BTreeSet<String>, EditorError> {
    let archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .map_err(|e| EditorError::Open(e.to_string()))?;
    Ok(archive
        .file_names()
        .filter_map(|n| n.ok().map(std::borrow::Cow::into_owned))
        .filter(|n| !n.ends_with('/'))
        .collect())
}

fn part(bytes: &[u8], name: &str) -> Result<Vec<u8>, EditorError> {
    use std::io::Read;
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .map_err(|e| EditorError::Open(e.to_string()))?;
    let mut data = Vec::new();
    archive
        .by_name(name)
        .map_err(|e| EditorError::Open(format!("{name}: {e}")))?
        .read_to_end(&mut data)
        .map_err(|e| EditorError::Open(e.to_string()))?;
    Ok(data)
}

fn text_of(bytes: &[u8]) -> Result<serde_json::Value, EditorError> {
    let mut e = open(Kind::Document, "x.docx", bytes)?;
    e.run("select.all", json!({}))?;
    Ok(e.state()["selectedText"].clone())
}

#[test]
fn the_merge_keeps_every_original_part_and_the_original_theme_over_the_whole_corpus() -> Check {
    let mut checked = 0;
    for entry in std::fs::read_dir(CORPUS)
        .map_err(|e| EditorError::Open(e.to_string()))?
        .flatten()
    {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".docx") {
            continue;
        }
        let original = corpus(&name)?;
        let produced = editor(&name)?.save("docx")?;
        let merged = acloud_editor::merge_package(&original, &produced)?;
        let before = names(&original)?;
        let after = names(&merged)?;
        assert!(
            before.is_subset(&after),
            "{name}: lost {:?}",
            before.difference(&after).collect::<Vec<_>>()
        );
        for theme in before.iter().filter(|n| n.contains("/theme/")) {
            assert_eq!(
                part(&merged, theme)?,
                part(&original, theme)?,
                "{name}: {theme}"
            );
        }
        assert_eq!(text_of(&merged)?, text_of(&original)?, "{name}: text");
        for media in before.iter().filter(|n| n.starts_with("word/media/")) {
            assert!(after.contains(media), "{name}: {media}");
        }
        for rels in after.iter().filter(|n| n.ends_with(".rels")) {
            let xml = String::from_utf8_lossy(&part(&merged, rels)?).into_owned();
            assert!(
                xml.starts_with("<?xml") && xml.contains("</Relationships>"),
                "{name}: {rels}"
            );
        }
        checked += 1;
    }
    assert!(checked >= 26, "the whole corpus ran: {checked}");
    Ok(())
}

fn source_with_extra_parts() -> Result<Vec<u8>, EditorError> {
    use std::io::Write;
    let original = corpus("lo-report.docx")?;
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&original))
        .map_err(|e| EditorError::Open(e.to_string()))?;
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();
    for index in 0..archive.len() {
        let mut file = archive
            .by_index(index)
            .map_err(|e| EditorError::Open(e.to_string()))?;
        let name = file
            .name()
            .map_err(|e| EditorError::Open(e.to_string()))?
            .into_owned();
        let mut data = Vec::new();
        std::io::Read::read_to_end(&mut file, &mut data)
            .map_err(|e| EditorError::Open(e.to_string()))?;
        if name == "word/_rels/document.xml.rels" {
            let xml = String::from_utf8_lossy(&data).replace("</Relationships>", "<Relationship Id=\"rIdX9\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/customXml\" Target=\"../customXml/item1.xml\"/></Relationships>");
            data = xml.into_bytes();
        }
        if name == "[Content_Types].xml" {
            data = String::from_utf8_lossy(&data).replace("</Types>", "<Override PartName=\"/customXml/item1.xml\" ContentType=\"application/xml\"/><Override PartName=\"/extras/keep.bin\" ContentType=\"application/octet-stream\"/></Types>").into_bytes();
        }
        writer
            .start_file(name, options)
            .map_err(|e| EditorError::Open(e.to_string()))?;
        writer
            .write_all(&data)
            .map_err(|e| EditorError::Open(e.to_string()))?;
    }
    writer
        .start_file("extras/keep.bin", options)
        .map_err(|e| EditorError::Open(e.to_string()))?;
    writer
        .write_all(b"orphan")
        .map_err(|e| EditorError::Open(e.to_string()))?;
    writer
        .start_file("customXml/item1.xml", options)
        .map_err(|e| EditorError::Open(e.to_string()))?;
    writer
        .write_all(b"<root>kept</root>")
        .map_err(|e| EditorError::Open(e.to_string()))?;
    Ok(writer
        .finish()
        .map_err(|e| EditorError::Open(e.to_string()))?
        .into_inner())
}

#[test]
fn custom_xml_and_unrelated_parts_of_the_original_survive_with_their_relationships() -> Check {
    let source = source_with_extra_parts()?;
    let produced = open(Kind::Document, "x.docx", &source)?.save("docx")?;
    assert!(
        !names(&produced)?.contains("extras/keep.bin"),
        "the engine alone drops a part nothing relates to"
    );
    let merged = acloud_editor::merge_package(&source, &produced)?;
    assert!(
        names(&merged)?.contains("customXml/item1.xml"),
        "{:?} / source {:?}",
        names(&merged)?,
        names(&source)?
    );
    assert_eq!(part(&merged, "customXml/item1.xml")?, b"<root>kept</root>");
    assert_eq!(part(&merged, "extras/keep.bin")?, b"orphan");
    let rels =
        String::from_utf8_lossy(&part(&merged, "word/_rels/document.xml.rels")?).into_owned();
    assert!(rels.contains("customXml/item1.xml"), "{rels}");
    let types = String::from_utf8_lossy(&part(&merged, "[Content_Types].xml")?).into_owned();
    assert!(types.contains("/customXml/item1.xml"), "{types}");
    Ok(())
}

#[test]
fn per_run_history_gives_one_entry_per_run_and_a_remote_run_clears_the_local_stack() -> Check {
    let mut e = editor(FIRST)?;
    e.set_per_run_history(true);
    let depth = |e: &dyn Editor| e.state()["undoDepth"].as_u64().unwrap_or(0);
    let start = depth(&*e);
    for letter in ["a", "b", "c"] {
        e.run("text.insert", json!({"text": letter}))?;
    }
    assert_eq!(depth(&*e) - start, 3);
    let outcome = e.run_remote("text.insert", json!({"text": "r"}))?;
    assert!(outcome.changed && !outcome.can_undo && !outcome.can_redo);
    assert_eq!(depth(&*e), 0);
    e.run("text.insert", json!({"text": "z"}))?;
    assert_eq!(depth(&*e), 1, "history starts again after the remote run");
    Ok(())
}

#[test]
fn every_command_has_a_collaboration_class_and_the_table_in_the_docs_matches() -> Check {
    let e = editor(FIRST)?;
    let mut rows: Vec<String> = e
        .commands()
        .iter()
        .map(|c| {
            format!(
                "{}\t{}\t{}",
                c.id,
                c.collab,
                if c.replayable { "edits" } else { "no edit" }
            )
        })
        .collect();
    rows.sort();
    assert!(
        e.commands()
            .iter()
            .all(|c| ["anchored", "exclusive", "local"].contains(&c.collab.as_str()))
    );
    let table = rows.join("\n") + "\n";
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../docs/editor-collab-classes.tsv"
    );
    if std::env::var("UPDATE_COLLAB_TABLE").is_ok() {
        std::fs::write(path, &table).map_err(|e| EditorError::Open(e.to_string()))?;
    }
    let recorded = std::fs::read_to_string(path).map_err(|e| EditorError::Open(e.to_string()))?;
    assert_eq!(
        recorded, table,
        "a command was added or reclassified: review it, then regenerate with UPDATE_COLLAB_TABLE=1"
    );
    for (id, class) in [
        ("text.insert", "anchored"),
        ("format.bold", "anchored"),
        ("table.insertRowBelow", "anchored"),
        ("table.insertColumnLeft", "exclusive"),
        ("edit.paste", "local"),
        ("caret.left", "local"),
        ("outline.moveUp", "exclusive"),
    ] {
        let found = e
            .commands()
            .into_iter()
            .find(|c| c.id == id)
            .map(|c| c.collab);
        assert_eq!(found.as_deref(), Some(class), "{id}");
    }
    Ok(())
}
