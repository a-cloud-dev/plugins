use crate::common::{ANNA, BEN, World};
use acloud::serde_json::{Value, json};

fn keys(issues: &Value) -> Vec<i64> {
    let rows = issues.as_array().unwrap().iter();
    rows.map(|row| row["id"].as_i64().unwrap()).collect()
}

fn planned(w: &mut World) -> (i64, Vec<i64>) {
    w.project("RUN");
    let sprint = w.send("/RUN/sprints", json!({}))["id"].as_i64().unwrap();
    let ids = ["One", "Two", "Three", "Four", "Five"].map(|name| w.issue("RUN", name));
    (sprint, ids.to_vec())
}

fn order(w: &mut World) -> Vec<i64> {
    keys(&w.read("/RUN/backlog")["issues"])
}

#[test]
fn several_issues_are_dropped_between_two_others_in_their_order() {
    let mut w = World::new();
    let (sprint, ids) = planned(&mut w);
    let [one, two, three, four, five] = ids[..] else {
        panic!("five issues")
    };

    let moved = w.send(
        "/issue/bulk",
        json!({"ids": [four, five], "sprintId": null, "beforeId": two}),
    );
    assert_eq!(
        (&moved["changed"], &moved["failed"]),
        (&json!(2), &json!(0))
    );
    assert_eq!(order(&mut w), [one, four, five, two, three]);

    w.send("/issue/bulk", json!({"ids": [one, four], "afterId": two}));
    assert_eq!(order(&mut w), [five, two, one, four, three]);

    w.send(
        "/issue/bulk",
        json!({"ids": [two, three], "sprintId": sprint}),
    );
    w.send(
        "/issue/bulk",
        json!({"ids": [five, four], "sprintId": sprint, "beforeId": three}),
    );
    assert_eq!(order(&mut w), [two, five, four, three, one]);

    w.act(BEN);
    let foreign = w
        .app
        .post("/issue/bulk", &json!({"ids": [one], "beforeId": two}));
    let foreign = w.ok(foreign);
    assert_eq!(foreign["failed"], 1);
    w.act(ANNA);
    assert_eq!(order(&mut w), [two, five, four, three, one]);
}

#[test]
fn the_roadmap_holds_epics_their_issues_order_and_releases() {
    let mut w = World::new();
    w.project("RUN");
    let kind = w.named("RUN", "types", "Epic");
    let epic = w.send("/RUN/issues", json!({"typeId": kind, "summary": "Pier"}));
    let epic = epic["id"].as_i64().unwrap();
    let (one, two) = (w.issue("RUN", "Dig"), w.issue("RUN", "Build"));
    for id in [one, two] {
        let changed = w
            .app
            .patch(&format!("/issue/{id}"), &json!({"parentId": epic}));
        w.ok(changed);
    }
    let link = json!({"issue": "RUN-3", "kind": "blocks"});
    w.send(&format!("/issue/{one}/links"), link);

    let roadmap = w.read("/RUN/roadmap");
    assert_eq!(keys(&roadmap["epics"]), [epic]);
    assert_eq!(keys(&roadmap["children"]), [one, two]);
    assert_eq!(roadmap["links"], json!([{"source": one, "target": two}]));
    let epics = &w.read("/RUN/backlog")["epics"];
    assert_eq!(
        (&epics[0]["key"], &epics[0]["total"]),
        (&json!("RUN-1"), &json!(2))
    );
}

#[test]
fn a_burndown_reaches_to_the_end_and_knows_nothing_of_tomorrow() {
    let mut w = World::new();
    let (sprint, ids) = planned(&mut w);
    let one = ids[0];
    let changed = w.app.patch(&format!("/issue/{one}"), &json!({"points": 5}));
    w.ok(changed);
    w.send(&format!("/issue/{one}/move"), json!({"sprintId": sprint}));
    let now = i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
    )
    .unwrap();
    w.send(
        &format!("/sprint/{sprint}/start"),
        json!({"startsAt": now, "endsAt": now + 5 * 86_400}),
    );
    let report = w.read(&format!("/RUN/reports?kind=burndown&sprint={sprint}"));
    let points = report["burndown"].as_array().unwrap();
    assert_eq!(points.len(), 6);
    assert_eq!(points[0]["remaining"].as_f64(), Some(5.0));
    assert!(points[2..].iter().all(|point| point["remaining"].is_null()));
    assert_eq!(points[5]["ideal"].as_f64(), Some(0.0));
}

#[test]
fn a_long_backlog_reaches_the_page_in_lean_rows() {
    let mut w = World::new();
    w.project("RUN");
    w.issue("RUN", "Plain");
    let answer = w
        .app
        .visit(acloud::http::Method::Get, "/RUN/backlog", &json!({}));
    let acloud::pages::Answer::Page(screen) = answer else {
        panic!("not a page")
    };
    let props: Value = acloud::serde_json::from_str(&screen.props).unwrap();
    let row = props["backlog"]["issues"][0].as_object().unwrap();
    assert_eq!(row["summary"], "Plain");
    assert!(!row.contains_key("dueDate") && !row.contains_key("rank"));
    assert_eq!(w.read("/RUN/backlog")["issues"][0]["dueDate"], Value::Null);
}

#[test]
fn the_backlog_knows_what_the_last_sprints_finished() {
    let mut w = World::new();
    w.project("RUN");
    let done = w.named("RUN", "statuses", "Done");
    for (round, points) in [8, 13, 5].into_iter().enumerate() {
        assert_eq!(w.read("/RUN/backlog")["usual"], Value::Null, "{round}");
        let sprint = w.send("/RUN/sprints", json!({}))["id"].as_i64().unwrap();
        let id = w.issue("RUN", "Work");
        let sized = json!({"points": points});
        assert_eq!(w.app.patch(&format!("/issue/{id}"), &sized).status, 200);
        w.send(&format!("/issue/{id}/move"), json!({"sprintId": sprint}));
        let span = json!({"startsAt": 1_800_000_000, "endsAt": 1_801_000_000});
        w.send(&format!("/sprint/{sprint}/start"), span);
        w.send(&format!("/issue/{id}/move"), json!({"statusId": done}));
        w.send(&format!("/sprint/{sprint}/complete"), json!({}));
    }
    let usual = w.read("/RUN/backlog")["usual"].clone();
    assert_eq!(usual, json!({"low": 5.0, "high": 13.0, "sprints": 3}));
}
