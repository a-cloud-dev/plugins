use crate::model::{AutoFilter, FilterColumn, FilterCondition};
use crate::xml::Element;

const WILDCARD_OPS: [(&str, &str, &str); 4] = [
    ("contains", "*", "*"),
    ("beginsWith", "", "*"),
    ("endsWith", "*", ""),
    ("notContains", "*", "*"),
];

fn condition_of(element: &Element) -> Option<FilterCondition> {
    let value = element.attr("val")?.to_owned();
    let op = element.attr("operator").unwrap_or("equal");
    if matches!(op, "equal" | "notEqual") {
        let negated = op == "notEqual";
        for (name, head, tail) in WILDCARD_OPS {
            let wants_negated = name == "notContains";
            if negated != wants_negated {
                continue;
            }
            let inner = value
                .strip_prefix(head)
                .and_then(|rest| rest.strip_suffix(tail));
            if let Some(inner) = inner.filter(|_| !head.is_empty() || !tail.is_empty()) {
                return Some(FilterCondition {
                    op: name.to_owned(),
                    value: inner.to_owned(),
                });
            }
        }
    }
    Some(FilterCondition {
        op: op.to_owned(),
        value,
    })
}

fn column_of(element: &Element) -> Option<FilterColumn> {
    let col: u32 = element.attr("colId")?.parse().ok()?;
    if let Some(filters) = element.child("filters") {
        let mut values: Vec<String> = filters
            .elements()
            .filter(|f| f.local_name() == "filter")
            .filter_map(|f| f.attr("val").map(str::to_owned))
            .collect();
        if matches!(filters.attr("blank"), Some("1" | "true")) {
            values.push(String::new());
        }
        let others = filters.elements().any(|f| f.local_name() != "filter");
        return (!others).then_some(FilterColumn {
            col,
            values: Some(values),
            ..FilterColumn::default()
        });
    }
    let custom = element.child("customFilters")?;
    let conditions: Vec<FilterCondition> = custom
        .elements()
        .filter(|c| c.local_name() == "customFilter")
        .filter_map(condition_of)
        .collect();
    (!conditions.is_empty()).then_some(FilterColumn {
        col,
        values: None,
        conditions,
        all: matches!(custom.attr("and"), Some("1" | "true")),
    })
}

pub fn read_auto_filter(top: &Element) -> Option<AutoFilter> {
    let element = top.child("autoFilter")?;
    Some(AutoFilter {
        range: element.attr("ref")?.to_owned(),
        columns: element
            .elements()
            .filter(|c| c.local_name() == "filterColumn")
            .filter_map(column_of)
            .collect(),
    })
}
