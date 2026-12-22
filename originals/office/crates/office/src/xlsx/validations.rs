use crate::model::DataValidation;
use crate::xml::Element;

const KINDS: [&str; 7] = [
    "list",
    "whole",
    "decimal",
    "date",
    "time",
    "textLength",
    "custom",
];

fn flag(element: &Element, key: &str) -> bool {
    matches!(element.attr(key), Some("1" | "true"))
}

fn validation_of(element: &Element) -> Option<DataValidation> {
    let kind = element.attr("type")?;
    if !KINDS.contains(&kind) {
        return None;
    }
    let formulas = ["formula1", "formula2"]
        .iter()
        .filter_map(|name| element.child(name))
        .map(Element::text)
        .collect();
    let text = |key: &str| {
        element
            .attr(key)
            .filter(|v| !v.is_empty())
            .map(str::to_owned)
    };
    Some(DataValidation {
        range: element.attr("sqref")?.to_owned(),
        kind: kind.to_owned(),
        operator: text("operator"),
        formulas,
        allow_blank: flag(element, "allowBlank"),
        dropdown: flag(element, "showDropDown").then_some(false),
        error_style: text("errorStyle"),
        error: text("error"),
        prompt: text("prompt"),
    })
}

pub fn read_data_validations(top: &Element) -> Vec<DataValidation> {
    top.child("dataValidations")
        .into_iter()
        .flat_map(Element::elements)
        .filter(|e| e.local_name() == "dataValidation")
        .filter_map(validation_of)
        .collect()
}
