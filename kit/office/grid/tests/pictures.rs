use std::io::{Cursor, Read, Write};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use office_bridge::Lock;
use office_grid::Editor;
use serde_json::json;

type Outcome<T = ()> = Result<T, Box<dyn std::error::Error>>;

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.xlsx");
const FOUR: &[u8] = include_bytes!("../../word/tests/four.png");
const NAME: &str = "a.xlsx";

fn parts(file: &[u8]) -> Outcome<Vec<(String, Vec<u8>)>> {
    let mut held = zip::ZipArchive::new(Cursor::new(file))?;
    let mut parts = Vec::new();
    for at in 0..held.len() {
        let mut part = held.by_index(at)?;
        let mut bytes = Vec::new();
        part.read_to_end(&mut bytes)?;
        parts.push((part.name()?.to_string(), bytes));
    }
    Ok(parts)
}

fn pictured() -> Outcome<Editor> {
    let mut editor = Editor::open(NAME, BLANK, None)?;
    editor.run(
        "insert.picture",
        &json!({ "base64": STANDARD.encode(FOUR) }),
    )?;
    Ok(editor)
}

fn holds(file: &[u8]) -> Outcome<bool> {
    Ok(parts(file)?.iter().any(|(_, part)| part == FOUR))
}

#[test]
fn a_deleted_picture_leaves_nothing_behind() -> Outcome {
    for is_reopened in [false, true] {
        let mut editor = pictured()?;
        if is_reopened {
            editor = Editor::open(NAME, &editor.save(NAME)?, None)?;
        }
        assert!(holds(&editor.save(NAME)?)?);
        let id = editor.window()["objects"][0]["id"].take();
        editor.run("object.delete", &json!({ "kind": "image", "id": id }))?;
        assert!(!holds(&editor.save(NAME)?)?);
    }
    Ok(())
}

const CROP: &str = "<a:srcRect l=\"50000\"/>";

fn drawn(change: impl Fn(String) -> String) -> Outcome<Vec<u8>> {
    let mut made = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, part) in parts(&pictured()?.save(NAME)?)? {
        made.start_file(name.as_str(), zip::write::SimpleFileOptions::default())?;
        if name.contains("drawings/drawing") {
            let text = change(String::from_utf8(part)?);
            made.write_all(text.as_bytes())?;
        } else {
            made.write_all(&part)?;
        }
    }
    Ok(made.finish()?.into_inner())
}

fn file(crop: &str) -> Outcome<Vec<u8>> {
    drawn(|text| text.replacen("<a:stretch>", &format!("{crop}<a:stretch>"), 1))
}

fn cropped() -> Outcome<Editor> {
    Ok(Editor::open(NAME, &file(CROP)?, None)?)
}

fn is_cut(file: &[u8]) -> Outcome<bool> {
    let parts = parts(file)?;
    let mut drawings = parts
        .iter()
        .filter(|(name, _)| name.contains("drawings/drawing"));
    let (_, drawing) = drawings.next().ok_or("no drawing")?;
    Ok(String::from_utf8_lossy(drawing).contains(&format!("{CROP}<a:stretch>")))
}

fn sizes(file: &[u8]) -> Outcome<Vec<(u32, u32)>> {
    let pictures = parts(file)?.into_iter();
    let pictures = pictures.filter(|(name, _)| name.contains("/media/"));
    let sizes = pictures.map(|(_, part)| Ok(image::load_from_memory(&part)?));
    let sizes = sizes.map(|picture| picture.map(|one| (one.width(), one.height())));
    sizes.collect()
}

#[test]
fn a_picture_cropped_elsewhere_stays_cropped() -> Outcome {
    let mut editor = cropped()?;
    editor.run("cell.set", &json!({ "cell": "A1", "input": "x" }))?;
    let mut saved = editor.save(NAME)?;
    for _ in 0..2 {
        assert!(is_cut(&saved)? && holds(&saved)?);
        assert_eq!(sizes(&saved)?, [(8, 8)]);
        saved = Editor::open(NAME, &saved, None)?.save(NAME)?;
    }
    Ok(())
}

#[test]
fn what_was_cut_away_is_drawn_nowhere() -> Outcome {
    let mut editor = cropped()?;
    let id = editor.window()["objects"][0]["id"]
        .as_u64()
        .ok_or("no picture")?;
    let drawn = editor.picture(u32::try_from(id)?);
    let picture = image::load_from_memory(&drawn)?;
    assert_eq!((picture.width(), picture.height()), (4, 8));
    Ok(())
}

