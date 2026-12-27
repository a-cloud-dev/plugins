use crate::common::*;
use acloud::serde_json::{Value, json};

fn asked(w: &mut World, tool: &str, input: &Value) -> Value {
    let outcome = w.app.tool(tool, input).unwrap();
    assert!(!outcome.text.is_empty());
    outcome.data.unwrap_or_default()
}

#[test]
fn an_assistant_creates_finds_and_moves_issues_for_a_person() {
    let mut w = World::new();
    w.project("WEB");
    let wanted = json!({"project": "WEB", "title": "Paint the quay", "text": "Blue\nand white", "assignee": "me", "due": "2027-01-31"});
    let made = asked(&mut w, "create_issue", &wanted);
    assert_eq!(made[0]["key"], "WEB-1");
    assert_eq!(made[0]["due"], "2027-01-31");
    let mine = asked(&mut w, "my_open_issues", &json!({}));
    assert_eq!(mine[0]["title"], "Paint the quay");
    let note = json!({"key": "WEB-1", "text": "Bought the paint"});
    w.app.tool("comment_on_issue", &note).unwrap();
    let read = asked(&mut w, "read_issue", &json!({"key": "web-1"}));
    assert!(read["description"].as_str().unwrap().contains("Blue"));
    assert_eq!(read["comments"][0]["text"], "Bought the paint");
    let next = read["next"].as_array().unwrap();
    assert!(next.contains(&json!("Done")));
    let done = json!({"key": "WEB-1", "status": "done"});
    assert_eq!(asked(&mut w, "move_issue", &done)[0]["done"], true);
    assert_eq!(asked(&mut w, "my_open_issues", &json!({})), json!([]));
    let query = json!({"query": "project = WEB AND text ~ \"quay\"", "most": 5});
    assert_eq!(asked(&mut w, "find_issues", &query)[0]["key"], "WEB-1");
}

#[test]
fn an_assistant_can_do_no_more_than_the_person() {
    let mut w = World::new();
    w.project("WEB");
    w.project("APP");
    w.member("WEB", BEN, "viewer");
    w.issue("WEB", "Open");
    w.issue("APP", "Hidden");
    let unknown = json!({"project": "WEB", "title": "Lost", "assignee": "Nobody Known"});
    assert!(w.app.tool("create_issue", &unknown).is_err());
    let late = json!({"project": "WEB", "title": "Lost", "due": "tomorrow"});
    assert!(w.app.tool("create_issue", &late).is_err());
    assert_eq!(w.found("text ~ \"Lost\""), Vec::<String>::new());
    w.act(BEN);
    let all = asked(&mut w, "find_issues", &json!({"query": ""}));
    assert_eq!(all.as_array().unwrap().len(), 1);
    assert!(w.app.tool("read_issue", &json!({"key": "APP-1"})).is_err());
    for (tool, input) in [
        ("create_issue", json!({"project": "WEB", "title": "No"})),
        ("move_issue", json!({"key": "WEB-1", "status": "Done"})),
        ("assign_issue", json!({"key": "WEB-1", "assignee": "me"})),
        ("comment_on_issue", json!({"key": "APP-1", "text": "Hm"})),
    ] {
        assert!(w.app.tool(tool, &input).is_err(), "{tool}");
    }
    w.act(ANNA);
    let given = json!({"key": "WEB-1", "assignee": "Anna"});
    assert_eq!(asked(&mut w, "assign_issue", &given)[0]["assignee"], "Anna");
}

#[test]
fn an_answer_to_an_assistant_stays_below_what_the_server_takes() {
    let mut w = World::new();
    w.project("WEB");
    let long = "ä\"".repeat(9_000);
    let body = json!({"project": "WEB", "title": "ä".repeat(255), "text": long});
    asked(&mut w, "create_issue", &body);
    for _ in 0..12 {
        let note = json!({"key": "WEB-1", "text": "ü\"".repeat(3_000)});
        w.app.tool("comment_on_issue", &note).unwrap();
    }
    let read = w.app.tool("read_issue", &json!({"key": "WEB-1"})).unwrap();
    let data = read.data.unwrap();
    assert_eq!(data["comments"].as_array().unwrap().len(), 10);
    assert!(read.text.len() + data.to_string().len() < 64 * 1024);
}
