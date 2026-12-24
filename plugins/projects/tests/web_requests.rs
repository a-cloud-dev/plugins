use crate::common::*;
use acloud::fetch::{Body, Request};
use acloud::serde_json::{Value, json};

const SERVER: &str = "hooks.example.org";

fn body(sent: &Request) -> Value {
    match &sent.body {
        Body::Bytes(bytes) => acloud::serde_json::from_slice(bytes).unwrap(),
        other => panic!("{other:?}"),
    }
}

fn call(to: &str, path: &str, body: &str) -> Value {
    let call = json!({"to": to, "method": "POST", "path": path, "body": body});
    json!({"name": "Tell others", "event": "created",
        "steps": [{"actions": [{"kind": "web", "argument": call.to_string()}]}]})
}

fn outcomes(w: &mut World) -> Vec<(String, String)> {
    let runs = w.read("/WEB/rules/runs");
    let word = |run: &Value, name: &str| run[name].as_str().unwrap_or_default().to_owned();
    let runs = runs.as_array().unwrap();
    runs.iter()
        .map(|run| (word(run, "outcome"), word(run, "detail")))
        .collect()
}

#[test]
fn a_rule_sends_a_web_request_with_the_values_of_the_issue() {
    let mut w = World::new();
    w.project("WEB");
    w.app.stand_ins().server("requests", SERVER, 443);
    w.app
        .stand_ins()
        .answer("https://hooks.example.org/", 200, "{}");
    w.send(
        "/WEB/rules",
        call(SERVER, "/new/{key}", r#"{"text": "{key}: {summary}"}"#),
    );
    w.send("/WEB/rules", call(SERVER, "/plain", ""));
    w.issue("WEB", "The \"long\" rope");
    w.app.run_jobs().unwrap();
    let sent: Vec<(String, Value)> = w
        .app
        .stand_ins()
        .requests
        .iter()
        .map(|sent| (sent.url.clone(), body(sent)))
        .collect();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0].0, "https://hooks.example.org/new/WEB-1");
    assert_eq!(sent[0].1, json!({"text": "WEB-1: The \"long\" rope"}));
    assert_eq!(sent[1].1["issue"]["summary"], "The \"long\" rope");
    assert_eq!(sent[1].1["rule"], "Tell others");
}

#[test]
fn a_refused_request_stands_in_the_log() {
    let mut w = World::new();
    w.project("WEB");
    w.app.stand_ins().server("requests", SERVER, 8443);
    w.app
        .stand_ins()
        .answer("https://hooks.example.org:8443/", 404, "");
    w.send("/WEB/rules", call("hooks.example.org:8443", "/gone", ""));
    w.issue("WEB", "Rope");
    w.app.run_jobs().unwrap();
    let mut found = outcomes(&mut w);
    found.sort();
    assert_eq!(
        found,
        [
            ("done".to_owned(), "web".to_owned()),
            (
                "failed".to_owned(),
                "hooks.example.org:8443: 404".to_owned()
            ),
        ]
    );
}

#[test]
fn only_servers_an_administrator_entered_can_be_chosen() {
    let mut w = World::new();
    w.project("WEB");
    w.app.stand_ins().server("requests", SERVER, 443);
    for wrong in [
        call("elsewhere.example", "/", ""),
        call(SERVER, "new", ""),
        call(SERVER, "/with space", ""),
        call(SERVER, "/", &"x".repeat(2001)),
    ] {
        assert_eq!(w.app.post("/WEB/rules", &wrong).status, 422, "{wrong}");
    }
}

#[test]
fn a_request_carries_the_headers_of_the_rule() {
    let mut w = World::new();
    w.project("WEB");
    w.app.stand_ins().server("requests", SERVER, 443);
    let address = "https://hooks.example.org/";
    w.app.stand_ins().answer(address, 200, "{}");
    let with = |headers: &str| {
        let call = json!({"to": SERVER, "method": "POST", "path": "/", "headers": headers});
        json!({"name": "Tell", "event": "created",
            "steps": [{"actions": [{"kind": "web", "argument": call.to_string()}]}]})
    };
    for wrong in ["X-Team", "Host: elsewhere", "X Team: a", "X-Team: a\u{7}"] {
        assert_eq!(w.app.post("/WEB/rules", &with(wrong)).status, 422);
    }
    w.send(
        "/WEB/rules",
        with("X-Team: harbour\ncontent-type: text/plain"),
    );
    w.issue("WEB", "Rope");
    w.app.run_jobs().unwrap();
    let sent = w.app.stand_ins().requests[0].headers.clone();
    let names: Vec<&str> = sent.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["X-Team", "content-type"]);
}
