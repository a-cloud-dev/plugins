mod common;

use acloud_editor::{Editor, EditorError, SpreadsheetEditor, merge_package};
use common::{editor, text_at, workbook};
use serde_json::json;

type Check = Result<(), EditorError>;

#[test]
fn opens_a_workbook_and_the_view_reports_cells_formulas_and_selection() -> Check {
    let mut e = editor()?;
    let view = e.view(&json!({}))?;
    assert_eq!(view["sheets"][0]["name"], "Sheet1");
    assert_eq!(view["active"], "A1");
    assert_eq!(text_at(&mut e, 3, 3)?, "20.5");
    let bold = view["cells"]
        .as_array()
        .and_then(|c| c.iter().find(|c| c["r"] == 0 && c["c"] == 0))
        .map(|c| c["b"] == true);
    assert_eq!(bold, Some(true));
    e.run("selection.set", json!({"range": "D2"}))?;
    let view = e.view(&json!({}))?;
    assert_eq!(view["formula"], "=B2*C2");
    assert_eq!(view["window"]["rows"], 60);
    Ok(())
}

#[test]
fn editing_a_cell_recalculates_and_undo_restores_it() -> Check {
    let mut e = editor()?;
    let before = e.revision();
    let outcome = e.run("cell.set", json!({"cell": "B2", "input": "10"}))?;
    assert!(outcome.changed && outcome.can_undo && outcome.dirty);
    assert!(e.revision() > before);
    assert_eq!(text_at(&mut e, 1, 3)?, "15");
    let undone = e.undo()?;
    assert!(undone.changed && !undone.can_undo && undone.can_redo);
    assert_eq!(text_at(&mut e, 1, 3)?, "6");
    e.redo()?;
    assert_eq!(text_at(&mut e, 1, 3)?, "15");
    Ok(())
}

#[test]
fn selection_commands_do_not_change_the_workbook() -> Check {
    let mut e = editor()?;
    let outcome = e.run("selection.set", json!({"range": "B2:C3"}))?;
    assert!(!outcome.changed && outcome.selection_changed && !outcome.can_undo);
    Ok(())
}

#[test]
fn refuses_file_and_path_commands() -> Check {
    let mut e = editor()?;
    assert!(matches!(
        e.run("file.saveAs", json!({"path": "/etc/x.xlsx"})),
        Err(EditorError::Refused(_))
    ));
    assert!(matches!(
        e.run(
            "cell.set",
            json!({"cell": "A1", "input": "x", "path": "/etc"})
        ),
        Err(EditorError::Refused(_))
    ));
    assert!(e.commands().iter().all(|c| !c.id.starts_with("file.")));
    Ok(())
}

#[test]
fn the_grid_has_no_raster_tiles() -> Check {
    let mut e = editor()?;
    assert!(matches!(
        e.tile(&json!({})),
        Err(EditorError::Unsupported(_))
    ));
    Ok(())
}

#[test]
fn hostile_bytes_are_an_error_not_a_panic() {
    assert!(SpreadsheetEditor::open("x.xlsx", b"PK\x03\x04 not a package").is_err());
    assert!(SpreadsheetEditor::open("x.xlsx", &[]).is_err());
}

#[test]
fn a_remote_run_clears_the_local_history() -> Check {
    let mut e = editor()?;
    e.run("cell.set", json!({"cell": "A5", "input": "mine"}))?;
    assert!(e.state()["canUndo"] == true);
    let outcome = e.run_remote("cell.set", json!({"cell": "A6", "input": "theirs"}))?;
    assert!(!outcome.can_undo && !outcome.can_redo);
    assert_eq!(e.state()["undoDepth"], 0);
    Ok(())
}

#[test]
fn the_saved_workbook_reopens_and_keeps_every_original_part_through_the_merge() -> Check {
    let original = workbook()?;
    let mut e = SpreadsheetEditor::open("book.xlsx", &original)?;
    e.run("cell.set", json!({"cell": "A7", "input": "added"}))?;
    let produced = e.save("xlsx")?;
    let merged = merge_package(&original, &produced)?;
    let mut again = SpreadsheetEditor::open("book.xlsx", &merged)?;
    assert_eq!(text_at(&mut again, 6, 0)?, "added");
    assert_eq!(text_at(&mut again, 3, 3)?, "20.5");
    Ok(())
}

#[test]
fn the_registry_classes_every_command() -> Check {
    let e = editor()?;
    let commands = e.commands();
    assert!(commands.len() > 200);
    for c in &commands {
        match c.collab.as_str() {
            "local" => assert!(c.local_only && !c.replayable, "{}", c.id),
            "anchored" | "exclusive" => assert!(c.replayable && !c.local_only, "{}", c.id),
            other => return Err(EditorError::Command(format!("{} has class {other}", c.id))),
        }
    }
    let class = |id: &str| {
        commands
            .iter()
            .find(|c| c.id == id)
            .map(|c| c.collab.as_str())
    };
    let table = [
        ("cell.set", "anchored"),
        ("home.bold", "anchored"),
        ("home.numberFormat", "anchored"),
        ("view.freezePanes", "anchored"),
        ("range.fill", "anchored"),
        ("home.insertRows", "exclusive"),
        ("home.deleteColumns", "exclusive"),
        ("home.insertSheet", "exclusive"),
        ("sheet.rename", "exclusive"),
        ("data.sort", "exclusive"),
        ("selection.set", "local"),
        ("sheet.activate", "local"),
        ("edit.undo", "local"),
        ("edit.copy", "local"),
        ("view.zoom", "local"),
    ];
    for (id, expected) in table {
        assert_eq!(class(id), Some(expected), "{id}");
    }
    Ok(())
}

