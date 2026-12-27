use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::common::*;
use crate::plans::{epic, screen};

fn act(w: &mut World, method: Method, address: &str, body: &Value) -> bool {
    matches!(w.app.visit(method, address, body), Answer::Redirect(_))
}

fn team(w: &mut World, name: &str, people: &[&str], pace: Option<f64>) -> bool {
    let body =
        json!({"back": "/plan/teams", "team": {"name": name, "people": people, "pace": pace}});
    act(w, Method::Post, "/teams", &body)
}

fn teams(w: &mut World) -> Value {
    screen(w, "/plan/teams?projects=WEB")["plan"]["teams"].clone()
}

fn give(w: &mut World, issue: i64, team: &Value) -> bool {
    let body = json!({"back": "/plan", "patch": {"teamId": team}});
    act(w, Method::Patch, &format!("/issues/{issue}"), &body)
}

fn with_crew() -> (World, Value) {
    let mut w = World::new();
    w.project("WEB");
    assert!(team(&mut w, "Harbour crew", &[], Some(10.0)));
    let crew = teams(&mut w)[0]["id"].clone();
    (w, crew)
}

#[test]
fn a_team_has_a_name_people_and_a_pace() {
    let mut w = World::new();
    w.project("WEB");
    assert!(team(&mut w, "Harbour crew", &[BEN.0], Some(12.0)));
    assert!(!team(&mut w, "Harbour crew", &[], None));
    assert!(!team(&mut w, " ", &[], None));
    assert!(!team(&mut w, "Ghosts", &["nobody"], None));
    assert!(!team(&mut w, "Stuck", &[], Some(0.0)));
    let held = teams(&mut w);
    assert_eq!(held.as_array().unwrap().len(), 1);
    assert_eq!(held[0]["people"][0]["name"], "Ben");
    assert_eq!(held[0]["pace"], 12.0);
}

#[test]
fn an_issue_is_found_by_its_team_until_the_team_is_gone() {
    let (mut w, crew) = with_crew();
    let site = epic(&mut w, "WEB", "Site");
    let lamp = w.issue("WEB", "Lamp");
    assert!(give(&mut w, site, &crew));
    assert!(give(&mut w, lamp, &crew));
    assert_eq!(w.found("team = \"harbour crew\" ORDER BY key").len(), 2);
    assert_eq!(w.found("team = \"harbour crew\" AND type = Task").len(), 1);
    assert!(w.found("project = WEB AND team IS EMPTY").is_empty());
    assert!(w.found("team = Nobody").is_empty());
    let plan = screen(&mut w, "/plan/teams?projects=WEB");
    assert_eq!(plan["plan"]["roadmap"]["epics"][0]["teamId"], crew);
    let gone = json!({"back": "/plan/teams"});
    let address = format!("/teams/{crew}");
    assert!(act(&mut w, Method::Delete, &address, &gone));
    assert_eq!(w.found("project = WEB AND team IS EMPTY").len(), 2);
    assert_eq!(teams(&mut w), json!([]));
}

#[test]
fn an_issue_shows_its_team_and_tells_who_gave_it() {
    let (mut w, crew) = with_crew();
    let lamp = w.issue("WEB", "Lamp");
    assert!(!give(&mut w, lamp, &json!(4711)));
    assert!(give(&mut w, lamp, &crew));
    let shown = screen(&mut w, "/WEB/issues/WEB-1");
    assert_eq!(
        shown["panel"]["detail"]["issue"]["teamName"],
        "Harbour crew"
    );
    let told = shown["panel"]["detail"]["activity"]
        .as_array()
        .unwrap()
        .clone();
    let entry = told.iter().find(|entry| entry["field"] == "team").unwrap();
    assert_eq!(entry["newValue"], "Harbour crew");
}

#[test]
fn only_the_people_of_a_team_change_it() {
    let mut w = World::new();
    w.project("WEB");
    assert!(team(&mut w, "Harbour crew", &[BEN.0], Some(12.0)));
    let held = teams(&mut w);
    let address = format!("/teams/{}", held[0]["id"]);
    let slower = json!({"back": "/plan", "team": {"pace": 8}});
    w.act(MIA);
    assert!(!act(&mut w, Method::Put, &address, &slower));
    assert!(!act(
        &mut w,
        Method::Delete,
        &address,
        &json!({"back": "/plan"})
    ));
    w.act(BEN);
    assert!(act(&mut w, Method::Put, &address, &slower));
    let left = json!({"back": "/plan", "team": {"people": [], "pace": null}});
    assert!(act(&mut w, Method::Put, &address, &left));
    w.act(ANNA);
    let held = teams(&mut w);
    assert_eq!(held[0]["name"], "Harbour crew");
    assert_eq!(held[0]["pace"], Value::Null);
    assert_eq!(held[0]["people"], json!([]));
}
