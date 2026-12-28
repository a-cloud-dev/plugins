use crate::common::*;
use acloud::serde_json::{Value, json};

fn board(name: &str, query: &str, settings: Value) -> Value {
    json!({"name": name, "kind": "kanban", "query": query, "settings": settings})
}

fn summaries(shown: &Value) -> Vec<String> {
    let issues = shown["issues"].as_array().unwrap();
    issues
        .iter()
        .map(|issue| issue["summary"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn a_second_board_filters_and_its_quick_filters_narrow_it() {
    let mut w = World::new();
    w.project("WEB");
    let one = w.issue("WEB", "Fast ferry");
    let two = w.issue("WEB", "Slow ferry");
    w.issue("WEB", "Ticket print");
    for id in [one, two] {
        let patched = w
            .app
            .patch(&format!("/issue/{id}"), &json!({"labels": ["ferry"]}));
        w.ok(patched);
    }
    let made = w.send(
        "/WEB/boards",
        board(
            "Ferries",
            "labels = ferry ORDER BY created",
            json!({"quickFilters": [{"name": "Fast", "query": "summary ~ fast"}]}),
        ),
    );
    let path = format!("/WEB/board?board={}", made["id"]);
    assert_eq!(summaries(&w.read(&path)), ["Fast ferry", "Slow ferry"]);
    assert_eq!(
        summaries(&w.read(&format!("{path}&quick=0"))),
        ["Fast ferry"]
    );
    assert_eq!(summaries(&w.read("/WEB/board")).len(), 3);
    assert_eq!(w.read("/WEB/boards").as_array().unwrap().len(), 2);
}

#[test]
fn a_board_over_all_projects_places_and_moves_foreign_issues() {
    let mut w = World::new();
    w.project("OPS");
    w.project("WEB");
    w.issue("WEB", "Mine");
    let theirs = w.issue("OPS", "Theirs");
    let made = w.send(
        "/WEB/boards",
        board("All", "type != Epic", json!({"everywhere": true})),
    );
    let path = format!("/WEB/board?board={}", made["id"]);
    let shown = w.read(&path);
    assert_eq!(summaries(&shown).len(), 2);
    let columns = shown["columns"].as_array().unwrap();
    let placed = shown["placed"].as_array().unwrap();
    assert_eq!(placed.len(), 1);
    assert_eq!(placed[0]["issue"], json!(theirs));
    assert_eq!(placed[0]["column"], columns[0]["id"]);
    let last = &columns[columns.len() - 1]["id"];
    let moved = w.send(&format!("/issue/{theirs}/move"), json!({"columnId": last}));
    assert_eq!(
        moved["issue"]["statusId"],
        json!(w.named("OPS", "statuses", "Done"))
    );
}

#[test]
fn people_see_only_their_projects_on_a_board_over_all() {
    let mut w = World::new();
    w.project("OPS");
    w.project("WEB");
    w.member("WEB", BEN, "member");
    w.issue("WEB", "Shared");
    w.issue("OPS", "Hidden");
    let made = w.send("/WEB/boards", board("All", "", json!({"everywhere": true})));
    w.act(BEN);
    let shown = w.read(&format!("/WEB/board?board={}", made["id"]));
    assert_eq!(summaries(&shown), ["Shared"]);
    let refused = w.app.post("/WEB/boards", &board("Mine", "", json!({})));
    assert_eq!(refused.status, 403);
    w.act(MIA);
    let foreign = w.app.get(&format!("/WEB/board?board={}", made["id"]));
    assert_eq!(foreign.status, 404);
}

#[test]
fn query_lanes_take_the_first_that_fits() {
    let mut w = World::new();
    w.project("WEB");
    let one = w.issue("WEB", "Urgent ferry");
    w.issue("WEB", "Calm ferry");
    w.issue("WEB", "Other");
    let lanes = json!([
        {"name": "Urgent", "query": "summary ~ urgent"},
        {"name": "Ferry", "query": "summary ~ ferry"}
    ]);
    let made = w.send(
        "/WEB/boards",
        board("Lanes", "", json!({"swimlane": "query", "lanes": lanes})),
    );
    let shown = w.read(&format!("/WEB/board?board={}", made["id"]));
    let placed = shown["placed"].as_array().unwrap();
    assert_eq!(placed.len(), 2);
    let first = placed.iter().find(|p| p["issue"] == json!(one)).unwrap();
    assert_eq!(first["lane"], "Urgent");
}

#[test]
fn a_board_is_changed_removed_and_checked() {
    let mut w = World::new();
    w.project("WEB");
    w.project("OPS");
    w.issue("WEB", "One");
    let main = w.read("/WEB/boards")[0]["id"].clone();
    let made = w.send("/WEB/boards", board("Second", "", json!({})));
    let own = format!("/WEB/boards/{}", made["id"]);
    let bad = w.app.put(&own, &board("Second", "labels = = x", json!({})));
    assert_eq!(bad.status, 422);
    let fields = w
        .app
        .put(&own, &board("Second", "", json!({"cardFields": ["shoe"]})));
    assert_eq!(fields.status, 422);
    let foreign = w.app.put(
        &format!("/OPS/boards/{}", made["id"]),
        &board("X", "", json!({})),
    );
    assert_eq!(foreign.status, 404);
    let todo = w.named("WEB", "statuses", "To Do");
    let column = json!({"name": "Only", "wipLimit": 2, "statusIds": [todo]});
    w.send(
        "/WEB/config",
        json!({"action": "setColumns", "board": made["id"], "columns": [column]}),
    );
    let shown = w.read(&format!("/WEB/board?board={}", made["id"]));
    assert_eq!(shown["columns"].as_array().unwrap().len(), 1);
    assert!(w.read("/WEB/board")["columns"].as_array().unwrap().len() > 1);
    assert_eq!(w.app.delete(&format!("/WEB/boards/{main}")).status, 422);
    assert_eq!(w.app.delete(&own).status, 204);
    assert_eq!(w.read("/WEB/boards").as_array().unwrap().len(), 1);
}

#[test]
fn cards_take_the_colour_of_the_first_query_that_fits() {
    let mut w = World::new();
    w.project("WEB");
    let one = w.issue("WEB", "Urgent ferry");
    w.issue("WEB", "Other");
    let colours = json!([
        {"name": "Urgent", "query": "summary ~ urgent", "signal": "red"},
        {"name": "Ferry", "query": "summary ~ ferry", "signal": "blue"}
    ]);
    let made = w.send(
        "/WEB/boards",
        board(
            "Colours",
            "",
            json!({"colourBy": "query", "colours": colours}),
        ),
    );
    let shown = w.read(&format!("/WEB/board?board={}", made["id"]));
    let placed = shown["placed"].as_array().unwrap();
    assert_eq!(placed.len(), 1);
    assert_eq!(placed[0]["issue"], json!(one));
    assert_eq!(placed[0]["colour"], "Urgent");
    let wrong = json!({"colours": [{"name": "X", "query": "summary ~ x", "signal": "plaid"}]});
    let own = format!("/WEB/boards/{}", made["id"]);
    assert_eq!(w.app.put(&own, &board("X", "", wrong)).status, 422);
}

#[test]
fn a_board_tells_since_when_a_card_rests_only_when_asked_to() {
    let mut w = World::new();
    w.project("WEB");
    let one = w.issue("WEB", "Rope");
    let progress = w.named("WEB", "statuses", "In Progress");
    w.send(&format!("/issue/{one}/move"), json!({"statusId": progress}));
    let mut since = |name: &str, fields: Value| {
        let made = w.send(
            "/WEB/boards",
            board(name, "", json!({"cardFields": fields})),
        );
        w.read(&format!("/WEB/board?board={}", made["id"]))["since"].clone()
    };
    assert_eq!(since("Plain", json!(["points"])), json!([]));
    let aged = since("Aged", json!(["age"]));
    assert_eq!(aged[0]["issue"], json!(one));
    assert!(aged[0]["at"].as_i64().unwrap() > 0);
}

#[test]
fn a_new_board_shows_little_on_its_cards() {
    let mut w = World::new();
    w.project("WEB");
    let shown = w.read("/WEB/board");
    assert_eq!(
        shown["setup"]["settings"]["cardFields"],
        json!(["priority", "due", "points"])
    );
    assert_eq!(shown["since"], json!([]));
}

#[test]
fn boards_on_the_former_default_become_calm_and_others_keep_their_choice() {
    let mut w = World::new();
    w.project("WEB");
    let former = json!(["priority", "points", "due", "parent", "labels", "age"]);
    let chosen = json!(["priority", "points", "due", "parent", "labels"]);
    let mut made = |name: &str, fields: &Value| {
        let settings = json!({"cardFields": fields, "swimlane": "epic"});
        w.send("/WEB/boards", board(name, "", settings))["id"].clone()
    };
    let (old, own) = (made("Old", &former), made("Own", &chosen));
    let calm = include_str!("../migrations/0049_calm_cards.sql");
    w.app
        .run(|| acloud::db::statement(calm.trim_end().trim_end_matches(';')).execute())
        .unwrap();
    let mut shown = |id: &Value| {
        let shown = w.read(&format!("/WEB/board?board={id}"));
        shown["setup"]["settings"].clone()
    };
    assert_eq!(
        shown(&old)["cardFields"],
        json!(["priority", "due", "points"])
    );
    assert_eq!(shown(&old)["swimlane"], "epic");
    assert_eq!(shown(&own)["cardFields"], chosen);
}
