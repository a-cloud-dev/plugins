use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

use super::order::{bill, confirm, learnt, post, row, three};
use super::world::{give, names, props, settle, shelf, started};

fn put(app: &mut TestApp, path: &str, body: &Value) -> Answer {
    app.visit(Method::Put, path, body)
}

fn named(app: &mut TestApp, list: &str, name: &str) -> Value {
    let all = shelf(app, "")[list].clone();
    let all = all.as_array().cloned().unwrap_or_default();
    let found = all.into_iter().find(|one| one["name"] == name);
    found.unwrap_or_default()
}

fn field(app: &mut TestApp, name: &str, sort: &str) -> Value {
    let choices = if sort == "choice" {
        json!([{ "id": 0, "name": "Haus" }, { "id": 0, "name": "Garten" }])
    } else {
        json!([])
    };
    let new = json!({ "name": name, "sort": sort, "choices": choices, "is_column": true });
    post(app, "/own", &new);
    named(app, "fields", name)["id"].clone()
}

fn fill(app: &mut TestApp, name: &str, field: &Value, text: &str) -> Answer {
    let id = row(app, name)["id"].clone();
    let filled = json!({ "ids": [id], "field": field, "text": text });
    post(app, "/values", &filled)
}

fn tag(app: &mut TestApp, name: &str, tag: &str) {
    let id = row(app, name)["id"].clone();
    post(
        app,
        "/tags",
        &json!({ "ids": [id], "tag": tag, "on": true }),
    );
}

#[test]
fn each_sort_of_field_is_kept_and_found_by_its_value() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    for (sort, text, kept, hit, miss) in [
        (
            "text",
            " Große Fähre ",
            "Große Fähre",
            "holds=grosse",
            "holds=boot",
        ),
        (
            "number",
            "-12.5",
            "-12.5",
            "least=-13&most=-12",
            "least=-12",
        ),
        (
            "money",
            "1.234,50 CHF",
            "1234.50 CHF",
            "least=1000",
            "most=1000",
        ),
        (
            "day",
            "2026-05-01",
            "2026-05-01",
            "least=2026-05-01&most=2026-05-01",
            "most=2026-04-30",
        ),
        ("truth", "yes", "yes", "holds=yes", "holds=no"),
        ("choice", "2", "2", "holds=2", "holds=1"),
    ] {
        let id = field(&mut app, sort, sort);
        fill(&mut app, "a.pdf", &id, text);
        let own = row(&mut app, "a.pdf")["own"].clone();
        let own = own.as_array().cloned().unwrap_or_default();
        assert!(
            own.contains(&json!({ "field": id, "text": kept })),
            "{own:?}"
        );
        for (query, wanted) in [(hit, vec!["a.pdf"]), (miss, vec![]), ("", vec!["a.pdf"])] {
            let found = shelf(&mut app, &format!("?field={id}&{query}"));
            assert_eq!(names(&found), wanted, "{sort} {query}");
        }
    }
    Ok(())
}

#[test]
fn what_does_not_fit_is_refused_and_an_empty_value_goes() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    for (sort, text) in [
        ("number", "zwölf"),
        ("money", "viel"),
        ("day", "2026-13-01"),
        ("truth", "ja"),
        ("choice", "9"),
        ("link", "3"),
    ] {
        let id = field(&mut app, sort, sort);
        fill(&mut app, "a.pdf", &id, text);
    }
    assert_eq!(row(&mut app, "a.pdf")["own"], json!([]));
    let id = field(&mut app, "Projekt", "text");
    fill(&mut app, "a.pdf", &id, "Bad");
    assert_eq!(
        row(&mut app, "a.pdf")["own"].as_array().map(Vec::len),
        Some(1)
    );
    fill(&mut app, "a.pdf", &id, " ");
    assert_eq!(row(&mut app, "a.pdf")["own"], json!([]));

    field(&mut app, "PROJEKT", "text");
    let fields = shelf(&mut app, "")["fields"].clone();
    assert_eq!(fields.as_array().map(Vec::len), Some(7));
    Ok(())
}

