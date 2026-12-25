use crate::common::*;
use acloud::serde_json::{Value, json};

struct Harbour {
    w: World,
    done: i64,
    started: i64,
}

impl Harbour {
    fn new(key: &str) -> Self {
        let mut w = World::new();
        w.project(key);
        w.member(key, BEN, "member");
        let done = w.named(key, "statuses", "Done");
        let started = w.named(key, "statuses", "In Progress");
        Self { w, done, started }
    }

    fn gate(&mut self, key: &str, to: i64, gate: Value) -> u16 {
        let config = self.w.config(key);
        let ways = config["transitions"].as_array().unwrap();
        let way = ways.iter().find(|t| t["toStatusId"] == to).unwrap()["id"].clone();
        let change = json!({"action": "setGate", "id": way, "gate": gate});
        self.w.app.post(&format!("/{key}/config"), &change).status
    }

    fn step(&mut self, id: i64, to: i64) -> (u16, String) {
        let path = format!("/issue/{id}/move");
        let answer = self.w.app.post(&path, &json!({"statusId": to}));
        (answer.status, String::from_utf8(answer.body).unwrap())
    }

    fn offers(&mut self, id: i64, to: i64) -> bool {
        let shown = self.w.read(&format!("/issue/{id}"));
        let ways = shown["transitions"].as_array().unwrap();
        ways.iter().any(|way| way["toStatusId"] == to)
    }
}

#[test]
fn a_step_is_for_chosen_people_and_not_for_whoever_took_the_last_one() {
    let mut h = Harbour::new("FOU");
    let (done, started) = (h.done, h.started);
    assert_eq!(h.gate("FOU", done, json!({"who": "people"})), 422);
    assert_eq!(
        h.gate("FOU", done, json!({"who": "people", "people": ["mia"]})),
        422
    );
    assert_eq!(h.gate("FOU", done, json!({"except": "everybody"})), 422);
    assert_eq!(
        h.gate("FOU", started, json!({"who": "people", "people": ["ben"]})),
        200
    );
    assert_eq!(h.gate("FOU", done, json!({"except": "mover"})), 200);
    let id = h.w.issue("FOU", "Rope");
    assert!(!h.offers(id, started));
    assert!(h.step(id, started).1.contains("Only chosen people"));
    h.w.act(BEN);
    assert_eq!(h.step(id, started).0, 200);
    assert!(!h.offers(id, done));
    assert!(h.step(id, done).1.contains("Whoever took the last step"));
    h.w.act(ANNA);
    assert!(h.offers(id, done));
    assert_eq!(h.step(id, done).0, 200);
}

#[test]
fn a_step_is_only_for_issues_that_fit_and_says_why() {
    let mut h = Harbour::new("FIT");
    let done = h.done;
    let query = "priority >= High AND status was \"In Progress\"";
    assert_eq!(h.gate("FIT", done, json!({"query": "priority >"})), 422);
    assert_eq!(h.gate("FIT", done, json!({"query": query})), 200);
    let id = h.w.issue("FIT", "Rope");
    assert!(!h.offers(id, done));
    assert!(h.step(id, done).1.contains("only for issues that fit"));
    let told = json!({"query": query, "told": "Start it first."});
    assert_eq!(h.gate("FIT", done, told), 200);
    assert!(h.step(id, done).1.contains("Start it first."));
    let started = h.started;
    assert_eq!(h.step(id, started).0, 200);
    assert_eq!(h.step(id, done).0, 422);
    let answer =
        h.w.app
            .patch(&format!("/issue/{id}"), &json!({"priority": 5}));
    h.w.ok(answer);
    assert!(h.offers(id, done));
    assert_eq!(h.step(id, done).0, 200);
}

#[test]
fn a_step_wants_a_comment_made_for_it() {
    let mut h = Harbour::new("COM");
    let done = h.done;
    assert_eq!(h.gate("COM", done, json!({"needs": ["comment"]})), 200);
    let id = h.w.issue("COM", "Rope");
    assert!(h.step(id, done).1.contains("A comment"));
    let comments = format!("/issue/{id}/comments");
    h.w.act(BEN);
    h.w.send(&comments, json!({"body": doc("Not mine")}));
    h.w.act(ANNA);
    assert_eq!(h.step(id, done).0, 422);
    h.w.send(&comments, json!({"body": doc("Because it holds")}));
    assert_eq!(h.step(id, done).0, 200);
}

#[test]
fn a_step_changes_fields_afterwards_or_is_not_taken_at_all() {
    let mut h = Harbour::new("AFT");
    let done = h.done;
    let field = json!({"action": "addField", "name": "Seen by", "kind": "text", "options": []});
    h.w.send("/AFT/config", field);
    let field = h.w.named("AFT", "fields", "Seen by");
    let act = |kind: &str, argument: &str| json!({"kind": kind, "argument": argument});
    let seen = json!({"field": field, "value": "{initiator}"}).to_string();
    let actions = json!([
        act("resolution", "Duplicate"),
        act("label", "checked"),
        act("value", &seen),
        act("comment", "{key} by {initiator}")
    ]);
    assert_eq!(h.gate("AFT", done, json!({"actions": actions})), 200);
    for wrong in [
        act("move", &done.to_string()),
        act("archive", ""),
        act("label", ""),
    ] {
        assert_eq!(h.gate("AFT", done, json!({"actions": [wrong]})), 422);
    }
    let id = h.w.issue("AFT", "Rope");
    h.w.act(BEN);
    assert_eq!(h.step(id, done).0, 200);
    let shown = h.w.read(&format!("/issue/{id}"));
    assert_eq!(shown["resolution"], "Duplicate");
    assert_eq!(shown["issue"]["labels"], json!(["checked"]));
    assert_eq!(shown["values"][field.to_string()], "Ben");
    assert_eq!(shown["comments"][0]["bodyText"], "AFT-1 by Ben");
    h.w.act(ANNA);
    let failing = json!({"actions": [act("label", "half"), act("sprint", "")]});
    assert_eq!(h.gate("AFT", done, failing), 200);
    let other = h.w.issue("AFT", "Mast");
    assert_eq!(h.step(other, done).0, 422);
    let shown = h.w.read(&format!("/issue/{other}"));
    assert_eq!(shown["issue"]["labels"], json!([]));
    assert_ne!(shown["issue"]["statusId"], done);
}

