use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

pub fn plan(w: &mut World, address: &str) -> Value {
    match w.app.visit(Method::Get, address, &json!({})) {
        Answer::Page(screen) => {
            assert_eq!(screen.name, "Plans");
            let props: Value = acloud::serde_json::from_str(&screen.props).unwrap();
            props["plan"].clone()
        }
        other => panic!("not a page: {other:?}"),
    }
}

pub fn epic(w: &mut World, key: &str, summary: &str) -> i64 {
    let kind = w.named(key, "types", "Epic");
    let made = w.send(
        &format!("/{key}/issues"),
        json!({"typeId": kind, "summary": summary}),
    );
    made["id"].as_i64().unwrap()
}

fn summaries(rows: &Value) -> Vec<String> {
    let rows = rows.as_array().unwrap().iter();
    rows.map(|row| row["summary"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn a_plan_shows_epics_and_links_of_several_projects() {
    let mut w = World::new();
    w.project("WEB");
    w.project("APP");
    w.project("OPS");
    let site = epic(&mut w, "WEB", "Site");
    let phone = epic(&mut w, "APP", "Phone");
    epic(&mut w, "OPS", "Quay");
    w.send(
        &format!("/issue/{site}/links"),
        json!({"issue": "APP-1", "kind": "blocks"}),
    );
    let all = plan(&mut w, "/plan");
    assert_eq!(all["projects"].as_array().unwrap().len(), 3);
    let two = plan(&mut w, "/plan?projects=WEB,APP,NONE");
    assert_eq!(summaries(&two["roadmap"]["epics"]).len(), 2);
    assert_eq!(
        two["roadmap"]["links"],
        json!([{"source": site, "target": phone}])
    );
}

#[test]
fn a_plan_never_tells_of_projects_or_issues_a_person_may_not_see() {
    let mut w = World::new();
    w.project("WEB");
    w.project("APP");
    w.member("WEB", BEN, "member");
    epic(&mut w, "WEB", "Open to Ben");
    epic(&mut w, "APP", "Hidden project");
    let secret = epic(&mut w, "WEB", "Hidden issue");
    let level = json!({"action": "setSecurity", "level": {"name": "Admins", "least": 3, "people": [], "standard": false}});
    assert_eq!(w.app.post("/WEB/config", &level).status, 200);
    let id = w.config("WEB")["security"][0]["id"].clone();
    let patched = w
        .app
        .patch(&format!("/issue/{secret}"), &json!({"securityId": id}));
    assert_eq!(patched.status, 200);
    w.act(BEN);
    let seen = plan(&mut w, "/plan?projects=WEB,APP");
    assert_eq!(summaries(&seen["roadmap"]["epics"]), ["Open to Ben"]);
    assert_eq!(seen["projects"].as_array().unwrap().len(), 1);
}

#[test]
fn capacity_counts_points_against_what_the_team_can_do() {
    let mut w = World::new();
    w.project("RUN");
    let sprint = w.send("/RUN/sprints", json!({}))["id"].as_i64().unwrap();
    let one = w.issue("RUN", "Sized");
    let two = w.issue("RUN", "Not sized");
    for id in [one, two] {
        let points = if id == one { json!(8) } else { Value::Null };
        let body = json!({"points": points, "assigneeId": ANNA.0});
        assert_eq!(w.app.patch(&format!("/issue/{id}"), &body).status, 200);
        w.send(&format!("/issue/{id}/move"), json!({"sprintId": sprint}));
    }
    w.send(
        &format!("/sprint/{sprint}/start"),
        json!({"startsAt": 1_800_000_000, "endsAt": 1_801_000_000}),
    );
    let seen = plan(&mut w, "/plan");
    let load = &seen["sprints"][0];
    assert_eq!(load["points"], 8.0);
    assert_eq!(load["unsizedIssues"], 1);
    assert_eq!(load["usual"], Value::Null);
    let person = &seen["people"][0];
    assert_eq!(
        (&person["points"], &person["issues"]),
        (&json!(8.0), &json!(2))
    );
}

#[test]
fn tried_dates_are_applied_together_or_not_at_all() {
    let mut w = World::new();
    w.project("WEB");
    let one = epic(&mut w, "WEB", "One");
    let two = epic(&mut w, "WEB", "Two");
    let shift = |id: i64, start: &str, end: &str| json!({"id": id, "start": start, "end": end});
    let body = json!({"shifts": [shift(one, "2027-01-04", "2027-01-20"), shift(two, "2027-02-01", "2027-02-20")], "back": "/plan"});
    let answer = w.app.visit(Method::Post, "/plan", &body);
    assert!(matches!(answer, Answer::Redirect(_)), "{answer:?}");
    let seen = w.read(&format!("/issue/{two}"));
    assert_eq!(seen["issue"]["dueDate"], "2027-02-20");
    let bars = plan(&mut w, "/plan")["roadmap"]["epics"].clone();
    assert_eq!(bars[0]["startDate"], "2027-01-04");
    assert_eq!(bars[1]["dueDate"], "2027-02-20");
    w.member("WEB", BEN, "viewer");
    w.act(BEN);
    let answer = w.app.visit(Method::Post, "/plan", &body);
    assert!(!matches!(answer, Answer::Redirect(_)), "{answer:?}");
}

pub fn screen(w: &mut World, address: &str) -> Value {
    match w.app.visit(Method::Get, address, &json!({})) {
        Answer::Page(screen) => acloud::serde_json::from_str(&screen.props).unwrap(),
        other => panic!("not a page: {other:?}"),
    }
}

#[test]
fn releases_and_calendar_of_a_plan_hold_all_projects_a_person_may_see() {
    let mut w = World::new();
    for key in ["WEB", "APP", "OPS"] {
        w.project(key);
        let version =
            json!({"action": "addVersion", "name": "Summer", "releaseDate": "2027-06-14"});
        w.send(&format!("/{key}/config"), version);
        let id = w.issue(key, &format!("Quay of {key}"));
        let summer = w.named(key, "versions", "Summer");
        let dates = json!({"dueDate": "2027-06-10", "versionIds": [summer]});
        assert_eq!(w.app.patch(&format!("/issue/{id}"), &dates).status, 200);
    }
    w.member("WEB", BEN, "viewer");
    w.member("APP", BEN, "viewer");
    let all = screen(&mut w, "/plan/releases")["releases"].clone();
    assert_eq!(all.as_array().unwrap().len(), 3);
    assert_eq!(all[2]["total"], 1);
    w.act(BEN);
    let releases = screen(&mut w, "/plan/releases?projects=WEB,APP,OPS")["releases"].clone();
    assert_eq!(releases.as_array().unwrap().len(), 2);
    let seen = screen(&mut w, "/plan/calendar?projects=WEB,APP,OPS&day=2027-06-01");
    let calendar = &seen["calendar"];
    let mut summaries = summaries(&calendar["issues"]);
    summaries.sort();
    assert_eq!(summaries, ["Quay of APP", "Quay of WEB"]);
    assert_eq!(calendar["releases"].as_array().unwrap().len(), 2);
    let status = &calendar["issues"][0]["statusId"];
    let statuses = seen["config"]["statuses"].as_array().unwrap();
    assert!(statuses.iter().any(|held| held["id"] == *status));
    let one = screen(&mut w, "/plan/calendar?projects=APP&day=2027-06-01");
    assert_eq!(one["calendar"]["issues"].as_array().unwrap().len(), 1);
}

#[test]
fn the_sprints_of_all_projects_tell_what_waits_for_what() {
    let mut w = World::new();
    let mut ids = Vec::new();
    for key in ["WEB", "APP"] {
        w.project(key);
        let sprint = w.send(&format!("/{key}/sprints"), json!({}))["id"].clone();
        let id = w.issue(key, &format!("Quay of {key}"));
        w.issue(key, "Not planned");
        w.send(&format!("/issue/{id}/move"), json!({"sprintId": sprint}));
        ids.push((id, sprint));
    }
    let (site, phone) = (ids[0].0, ids[1].0);
    let link = |other: &str| json!({"issue": other, "kind": "blocks"});
    w.send(&format!("/issue/{site}/links"), link("APP-1"));
    let asked = "/plan/program?projects=WEB,APP";
    let program = screen(&mut w, asked)["program"].clone();
    assert_eq!(summaries(&program["issues"]).len(), 2);
    assert_eq!(program["sprints"].as_array().unwrap().len(), 2);
    let expected = json!([{"issue": phone, "by": site, "key": "WEB-1", "sprintId": ids[0].1}]);
    assert_eq!(program["blockers"], expected);
    w.member("APP", BEN, "viewer");
    w.act(BEN);
    let program = screen(&mut w, asked)["program"].clone();
    assert_eq!(summaries(&program["issues"]), ["Quay of APP"]);
    assert_eq!(program["blockers"], json!([]));
}

#[test]
fn a_plan_knows_the_pace_of_its_projects_and_what_is_in_progress() {
    let mut w = World::new();
    w.project("WEB");
    let site = epic(&mut w, "WEB", "Site");
    let shown = plan(&mut w, "/plan?projects=WEB");
    assert_eq!(shown["paces"][0]["pointsADay"], Value::Null);
    let id = w.issue("WEB", "Sized");
    let body = json!({"parentId": site, "points": 6.0});
    let response = w.app.patch(&format!("/issue/{id}"), &body);
    w.ok(response);
    let made = w.send("/WEB/sprints", json!({"name": "One"}));
    let sprint = made["id"].as_i64().unwrap();
    w.send(&format!("/issue/{id}/move"), json!({"sprintId": sprint}));
    let span = json!({"startsAt": 1_800_000_000, "endsAt": 1_801_000_000});
    w.send(&format!("/sprint/{sprint}/start"), span);
    let done = w.named("WEB", "statuses", "Done");
    w.send(&format!("/issue/{id}/move"), json!({"statusId": done}));
    w.send(&format!("/sprint/{sprint}/complete"), json!({}));
    let shown = plan(&mut w, "/plan?projects=WEB");
    assert_eq!(shown["paces"][0]["pointsADay"], 6.0);
    let child = &shown["roadmap"]["children"][0];
    assert_eq!(
        (&child["points"], &child["started"]),
        (&json!(6.0), &json!(false))
    );
}

fn standing(w: &mut World) -> Value {
    let answer = w
        .app
        .visit(Method::Get, "/plan/summary?projects=WEB,OPS", &json!({}));
    let Answer::Page(screen) = answer else {
        panic!("{answer:?}");
    };
    assert_eq!(screen.name, "PlanSummary");
    acloud::serde_json::from_str(&screen.props).unwrap()
}

#[test]
fn a_plan_tells_how_its_projects_stand() {
    let mut w = World::new();
    let web = w.project("WEB");
    w.project("OPS");
    let rope = w.issue("WEB", "Rope");
    let late = w.issue("WEB", "Late");
    let quay = w.issue("OPS", "Quay");
    for change in [json!({"dueDate": "2020-01-02"}), json!({"flagged": true})] {
        let answer = w.app.patch(&format!("/issue/{late}"), &change);
        w.ok(answer);
    }
    let sprint = w.send("/WEB/sprints", json!({}))["id"].clone();
    for id in [rope, late] {
        w.send(&format!("/issue/{id}/move"), json!({"sprintId": sprint}));
    }
    let span = json!({"goal": "", "startsAt": 1_000_000, "endsAt": 2_209_600});
    w.send(&format!("/sprint/{sprint}/start"), span);
    let done = w.named("WEB", "statuses", "Done");
    w.send(&format!("/issue/{rope}/move"), json!({"statusId": done}));
    let version = json!({"action": "addVersion", "name": "One"});
    w.send("/WEB/config", version);
    w.member("WEB", BEN, "viewer");
    let props = standing(&mut w);
    let counted = json!({"projectId": web, "open": 1, "resolved": 1, "created": 2, "overdue": 1, "flagged": 1});
    let projects = props["standing"]["projects"].as_array().unwrap();
    assert!(projects.contains(&counted), "{projects:?}");
    assert_eq!(projects.len(), 2);
    let running = &props["standing"]["sprints"][0];
    assert_eq!(
        (&running["done"], &running["total"]),
        (&json!(1), &json!(2))
    );
    assert_eq!(props["releases"][0]["name"], "One");
    w.act(BEN);
    let props = standing(&mut w);
    assert_eq!(props["standing"]["projects"], json!([counted]));
    assert!(!props.to_string().contains(&format!("\"id\":{quay},")));
}
