use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};

fn shown(answer: Answer) -> (String, Value) {
    match answer {
        Answer::Page(screen) => {
            let props = acloud::serde_json::from_str(&screen.props).unwrap();
            (screen.name, props)
        }
        other => panic!("not a page: {other:?}"),
    }
}

fn open(w: &mut World, address: &str) -> (String, Value) {
    shown(w.app.visit(Method::Get, address, &json!({})))
}

fn sent(w: &mut World, method: Method, address: &str, body: Value) {
    let answer = w.app.visit(method, address, &body);
    assert!(matches!(answer, Answer::Redirect(_)), "{answer:?}");
}

#[test]
fn the_board_opens_an_issue_beside_it_and_changes_it() {
    let mut w = World::new();
    w.project("WEB");
    let id = w.issue("WEB", "Publish the page");
    let done = w.named("WEB", "statuses", "Done");
    let back = "/WEB/board?issue=WEB-1";
    let (name, props) = open(&mut w, back);
    assert_eq!(name, "ProjectBoard");
    assert_eq!(props["panel"]["detail"]["issue"]["key"], "WEB-1");
    assert_eq!(props["board"]["issues"].as_array().unwrap().len(), 1);
    let comment = json!({"body": doc("Ready"), "back": back});
    sent(
        &mut w,
        Method::Post,
        &format!("/issues/{id}/comments"),
        comment,
    );
    let change = json!({"patch": {"summary": "Publish it"}, "back": back});
    sent(&mut w, Method::Patch, &format!("/issues/{id}"), change);
    let drop = json!({"to": {"statusId": done}, "back": back});
    sent(&mut w, Method::Post, &format!("/issues/{id}/move"), drop);
    let (_, props) = open(&mut w, back);
    let detail = &props["panel"]["detail"];
    assert_eq!(detail["issue"]["summary"], "Publish it");
    assert_eq!(detail["issue"]["resolved"], true);
    assert_eq!(detail["comments"][0]["bodyText"], "Ready");
    let (name, _) = open(&mut w, "/WEB/issues/WEB-1");
    assert_eq!(name, "ProjectIssue");
}

#[test]
fn the_directory_stars_projects_and_hides_them_from_strangers() {
    let mut w = World::new();
    w.project("WEB");
    let star = json!({"starred": true, "back": "/directory"});
    sent(&mut w, Method::Put, "/projects/WEB/star", star);
    let (name, props) = open(&mut w, "/directory?q=we");
    assert_eq!(name, "Directory");
    assert_eq!(props["found"][0]["starred"], true);
    let away = json!({"starred": true, "back": "//elsewhere"});
    let answer = w.app.visit(Method::Put, "/projects/WEB/star", &away);
    assert_eq!(answer, Answer::NotFound);
    w.act(BEN);
    let (_, props) = open(&mut w, "/directory");
    assert_eq!(props["found"], json!([]));
    let answer = w.app.visit(Method::Get, "/WEB/board", &json!({}));
    assert_eq!(answer, Answer::NotFound);
}

#[test]
fn a_new_project_opens_on_its_first_tab() {
    let mut w = World::new();
    let new = json!({"key": "APP", "name": "App", "kind": "kanban"});
    let answer = w.app.visit(Method::Post, "/projects", &new);
    assert_eq!(answer, Answer::Redirect("/APP/board".to_owned()));
    let again = w.app.visit(Method::Post, "/projects", &new);
    assert!(matches!(again, Answer::Invalid(_)), "{again:?}");
}

#[test]
fn a_picked_file_larger_than_a_request_is_imported() {
    let mut w = World::new();
    w.project("BIG");
    let goal = "x".repeat(900);
    let rows: String = (1..=400)
        .map(|n| format!("Row {n},Story,{goal}\n"))
        .collect();
    let file = format!("Summary,Type,Description\n{rows}");
    assert!(file.len() > 256 * 1024);
    let mut part = json!({});
    let mut created = 0;
    let mut pieces = 0;
    while !part.is_null() {
        w.app
            .stand_ins()
            .attach("issues.csv", "text/csv", file.as_bytes());
        let answer = w.app.visit(Method::Post, "/BIG/import", &part);
        let Answer::Data(found) = answer else {
            panic!("{answer:?}");
        };
        let found: Value = from_str(&found).unwrap();
        created += found["created"].as_i64().unwrap();
        part = found["next"].clone();
        pieces += 1;
    }
    assert_eq!((created, pieces), (400, 2));
    assert_eq!(w.get("/BIG/issues/BIG-400").status, 200);
}

#[test]
fn a_sprint_is_planned_started_and_completed_from_the_backlog() {
    let mut w = World::new();
    w.send(
        "/",
        json!({"key": "OPS", "name": "Operations", "kind": "scrum"}),
    );
    let id = w.issue("OPS", "Load the ship");
    let back = "/OPS/backlog";
    let change = |op: Value| json!({"sprint": op, "back": back});
    sent(
        &mut w,
        Method::Post,
        "/OPS/sprints",
        change(json!({"op": "create"})),
    );
    let (name, props) = open(&mut w, back);
    assert_eq!(name, "ProjectBacklog");
    let sprint = props["backlog"]["sprints"][0]["id"].as_i64().unwrap();
    let to = json!({"to": {"sprintId": sprint}, "back": back});
    sent(&mut w, Method::Post, &format!("/issues/{id}/move"), to);
    let start = json!({"op": "start", "id": sprint, "name": "First", "goal": "", "startsAt": 1_800_000_000, "endsAt": 1_801_000_000});
    sent(&mut w, Method::Post, "/OPS/sprints", change(start));
    assert_eq!(
        open(&mut w, back).1["backlog"]["sprints"][0]["state"],
        "active"
    );
    let complete = json!({"op": "complete", "id": sprint, "moveTo": null});
    sent(&mut w, Method::Post, "/OPS/sprints", change(complete));
    let (_, props) = open(&mut w, back);
    assert_eq!(props["backlog"]["issues"][0]["sprintId"], Value::Null);
}
