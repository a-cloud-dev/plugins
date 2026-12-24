use crate::common::*;
use acloud::serde_json::{Value, json};

fn change(w: &mut World, key: &str, body: Value) -> u16 {
    w.app.post(&format!("/{key}/config"), &body).status
}

fn follow(w: &mut World, key: &str, source: Value) -> u16 {
    change(w, key, json!({"action": "follow", "project": source}))
}

fn names(w: &mut World, key: &str, list: &str) -> Vec<String> {
    let config = w.config(key);
    let found = config[list].as_array().unwrap();
    found
        .iter()
        .map(|entry| entry["name"].as_str().unwrap().to_owned())
        .collect()
}

fn add_status(w: &mut World, key: &str, name: &str) -> u16 {
    let body = json!({"action": "addStatus", "name": name, "category": "progress"});
    change(w, key, body)
}

#[test]
fn a_change_in_one_project_reaches_every_project_with_the_same_settings() {
    let mut w = World::new();
    w.project("WEB");
    w.project("APP");
    let issue = w.issue("APP", "Stays where it is");
    assert_eq!(follow(&mut w, "APP", json!("WEB")), 200);
    assert_eq!(add_status(&mut w, "WEB", "Waiting"), 200);
    assert!(names(&mut w, "APP", "statuses").contains(&"Waiting".to_owned()));

    let field = json!({"action": "addField", "name": "Berth", "kind": "text", "options": []});
    assert_eq!(change(&mut w, "WEB", field), 200);
    let bug = w.named("WEB", "types", "Bug");
    let berth = w.named("WEB", "fields", "Berth");
    let layout = json!({"action": "editType", "id": bug, "name": "Defect", "layout": {"needs": [format!("field:{berth}")]}});
    assert_eq!(change(&mut w, "WEB", layout), 200);
    let own_berth = w.named("APP", "fields", "Berth");
    let config = w.config("APP");
    let kinds = config["types"].as_array().unwrap();
    let defect = kinds.iter().find(|kind| kind["name"] == "Defect").unwrap();
    assert_eq!(
        defect["layout"]["needs"],
        json!([format!("field:{own_berth}")])
    );

    let todo = w.named("WEB", "statuses", "To Do");
    let rename = json!({"action": "renameStatus", "id": todo, "name": "Open", "category": "todo"});
    assert_eq!(change(&mut w, "WEB", rename), 200);
    let own = w.named("APP", "statuses", "Open");
    let detail = w.read(&format!("/issue/{issue}"));
    assert_eq!(detail["issue"]["statusId"], own);
    let waiting = w.named("APP", "statuses", "Waiting");
    let theirs = w.named("WEB", "statuses", "Waiting");
    let columns = w.config("APP")["columns"].clone();
    let held: Vec<i64> = columns
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|c| c["statusIds"].as_array().unwrap().clone())
        .map(|id| id.as_i64().unwrap())
        .collect();
    assert!(held.contains(&own));
    assert_ne!(waiting, theirs);
}

