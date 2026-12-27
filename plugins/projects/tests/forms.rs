use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};

use crate::common::{ANNA, BEN, MIA, World, keys};

fn open(w: &mut World, address: &str) -> Option<Value> {
    match w.app.visit(Method::Get, address, &json!({})) {
        Answer::Page(screen) => Some(from_str(&screen.props).unwrap()),
        _ => None,
    }
}

fn sent(w: &mut World, method: Method, address: &str, body: &Value) -> bool {
    matches!(w.app.visit(method, address, body), Answer::Redirect(_))
}

fn form(w: &mut World, key: &str, questions: &Value, everyone: bool) -> Value {
    let task = w.named(key, "types", "Task");
    json!({"form": {"name": "Order a sign", "typeId": task, "questions": questions,
        "label": "signs", "everyone": everyone, "open": true}, "back": "/"})
}

fn asked(field: &str, needed: bool) -> Value {
    json!({"field": field, "needed": needed})
}

fn first_form(w: &mut World, key: &str) -> i64 {
    let settings = open(w, &format!("/{key}/settings")).unwrap();
    settings["forms"][0]["id"].as_i64().unwrap()
}

fn handed_in_by_a_stranger(w: &mut World) -> String {
    w.project("WEB");
    let questions = json!([
        asked("summary", true),
        asked("description", false),
        asked("dueDate", true),
        asked("files", true)
    ]);
    let body = form(w, "WEB", &questions, true);
    assert!(sent(w, Method::Post, "/WEB/forms", &body));
    let id = first_form(w, "WEB");
    let path = format!("/forms/{id}");

    w.act(BEN);
    assert_eq!(
        open(w, "/directory").unwrap()["forms"][0]["name"],
        "Order a sign"
    );
    let answers = json!({"answers": {"summary": "Mind the step", "description": "Two lines\nof text", "dueDate": "2027-03-01", "priority": 5}});
    assert!(!sent(w, Method::Post, &path, &answers));
    w.app.stand_ins().attach("quay.png", "image/png", b"drawn");
    assert!(sent(w, Method::Post, &path, &answers));
    path
}

#[test]
fn a_stranger_hands_something_in_and_sees_nothing_of_the_project() {
    let mut w = World::new();
    let path = handed_in_by_a_stranger(&mut w);
    let lacking = json!({"answers": {"summary": "No date", "dueDate": " "}});
    assert!(!sent(&mut w, Method::Post, &path, &lacking));
    let page = open(&mut w, &path).unwrap()["form"].clone();
    assert_eq!(
        (&page["inside"], &page["project"]),
        (&json!(false), &json!("WEB"))
    );
    assert_eq!(page["entries"][0]["status"], "To Do");
    assert!(open(&mut w, "/WEB/issues/WEB-1").is_none());
    assert_eq!(w.found("order by key"), Vec::<String>::new());

    w.act(MIA);
    assert_eq!(open(&mut w, &path).unwrap()["form"]["entries"], json!([]));
}

#[test]
fn what_a_stranger_hands_in_is_complete_and_its_state_is_told() {
    let mut w = World::new();
    let path = handed_in_by_a_stranger(&mut w);
    w.act(ANNA);
    let found = w.read("/search?q=labels%20%3D%20signs")["issues"].clone();
    assert_eq!(keys(&found), ["WEB-1"]);
    let issue = &found[0];
    assert_eq!(
        (&issue["priority"], &issue["dueDate"]),
        (&json!(3), &json!("2027-03-01"))
    );
    let detail = w.read(&format!("/issue/{}", issue["id"]));
    assert_eq!(
        (&detail["reporterName"], &detail["watchers"]),
        (&json!("Ben"), &json!([]))
    );
    assert_eq!(
        detail["description"]["content"].as_array().unwrap().len(),
        2
    );
    let done = w.named("WEB", "statuses", "Done");
    w.send(
        &format!("/issue/{}/move", issue["id"]),
        json!({"statusId": done}),
    );
    w.act(BEN);
    let page = open(&mut w, &path).unwrap();
    assert_eq!(page["form"]["entries"][0]["category"], "done");
}

#[test]
fn a_form_for_the_project_or_a_closed_one_is_hidden_from_others() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", MIA, "viewer");
    let questions = json!([asked("summary", true)]);
    let mut body = form(&mut w, "WEB", &questions, false);
    assert!(sent(&mut w, Method::Post, "/WEB/forms", &body));
    let path = format!("/forms/{}", first_form(&mut w, "WEB"));
    let answers = json!({"answers": {"summary": "Paint the pier"}});
    w.act(BEN);
    assert!(open(&mut w, &path).is_none());
    assert!(!sent(&mut w, Method::Post, &path, &answers));
    assert_eq!(open(&mut w, "/directory").unwrap()["forms"], json!([]));
    assert!(!sent(&mut w, Method::Put, &path, &body));
    w.act(MIA);
    assert!(sent(&mut w, Method::Post, &path, &answers));
    assert!(!sent(&mut w, Method::Delete, &path, &json!({"back": "/"})));

    w.act(ANNA);
    body["form"]["open"] = json!(false);
    assert!(sent(&mut w, Method::Put, &path, &body));
    assert_eq!(open(&mut w, &path).unwrap()["form"]["open"], json!(false));
    assert!(!sent(&mut w, Method::Post, &path, &answers));
    w.act(MIA);
    assert!(open(&mut w, &path).is_none());
    w.act(ANNA);
    assert!(sent(&mut w, Method::Delete, &path, &json!({"back": "/"})));
    assert_eq!(w.found("order by key"), ["WEB-1"]);
}

