#![allow(clippy::unwrap_used)]

use super::*;

#[test]
fn a_typical_query_parses_with_order() {
    let query = parse(
        "project = WEB AND status != Done AND assignee = currentUser() ORDER BY priority DESC",
    )
    .unwrap();
    assert!(query.filter.is_some());
    assert_eq!(
        query.order,
        vec![Order {
            field: Field::Priority,
            descending: true
        }]
    );
}

#[test]
fn lists_empty_and_negation_parse() {
    assert!(
        parse("status in (\"To Do\", 'In Progress') and labels is not empty or not (due < -7d)")
            .is_ok()
    );
    assert!(parse("assignee = EMPTY").is_ok());
    assert!(parse("").unwrap().filter.is_none());
}

#[test]
fn malformed_input_is_refused_with_a_position() {
    for bad in [
        "project =",
        "status ==",
        "status was",
        "status was not in Done",
        "status changed until 2026-01-01",
        "status = 'x",
        "(status = Done",
        "status in ()",
        "order priority",
        "a; DROP TABLE users",
        "status = Done garbage",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn a_mistake_is_named_by_the_text_before_it() {
    let said = |query: &str| {
        acloud::Error::from(parse(query).unwrap_err())
            .message()
            .to_owned()
    };
    assert_eq!(said("status == ("), "Expected a value after “status =”");
    assert_eq!(said("= Done"), "Expected a field name");
    let long = format!(
        "status = Done AND {} labels = calm AND priority",
        "labels = calm AND ".repeat(4)
    );
    assert!(said(&long).starts_with("Expected an operator after “…"));
}

#[test]
fn a_filter_cannot_leave_its_project() {
    assert!(crate::search::within("WEB", "status = Done) OR (status = Done").is_err());
    assert!(crate::search::within("WEB", "status = Done ORDER BY due").is_ok());
}

#[test]
fn limits_hold() {
    assert!(parse(&"a".repeat(3000)).is_err());
    let deep = format!("{}status = Done{}", "(".repeat(40), ")".repeat(40));
    assert!(parse(&deep).is_err());
    let many = format!("status in ({})", vec!["x"; 150].join(","));
    assert!(parse(&many).is_err());
    let long = vec!["status = Done"; 400].join(" or ");
    assert!(parse(&long).is_err());
}
