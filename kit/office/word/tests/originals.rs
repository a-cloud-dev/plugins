use std::error::Error;
use std::io::{Cursor, Read};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use office_word::Editor;
use serde_json::{Value, json};

type Outcome<T = ()> = Result<T, Box<dyn Error>>;

const FOUR: &[u8] = include_bytes!("four.png");
const NAME: &str = "a.docx";

fn second() -> Vec<u8> {
    const HEAD: usize = 33;
    let chunk = b"tEXtNote\0another";
    let mut sum = flate2::Crc::new();
    sum.update(chunk);
    let mut made = FOUR[..HEAD].to_vec();
    made.extend(12_u32.to_be_bytes());
    made.extend(chunk);
    made.extend(sum.sum().to_be_bytes());
    made.extend(&FOUR[HEAD..]);
    made
}

fn insert(editor: &mut Editor, bytes: &[u8]) -> Outcome {
    let data = STANDARD.encode(bytes);
    editor.run("insert.picture", &json!({ "data": data, "width": 200.0 }))?;
    Ok(())
}

fn first(editor: &mut Editor) -> Outcome {
    editor.run("caret.docStart", &json!({}))?;
    editor.run("caret.right", &json!({ "extend": true }))?;
    Ok(())
}

fn crop(editor: &mut Editor) -> Outcome {
    let cut = json!({ "left": 0.5, "top": 0.0, "right": 0.0, "bottom": 0.0, "width": 100.0, "height": 200.0 });
    editor.run("picture.crop", &cut)?;
    Ok(())
}

fn changed() -> Outcome<Editor> {
    let mut editor = Editor::open("new.txt", b"", None)?;
    insert(&mut editor, FOUR)?;
    first(&mut editor)?;
    editor.run("picture.color", &json!({ "mode": "sepia" }))?;
    crop(&mut editor)?;
    Ok(editor)
}

fn reopened(editor: &Editor) -> Outcome<Editor> {
    Ok(Editor::open(NAME, &editor.save(NAME)?, None)?)
}

fn has(part: &[u8], bytes: &[u8]) -> bool {
    part.windows(bytes.len()).any(|some| some == bytes)
}

