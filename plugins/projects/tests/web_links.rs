use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

const HANDBOOK: &str = "https://handbook.example/ropes?page=2#knots";

fn sent(w: &mut World, method: Method, address: &str, body: &Value) -> bool {
    matches!(w.app.visit(method, address, body), Answer::Redirect(_))
}

fn add(w: &mut World, place: &Value, title: &str, url: &str) -> bool {
    let link = json!({"title": title, "url": url});
    let body = json!({"place": place, "link": link, "back": "/"});
    sent(w, Method::Post, "/weblinks", &body)
}

fn on_issue(w: &mut World, id: i64) -> Value {
    w.read(&format!("/issue/{id}"))["webLinks"].clone()
}

fn shortcuts(w: &mut World) -> Value {
    match w.app.visit(Method::Get, "/WEB/summary", &json!({})) {
        Answer::Page(screen) => {
            let props: Value = acloud::serde_json::from_str(&screen.props).unwrap();
            props["shortcuts"].clone()
        }
        other => panic!("not a page: {other:?}"),
    }
}

#[test]
fn an_issue_leads_to_web_pages_and_a_clone_takes_them_along() {
    let mut w = World::new();
    w.project("WEB");
    let id = w.issue("WEB", "Rope");
    let place = json!({"issue": id});
    assert!(add(&mut w, &place, " Knots ", HANDBOOK));
    assert!(add(&mut w, &place, "", "https://example.org/"));
    for wrong in [
        "http://example.org",
        "javascript:alert(1)",
        "https://",
        "https://a b",
        "",
    ] {
        assert!(!add(&mut w, &place, "x", wrong), "{wrong}");
    }
    let held = on_issue(&mut w, id);
    assert_eq!(held[0]["title"], "Knots");
    assert_eq!(held[0]["url"], HANDBOOK);
    assert_eq!(held[1]["title"], "example.org");
    let made = w.send(
        &format!("/issue/{id}/copy"),
        json!({"summary": "Rope 2", "links": true}),
    );
    let copy = made["issue"]["id"]
        .as_i64()
        .or(made["id"].as_i64())
        .unwrap();
    assert_eq!(on_issue(&mut w, copy)[1]["url"], "https://example.org/");
    let address = format!("/weblinks/{}", held[0]["id"]);
    assert!(sent(
        &mut w,
        Method::Delete,
        &address,
        &json!({"back": "/"})
    ));
    let detail = w.read(&format!("/issue/{id}"));
    assert_eq!(detail["webLinks"].as_array().unwrap().len(), 1);
    let told = detail["activity"].as_array().unwrap();
    assert!(told.iter().any(|entry| entry["oldValue"] == "web Knots"));
}

#[test]
fn shortcuts_and_links_of_a_release_are_changed_by_administrators_only() {
    let mut w = World::new();
    let project = json!({"project": w.project("WEB")});
    w.member("WEB", BEN, "member");
    w.send(
        "/WEB/config",
        json!({"action": "addVersion", "name": "Summer"}),
    );
    let release = json!({"version": w.named("WEB", "versions", "Summer")});
    assert!(add(&mut w, &project, "Handbook", HANDBOOK));
    assert!(add(&mut w, &release, "Notes", HANDBOOK));
    assert_eq!(w.read("/WEB/releases")[0]["links"][0]["title"], "Notes");
    let id = shortcuts(&mut w)[0]["id"].clone();
    let address = format!("/weblinks/{id}");
    let link = json!({"title": "Manual", "url": HANDBOOK});
    let change = json!({"link": link, "back": "/"});
    w.act(BEN);
    assert!(!add(&mut w, &project, "Mine", HANDBOOK));
    assert!(!add(&mut w, &release, "Mine", HANDBOOK));
    assert!(!sent(&mut w, Method::Put, &address, &change));
    assert_eq!(shortcuts(&mut w)[0]["title"], "Handbook");
    w.act(MIA);
    assert!(!sent(
        &mut w,
        Method::Delete,
        &address,
        &json!({"back": "/"})
    ));
    w.act(ANNA);
    assert!(sent(&mut w, Method::Put, &address, &change));
    assert_eq!(shortcuts(&mut w)[0]["title"], "Manual");
    assert!(sent(
        &mut w,
        Method::Delete,
        &address,
        &json!({"back": "/"})
    ));
    assert_eq!(shortcuts(&mut w), json!([]));
}
