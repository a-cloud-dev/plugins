use office_grid::Editor;
use serde_json::json;

const BUDGET: &[u8] = include_bytes!("../../../../plugins/office/templates/budget-de.xlsx");

#[test]
fn a_cell_that_is_only_coloured_is_not_counted_as_data_of_the_workbook()
-> Result<(), Box<dyn std::error::Error>> {
    let mut editor = Editor::open("budget.xlsx", BUDGET, None)?;
    let told = editor.ask("review.workbookStatistics", &json!({}))?;
    let counts = &told["value"];
    assert_eq!(counts["workbook"]["sheets"], 1);
    assert_eq!(
        counts["workbook"]["cellsWithData"],
        counts["sheet"]["cellsWithData"]
    );
    Ok(())
}
