use std::path::Path;

use office_deck::Editor;

type Outcome = Result<(), Box<dyn std::error::Error>>;

const LOST: &[(&str, u64)] = &[
    ("dml-effect.pptx", 0),
    ("shp-groupshape.pptx", 0),
    ("sld-notes.pptx", 0),
    ("tbl-cell.pptx", 0),
];

fn sample(name: &str) -> std::io::Result<Vec<u8>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../samples/deck");
    std::fs::read(folder.join(name))
}

#[test]
fn files_of_other_programs_keep_their_content_or_say_what_goes() -> Outcome {
    for (name, expected) in LOST {
        let before = sample(name)?;
        let mut editor = Editor::open(name, &before, None)?;
        editor.view();
        let after = editor.save(name)?;
        let lost: u64 = office_bridge::losses(&before, &after, None)
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|loss| loss["count"].as_u64())
            .sum();
        assert_eq!(lost, *expected, "{name}");
        let again = Editor::open(name, &after, None)?.save(name)?;
        assert_eq!(
            office_bridge::losses(&after, &again, None),
            serde_json::json!([]),
            "{name}"
        );
    }
    Ok(())
}

#[test]
fn notes_pages_keep_their_number_and_only_where_there_was_one() -> Outcome {
    let numbers = |bytes: &[u8]| -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let mut parts = zip::ZipArchive::new(std::io::Cursor::new(bytes))?;
        let page = std::io::read_to_string(parts.by_name("ppt/notesSlides/notesSlide1.xml")?)?;
        let fields = page.split("type=\"slidenum\"").skip(1);
        Ok(fields
            .filter_map(|field| Some(field.split_once("<a:t>")?.1.split_once('<')?.0.to_owned()))
            .collect())
    };
    let before = sample("sld-notes.pptx")?;
    let after = Editor::open("sld-notes.pptx", &before, None)?.save("sld-notes.pptx")?;
    assert_eq!(numbers(&before)?, ["1"]);
    assert_eq!(numbers(&after)?, ["1"]);
    let again = Editor::open("sld-notes.pptx", &after, None)?.save("sld-notes.pptx")?;
    assert_eq!(numbers(&again)?, ["1"]);

    let bare = sample("shp-groupshape.pptx")?;
    let mut editor = Editor::open("shp-groupshape.pptx", &bare, None)?;
    editor.run("slide.notes", &serde_json::json!({ "text": "said" }))?;
    assert_eq!(numbers(&editor.save("shp-groupshape.pptx")?)?, [""; 0]);
    Ok(())
}
