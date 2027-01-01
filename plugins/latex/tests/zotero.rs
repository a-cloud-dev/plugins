use acloud::fetch::HeaderValue;
use acloud::host::SettingValue;
use acloud::pages::Answer;
use acloud::serde_json::json;

use crate::kit::Desk;

const API: &str = "https://api.zotero.org";
const SEA: &str = "@book{sea,\n\ttitle = {The Sea}\n}\n";

fn on() -> Desk {
    let mut desk = Desk::undeclared();
    desk.app.set_setting("zotero", SettingValue::Boolean(true));
    let mut held = desk.app.stand_ins();
    held.answer(&format!("{API}/keys/current"), 200, r#"{"userID": 12}"#);
    let groups = r#"[{"id": 4, "data": {"name": "Harbour"}}]"#;
    held.answer(&format!("{API}/users/12/groups"), 200, groups);
    let mine = r#"[{"key": "ABCD2345", "data": {"name": "Tides"}}]"#;
    held.answer(&format!("{API}/users/12/collections"), 200, mine);
    held.answer(&format!("{API}/groups/4/collections"), 200, "[]");
    drop(held);
    desk
}

fn list(desk: &mut Desk, source: &str, pages: &[&str]) {
    let mut held = desk.app.stand_ins();
    let at = format!(
        "{API}/{source}/items/top?format=json&include=bibtex&sort=dateAdded&direction=asc&limit=100&start="
    );
    held.answer(&at, 200, "[]");
    for (number, page) in pages.iter().enumerate() {
        let one = json!({"key": "ABCD2345", "bibtex": page});
        let page = json!([one]).to_string();
        held.answer(&format!("{at}{}", number * 100), 200, page.as_str());
    }
}

fn body(desk: &mut Desk, project: i64) -> String {
    let entry = desk.entry(project, "zotero.bib");
    desk.whole(&format!(
        "/projects/{project}/entries/{entry}?part={{part}}"
    ))
}

#[test]
fn a_list_of_zotero_becomes_a_file_and_is_fetched_again() {
    let mut desk = on();
    let project = desk.project("blank");
    let path = format!("/projects/{project}/zotero");
    assert_eq!(desk.data(&path)["has_key"], false);
    assert!(desk.app.stand_ins().requests.is_empty());
    desk.put(&path, json!({"key": " abc "}));
    let shown = desk.data(&path);
    let shelves = json!([
        {"source": "users/12", "name": "", "inside": false},
        {"source": "users/12/collections/ABCD2345", "name": "Tides", "inside": true},
        {"source": "groups/4", "name": "Harbour", "inside": false},
    ]);
    assert_eq!(
        (&shown["has_key"], &shown["shelves"]),
        (&json!(true), &shelves)
    );
    let source = "users/12/collections/ABCD2345";
    list(&mut desk, source, &[SEA, SEA]);
    let wish = json!({"source": source, "name": "Tides"});
    assert_eq!(
        Desk::answered(&desk.post(&path, wish.clone())),
        json!({"fresh": [], "missing": 0, "names": []})
    );
    assert_eq!(body(&mut desk, project).matches("@book{sea").count(), 2);
    assert!(body(&mut desk, project).contains("@book{sea-2,"));
    let shown = desk.data(&path);
    assert_eq!(
        (&shown["source"], &shown["name"]),
        (&json!(source), &json!("Tides"))
    );
    list(&mut desk, source, &["@book{tide,\n}"]);
    let fresh = Desk::answered(&desk.post(&path, wish));
    assert_eq!(fresh["fresh"].as_array().map(Vec::len), Some(1));
    for one in &desk.app.stand_ins().requests {
        let is_signed = one
            .headers
            .iter()
            .any(|(_, value)| matches!(value, HeaderValue::Bearer(_)));
        assert!(is_signed && one.url.starts_with(API), "{}", one.url);
    }
}

#[test]
fn a_key_zotero_refuses_is_not_kept_and_a_dead_one_is_said() {
    let mut desk = on();
    let project = desk.project("blank");
    let path = format!("/projects/{project}/zotero");
    let current = format!("{API}/keys/current");
    desk.app.stand_ins().answer(&current, 403, "Invalid key");
    let refused = desk.put(&path, json!({"key": "abc"}));
    assert!(matches!(refused, Answer::Invalid(_)), "{refused:?}");
    assert!(desk.app.stand_ins().secrets.is_empty());
    desk.app
        .stand_ins()
        .answer(&current, 200, r#"{"userID": 12}"#);
    desk.put(&path, json!({"key": "abc"}));
    desk.app.stand_ins().answer(&current, 403, "Invalid key");
    let shown = desk.data(&path);
    assert_eq!(
        (&shown["is_refused"], &shown["shelves"]),
        (&json!(true), &json!([]))
    );
    desk.put(&path, json!({"key": ""}));
    assert!(desk.app.stand_ins().secrets.is_empty());
}

#[test]
fn nothing_is_asked_that_is_no_list_or_not_allowed() {
    let mut desk = on();
    let project = desk.project("blank");
    let path = format!("/projects/{project}/zotero");
    let wish = json!({"source": "keys/current?x=", "name": "x"});
    assert!(matches!(desk.post(&path, wish), Answer::NotFound));
    desk.app.set_setting("zotero", SettingValue::Boolean(false));
    let wish = json!({"source": "users/12", "name": "x"});
    assert!(matches!(desk.post(&path, wish), Answer::Invalid(_)));
    assert!(matches!(desk.get(&path), Answer::Invalid(_)));
    assert!(desk.app.stand_ins().requests.is_empty());
    let shown = desk.props(&format!("/projects/{project}"));
    assert_eq!(shown["has_zotero"], false);
}

#[test]
fn a_group_the_key_may_not_read_does_not_hide_the_other_lists() {
    let mut desk = on();
    let project = desk.project("blank");
    let path = format!("/projects/{project}/zotero");
    desk.put(&path, json!({"key": "abc"}));
    let closed = format!("{API}/groups/4/collections");
    desk.app.stand_ins().answer(&closed, 403, "Forbidden");
    let shown = desk.data(&path);
    assert_eq!(shown["is_refused"], false);
    let sources = shown["shelves"].as_array().map(Vec::len);
    assert_eq!(sources, Some(2), "{shown}");
}

#[test]
fn what_zotero_gives_no_source_for_is_counted_and_named() {
    let mut desk = on();
    let project = desk.project("blank");
    let path = format!("/projects/{project}/zotero");
    desk.put(&path, json!({"key": "abc"}));
    let items = json!([
        {"key": "AAAA2345", "bibtex": SEA},
        {"key": "BBBB2345", "bibtex": "\n"},
        {"key": "CCCC2345"},
        {"key": "../x", "bibtex": ""},
    ]);
    let named = json!([
        {"key": "BBBB2345", "data": {"title": "", "note": "<p>Ask <b>the</b> pilot &amp; crew</p>"}},
        {"key": "CCCC2345", "data": {"title": "Chart.pdf"}},
    ]);
    let mut held = desk.app.stand_ins();
    let top = format!(
        "{API}/users/12/items/top?format=json&include=bibtex&sort=dateAdded&direction=asc&limit=100&start="
    );
    held.answer(&format!("{top}0"), 200, items.to_string());
    held.answer(&format!("{top}100"), 200, "[]");
    let asked = format!("{API}/users/12/items?itemKey=BBBB2345,CCCC2345");
    held.answer(&asked, 200, named.to_string());
    drop(held);
    let wish = json!({"source": "users/12", "name": "x"});
    let told = Desk::answered(&desk.post(&path, wish));
    assert_eq!(told["missing"], 3);
    assert_eq!(told["names"], json!(["Ask the pilot & crew", "Chart.pdf"]));
    assert!(body(&mut desk, project).contains("@book{sea,"));
}
