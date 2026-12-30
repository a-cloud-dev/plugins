use acloud::http::Method;
use acloud::serde_json::{Value, json};
use acloud::testing::TestApp;

use super::world::{FAX, LETTER, MIXED, folder_with, names, props, shelf, started};

fn three(app: &mut TestApp) -> acloud::Result<Vec<Value>> {
    let files = [
        ("a-power.pdf", LETTER),
        ("b-copy.pdf", LETTER),
        ("c-both.pdf", MIXED),
    ];
    folder_with(app, &files)?;
    let rows = shelf(app, "?order=name")["rows"].clone();
    Ok(rows.as_array().cloned().unwrap_or_default())
}

#[test]
fn every_word_has_to_be_there_and_some_must_not() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let mut found = |words: &str| names(&shelf(&mut app, &format!("?order=name&words={words}")));

    assert_eq!(found("möwenbucht ÜBERSEE"), ["c-both.pdf"]);
    assert_eq!(found("grundpreis -übersee"), ["a-power.pdf", "b-copy.pdf"]);
    assert_eq!(
        found("%22seite zwei nennt%22"),
        ["a-power.pdf", "b-copy.pdf"]
    );
    assert_eq!(found("%22zwei seite%22"), Vec::<String>::new());
    assert_eq!(found("preis b-copy"), ["b-copy.pdf"]);
    assert_eq!(found("100%25_"), Vec::<String>::new());
    Ok(())
}

#[test]
fn the_same_file_twice_is_said() -> acloud::Result<()> {
    let mut app = started()?;
    let rows = three(&mut app)?;
    let copies: Vec<_> = rows.iter().map(|row| row["copies"].clone()).collect();

    assert_eq!(json!(copies), json!([2, 2, 1]));
    assert_eq!(names(&shelf(&mut app, "?show=twice")).len(), 2);
    Ok(())
}

#[test]
fn fields_and_tags_narrow_the_list_and_a_view_keeps_them() -> acloud::Result<()> {
    let mut app = started()?;
    let rows = three(&mut app)?;
    let ids = json!([rows[0]["id"], rows[2]["id"]]);
    let fields = json!({ "sender": "Stadtwerke", "kind": "Invoice", "date": "2026-03-01" });
    app.visit(
        Method::Post,
        "/fields",
        &json!({ "ids": ids, "fields": fields }),
    );
    app.visit(
        Method::Post,
        "/tags",
        &json!({ "ids": [rows[0]["id"]], "tag": "Taxes", "on": true }),
    );

    let all = shelf(&mut app, "");
    let [sender, kind, tag] = ["senders", "kinds", "tags"].map(|group| all[group][0]["id"].clone());
    let query = format!("?sender={sender}&kind={kind}&from=2026-01-01&to=2026-12-31");
    let wanted = shelf(&mut app, &query)["wanted"].clone();
    app.visit(
        Method::Post,
        "/views",
        &json!({ "name": "Taxes 2026", "wanted": wanted }),
    );

    assert_eq!(names(&shelf(&mut app, &query)).len(), 2);
    assert_eq!(
        names(&shelf(&mut app, &format!("?tag={tag}"))),
        ["a-power.pdf"]
    );
    assert_eq!(
        names(&shelf(&mut app, "?to=2026-02-28")),
        Vec::<String>::new()
    );
    let view = shelf(&mut app, "")["views"][0].clone();
    assert_eq!(
        (&view["name"], &view["wanted"]["sender"]),
        (&json!("Taxes 2026"), &sender)
    );

    app.visit(Method::Delete, &format!("/labels/{sender}"), &json!({}));
    app.visit(
        Method::Delete,
        &format!("/views/{}", view["id"]),
        &json!({}),
    );
    let after = shelf(&mut app, "?order=name");
    assert_eq!(after["rows"][0]["sender"], Value::Null);
    assert_eq!(
        (&after["views"], after["rows"][0]["kind"] == kind),
        (&json!([]), true)
    );
    Ok(())
}

#[test]
fn a_long_list_comes_in_parts() -> acloud::Result<()> {
    let mut app = started()?;
    let names_of: Vec<String> = (0..60).map(|number| format!("{number:02}.pdf")).collect();
    let files: Vec<(&str, &[u8])> = names_of
        .iter()
        .map(|name| (name.as_str(), &b"broken"[..]))
        .collect();
    folder_with(&mut app, &files)?;

    let first = shelf(&mut app, "?order=name");
    let second = shelf(&mut app, "?order=name&part=1");

    assert_eq!((names(&first).len(), &first["total"]), (50, &json!(60)));
    assert_eq!(names(&second), names_of[50..]);
    Ok(())
}

#[test]
fn a_folder_narrows_the_list_to_what_is_in_it() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "A");
    let inner = app.stand_ins().add_folder(Some(&folder), "B");
    let beside = app.stand_ins().add_folder(Some(&folder), "B 2");
    app.stand_ins().add_file(Some(&inner), "in.pdf", FAX);
    app.stand_ins()
        .add_file(Some(&beside), "beside.pdf", b"broken");
    super::world::give(&mut app, "1", &folder);
    app.run_workers()?;

    let all = shelf(&mut app, "");
    let place = all["folders"].as_array().and_then(|folders| {
        folders
            .iter()
            .find(|folder| folder["name"] == "A / B")
            .cloned()
    });
    let place = place.unwrap_or_default()["id"].clone();

    assert_eq!(
        names(&shelf(&mut app, &format!("?place={place}"))),
        ["in.pdf"]
    );
    Ok(())
}

#[test]
fn a_folder_already_in_the_list_is_said() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = folder_with(&mut app, &[])?;
    let again = props(app.visit(Method::Post, "/folders", &json!({ "folder": folder })));
    assert_eq!(again, json!("known"));
    Ok(())
}
