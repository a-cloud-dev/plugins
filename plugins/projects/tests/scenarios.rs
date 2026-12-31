use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::common::*;
use crate::plans::{epic, plan, screen};

const KEPT: &str = "/plan/scenarios";

fn done(w: &mut World, method: Method, address: &str, body: &Value) -> bool {
    let answer = w.app.visit(method, address, body);
    matches!(answer, Answer::Redirect(_) | Answer::Data(_))
}

fn scenario(projects: &str, name: &str, ids: &[i64], start: &str) -> Value {
    let one = |id: &i64| json!({"id": id, "start": start, "end": "2027-02-20"});
    let shifts: Vec<Value> = ids.iter().map(one).collect();
    json!({"back": "/plan", "scenario": {"name": name, "projects": projects, "shifts": shifts}})
}

fn two_projects() -> (World, i64, i64) {
    let mut w = World::new();
    w.project("WEB");
    w.project("APP");
    let site = epic(&mut w, "WEB", "Site");
    let phone = epic(&mut w, "APP", "Phone");
    (w, site, phone)
}

fn season(w: &mut World) -> String {
    let body = json!({"back": "/plan", "plan": {"name": "Season", "projects": "WEB,APP"}});
    assert!(done(w, Method::Post, "/plan/saved", &body));
    screen(w, "/plan")["plans"][0]["id"].to_string()
}

fn shared_season(w: &mut World) -> String {
    let id = season(w);
    w.member("WEB", BEN, "member");
    let share = json!({"userId": BEN.0});
    assert!(done(w, Method::Post, &format!("/shares/plan/{id}"), &share));
    id
}

#[test]
fn scenarios_are_kept_for_one_choice_of_projects() {
    let (mut w, site, _) = two_projects();
    let wanted = |name: &str, start: &str| scenario("APP,WEB", name, &[site], start);
    assert!(done(
        &mut w,
        Method::Post,
        KEPT,
        &wanted("Later", "2027-02-01")
    ));
    assert!(!done(&mut w, Method::Post, KEPT, &wanted("Wrong", "soon")));
    assert!(!done(
        &mut w,
        Method::Post,
        KEPT,
        &wanted(" ", "2027-02-01")
    ));
    let held = plan(&mut w, "/plan?projects=WEB,APP")["scenarios"].clone();
    assert_eq!(held.as_array().unwrap().len(), 1);
    assert_eq!(held[0]["shifts"][0]["start"], "2027-02-01");
    assert_eq!(plan(&mut w, "/plan?projects=WEB")["scenarios"], json!([]));
    let issue = w.read(&format!("/issue/{site}"));
    assert_eq!(issue["issue"]["startDate"], Value::Null);
}

#[test]
fn a_scenario_belongs_to_the_person_who_kept_it() {
    let (mut w, site, _) = two_projects();
    let both = "/plan?projects=WEB,APP";
    let wanted = |name: &str| scenario("WEB,APP", name, &[site], "2027-02-01");
    assert!(done(&mut w, Method::Post, KEPT, &wanted("Later")));
    let one = format!("{KEPT}/{}", plan(&mut w, both)["scenarios"][0]["id"]);
    assert!(done(&mut w, Method::Put, &one, &wanted("Much later")));
    w.member("WEB", BEN, "admin");
    w.member("APP", BEN, "admin");
    w.act(BEN);
    assert_eq!(plan(&mut w, both)["scenarios"], json!([]));
    let back = json!({"back": "/plan"});
    assert!(!done(&mut w, Method::Put, &one, &wanted("Mine")));
    assert!(!done(&mut w, Method::Delete, &one, &back));
    w.act(ANNA);
    assert_eq!(plan(&mut w, both)["scenarios"][0]["name"], "Much later");
    assert!(done(&mut w, Method::Delete, &one, &back));
    assert_eq!(plan(&mut w, both)["scenarios"], json!([]));
}

