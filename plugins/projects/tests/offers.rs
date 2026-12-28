use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn shown(w: &mut World, address: &str) -> Value {
    match w.app.visit(Method::Get, address, &json!({})) {
        Answer::Page(screen) => acloud::serde_json::from_str(&screen.props).unwrap(),
        other => panic!("{address} is not a page: {other:?}"),
    }
}

fn offered(found: &Value, id: i64) -> Option<Vec<i64>> {
    let offers = found["offers"].as_array().unwrap();
    let own = |offer: &&Value| offer["issues"].as_array().unwrap().contains(&json!(id));
    let to = |offer: &Value| {
        let mut to: Vec<i64> = offer["to"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_i64)
            .collect();
        to.sort_unstable();
        to
    };
    offers.iter().find(own).map(to)
}

fn alone(w: &mut World, id: i64) -> Vec<i64> {
    let shown = w.read(&format!("/issue/{id}"));
    let ways = shown["transitions"].as_array().unwrap();
    let mut to: Vec<i64> = ways
        .iter()
        .filter_map(|way| way["toStatusId"].as_i64())
        .collect();
    to.sort_unstable();
    to
}

fn gate(w: &mut World, key: &str, to: i64, gate: &Value) {
    let config = w.config(key);
    let ways = config["transitions"].as_array().unwrap();
    let way = ways.iter().find(|t| t["toStatusId"] == to).unwrap()["id"].clone();
    w.send(
        &format!("/{key}/config"),
        json!({"action": "setGate", "id": way, "gate": gate}),
    );
}

#[test]
fn a_list_knows_the_steps_of_every_row_as_the_issue_itself_does() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", BEN, "member");
    let done = w.named("WEB", "statuses", "Done");
    let started = w.named("WEB", "statuses", "In Progress");
    let ids = ["One", "Two", "Three", "Four"].map(|name| w.issue("WEB", name));
    let even = &shown(&mut w, "/WEB/issues")["found"];
    assert_eq!(
        even["offers"].as_array().unwrap().len(),
        1,
        "one answer for equal rows"
    );
    w.send(
        "/issue/bulk",
        json!({"ids": [ids[1]], "patch": {"priority": 5}}),
    );
    w.send("/issue/bulk", json!({"ids": [ids[2]], "statusId": started}));
    w.send(
        "/issue/bulk",
        json!({"ids": [ids[3]], "patch": {"assigneeId": BEN.0}}),
    );
    let gates = [
        json!({"query": "priority = Highest"}),
        json!({"except": "mover"}),
        json!({"who": "assignee"}),
        json!({"who": "admin"}),
        json!({"who": "people", "people": [BEN.0]}),
    ];
    for one in gates {
        gate(&mut w, "WEB", done, &one);
        for who in [ANNA, BEN] {
            w.act(who);
            let found = shown(&mut w, "/WEB/issues")["found"].clone();
            for id in ids {
                assert_eq!(offered(&found, id), Some(alone(&mut w, id)), "{one} {id}");
            }
        }
        w.act(ANNA);
    }
}

#[test]
fn who_may_only_read_is_offered_no_step_and_no_people() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", BEN, "viewer");
    let one = w.issue("WEB", "One");
    let props = shown(&mut w, "/search?q=one");
    assert!(offered(&props["found"], one).is_some());
    assert_eq!(props["crews"].as_array().unwrap().len(), 1);
    w.act(BEN);
    let props = shown(&mut w, "/search?q=one");
    assert_eq!(keys(&props["found"]["page"]["issues"]), ["WEB-1"]);
    assert_eq!(props["found"]["offers"], json!([]));
    assert_eq!(props["crews"], json!([]));
}

#[test]
fn a_changed_issue_stays_in_the_list_and_says_that_it_no_longer_fits() {
    let mut w = World::new();
    w.project("WEB");
    w.project("OPS");
    let (one, two) = (w.issue("WEB", "One"), w.issue("WEB", "Two"));
    let hidden = w.issue("OPS", "Hidden");
    w.member("WEB", BEN, "member");
    w.send(
        "/issue/bulk",
        json!({"ids": [one], "patch": {"priority": 5}}),
    );
    for path in ["/WEB/issues", "/search"] {
        w.act(BEN);
        let asked = format!(
            "{path}?q={}&keep={one}.{two}.{hidden}.x",
            encoded("priority = Medium ORDER BY created")
        );
        let found = shown(&mut w, &asked)["found"].clone();
        assert_eq!(keys(&found["page"]["issues"]), ["WEB-2"]);
        assert_eq!(found["page"]["total"], 1);
        assert_eq!(
            keys(&found["staying"]),
            ["WEB-1"],
            "nothing of what one may not see"
        );
        assert_eq!(found["unfit"], json!([one]));
        assert_eq!(found["kept"], json!([one, two]));
        assert!(offered(&found, one).is_some());
    }
}

#[test]
fn the_backlog_knows_the_steps_of_its_rows_and_keeps_what_was_changed_in_place() {
    let mut w = World::new();
    w.project("WEB");
    w.project("OPS");
    let done = w.named("WEB", "statuses", "Done");
    let ids = ["One", "Two"].map(|name| w.issue("WEB", name));
    let hidden = w.issue("OPS", "Hidden");
    w.member("WEB", BEN, "member");
    w.member("WEB", MIA, "viewer");
    gate(&mut w, "WEB", done, &json!({"query": "summary ~ One"}));
    w.act(BEN);
    let page = shown(&mut w, "/WEB/backlog");
    for id in ids {
        let steps = alone(&mut w, id);
        assert_eq!(offered(&page["keeping"], id), Some(steps));
    }
    w.send("/issue/bulk", json!({"ids": [ids[0]], "statusId": done}));
    let asked = format!("/WEB/backlog?keep={}.{}.{hidden}.x", ids[0], ids[1]);
    let page = shown(&mut w, &asked);
    assert_eq!(page["backlog"]["issues"].as_array().unwrap().len(), 1);
    let keeping = &page["keeping"];
    assert_eq!(keys(&keeping["staying"]), ["WEB-1"]);
    assert_eq!(keeping["kept"], json!(ids));
    assert!(offered(keeping, ids[0]).is_some());
    w.act(MIA);
    assert_eq!(shown(&mut w, &asked)["keeping"]["offers"], json!([]));
    w.act(ANNA);
    let elsewhere = shown(&mut w, &format!("/WEB/backlog?keep={hidden}"));
    assert_eq!(elsewhere["keeping"]["kept"], json!([]));
}
