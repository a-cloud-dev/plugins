use std::path::Path;

use office_word::Editor;

type Outcome = Result<(), Box<dyn std::error::Error>>;

const LOST: &[(&str, u64)] = &[
    ("comments-rich-para.docx", 0),
    ("external-picture.docx", 1),
    ("footnote-hyperlink.docx", 0),
    ("hdr-header-footer.docx", 0),
    ("headerfooter.odt", 0),
    ("par-hyperlinks.docx", 0),
    ("sct-section-props.docx", 0),
    ("shp-inline-shape-access.docx", 1),
];

fn sample(name: &str) -> std::io::Result<Vec<u8>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../samples/word");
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
fn a_locked_document_stays_locked() -> Outcome {
    let name = "par-hyperlinks.docx";
    let locked = wordcraft_engine::io::save_bytes_with(
        name,
        &wordcraft_engine::io::open_bytes(name, &sample(name)?)?,
        Some("harbour"),
        &wordcraft_engine::io::ExportOptions::default(),
    )?;

    assert!(Editor::open(name, &locked, None).is_err());
    let saved = Editor::open(name, &locked, Some("harbour"))?.save(name)?;
    assert!(Editor::open(name, &saved, None).is_err());
    assert!(Editor::open(name, &saved, Some("harbour")).is_ok());
    Ok(())
}