#[test]
fn a_plan_is_open_only_to_those_it_is_shared_with() {
    let (mut w, site, _) = two_projects();
    let id = season(&mut w);
    w.member("WEB", BEN, "member");
    w.act(BEN);
    let address = format!("/plan?plan={id}");
    let seen = w.app.visit(Method::Get, &address, &json!({}));
    assert!(!matches!(seen, Answer::Page(_)));
    let mine = scenario(&id, "Mine", &[site], "2027-02-01");
    assert!(!done(&mut w, Method::Post, KEPT, &mine));
    assert_eq!(screen(&mut w, "/plan")["plans"], json!([]));
}

#[test]
fn a_shared_plan_shows_its_scenarios_but_no_hidden_issue() {
    let (mut w, site, phone) = two_projects();
    let id = shared_season(&mut w);
    let later = scenario(&id, "Later", &[site, phone], "2027-02-01");
    assert!(done(&mut w, Method::Post, KEPT, &later));
    let address = format!("/plan?plan={id}");
    w.act(BEN);
    let seen = screen(&mut w, &address);
    let saved = &seen["plans"][0];
    assert_eq!(
        (&saved["partial"], &saved["mine"]),
        (&json!(true), &json!(false))
    );
    let shown = &seen["plan"]["scenarios"][0];
    assert_eq!(shown["shifts"].as_array().unwrap().len(), 1);
    assert_eq!(
        (&shown["shifts"][0]["id"], &shown["mine"]),
        (&json!(site), &json!(false))
    );
    w.act(ANNA);
    let held = plan(&mut w, &address)["scenarios"].clone();
    assert_eq!(held[0]["shifts"].as_array().unwrap().len(), 2);
}

#[test]
fn only_the_owner_changes_a_plan_and_clears_its_scenarios() {
    let (mut w, site, _) = two_projects();
    let id = shared_season(&mut w);
    let one = format!("/plan/saved/{id}");
    let name = json!({"back": "/plan", "plan": {"name": "Autumn"}});
    w.act(BEN);
    assert!(!done(&mut w, Method::Put, &one, &name));
    assert!(!done(&mut w, Method::Delete, &one, &json!({})));
    let mine = scenario(&id, "Mine", &[site], "2027-02-01");
    assert!(done(&mut w, Method::Post, KEPT, &mine));
    w.act(ANNA);
    assert!(done(&mut w, Method::Put, &one, &name));
    let seen = screen(&mut w, &format!("/plan?plan={id}"));
    assert_eq!(seen["plans"][0]["name"], "Autumn");
    let theirs = format!("{KEPT}/{}", seen["plan"]["scenarios"][0]["id"]);
    assert!(done(
        &mut w,
        Method::Delete,
        &theirs,
        &json!({"back": "/plan"})
    ));
    assert!(done(&mut w, Method::Delete, &one, &json!({})));
    assert_eq!(screen(&mut w, "/plan")["plans"], json!([]));
}

#[test]
fn a_removed_person_leaves_no_plan_and_no_scenario() {
    let (mut w, site, _) = two_projects();
    let id = season(&mut w);
    let later = scenario(&id, "Later", &[site], "2027-02-01");
    assert!(done(&mut w, Method::Post, KEPT, &later));
    let gone = acloud::events::platform::PERSON_REMOVED;
    let nobody = acloud::farewell::GivenTo::Nobody;
    w.app.stand_ins().remove_person(ANNA.0, nobody);
    w.app.deliver(gone, ANNA.0).unwrap();
    assert_eq!(screen(&mut w, "/plan")["plans"], json!([]));
    let held = scenario("WEB", "Alone", &[site], "2027-02-01");
    assert!(done(&mut w, Method::Post, KEPT, &held));
    w.app.deliver(gone, ANNA.0).unwrap();
    let left = plan(&mut w, "/plan?projects=WEB")["scenarios"].clone();
    assert_eq!(left, json!([]));
}