#[test]
fn parameter_descriptions_name_the_required_keys_the_way_the_page_reads_them() -> Check {
    let e = editor()?;
    let commands = e.commands();
    let params = |id: &str| {
        commands
            .iter()
            .find(|c| c.id == id)
            .map(|c| c.params.clone())
    };
    let set = params("cell.set").unwrap_or_default();
    assert!(
        set.contains("\"input\": ") && set.contains("\"cell\"?: "),
        "{set}"
    );
    let freeze = params("view.freezePanes").unwrap_or_default();
    assert!(!freeze.contains("unfreezes"), "{freeze}");
    let bold = params("home.bold").unwrap_or_default();
    assert!(
        bold.starts_with("{\"range\"?: value, \"on\"?: bool}"),
        "{bold}"
    );
    let shortcuts: Vec<&str> = commands
        .iter()
        .map(|c| c.shortcut.as_str())
        .filter(|s| !s.is_empty())
        .collect();
    assert!(shortcuts.iter().any(|s| s.starts_with("Mod+")));
    assert!(shortcuts.iter().all(|s| !s.contains("Cmd+")));
    Ok(())
}

#[test]
fn frozen_rows_and_columns_stay_in_the_window_while_the_scroll_position_moves() -> Check {
    let mut e = editor()?;
    e.run("view.freezePanes", json!({"cell": "B2"}))?;
    let view = e.view(&json!({"row": 2, "col": 2, "rows": 3, "cols": 2}))?;
    assert_eq!(view["freeze"], json!({"rows": 1, "cols": 1}));
    assert_eq!(view["rowIndex"], json!([0, 2, 3, 4]));
    assert_eq!(view["colIndex"], json!([0, 2, 3]));
    assert_eq!(view["rowHeights"].as_array().map(Vec::len), Some(4));
    let far = e.view(&json!({"row": 4_000_000_000u64, "col": 4_000_000_000u64}))?;
    assert!(far["rowIndex"].as_array().is_some_and(|r| r.len() <= 400));
    Ok(())
}

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../office/tests/corpus/xlsx"
);

fn corpus() -> Result<Vec<(String, Vec<u8>)>, EditorError> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(CORPUS).map_err(|e| EditorError::Open(e.to_string()))? {
        let path = entry.map_err(|e| EditorError::Open(e.to_string()))?.path();
        if path.extension().is_some_and(|e| e == "xlsx") {
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
            let bytes = std::fs::read(&path).map_err(|e| EditorError::Open(e.to_string()))?;
            files.extend(name.map(|n| (n, bytes)));
        }
    }
    files.sort();
    Ok(files)
}

fn part_names(bytes: &[u8]) -> Result<std::collections::BTreeSet<String>, EditorError> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .map_err(|e| EditorError::Save(e.to_string()))?;
    Ok((0..archive.len())
        .filter_map(|i| {
            archive
                .by_index(i)
                .ok()
                .and_then(|f| f.name().ok().map(|n| n.into_owned()))
        })
        .collect())
}

#[test]
fn the_xlsx_corpus_opens_edits_saves_and_merges_without_losing_a_part() -> Check {
    let files = corpus()?;
    assert!(files.len() > 20, "{} files", files.len());
    let mut checked = 0;
    for (name, original) in files {
        let mut e = SpreadsheetEditor::open(&name, &original)
            .map_err(|e| EditorError::Open(format!("{name}: {e}")))?;
        e.view(&json!({}))?;
        e.run("cell.set", json!({"cell": "Z99", "input": "edited"}))?;
        let produced = e.save("xlsx")?;
        let merged = merge_package(&original, &produced)?;
        let kept = part_names(&merged)?;
        for part in part_names(&original)? {
            assert!(kept.contains(&part), "{name} lost {part}");
        }
        let mut again = SpreadsheetEditor::open(&name, &merged)?;
        let far = again.view(&json!({"row": 90, "col": 20, "rows": 20, "cols": 10}))?;
        assert!(far["cells"].to_string().contains("edited"), "{name}");
        checked += 1;
    }
    assert!(checked > 20);
    Ok(())
}

#[test]
fn the_table_of_collaboration_classes_in_the_docs_matches_the_registry() -> Check {
    let e = editor()?;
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
    let table = rows.join("\n") + "\n";
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../docs/editor-collab-classes-spreadsheet.tsv"
    );
    if std::env::var("UPDATE_COLLAB_TABLE").is_ok() {
        std::fs::write(path, &table).map_err(|e| EditorError::Open(e.to_string()))?;
    }
    let recorded = std::fs::read_to_string(path).map_err(|e| EditorError::Open(e.to_string()))?;
    assert_eq!(
        recorded, table,
        "a command was added or reclassified: review it, then regenerate with UPDATE_COLLAB_TABLE=1"
    );
    Ok(())
}

#[test]
fn the_view_reports_count_sum_and_average_of_the_selection() -> Check {
    let mut e = editor()?;
    e.run("selection.set", json!({"range": "B2:C3"}))?;
    let view = e.view(&json!({}))?;
    assert_eq!(view["stats"]["count"], 4);
    assert_eq!(view["stats"]["numeric"], 4);
    assert_eq!(view["stats"]["sum"], 14.75);
    assert_eq!(view["stats"]["average"], 3.6875);
    assert_eq!(view["sheetName"], "Sheet1");
    Ok(())
}
