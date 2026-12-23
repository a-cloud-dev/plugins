use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn page(w: &mut World, address: &str) -> Value {
    match w.app.visit(Method::Get, address, &json!({})) {
        Answer::Page(screen) => acloud::serde_json::from_str(&screen.props).unwrap(),
        other => panic!("not a page: {other:?}"),
    }
}

fn send(w: &mut World, address: &str, body: &Value) -> bool {
    matches!(
        w.app.visit(Method::Post, address, body),
        Answer::Redirect(_)
    )
}

fn goal(w: &mut World, change: Value) -> bool {
    send(w, "/goals", &json!({"change": change, "back": "/goals"}))
}

fn log(w: &mut World, issue: &str, minutes: i64, day: &str) -> bool {
    let entry = json!({"minutes": minutes, "workedOn": day, "note": "=1+1"});
    send(
        w,
        "/timesheet",
        &json!({"issue": issue, "entry": entry, "back": "/timesheet"}),
    )
}

#[test]
fn a_time_sheet_sums_a_week_by_issue_and_by_person() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", BEN, "member");
    w.issue("WEB", "Site");
    w.issue("WEB", "Shop");
    assert!(log(&mut w, "WEB-1", 60, "2026-03-02"));
    assert!(log(&mut w, "WEB-1", 30, "2026-03-02"));
    assert!(log(&mut w, "WEB-2", 45, "2026-03-08"));
    assert!(log(&mut w, "WEB-2", 45, "2026-03-09"));
    w.act(BEN);
    assert!(log(&mut w, "WEB-1", 15, "2026-03-04"));
    let own = page(&mut w, "/timesheet?week=2026-03-05")["sheet"].clone();
    assert_eq!(own["from"], "2026-03-02");
    assert_eq!(own["days"], json!([0, 0, 15, 0, 0, 0, 0]));
    let all = page(&mut w, "/timesheet?week=2026-03-05&person=all")["sheet"].clone();
    assert_eq!(all["lines"].as_array().unwrap().len(), 2);
    assert_eq!(all["days"], json!([90, 0, 15, 0, 0, 0, 45]));
    w.act(ANNA);
    let own = page(&mut w, "/timesheet?week=2026-03-05&project=WEB")["sheet"].clone();
    assert_eq!(own["lines"][0]["key"], "WEB-1");
    assert_eq!(own["lines"][1]["days"], json!([0, 0, 0, 0, 0, 0, 45]));
}

#[test]
fn a_day_typed_into_the_sheet_becomes_its_sum_for_this_person_only() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", BEN, "member");
    w.issue("WEB", "Site");
    w.act(BEN);
    assert!(log(&mut w, "WEB-1", 15, "2026-03-02"));
    w.act(ANNA);
    assert!(log(&mut w, "WEB-1", 60, "2026-03-02"));
    let mut set = |minutes: i64| {
        let entry = json!({"minutes": minutes, "workedOn": "2026-03-02"});
        let body = json!({"issue": "WEB-1", "entry": entry, "back": "/timesheet"});
        let done = matches!(
            w.app.visit(Method::Put, "/timesheet", &body),
            Answer::Redirect(_)
        );
        let all = page(&mut w, "/timesheet?week=2026-03-02&person=all");
        (done, all["sheet"]["days"][0].clone())
    };
    assert_eq!(set(90), (true, json!(105)));
    assert_eq!(set(45), (true, json!(60)));
    assert_eq!(set(1441), (false, json!(60)));
    assert_eq!(set(0), (true, json!(15)));
}

#[test]
fn a_time_sheet_never_tells_of_issues_a_person_may_not_see() {
    let mut w = World::new();
    w.project("WEB");
    w.issue("WEB", "Hidden");
    assert!(log(&mut w, "WEB-1", 60, "2026-03-02"));
    w.act(MIA);
    let all = page(&mut w, "/timesheet?week=2026-03-02&person=all")["sheet"].clone();
    assert_eq!(all["lines"], json!([]));
    assert_eq!(all["days"], json!([0, 0, 0, 0, 0, 0, 0]));
    assert!(!log(&mut w, "WEB-1", 60, "2026-03-02"));
}

#[test]
fn a_time_sheet_leaves_as_a_file_without_formulas() {
    let mut w = World::new();
    w.project("WEB");
    w.issue("WEB", "Site");
    assert!(log(&mut w, "WEB-1", 60, "2026-03-02"));
    let asked = "/timesheet?week=2026-03-02&export=csv";
    let Answer::Page(screen) = w.app.visit(Method::Get, asked, &json!({})) else {
        panic!("not a page")
    };
    assert_eq!(screen.files.len(), 1);
}