#[test]
fn a_form_checks_its_questions_and_outlives_a_deleted_field() {
    let mut w = World::new();
    w.project("WEB");
    for (name, kind) in [("Pier", "select"), ("Keeper", "user")] {
        let field = json!({"change": {"action": "addField", "name": name, "kind": kind, "options": ["East", "West"]}, "back": "/"});
        assert!(sent(&mut w, Method::Post, "/WEB/config", &field));
    }
    let pier = w.named("WEB", "fields", "Pier");
    let keeper = w.named("WEB", "fields", "Keeper");
    let own = format!("own:{pier}");
    for wrong in [
        json!([asked("priority", true)]),
        json!([asked("summary", true), asked("assignee", true)]),
        json!([
            asked("summary", true),
            asked(&format!("own:{keeper}"), false)
        ]),
        json!([asked("summary", true), asked("summary", true)]),
    ] {
        let body = form(&mut w, "WEB", &wrong, false);
        assert!(!sent(&mut w, Method::Post, "/WEB/forms", &body), "{wrong}");
    }
    let questions = json!([asked("summary", true), asked(&own, true)]);
    let body = form(&mut w, "WEB", &questions, false);
    assert!(sent(&mut w, Method::Post, "/WEB/forms", &body));
    let path = format!("/forms/{}", first_form(&mut w, "WEB"));
    let mut answers = json!({"answers": {"summary": "A bench"}});
    assert!(!sent(&mut w, Method::Post, &path, &answers));
    answers["answers"][&own] = json!("East");
    assert!(sent(&mut w, Method::Post, &path, &answers));
    assert_eq!(w.found("Pier = East"), ["WEB-1"]);
    let gone = json!({"change": {"action": "deleteField", "id": pier}, "back": "/"});
    assert!(sent(&mut w, Method::Post, "/WEB/config", &gone));
    assert!(sent(
        &mut w,
        Method::Post,
        &path,
        &json!({"answers": {"summary": "A lamp"}})
    ));
    let page = open(&mut w, &path).unwrap();
    assert_eq!(page["form"]["questions"].as_array().unwrap().len(), 1);
}

#[test]
fn a_question_that_depends_on_an_answer_is_needed_only_then() {
    let mut w = World::new();
    w.project("WEB");
    let when = |field: &str| json!({"field": "dueDate", "needed": true, "when": {"field": field, "value": "5"}});
    for wrong in [
        json!([
            asked("summary", true),
            when("priority"),
            asked("priority", false)
        ]),
        json!([asked("summary", true), when("summary")]),
    ] {
        let body = form(&mut w, "WEB", &wrong, false);
        assert!(!sent(&mut w, Method::Post, "/WEB/forms", &body), "{wrong}");
    }
    let questions = json!([
        asked("summary", true),
        asked("priority", false),
        when("priority")
    ]);
    let body = form(&mut w, "WEB", &questions, false);
    assert!(sent(&mut w, Method::Post, "/WEB/forms", &body));
    let path = format!("/forms/{}", first_form(&mut w, "WEB"));
    let calm = json!({"answers": {"summary": "Calm", "priority": 2, "dueDate": "2027-03-01"}});
    let mut urgent = json!({"answers": {"summary": "Urgent", "priority": 5}});
    assert!(sent(&mut w, Method::Post, &path, &calm));
    assert!(!sent(&mut w, Method::Post, &path, &urgent));
    urgent["answers"]["dueDate"] = json!("2027-03-01");
    assert!(sent(&mut w, Method::Post, &path, &urgent));
    assert_eq!(w.found("due is not empty"), ["WEB-2"]);
}

#[test]
fn a_question_follows_the_first_of_two_dependent_choices() {
    let mut w = World::new();
    w.project("WEB");
    let add = json!({"action": "addField", "name": "Part", "kind": "cascade",
        "options": ["Engine -> Pump", "Hull -> Keel"]});
    w.send("/WEB/config", add);
    let part = format!("own:{}", w.named("WEB", "fields", "Part"));
    let questions = json!([
        asked("summary", true),
        asked(&part, true),
        {"field": "dueDate", "needed": true, "when": {"field": part, "value": "Engine"}}
    ]);
    let body = form(&mut w, "WEB", &questions, false);
    assert!(sent(&mut w, Method::Post, "/WEB/forms", &body));
    let path = format!("/forms/{}", first_form(&mut w, "WEB"));
    let told = |choice: &str| json!({"answers": {"summary": "Leak", part.clone(): choice}});
    assert!(!sent(&mut w, Method::Post, &path, &told("Engine → Pump")));
    assert!(sent(&mut w, Method::Post, &path, &told("Hull → Keel")));
}
