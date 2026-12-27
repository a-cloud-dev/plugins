use serde_json::{Value, json};

use super::{Done, PITCH, Table};

fn remarks(table: &mut Table, slide: usize) -> Result<Value, String> {
    table.run(0, "comment.list", json!({ "slide": slide }))
}

#[test]
fn a_comment_goes_to_the_shape_and_slide_where_it_was_begun() -> Done {
    let mut table = Table::with(PITCH, 2)?;
    let note = table.boxed(0, "Miete", 10)?;
    table.agree()?;
    table.run(0, "edit.select", json!({ "ids": [note] }))?;
    let held = table.run(0, "surface.hold", json!({}))?;
    assert_eq!(held["frames"].as_array().map(Vec::len), Some(1), "{held}");
    table.run(1, "slide.go", json!({ "index": 1 }))?;
    table.run(1, "slide.move", json!({ "from": 1, "to": 0 }))?;
    table.agree()?;
    table.run(0, "slide.go", json!({ "index": 2 }))?;
    let held = table.run(0, "surface.held", json!({}))?;
    assert_eq!((&held["slide"], &held["gone"]), (&json!(1), &json!(false)));
    assert_eq!(held["frames"], json!([]));
    table.run(0, "surface.remark", json!({ "text": "Stimmt das?" }))?;
    assert_eq!(remarks(&mut table, 1)?[0]["text"], "Stimmt das?");
    assert_eq!(remarks(&mut table, 2)?, json!([]));
    assert_eq!(table.run(0, "surface.held", json!({}))?, Value::Null);
    Ok(())
}

#[test]
fn a_comment_on_a_shape_drawn_at_once_with_another_stays_with_its_own() -> Done {
    let mut table = Table::with(PITCH, 2)?;
    let first = table.boxed(0, "left", 10)?;
    let second = table.boxed(1, "right", 500)?;
    assert_eq!(first, second);
    for who in [0, 1] {
        table.run(who, "edit.select", json!({ "ids": [first] }))?;
        table.run(who, "surface.hold", json!({}))?;
    }
    let places = |table: &mut Table| -> Result<[Value; 2], String> {
        Ok([
            table.run(0, "surface.held", json!({}))?["frames"].take(),
            table.run(1, "surface.held", json!({}))?["frames"].take(),
        ])
    };
    let before = places(&mut table)?;
    table.agree()?;
    assert_eq!(places(&mut table)?, before);
    Ok(())
}

#[test]
fn a_comment_whose_shape_is_deleted_meanwhile_is_not_put_elsewhere() -> Done {
    let mut table = Table::with(PITCH, 2)?;
    let note = table.boxed(0, "Miete", 10)?;
    table.agree()?;
    table.run(0, "edit.select", json!({ "ids": [note] }))?;
    table.run(0, "surface.hold", json!({}))?;
    table.run(1, "edit.select", json!({ "ids": [note] }))?;
    table.run(1, "edit.delete", json!({}))?;
    table.agree()?;
    assert_eq!(table.run(0, "surface.held", json!({}))?["gone"], true);
    let sent = table.run(0, "surface.remark", json!({ "text": "Stimmt das?" }));
    assert!(sent.is_err_and(|why| why.contains("commented on")));
    assert_eq!(remarks(&mut table, 0)?, json!([]));
    Ok(())
}