#[test]
fn a_choice_keeps_its_documents_when_renamed_and_loses_them_when_removed() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let id = field(&mut app, "Ort", "choice");
    fill(&mut app, "a.pdf", &id, "1");
    fill(&mut app, "b.pdf", &id, "2");
    let choices = json!([{ "id": 1, "name": "Wohnung" }, { "id": 0, "name": "Keller" }]);
    let new = json!({ "name": "Wo", "sort": "choice", "choices": choices, "is_column": false });
    put(&mut app, &format!("/own/{id}"), &new);

    let kept = named(&mut app, "fields", "Wo");
    let choices = json!([{ "id": 1, "name": "Wohnung" }, { "id": 3, "name": "Keller" }]);
    assert_eq!((&kept["id"], &kept["choices"]), (&id, &choices));
    assert_eq!(names(&shelf(&mut app, &format!("?field={id}"))), ["a.pdf"]);
    app.visit(Method::Delete, &format!("/own/{id}"), &json!({}));
    assert_eq!(row(&mut app, "a.pdf")["own"], json!([]));
    assert_eq!(shelf(&mut app, "")["fields"], json!([]));
    Ok(())
}

#[test]
fn links_stand_on_both_sides_and_only_while_both_may_be_seen() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = three(&mut app)?;
    let id = field(&mut app, "Gehört zu", "link");
    let one = row(&mut app, "a.pdf")["id"].clone();
    let other = row(&mut app, "c.pdf");
    let link = json!({ "id": one, "field": id, "other": other["id"], "on": true });
    post(&mut app, "/links", &link);
    let of = |app: &mut TestApp, id: &Value| {
        let found = app.visit(Method::Get, &format!("/documents/{id}/links"), &json!({}));
        let found = props(found).as_array().cloned().unwrap_or_default();
        found
            .iter()
            .map(|one| one["name"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(of(&mut app, &one), ["c.pdf"]);
    assert_eq!(of(&mut app, &other["id"]), ["a.pdf"]);
    let path = format!("/documents/{one}/linkable?words=eiche");
    let offered = props(app.visit(Method::Get, &path, &json!({})));
    assert_eq!(offered[0]["name"], "c.pdf");
    let path = format!("/documents/{one}/linkable");
    let offered = props(app.visit(Method::Get, &path, &json!({})));
    assert_eq!(offered.as_array().map(Vec::len), Some(2));

    app.stand_ins().add_group("8", "House", &["1", "2"]);
    app.stand_ins()
        .share_file(&folder, Grantee::Group("8".to_owned()), false);
    app.sign_in("2", "Ada");
    give(&mut app, "2", &folder);
    settle(&mut app)?;
    assert_eq!(shelf(&mut app, "")["fields"], json!([]));
    assert!(of(&mut app, &one).is_empty());
    let own = row(&mut app, "a.pdf")["id"].clone();
    let foreign = json!({ "id": own, "field": id, "other": one, "on": true });
    assert!(matches!(
        post(&mut app, "/links", &foreign),
        Answer::NotFound
    ));
    assert!(matches!(
        fill(&mut app, "a.pdf", &id, "x"),
        Answer::NotFound
    ));
    assert!(names(&shelf(&mut app, &format!("?field={id}"))).is_empty());
    app.sign_in("1", "Bea");

    let file = other["file"].as_str().unwrap_or_default().to_owned();
    app.stand_ins().remove_file(&file);
    assert!(of(&mut app, &one).is_empty());
    Ok(())
}

#[test]
fn a_tag_stands_for_the_tags_in_it() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    post(
        &mut app,
        "/labels",
        &json!({ "name": "Haus", "colour": "green" }),
    );
    let house = named(&mut app, "tags", "Haus")["id"].clone();
    post(
        &mut app,
        "/labels",
        &json!({ "name": "Miete", "parent": house }),
    );
    let rent = named(&mut app, "tags", "Miete");
    tag(&mut app, "a.pdf", "Miete");
    tag(&mut app, "c.pdf", "Haus");
    post(
        &mut app,
        "/rules",
        &json!({ "has_tag": "Haus", "kind": "Wohnen" }),
    );
    learnt(&mut app)?;

    assert_eq!(rent["parent"], house);
    assert_eq!(named(&mut app, "tags", "Haus")["colour"], "green");
    assert_eq!(
        names(&shelf(&mut app, &format!("?tag={house}"))),
        ["a.pdf", "c.pdf"]
    );
    assert_eq!(
        names(&shelf(&mut app, &format!("?tag={}", rent["id"]))),
        ["a.pdf"]
    );
    let kind = named(&mut app, "kinds", "Wohnen")["id"].clone();
    assert_eq!(row(&mut app, "a.pdf")["kind"], kind);
    let circle = json!({ "name": "Haus", "parent": rent["id"] });
    put(&mut app, &format!("/tags/{house}"), &circle);
    assert_eq!(named(&mut app, "tags", "Haus")["parent"], Value::Null);
    app.visit(Method::Delete, &format!("/labels/{house}"), &json!({}));
    assert_eq!(named(&mut app, "tags", "Miete")["parent"], Value::Null);

    app.sign_in("2", "Ada");
    let foreign = json!({ "name": "Meins", "parent": rent["id"] });
    assert!(matches!(
        post(&mut app, "/labels", &foreign),
        Answer::NotFound
    ));
    Ok(())
}

#[test]
fn new_documents_get_the_inbox_tag_until_they_are_confirmed() -> acloud::Result<()> {
    let mut app = started()?;
    post(
        &mut app,
        "/labels",
        &json!({ "name": "Eingang", "is_inbox": true }),
    );
    let folder = three(&mut app)?;
    let letter = bill("Hafenwerk GmbH", "01.10.2025", "HW-3", "ein Tau");
    app.stand_ins().add_file(Some(&folder), "d.pdf", &letter);
    settle(&mut app)?;
    learnt(&mut app)?;
    let tag = named(&mut app, "tags", "Eingang")["id"].clone();
    let id = row(&mut app, "d.pdf")["id"].clone();

    assert_eq!(names(&shelf(&mut app, &format!("?tag={tag}"))), ["d.pdf"]);
    confirm(&mut app, "d.pdf");
    assert_eq!(row(&mut app, "d.pdf")["tags"], json!([]));
    post(&mut app, "/reopened", &json!({ "ids": [id] }));
    assert_eq!(row(&mut app, "d.pdf")["tags"], json!([tag]));
    Ok(())
}

#[test]
fn rules_ask_and_set_fields_and_wait_for_their_day() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let place = field(&mut app, "Ort", "choice");
    let cost = field(&mut app, "Kosten", "number");
    let until = field(&mut app, "Frist", "day");
    fill(&mut app, "b.pdf", &place, "1");
    fill(&mut app, "a.pdf", &cost, "50");
    let sets = json!({ "if_field": cost, "if_least": "10", "own": place, "own_text": "2" });
    post(&mut app, "/rules", &sets);
    let always = json!({ "words": "hafenwerk", "own": place, "own_text": "2" });
    post(&mut app, "/rules", &always);
    let due =
        json!({ "moment": "day", "base": "own", "day_field": until, "days": -3, "tag": "Bald" });
    post(&mut app, "/rules", &due);
    post(
        &mut app,
        "/rules",
        &json!({ "words": "eiche", "own": cost, "own_text": "viel" }),
    );
    learnt(&mut app)?;
    let held = |app: &mut TestApp, name: &str| row(app, name)["own"].clone();
    let is_in = |held: &Value, text: &str| {
        let held = held.as_array().cloned().unwrap_or_default();
        held.contains(&json!({ "field": place, "text": text }))
    };

    assert_eq!(
        shelf(&mut app, "")["rules"].as_array().map(Vec::len),
        Some(3)
    );
    assert!(is_in(&held(&mut app, "a.pdf"), "2") && is_in(&held(&mut app, "b.pdf"), "1"));
    fill(&mut app, "a.pdf", &until, "2099-01-01");
    fill(&mut app, "c.pdf", &until, "2026-01-01");
    learnt(&mut app)?;
    assert_eq!(row(&mut app, "a.pdf")["tags"], json!([]));
    assert_eq!(
        row(&mut app, "c.pdf")["tags"].as_array().map(Vec::len),
        Some(1)
    );
    app.visit(Method::Delete, &format!("/own/{place}"), &json!({}));
    assert_eq!(
        shelf(&mut app, "")["rules"].as_array().map(Vec::len),
        Some(1)
    );
    Ok(())
}
