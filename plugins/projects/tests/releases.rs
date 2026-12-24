use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};

fn hub(w: &mut World, id: i64) -> Value {
    let address = format!("/REL/releases/{id}");
    match w.app.visit(Method::Get, &address, &json!({})) {
        Answer::Page(screen) => from_str::<Value>(&screen.props).unwrap()["hub"].clone(),
        other => panic!("{other:?}"),
    }
}

fn change(w: &mut World, body: Value) -> u16 {
    w.app.post("/REL/config", &body).status
}

fn version(w: &mut World, name: &str) -> i64 {
    let body = json!({"action": "addVersion", "name": name});
    assert_eq!(change(w, body), 200);
    w.named("REL", "versions", name)
}

fn held(w: &mut World, summary: &str, versions: &[i64]) -> i64 {
    let id = w.issue("REL", summary);
    let body = json!({"versionIds": versions});
    let answer = w.app.patch(&format!("/issue/{id}"), &body);
    w.ok(answer);
    id
}

#[test]
fn open_issues_go_to_the_next_release_and_are_named_as_slipped() {
    let mut w = World::new();
    w.project("REL");
    let one = version(&mut w, "One");
    let two = version(&mut w, "Two");
    let patch = version(&mut w, "One.1");
    let shipped = held(&mut w, "Shipped", &[one]);
    held(&mut w, "Late", &[one]);
    held(&mut w, "Late in both", &[one, two]);
    held(&mut w, "Never here", &[patch]);
    let done = w.named("REL", "statuses", "Done");
    w.send(&format!("/issue/{shipped}/move"), json!({"statusId": done}));
    let release = |to: i64| json!({"action": "releaseVersion", "id": one, "released": true, "moveTo": to, "releaseDate": "2027-03-01"});
    assert_eq!(change(&mut w, release(one)), 422);
    assert_eq!(change(&mut w, release(two)), 200);
    let found = hub(&mut w, one);
    assert_eq!(keys(&found["issues"]), ["REL-1"]);
    assert_eq!(keys(&found["slipped"]), ["REL-2", "REL-3"]);
    assert_eq!(found["release"]["releaseDate"], "2027-03-01");
    assert_eq!(found["release"]["released"], true);
    assert_eq!(keys(&hub(&mut w, two)["issues"]), ["REL-2", "REL-3"]);
    assert_eq!(hub(&mut w, patch)["slipped"], json!([]));
    let back = json!({"action": "releaseVersion", "id": one, "released": false});
    assert_eq!(change(&mut w, back), 200);
    assert_eq!(
        change(
            &mut w,
            json!({"action": "releaseVersion", "id": two, "released": true})
        ),
        200
    );
    assert_eq!(hub(&mut w, two)["issues"].as_array().unwrap().len(), 2);
    assert_eq!(change(&mut w, release(two)), 422);
}

#[test]
fn a_release_warns_of_finished_issues_with_open_pull_requests() {
    let mut w = World::new();
    let project = w.project("REL");
    let one = version(&mut w, "One");
    let id = held(&mut w, "Rope", &[one]);
    let made = w
        .app
        .visit(Method::Post, "/REL/sources", &json!({"kind": "git"}));
    assert!(matches!(made, Answer::Data(_)), "{made:?}");
    let pull = json!({"action": "opened", "repository": {"full_name": "harbour/web"}, "pull_request": {
        "number": 4, "title": "REL-1 Rope", "html_url": "https://forge.example/4", "state": "open",
        "draft": false, "merged": false, "head": {"ref": "rope"}, "user": {"login": "nele"},
        "updated_at": "2026-12-22T09:00:00Z"}});
    let bytes = pull.to_string();
    w.app.report("git", project, bytes.as_bytes()).unwrap();
    assert_eq!(hub(&mut w, one)["openPulls"], 0);
    let done = w.named("REL", "statuses", "Done");
    w.send(&format!("/issue/{id}/move"), json!({"statusId": done}));
    let found = hub(&mut w, one);
    assert_eq!(
        (&found["openPulls"], &found["failedBuilds"]),
        (&json!(1), &json!(0))
    );
    w.act(BEN);
    let answer = w
        .app
        .visit(Method::Get, &format!("/REL/releases/{one}"), &json!({}));
    assert_eq!(answer, Answer::NotFound);
}

#[test]
fn a_release_waits_on_the_own_work_of_who_should_approve_it() {
    let mut w = World::new();
    w.project("ASK");
    w.member("ASK", BEN, "viewer");
    let add = |name: &str, team: Value| json!({"action": "addVersion", "name": name, "team": team});
    w.send(
        "/ASK/config",
        add("Summer", json!({"approvers": ["ben", "anna"]})),
    );
    w.send("/ASK/config", add("Winter", json!({"approvers": ["anna"]})));
    let asked = |w: &mut World| -> Vec<String> {
        let list = w.read("/")["approvals"].as_array().unwrap().clone();
        let name = |entry: &Value| entry["name"].as_str().unwrap().to_owned();
        list.iter().map(name).collect()
    };
    assert_eq!(asked(&mut w), ["Summer", "Winter"]);
    let summer = w.named("ASK", "versions", "Summer");
    let issue = w.issue("ASK", "Lamp");
    let planned = json!({"versionIds": [summer]});
    let answer = w.app.patch(&format!("/issue/{issue}"), &planned);
    w.ok(answer);
    w.act(BEN);
    assert_eq!(asked(&mut w), ["Summer"]);
    assert_eq!(w.read("/")["approvals"][0]["total"], 1);
    let yes = json!({"state": "approved", "back": "/"});
    let address = format!("/ASK/releases/{summer}/approval");
    w.app.visit(Method::Put, &address, &yes);
    assert_eq!(asked(&mut w), Vec::<String>::new());
    w.act(ANNA);
    assert_eq!(asked(&mut w), ["Summer", "Winter"]);
    let out = json!({"action": "releaseVersion", "id": summer, "released": true});
    w.send("/ASK/config", out);
    assert_eq!(asked(&mut w), ["Winter"]);
}
