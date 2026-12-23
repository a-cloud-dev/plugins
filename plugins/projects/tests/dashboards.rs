use crate::common::{ANNA, BEN, World};
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn titles(shown: &Value) -> Vec<String> {
    let list = shown.as_array().unwrap().iter();
    list.map(|data| data["gadget"]["title"].as_str().unwrap().to_owned())
        .collect()
}

fn gadget(title: &str, kind: &str, more: &Value) -> Value {
    let mut made = json!({"title": title, "kind": kind, "query": "project = DBO"});
    for (key, value) in more.as_object().unwrap() {
        made[key] = value.clone();
    }
    made
}

fn team() -> (World, i64) {
    let mut w = World::new();
    w.project("DBO");
    w.issue("DBO", "One");
    w.send("/dashboard/gadgets", gadget("First", "list", &json!({})));
    let all = w.send("/dashboards", json!({"action": "add", "name": "Team"}));
    assert_eq!(
        (&all[0]["name"], &all[1]["name"]),
        (&json!(""), &json!("Team"))
    );
    let team = all[1]["id"].as_i64().unwrap();
    for title in ["A", "B", "C"] {
        let made = gadget(title, "list", &json!({}));
        w.send(
            "/dashboards",
            json!({"action": "addGadget", "dashboard": team, "gadget": made}),
        );
    }
    (w, team)
}

#[test]
fn a_dashboard_is_named_and_its_gadgets_are_moved_and_changed() {
    let (mut w, team) = team();
    let path = format!("/dashboard?id={team}");
    let shown = w.read(&path);
    assert_eq!(titles(&shown), ["A", "B", "C"]);
    let last = shown[2]["gadget"]["id"].clone();
    w.send(
        "/dashboards",
        json!({"action": "moveGadget", "id": last, "by": -1}),
    );
    let renamed = gadget("Last", "count", &json!({"groupBy": "project"}));
    w.send(
        "/dashboards",
        json!({"action": "editGadget", "id": last, "gadget": renamed}),
    );
    let shown = w.read(&path);
    assert_eq!(titles(&shown), ["A", "Last", "B"]);
    assert_eq!(shown[1]["buckets"][0]["count"], 1);
    assert_eq!(titles(&w.read("/dashboard")), ["First"]);
}

#[test]
fn a_shared_dashboard_is_changed_only_by_its_owner() {
    let (mut w, team) = team();
    let path = format!("/dashboard?id={team}");
    let last = w.read(&path)[2]["gadget"]["id"].clone();
    w.act(BEN);
    assert_eq!(w.get(&path).status, 404);
    w.act(ANNA);
    let shares = format!("/dashboards/{team}/shares");
    let given = w.send(&shares, json!({"userId": BEN.0}));
    w.act(BEN);
    let shown = w.read(&path);
    assert_eq!((titles(&shown).len(), &shown[0]["total"]), (3, &json!(0)));
    let seen = w.read("/dashboards");
    assert_eq!(
        (&seen[0]["mine"], &seen[0]["ownerName"]),
        (&json!(false), &json!("Anna"))
    );
    for change in [
        json!({"action": "rename", "id": team, "name": "Mine"}),
        json!({"action": "remove", "id": team}),
        json!({"action": "removeGadget", "id": last}),
        json!({"action": "addGadget", "dashboard": team, "gadget": gadget("X", "list", &json!({}))}),
    ] {
        assert_eq!(w.app.post("/dashboards", &change).status, 404);
    }
    assert_eq!(w.get(&shares).status, 404);
    w.act(ANNA);
    let share = given[0]["id"].as_i64().unwrap();
    assert_eq!(w.app.delete(&format!("{shares}/{share}")).status, 200);
    w.act(BEN);
    assert_eq!(w.get(&path).status, 404);
    w.act(ANNA);
    let left = w.send("/dashboards", json!({"action": "remove", "id": team}));
    assert_eq!(left.as_array().unwrap().len(), 1);
}

