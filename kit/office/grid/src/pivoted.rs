use gridcraft_engine::model::{PivotLayout, PivotTable};
use serde_json::{Value as Json, json};

pub(crate) fn told(pivot: &PivotTable) -> Json {
    let is_tabular = pivot.layout == PivotLayout::Tabular;
    let subtotals = match (pivot.subtotals, pivot.subtotals_top && !is_tabular) {
        (false, _) => "none",
        (true, true) => "top",
        (true, false) => "bottom",
    };
    let grand_totals = match (pivot.grand_totals_rows, pivot.grand_totals_cols) {
        (true, true) => "on",
        (true, false) => "rows",
        (false, true) => "columns",
        (false, false) => "off",
    };
    let layout = match pivot.layout {
        PivotLayout::Compact => "compact",
        PivotLayout::Outline => "outline",
        PivotLayout::Tabular => "tabular",
    };
    json!({
        "name": pivot.name,
        "style": pivot.style,
        "subtotals": subtotals,
        "grandTotals": grand_totals,
        "layout": layout,
    })
}
