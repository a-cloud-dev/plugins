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
        let mut editor = Editor::open(name, &before)?;
        editor.view();
        let after = editor.save(name)?;
        let lost: u64 = office_bridge::losses(&before, &after)
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|loss| loss["count"].as_u64())
            .sum();
        assert_eq!(lost, *expected, "{name}");
        let again = Editor::open(name, &after)?.save(name)?;
        assert_eq!(
            office_bridge::losses(&after, &again),
            serde_json::json!([]),
            "{name}"
        );
    }
    Ok(())
}