#[test]
fn what_goes_from_a_project_goes_from_its_steps_and_a_follower_gets_its_own() {
    let mut h = Harbour::new("SRC");
    let done = h.done;
    let field = json!({"action": "addField", "name": "Seen by", "kind": "text", "options": []});
    h.w.send("/SRC/config", field);
    h.w.send(
        "/SRC/config",
        json!({"action": "addComponent", "name": "Hull"}),
    );
    let field = h.w.named("SRC", "fields", "Seen by");
    let hull = h.w.named("SRC", "components", "Hull");
    let act = |kind: &str, argument: String| json!({"kind": kind, "argument": argument});
    let seen = json!({"field": field, "value": "Ben"}).to_string();
    let gate = json!({"needs": [format!("field:{field}")], "query": "\"Seen by\" is not empty",
        "actions": [act("value", seen), act("component", hull.to_string())]});
    assert_eq!(h.gate("SRC", done, gate), 200);
    h.w.project("FOL");
    h.w.send("/FOL/config", json!({"action": "follow", "project": "SRC"}));
    let own = h.w.named("FOL", "fields", "Seen by");
    let gate_of = |config: Value| {
        let ways = config["transitions"].as_array().unwrap().clone();
        ways.into_iter()
            .find(|way| way["gate"].is_object())
            .unwrap()["gate"]
            .clone()
    };
    let theirs = gate_of(h.w.config("FOL"));
    assert_eq!(theirs["needs"], json!([format!("field:{own}")]));
    assert_eq!(theirs["actions"].as_array().unwrap().len(), 1);
    assert!(
        theirs["actions"][0]["argument"]
            .as_str()
            .unwrap()
            .contains(&own.to_string())
    );
    h.w.send("/SRC/config", json!({"action": "deleteField", "id": field}));
    let kept = gate_of(h.w.config("SRC"));
    assert_eq!(kept["needs"], json!([]));
    assert_eq!(kept["actions"].as_array().unwrap().len(), 1);
    let id = h.w.issue("SRC", "Rope");
    assert!(h.offers(id, done));
    assert_eq!(h.step(id, done).0, 422);
}

#[test]
fn a_step_wants_a_field_to_follow_a_pattern() {
    let mut h = Harbour::new("PAT");
    let done = h.done;
    let field = json!({"action": "addField", "name": "Berth", "kind": "text", "options": []});
    h.w.send("/PAT/config", field);
    let berth = h.w.named("PAT", "fields", "Berth");
    let own = format!("field:{berth}");
    let shape = |field: &str, pattern: &str| json!({"field": field, "pattern": pattern});
    for wrong in [
        shape("summary", "("),
        shape("points", "a"),
        shape("field:99", "a"),
    ] {
        assert!(h.gate("PAT", done, json!({"shapes": [wrong]})) >= 400);
    }
    let both = [shape("summary", "^Rope"), shape(&own, "^[A-Z]{2}-[0-9]+$")];
    assert_eq!(h.gate("PAT", done, json!({"shapes": both})), 200);
    let id = h.w.issue("PAT", "Rope");
    assert!(h.offers(id, done));
    let refused = h.step(id, done);
    assert_eq!(refused.0, 422);
    assert!(refused.1.contains("Berth has to follow the pattern"));
    let set = |value: &str| json!({"values": {berth.to_string(): value}});
    let path = format!("/issue/{id}");
    let answer = h.w.app.patch(&path, &set("nk-7"));
    h.w.ok(answer);
    let told = json!({"shapes": both, "told": "Berths look like NK-7."});
    assert_eq!(h.gate("PAT", done, told), 200);
    assert!(h.step(id, done).1.contains("Berths look like NK-7."));
    let answer = h.w.app.patch(&path, &set("NK-7"));
    h.w.ok(answer);
    assert_eq!(h.step(id, done).0, 200);
    h.w.project("PAF");
    h.w.send("/PAF/config", json!({"action": "follow", "project": "PAT"}));
    let theirs = h.w.named("PAF", "fields", "Berth");
    let shapes = |config: Value| {
        let ways = config["transitions"].as_array().unwrap().clone();
        let way = ways.into_iter().find(|way| way["gate"].is_object());
        way.unwrap()["gate"]["shapes"].clone()
    };
    let followed = shapes(h.w.config("PAF"));
    assert_eq!(followed[1]["field"], format!("field:{theirs}"));
    h.w.send("/PAT/config", json!({"action": "deleteField", "id": berth}));
    let kept = shapes(h.w.config("PAT"));
    assert_eq!(kept.as_array().unwrap().len(), 1);
}
