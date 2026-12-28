use std::path::Path;

use office_grid::Editor;
use serde_json::json;

type Outcome = Result<(), Box<dyn std::error::Error>>;

const LOST: &[(&str, u64)] = &[
    ("charts.xlsx", 0),
    ("pivot-charts.xlsx", 2),
    ("pivot.xlsx", 0),
    ("table.xlsx", 0),
];

fn sample(name: &str) -> std::io::Result<Vec<u8>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../samples/grid");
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
            json!([]),
            "{name}"
        );
    }
    Ok(())
}

#[test]
fn an_opendocument_workbook_is_read_and_goes_on_as_xlsx() -> Outcome {
    let editor = Editor::open("calc.ods", &sample("calc.ods")?, None)?;

    assert!(editor.save("calc.ods").is_err());
    assert!(Editor::open("calc.xlsx", &editor.save("calc.xlsx")?, None).is_ok());
    Ok(())
}

#[test]
fn the_design_of_a_workbook_stays_whole() -> Outcome {
    let before = sample("charts.xlsx")?;
    let saved = Editor::open("charts.xlsx", &before, None)?.save("charts.xlsx")?;

    assert_eq!(design(&saved)?, design(&before)?);
    Ok(())
}

fn part(bytes: &[u8], name: &str) -> Result<String, Box<dyn std::error::Error>> {
    let mut parts = zip::ZipArchive::new(std::io::Cursor::new(bytes))?;
    Ok(std::io::read_to_string(parts.by_name(name)?)?)
}

fn design(bytes: &[u8]) -> Result<String, Box<dyn std::error::Error>> {
    part(bytes, "xl/theme/theme1.xml")
}

fn chart(bytes: &[u8]) -> Result<String, Box<dyn std::error::Error>> {
    part(bytes, "xl/charts/chart1.xml")
}

#[test]
fn a_pivot_chart_keeps_its_look_when_a_cell_beside_it_changes() -> Outcome {
    let before = sample("pivot.xlsx")?;
    let mut editor = Editor::open("pivot.xlsx", &before, None)?;
    editor.run("edit.goTo", &json!({ "reference": "J20" }))?;
    editor.run(
        "surface.enter",
        &json!({ "text": "beside", "then": "stay" }),
    )?;
    let after = editor.save("pivot.xlsx")?;

    assert_eq!(chart(&after)?, chart(&before)?);
    assert!(chart(&after)?.contains("<c:pivotSource>"));
    Ok(())
}