#[test]
fn two_names_can_change_places_and_steps_follow() {
    let mut w = World::new();
    w.project("WEB");
    w.project("APP");
    assert_eq!(follow(&mut w, "APP", json!("WEB")), 200);
    let progress = w.named("WEB", "statuses", "In Progress");
    let review = w.named("WEB", "statuses", "In Review");
    let own = w.named("APP", "statuses", "In Progress");
    for (id, name) in [
        (progress, "x"),
        (review, "In Progress"),
        (progress, "In Review"),
    ] {
        let body =
            json!({"action": "renameStatus", "id": id, "name": name, "category": "progress"});
        assert_eq!(change(&mut w, "WEB", body), 200);
    }
    assert_eq!(w.named("APP", "statuses", "In Review"), own);
    let config = w.config("WEB");
    let step = config["transitions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["toStatusId"] == progress)
        .unwrap()["id"]
        .clone();
    let gone = json!({"action": "removeTransition", "id": step});
    assert_eq!(change(&mut w, "WEB", gone), 200);
    let issue = w.issue("APP", "Held back");
    let moved = w
        .app
        .post(&format!("/issue/{issue}/move"), &json!({"statusId": own}));
    assert_eq!(moved.status, 422);
}

#[test]
fn shared_settings_change_only_at_their_source_and_can_be_left() {
    let mut w = World::new();
    w.project("WEB");
    w.project("APP");
    w.project("OPS");
    assert_eq!(follow(&mut w, "APP", json!("WEB")), 200);
    assert_eq!(add_status(&mut w, "APP", "Own"), 422);
    let component = json!({"action": "addComponent", "name": "Pier"});
    assert_eq!(change(&mut w, "APP", component), 200);
    assert_eq!(follow(&mut w, "OPS", json!("APP")), 422);
    assert_eq!(follow(&mut w, "WEB", json!("OPS")), 422);
    assert_eq!(follow(&mut w, "OPS", json!("OPS")), 422);
    assert_eq!(follow(&mut w, "APP", Value::Null), 200);
    assert_eq!(add_status(&mut w, "APP", "Own"), 200);
    assert_eq!(add_status(&mut w, "WEB", "Theirs"), 200);
    assert!(!names(&mut w, "APP", "statuses").contains(&"Theirs".to_owned()));

    w.member("OPS", BEN, "admin");
    w.act(BEN);
    assert_eq!(follow(&mut w, "OPS", json!("WEB")), 404);
    assert_eq!(follow(&mut w, "WEB", json!("OPS")), 404);
}

#[test]
fn nothing_that_issues_use_is_lost() {
    let mut w = World::new();
    w.project("WEB");
    w.project("APP");
    assert_eq!(add_status(&mut w, "APP", "Moored"), 200);
    let moored = w.named("APP", "statuses", "Moored");
    let way = json!({"action": "addTransition", "name": "Moor", "toStatusId": moored});
    assert_eq!(change(&mut w, "APP", way), 200);
    let issue = w.issue("APP", "Boat");
    w.send(&format!("/issue/{issue}/move"), json!({"statusId": moored}));
    assert_eq!(follow(&mut w, "APP", json!("WEB")), 422);
    assert!(names(&mut w, "APP", "statuses").contains(&"Moored".to_owned()));
    assert_eq!(add_status(&mut w, "APP", "Still own"), 200);

    let done = w.named("APP", "statuses", "Done");
    w.send(&format!("/issue/{issue}/move"), json!({"statusId": done}));
    assert_eq!(follow(&mut w, "APP", json!("WEB")), 200);
    assert!(!names(&mut w, "APP", "statuses").contains(&"Moored".to_owned()));
    let theirs = w.named("WEB", "statuses", "Done");
    let gone = json!({"action": "deleteStatus", "id": theirs});
    assert_eq!(change(&mut w, "WEB", gone), 422);
    assert!(names(&mut w, "WEB", "statuses").contains(&"Done".to_owned()));

    assert_eq!(w.app.delete("/WEB").status, 204);
    assert_eq!(add_status(&mut w, "APP", "On its own again"), 200);
}

#[test]
fn a_new_project_starts_with_the_settings_of_another() {
    let mut w = World::new();
    w.project("WEB");
    assert_eq!(add_status(&mut w, "WEB", "Waiting"), 200);
    let config = w.config("WEB");
    let columns: Vec<Value> = config["statuses"]
        .as_array()
        .unwrap()
        .iter()
        .map(|status| json!({"name": format!("{} lane", status["name"].as_str().unwrap()), "statusIds": [status["id"]]}))
        .collect();
    let body = json!({"action": "setColumns", "columns": columns});
    assert_eq!(change(&mut w, "WEB", body), 200);
    let made = w.send(
        "/",
        json!({"key": "NEW", "name": "New", "kind": "bugs", "like": "WEB"}),
    );
    assert_eq!(made["key"], "NEW");
    for list in ["types", "statuses"] {
        assert_eq!(names(&mut w, "NEW", list), names(&mut w, "WEB", list));
    }
    let columns = w.config("NEW")["columns"].clone();
    let every: Vec<_> = columns
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["statusIds"].as_array().unwrap().len())
        .collect();
    assert_eq!(every, [1, 1, 1, 1, 1]);
}

#[test]
fn a_status_goes_and_its_issues_and_rules_go_to_another() {
    let mut w = World::new();
    w.project("WEB");
    w.project("APP");
    assert_eq!(add_status(&mut w, "WEB", "Waiting"), 200);
    let to = w.named("WEB", "statuses", "Waiting");
    let way = json!({"action": "addTransition", "name": "Wait", "typeId": null, "fromStatusId": null, "toStatusId": to});
    assert_eq!(change(&mut w, "WEB", way), 200);
    assert_eq!(follow(&mut w, "APP", json!("WEB")), 200);
    for key in ["WEB", "APP"] {
        let waiting = w.named(key, "statuses", "Waiting");
        let step = json!({"actions": [{"kind": "move", "argument": waiting.to_string()}]});
        w.send(
            &format!("/{key}/rules"),
            json!({"name": "Wait", "event": "moved", "toStatusId": waiting, "steps": [step]}),
        );
        let issue = w.issue(key, "Boat");
        w.send(
            &format!("/issue/{issue}/move"),
            json!({"statusId": waiting}),
        );
    }
    let (old, done) = (
        w.named("WEB", "statuses", "Waiting"),
        w.named("WEB", "statuses", "Done"),
    );
    let gone = |heir: Value| json!({"action": "deleteStatus", "id": old, "heir": heir});
    assert_eq!(change(&mut w, "WEB", gone(json!(null))), 422);
    assert_eq!(change(&mut w, "WEB", gone(json!(old))), 422);
    assert_eq!(change(&mut w, "WEB", gone(json!(done))), 200);
    for key in ["WEB", "APP"] {
        assert!(!names(&mut w, key, "statuses").contains(&"Waiting".to_owned()));
        let done = w.named(key, "statuses", "Done");
        let detail = w.read(&format!("/{key}/issues/{key}-1"));
        assert_eq!(detail["issue"]["statusId"], done);
        assert_eq!(
            w.found(&format!("project = {key} AND resolution = Done")),
            [format!("{key}-1")]
        );
        let rule = w.read(&format!("/{key}/rules"))[0].clone();
        assert_eq!(rule["toStatusId"], done);
        assert_eq!(rule["steps"][0]["actions"][0]["argument"], done.to_string());
    }
}