#[test]
fn a_two_way_table_and_a_trend_count_what_the_query_finds() {
    let mut w = World::new();
    w.project("DBO");
    let done = w.named("DBO", "statuses", "Done");
    for (summary, person) in [
        ("One", Some("anna")),
        ("Two", Some("anna")),
        ("Three", None),
    ] {
        let id = w.issue("DBO", summary);
        if let Some(person) = person {
            w.app
                .patch(&format!("/issue/{id}"), &json!({"assigneeId": person}));
        }
        if summary == "One" {
            w.send(&format!("/issue/{id}/move"), json!({"statusId": done}));
        }
    }
    let table = gadget(
        "Table",
        "matrix",
        &json!({"groupBy": "assignee", "across": "status"}),
    );
    w.send("/dashboard/gadgets", table);
    w.send("/dashboard/gadgets", gadget("Trend", "trend", &json!({})));
    let shown = w.read("/dashboard");
    assert_eq!(
        (&shown[0]["total"], &shown[0]["columns"]),
        (&json!(3), &json!(["To Do", "Done"]))
    );
    assert_eq!(
        shown[0]["lines"],
        json!([{"label": "Anna", "total": 2, "counts": [1, 1]}, {"label": "", "total": 1, "counts": [1, 0]}])
    );
    let weeks = shown[1]["weeks"].as_array().unwrap();
    assert_eq!(weeks.len(), 8);
    assert_eq!(
        (&weeks[7]["created"], &weeks[7]["resolved"]),
        (&json!(3), &json!(1))
    );
    let wrong = gadget("No", "matrix", &json!({"across": "weather"}));
    assert_eq!(w.app.post("/dashboard/gadgets", &wrong).status, 422);
}

#[test]
fn a_gadget_shows_how_far_the_running_sprints_are() {
    let mut w = World::new();
    w.project("RUN");
    let (one, two) = (w.issue("RUN", "One"), w.issue("RUN", "Two"));
    let sprint = w.send("/RUN/sprints", json!({"name": "Sprint 1"}))["id"].clone();
    for (id, points) in [(one, 3), (two, 5)] {
        w.app
            .patch(&format!("/issue/{id}"), &json!({"points": points}));
        w.send(&format!("/issue/{id}/move"), json!({"sprintId": sprint}));
    }
    w.send(
        "/dashboard/gadgets",
        gadget("Sprints", "sprint", &json!({"query": "project = RUN"})),
    );
    assert_eq!(w.read("/dashboard")[0]["sprints"], json!([]));
    let (start, end) = (1_800_000_000, 1_801_209_600);
    w.send(
        &format!("/sprint/{sprint}/start"),
        json!({"startsAt": start, "endsAt": end}),
    );
    let done = w.named("RUN", "statuses", "Done");
    w.send(&format!("/issue/{one}/move"), json!({"statusId": done}));
    let board = w.read("/dashboard");
    assert_eq!(board[0]["error"], Value::Null);
    let shown = &board[0]["sprints"][0];
    assert_eq!(
        (&shown["issues"], &shown["done"], &shown["points"]),
        (&json!(2), &json!(1), &json!(8.0))
    );
    assert_eq!(shown["pointsDone"], json!(3.0));
    let burning = || gadget("Burndown", "burndown", &json!({"query": "project = RUN"}));
    w.send("/dashboard/gadgets", burning());
    let days = w.read("/dashboard")[1]["burndown"].clone();
    assert_eq!(days.as_array().map(Vec::len), Some(15));
    assert_eq!(days[0]["ideal"], json!(8.0));
    w.act(BEN);
    w.send(
        "/dashboard/gadgets",
        gadget("Sprints", "sprint", &json!({"query": "project = RUN"})),
    );
    w.send("/dashboard/gadgets", burning());
    let hidden = w.read("/dashboard");
    assert_eq!(hidden[0]["sprints"], json!([]));
    assert_eq!(hidden[1]["burndown"], json!([]));
}

#[test]
fn a_ready_dashboard_comes_in_one_step() {
    let mut w = World::new();
    let gadgets = ["list", "sprint", "count"].map(|kind| gadget(kind, kind, &json!({})));
    let change = json!({"action": "addGadgets", "gadgets": gadgets});
    let body = json!({"change": change, "back": "/dashboard"});
    let answer = w.app.visit(Method::Post, "/dashboard", &body);
    assert!(matches!(answer, Answer::Redirect(_)));
    let Answer::Page(screen) = w.app.visit(Method::Get, "/dashboard", &json!({})) else {
        panic!("not a page")
    };
    let props: Value = acloud::serde_json::from_str(&screen.props).unwrap();
    assert_eq!(props["gadgets"].as_array().unwrap().len(), 3);
}
