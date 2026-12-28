use std::io::{Cursor, Read};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use office_word::Editor;
use serde_json::{Value, json};
use zip::ZipArchive;

use super::{BLANK, Table};

type Done<T = ()> = Result<T, String>;

const PICTURE: &[u8] = include_bytes!("../four.png");
const NAME: &str = "a.docx";

fn holding() -> Done<Editor> {
    let mut editor = Editor::open(NAME, BLANK, None)?;
    let picture = STANDARD.encode(PICTURE);
    editor.run("insert.picture", &json!({ "data": picture }))?;
    grasp(editor)
}

fn grasp(mut editor: Editor) -> Done<Editor> {
    if editor.view()["object"].is_null() {
        editor.run("select.objects", &json!({ "index": 0 }))?;
    }
    Ok(editor)
}

fn again(editor: &Editor) -> Done<Editor> {
    grasp(Editor::open(NAME, &editor.save(NAME)?, None)?)
}

fn parts(editor: &Editor, folder: &str) -> Done<Vec<Vec<u8>>> {
    let saved = editor.save(NAME)?;
    let mut file = ZipArchive::new(Cursor::new(saved)).map_err(|error| error.to_string())?;
    let mut found = Vec::new();
    for at in 0..file.len() {
        let mut part = file.by_index(at).map_err(|error| error.to_string())?;
        let is_wanted = part.name().is_ok_and(|name| name.starts_with(folder));
        if is_wanted {
            let mut content = Vec::new();
            part.read_to_end(&mut content)
                .map_err(|error| error.to_string())?;
            found.push(content);
        }
    }
    Ok(found)
}

fn pictures(editor: &Editor) -> Done<Vec<Vec<u8>>> {
    parts(editor, "word/media/")
}

fn looks() -> [(&'static str, Value); 5] {
    [
        ("picture.corrections", json!({ "brightness": 20 })),
        ("picture.color", json!({ "mode": "sepia" })),
        ("picture.style", json!({ "style": "thickFrame" })),
        ("picture.border", json!({ "color": "FF0000", "width": 3 })),
        ("picture.transparency", json!({ "percent": 50 })),
    ]
}

#[test]
fn a_changed_picture_is_reset_after_the_file_was_closed() -> Done {
    for (id, params) in looks() {
        let mut editor = holding()?;
        editor.run(id, &params)?;
        assert_ne!(pictures(&editor)?, [PICTURE], "{id}");
        let mut later = again(&again(&editor)?)?;
        later.run("picture.reset", &json!({}))?;
        assert_eq!(pictures(&later)?, [PICTURE], "{id}");
        assert!(parts(&later, "customxml/pictures")?.is_empty(), "{id}");
    }
    Ok(())
}

#[test]
fn a_second_look_replaces_the_first_after_the_file_was_closed() -> Done {
    let style = |name: &str| json!({ "style": name });
    let mut wanted = holding()?;
    wanted.run("picture.style", &style("rounded"))?;
    let mut editor = holding()?;
    editor.run("picture.style", &style("thickFrame"))?;
    let mut later = again(&editor)?;
    later.run("picture.style", &style("rounded"))?;
    assert_eq!(pictures(&later)?, pictures(&wanted)?);
    Ok(())
}

#[test]
fn a_deleted_picture_leaves_no_original_behind() -> Done {
    let mut editor = holding()?;
    editor.run("picture.color", &json!({ "mode": "sepia" }))?;
    assert_eq!(parts(&editor, "customxml/pictures")?.len(), 1);
    editor.run("text.delete", &json!({}))?;
    assert!(pictures(&editor)?.is_empty());
    assert!(parts(&editor, "customxml/pictures")?.is_empty());
    Ok(())
}

#[test]
fn undo_takes_the_original_back_with_the_change() -> Done {
    let mut editor = holding()?;
    editor.run("picture.color", &json!({ "mode": "sepia" }))?;
    editor.run("edit.undo", &json!({}))?;
    assert_eq!(pictures(&editor)?, [PICTURE]);
    assert!(parts(&editor, "customxml/pictures")?.is_empty());
    editor.run("edit.redo", &json!({}))?;
    let mut later = again(&editor)?;
    later.run("picture.reset", &json!({}))?;
    assert_eq!(pictures(&later)?, [PICTURE]);
    Ok(())
}

#[test]
fn whoever_saves_keeps_the_original_of_a_picture_another_changed() -> Done {
    let mut table = Table::with(BLANK, 2)?;
    let picture = STANDARD.encode(PICTURE);
    table.run(0, "insert.picture", json!({ "data": picture }))?;
    table.agree()?;
    table.run(0, "select.objects", json!({ "index": 0 }))?;
    table.run(0, "picture.color", json!({ "mode": "sepia" }))?;
    table.agree()?;
    let mut later = again(&table.people[1])?;
    later.run("picture.reset", &json!({}))?;
    assert_eq!(pictures(&later)?, [PICTURE]);
    Ok(())
}