#[test]
fn compressing_drops_what_was_cut_away_until_it_is_undone() -> Outcome {
    for params in [json!({ "all": true }), json!({ "id": 1 })] {
        let mut editor = cropped()?;
        let told = editor.run("picture.compress", &params)?;
        assert_eq!(told["value"]["pictures"], 1);
        let saved = editor.save(NAME)?;
        assert!(!is_cut(&saved)? && !holds(&saved)?);
        assert_eq!(sizes(&saved)?, [(4, 8)]);
        editor.run("edit.undo", &json!({}))?;
        let saved = editor.save(NAME)?;
        assert!(is_cut(&saved)? && holds(&saved)?);
    }
    Ok(())
}

#[test]
fn a_picture_cropped_meanwhile_elsewhere_stays_cropped_too() -> Outcome {
    let mut editor = pictured()?;
    editor.run("room.start", &json!({}))?;
    editor.renew(NAME, &cropped()?.save(NAME)?, true)?;
    let saved = editor.save(NAME)?;
    assert!(is_cut(&saved)? && holds(&saved)?);
    Ok(())
}

fn width(editor: &mut Editor) -> Outcome<u32> {
    let id = editor.window()["objects"][0]["id"].as_u64();
    let drawn = editor.picture(u32::try_from(id.ok_or("no picture")?)?);
    Ok(image::load_from_memory(&drawn)?.width())
}

#[test]
fn a_crop_is_read_however_it_is_written() -> Outcome {
    for crop in [
        "<a:srcRect l=\"50000\"></a:srcRect>",
        "<a:srcRect\n l = '50000' ></a:srcRect >",
        "<a:srcRect l='50000' />",
    ] {
        let mut editor = Editor::open(NAME, &file(crop)?, None)?;
        assert_eq!(width(&mut editor)?, 4, "{crop}");
        let saved = editor.save(NAME)?;
        assert!(holds(&saved)?, "{crop}");
        assert_eq!(width(&mut Editor::open(NAME, &saved, None)?)?, 4, "{crop}");
    }
    Ok(())
}

#[test]
fn a_link_in_single_quotes_is_found() -> Outcome {
    let quoted = |text: String| {
        let (before, rest) = text.split_once("r:embed=\"").unwrap_or_default();
        let (id, after) = rest.split_once('"').unwrap_or_default();
        let after = after.replacen("<a:stretch>", &format!("{CROP}<a:stretch>"), 1);
        format!("{before}r:embed='{id}'{after}")
    };
    let mut editor = Editor::open(NAME, &drawn(quoted)?, None)?;
    assert_eq!(width(&mut editor)?, 4);
    Ok(())
}

#[test]
fn a_drawing_with_other_prefixes_keeps_its_picture() -> Outcome {
    let names = [
        ("a:", "d:"),
        (":a=", ":d="),
        ("xdr:", "x:"),
        (":xdr=", ":x="),
    ];
    let other = |text: String| {
        let text = text.replacen("<a:stretch>", &format!("{CROP}<a:stretch>"), 1);
        names
            .iter()
            .fold(text, |text, (old, new)| text.replace(old, new))
    };
    let mut editor = Editor::open(NAME, &drawn(other)?, None)?;
    assert_eq!(width(&mut editor)?, 8);
    Ok(())
}

#[test]
fn a_crop_in_a_workbook_with_a_password_stays() -> Outcome {
    let locked = gridcraft_xlsx::testing::encrypt_workbook(&file(CROP)?, "x");
    let mut editor = Editor::open(NAME, &locked, Some("x"))?;
    assert_eq!(width(&mut editor)?, 4);
    let (saved, _) =
        Lock::of(&editor.save(NAME)?, Some("x")).map(|(saved, lock)| (saved.into_owned(), lock))?;
    assert!(is_cut(&saved)? && holds(&saved)?);
    let wrong = Editor::open(NAME, &locked, Some("y")).err();
    assert!(wrong.is_some_and(|told| told.contains("password")));
    Ok(())
}

#[test]
fn a_crop_with_an_end_tag_loses_no_other_picture() -> Outcome {
    let crop = "<a:srcRect l=\"50000\"></a:srcRect>";
    let twice = |text: String| {
        let text = text.replacen("<a:stretch>", &format!("{crop}<a:stretch>"), 1);
        let (before, rest) = text.split_once("<xdr:twoCellAnchor").unwrap_or_default();
        let (picture, after) = rest.split_once("</xdr:twoCellAnchor>").unwrap_or_default();
        let picture = format!("<xdr:twoCellAnchor{picture}</xdr:twoCellAnchor>");
        format!("{before}{picture}{picture}{after}")
    };
    let mut editor = Editor::open(NAME, &drawn(twice)?, None)?;
    let objects = editor.window()["objects"].take();
    assert_eq!(objects.as_array().map(Vec::len), Some(2));
    Ok(())
}