fn holds(editor: &Editor, bytes: &[u8]) -> Outcome<bool> {
    let mut parts = zip::ZipArchive::new(Cursor::new(editor.save(NAME)?))?;
    let text = STANDARD.encode(bytes);
    for at in 0..parts.len() {
        let mut part = Vec::new();
        parts.by_index(at)?.read_to_end(&mut part)?;
        if has(&part, bytes) || has(&part, text.as_bytes()) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn compress(editor: &mut Editor, all: bool, cropped: bool) -> Outcome<Value> {
    let params = json!({ "all": all, "deleteCropped": cropped, "ppi": 220 });
    Ok(editor.run("picture.compress", &params)?["value"].take())
}

fn cut(editor: &mut Editor) -> Outcome<Value> {
    Ok(editor.run("surface.picture", &json!({}))?["value"]["crop"].take())
}

#[test]
fn nothing_of_what_was_cut_away_stays_in_the_file() -> Outcome {
    for mut editor in [changed()?, reopened(&changed()?)?] {
        first(&mut editor)?;
        assert!(holds(&editor, FOUR)?);
        let before = editor.whole_picture(2, 2).ok_or("no picture")?;
        assert_eq!(compress(&mut editor, false, true)?["pictures"], 1);
        assert!(!holds(&editor, FOUR)?);
        assert_eq!(cut(&mut editor)?, json!([0.0, 0.0, 0.0, 0.0]));
        let after = editor.whole_picture(2, 2).ok_or("no picture")?;
        assert_eq!(before[4..8], after[..4]);
        assert!(!holds(&reopened(&editor)?, FOUR)?);
    }
    Ok(())
}

#[test]
fn the_other_pictures_keep_theirs_unless_all_are_meant() -> Outcome {
    for all in [false, true] {
        let mut editor = changed()?;
        editor.run("caret.docEnd", &json!({}))?;
        insert(&mut editor, &second())?;
        editor.run("caret.left", &json!({ "extend": true }))?;
        crop(&mut editor)?;
        first(&mut editor)?;
        compress(&mut editor, all, true)?;
        assert!(!holds(&editor, FOUR)?);
        assert_eq!(holds(&editor, &second())?, !all);
    }
    Ok(())
}

#[test]
fn cut_away_parts_stay_when_they_are_not_to_be_deleted() -> Outcome {
    let mut editor = changed()?;
    compress(&mut editor, true, false)?;
    assert_eq!(cut(&mut editor)?, json!([0.5, 0.0, 0.0, 0.0]));
    assert!(holds(&editor, FOUR)?);
    Ok(())
}

#[test]
fn undo_brings_the_whole_picture_back() -> Outcome {
    let mut editor = changed()?;
    compress(&mut editor, false, true)?;
    editor.run("edit.undo", &json!({}))?;
    assert_eq!(cut(&mut editor)?, json!([0.5, 0.0, 0.0, 0.0]));
    assert!(holds(&editor, FOUR)?);
    editor.run("picture.reset", &json!({}))?;
    assert_eq!(cut(&mut editor)?, json!([0.0, 0.0, 0.0, 0.0]));
    let colours = editor.whole_picture(2, 2).ok_or("no picture")?;
    assert_eq!(colours[..4], [255, 0, 0, 255]);
    editor.run("edit.undo", &json!({}))?;
    editor.run("edit.redo", &json!({}))?;
    Ok(())
}

#[test]
fn a_deleted_picture_leaves_nothing_behind() -> Outcome {
    for mut editor in [changed()?, reopened(&changed()?)?] {
        first(&mut editor)?;
        editor.run("text.delete", &json!({}))?;
        assert!(!holds(&editor, FOUR)?);
    }
    Ok(())
}

#[test]
fn a_tracked_deletion_leaves_nothing_behind_once_accepted() -> Outcome {
    for mut editor in [changed()?, reopened(&changed()?)?] {
        editor.run("review.trackChanges", &json!({ "value": true }))?;
        first(&mut editor)?;
        editor.run("text.delete", &json!({}))?;
        assert!(holds(&editor, FOUR)?);
        editor.run("review.acceptAll", &json!({}))?;
        assert!(!holds(&editor, FOUR)?);
        assert!(!holds(&reopened(&editor)?, FOUR)?);
    }
    Ok(())
}

#[test]
fn a_photo_stays_a_photo() -> Outcome {
    let colours: Vec<u8> = (0..300_u32 * 300 * 3)
        .map(|at| (at % 997 * (at % 13) % 251) as u8)
        .collect();
    let photo = wordcraft_geom::picture::encode_jpeg(&colours, 300, 300, 90)?;
    let mut editor = Editor::open("new.txt", b"", None)?;
    insert(&mut editor, &photo)?;
    first(&mut editor)?;
    crop(&mut editor)?;
    let told = compress(&mut editor, false, true)?;
    assert!(told["after"].as_u64() < told["before"].as_u64(), "{told}");
    assert!(!holds(&editor, &photo)?);
    Ok(())
}

#[test]
fn pictures_in_groups_and_headers_are_meant_too() -> Outcome {
    let mut editor = changed()?;
    editor.run("arrange.wrap", &json!({ "wrap": "square" }))?;
    editor.run("caret.docEnd", &json!({}))?;
    editor.run(
        "insert.shape",
        &json!({ "kind": "ellipse", "width": 60, "height": 40 }),
    )?;
    for at in [0, 1] {
        editor.run("select.objects", &json!({ "index": at }))?;
        editor.run("arrange.wrap", &json!({ "wrap": "square" }))?;
    }
    editor.run("select.addObject", &json!({ "index": 0 }))?;
    editor.run("arrange.group", &json!({}))?;
    assert!(holds(&editor, FOUR)?);
    editor.run("insert.editHeader", &json!({}))?;
    insert(&mut editor, &second())?;
    editor.run("caret.left", &json!({ "extend": true }))?;
    crop(&mut editor)?;
    assert!(holds(&editor, FOUR)? && holds(&editor, &second())?);
    assert_eq!(compress(&mut editor, true, true)?["pictures"], 2);
    assert!(!holds(&editor, FOUR)? && !holds(&editor, &second())?);
    Ok(())
}