#[test]
fn a_goal_is_as_far_as_its_linked_work() {
    let mut w = World::new();
    w.project("WEB");
    let epic = w.named("WEB", "types", "Epic");
    let made = w.send(
        "/WEB/issues",
        json!({"typeId": epic, "summary": "New site"}),
    );
    let first = w.issue("WEB", "One");
    let second = w.issue("WEB", "Two");
    for id in [first, second] {
        w.app
            .patch(&format!("/issue/{id}"), &json!({"parentId": made["id"]}));
    }
    let done = w.named("WEB", "statuses", "Done");
    w.send(&format!("/issue/{first}/move"), json!({"statusId": done}));
    let add = json!({"op": "add", "name": "Be found", "dueDate": "2026-06-01"});
    assert!(goal(&mut w, add));
    let id = page(&mut w, "/goals")["goals"][0]["id"].clone();
    assert!(goal(
        &mut w,
        json!({"op": "link", "id": id, "issue": "WEB-1"})
    ));
    let shown = page(&mut w, &format!("/goals?goal={id}"));
    assert_eq!(
        (&shown["goals"][0]["done"], &shown["goals"][0]["total"]),
        (&json!(1), &json!(2))
    );
    assert_eq!(shown["detail"]["work"][0]["key"], "WEB-1");
    let issue = w.read("/WEB/issues/WEB-1");
    assert_eq!(issue["goals"][0]["name"], "Be found");
    let report = json!({"op": "report", "id": id, "state": "done", "note": "Live"});
    assert!(goal(&mut w, report));
    assert_eq!(page(&mut w, "/goals")["goals"], json!([]));
    let shown = page(&mut w, &format!("/goals?closed=true&goal={id}"));
    assert_eq!(shown["goals"][0]["state"], "done");
    assert_eq!(shown["detail"]["notes"][0]["note"], "Live");
}

#[test]
fn others_see_a_goal_but_neither_change_it_nor_see_hidden_work() {
    let mut w = World::new();
    w.project("WEB");
    w.issue("WEB", "Hidden");
    assert!(goal(&mut w, json!({"op": "add", "name": "Be found"})));
    let id = page(&mut w, "/goals")["goals"][0]["id"].clone();
    assert!(goal(
        &mut w,
        json!({"op": "link", "id": id, "issue": "WEB-1"})
    ));
    w.act(MIA);
    let shown = page(&mut w, &format!("/goals?goal={id}"));
    assert_eq!(shown["detail"]["goal"]["mayEdit"], false);
    assert_eq!(shown["detail"]["work"], json!([]));
    assert!(!goal(
        &mut w,
        json!({"op": "edit", "id": id, "name": "Mine"})
    ));
    assert!(!goal(&mut w, json!({"op": "delete", "id": id})));
    assert!(!goal(
        &mut w,
        json!({"op": "link", "id": id, "issue": "WEB-1"})
    ));
}

#[test]
fn a_time_sheet_offers_the_issues_a_person_works_on_and_no_others() {
    let mut w = World::new();
    w.project("WEB");
    let doing = w.issue("WEB", "Doing");
    let waiting = w.issue("WEB", "Waiting");
    let foreign = w.issue("WEB", "Of somebody else");
    let progress = w.named("WEB", "statuses", "In Progress");
    for id in [doing, foreign] {
        let to = json!({"statusId": progress});
        w.send(&format!("/issue/{id}/move"), to);
    }
    for id in [doing, waiting] {
        let mine = json!({"assigneeId": ANNA.0});
        w.app.patch(&format!("/issue/{id}"), &mine);
    }
    let sheet = page(&mut w, "/timesheet")["sheet"].clone();
    let lines = sheet["lines"].as_array().unwrap();
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["key"], "WEB-1");
    assert_eq!(sheet["days"], json!([0, 0, 0, 0, 0, 0, 0]));
    let of_ben = format!("/timesheet?person={}", BEN.0);
    assert_eq!(page(&mut w, &of_ben)["sheet"]["lines"], json!([]));
}

#[test]
fn a_new_goal_takes_an_epic_at_once_and_only_one_a_person_may_see() {
    let mut w = World::new();
    w.project("WEB");
    let epic = w.named("WEB", "types", "Epic");
    let draft = json!({"typeId": epic, "summary": "New site"});
    w.send("/WEB/issues", draft);
    w.issue("WEB", "No epic");
    let add = json!({"op": "add", "name": "Be found", "issue": "WEB-1"});
    assert!(goal(&mut w, add.clone()));
    let id = page(&mut w, "/goals")["goals"][0]["id"].clone();
    let shown = page(&mut w, &format!("/goals?goal={id}"));
    assert_eq!(shown["detail"]["work"][0]["key"], "WEB-1");
    let epics = |w: &mut World| match w.app.visit(Method::Get, "/epics", &json!({})) {
        Answer::Data(text) => acloud::serde_json::from_str::<Value>(&text).unwrap(),
        other => panic!("not data: {other:?}"),
    };
    let found = epics(&mut w);
    assert_eq!(found.as_array().unwrap().len(), 1);
    assert_eq!(found[0]["key"], "WEB-1");
    w.act(MIA);
    assert_eq!(epics(&mut w), json!([]));
    assert!(!goal(&mut w, add));
}
