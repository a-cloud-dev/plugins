use crate::common::*;
use acloud::serde_json::{Value, json};

#[test]
fn people_outside_a_project_cannot_see_it_or_its_keys() {
    let mut w = World::new();
    let web = w.project("WEB");
    let secret = w.issue("WEB", "secret plan");
    w.act(BEN);
    for address in [
        format!("/issue/{secret}"),
        format!("/{web}"),
        "/WEB".to_owned(),
        "/WEB/issues/WEB-1".to_owned(),
        "/WEB/board".to_owned(),
        "/WEB/reports".to_owned(),
        "/WEB/backlog".to_owned(),
        "/WEB/roadmap".to_owned(),
        "/WEB/releases".to_owned(),
        "/WEB/config".to_owned(),
    ] {
        assert_eq!(w.get(&address).status, 404, "{address}");
    }
    assert_eq!(w.read("/directory"), json!([]));
    assert_eq!(w.read("/quick?q=secret"), json!([]));
    assert_eq!(w.read("/quick?q=WEB-1"), json!([]));
    let page = w.read("/search?q=text%20~%20secret");
    assert_eq!(
        (page["total"].clone(), page["issues"].clone()),
        (json!(0), json!([]))
    );
    w.project("BEN");
    let mine = w.issue("BEN", "mine");
    let link = w.app.post(
        &format!("/issue/{mine}/links"),
        &json!({"issue": "WEB-1", "kind": "relates"}),
    );
    assert_eq!(link.status, 422);
    w.act(ANNA);
    let other = w.app.post(
        &format!("/issue/{secret}/links"),
        &json!({"issue": "BEN-1", "kind": "relates"}),
    );
    assert!(other.status >= 400);
}

#[test]
fn viewers_cannot_edit_and_strangers_never_learn_that_a_project_exists() {
    let mut w = World::new();
    w.project("SEC");
    let id = w.issue("SEC", "Rotate the keys");
    w.member("SEC", BEN, "viewer");
    let task = w.named("SEC", "types", "Task");
    w.act(BEN);
    assert_eq!(w.get("/SEC/board").status, 200);
    let patch = w
        .app
        .patch(&format!("/issue/{id}"), &json!({"summary": "Hacked"}));
    assert_eq!(patch.status, 403);
    let create = w
        .app
        .post("/SEC/issues", &json!({"typeId": task, "summary": "Nope"}));
    assert_eq!(create.status, 403);
    let comment = w.app.post(
        &format!("/issue/{id}/comments"),
        &json!({"body": doc("hi")}),
    );
    assert_eq!(comment.status, 403);
    w.act(MIA);
    assert_eq!(w.get("/SEC/board").status, 404);
    assert_eq!(w.get("/SEC/issues/SEC-1").status, 404);
    assert_eq!(w.read("/quick?q=keys"), json!([]));
    let patch = w
        .app
        .patch(&format!("/issue/{id}"), &json!({"summary": "Hacked"}));
    assert_eq!(patch.status, 404);
}

#[test]
fn roles_decide_who_may_edit_and_groups_grant_access() {
    let mut w = World::new();
    w.project("WEB");
    let one = w.issue("WEB", "one");
    w.app
        .stand_ins()
        .add_group("builders", "builders", &["mia"]);
    w.member("WEB", BEN, "viewer");
    w.act(MIA);
    assert_eq!(w.get(&format!("/issue/{one}")).status, 404);
    w.act(ANNA);
    w.put(
        "/WEB/members",
        json!({"groupId": "builders", "role": "member"}),
    );
    w.act(MIA);
    let patch = w
        .app
        .patch(&format!("/issue/{one}"), &json!({"summary": "changed"}));
    assert_eq!(patch.status, 200);
    let promote = w
        .app
        .put("/WEB/members", &json!({"userId": "ben", "role": "admin"}));
    assert_eq!(promote.status, 403);
    w.act(ANNA);
    let members = w.read("/WEB/members");
    let admin = members
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["userId"] == "anna")
        .unwrap()["id"]
        .as_i64()
        .unwrap();
    assert_eq!(w.app.delete(&format!("/WEB/members/{admin}")).status, 422);
}

#[test]
fn a_whole_group_joins_a_project_and_its_members_gain_access() {
    let mut w = World::new();
    w.app
        .stand_ins()
        .add_group("builders", "builders", &["mia"]);
    w.project("TEAM");
    w.issue("TEAM", "Pour the foundation");
    w.act(MIA);
    assert_eq!(w.get("/TEAM/board").status, 404);
    w.act(ANNA);
    let found = w.read("/TEAM/candidates?q=build");
    assert_eq!(found["groups"][0]["name"], "builders");
    w.put(
        "/TEAM/members",
        json!({"groupId": "builders", "role": "member"}),
    );
    w.act(MIA);
    assert_eq!(w.get("/TEAM/board").status, 200);
    assert_eq!(w.get("/TEAM/candidates?q=build").status, 403);
    w.act(ANNA);
    assert_eq!(w.read("/TEAM/candidates?q=build")["groups"], json!([]));
}

#[test]
fn a_removed_member_loses_access_at_once_also_as_creator() {
    let mut w = World::new();
    w.project("REV");
    let id = w.issue("REV", "Kept");
    w.member("REV", BEN, "admin");
    w.act(BEN);
    let members = w.read("/REV/members");
    let creator = members
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["userId"] == "anna")
        .unwrap()["id"]
        .as_i64()
        .unwrap();
    let response = w.app.delete(&format!("/REV/members/{creator}"));
    w.ok(response);
    w.act(ANNA);
    assert_eq!(w.get("/REV/board").status, 404);
    assert_eq!(w.get(&format!("/issue/{id}")).status, 404);
    assert_eq!(w.found("project = REV"), Vec::<String>::new());
    assert_eq!(w.read("/directory"), json!([]));
}

#[test]
fn someone_without_membership_gets_not_found_even_on_changes() {
    let mut w = World::new();
    w.project("ADM");
    let id = w.issue("ADM", "private");
    w.act(("root", "Site administrator"));
    assert_eq!(w.get("/ADM/settings-or-anything").status, 404);
    assert_eq!(w.get("/ADM").status, 404);
    assert_eq!(w.app.delete("/ADM").status, 404);
    assert_eq!(w.app.delete(&format!("/issue/{id}")).status, 404);
    let response: Value = w.read("/");
    assert_eq!(response["projects"], json!([]));
}

#[test]
fn a_saved_filter_is_renamed_shared_and_unshared_only_by_its_owner() {
    let mut w = World::new();
    let made = w.send(
        "/filters",
        json!({"name": "Mine", "query": "priority = High"}),
    );
    let id = made["id"].as_i64().unwrap();
    w.put(
        &format!("/filters/{id}"),
        json!({"name": "Urgent", "query": "priority = High"}),
    );
    w.act(BEN);
    assert_eq!(w.read("/filters"), json!([]));
    let stolen = w.app.put(
        &format!("/filters/{id}"),
        &json!({"name": "Stolen", "query": "priority = High"}),
    );
    assert_eq!(stolen.status, 404);
    let share = w
        .app
        .post(&format!("/filters/{id}/shares"), &json!({"userId": "ben"}));
    assert_eq!(share.status, 404);
    assert_eq!(w.app.delete(&format!("/filters/{id}")).status, 404);
    w.act(ANNA);
    let shared = w.send(&format!("/filters/{id}/shares"), json!({"userId": "ben"}));
    let share = shared[0]["id"].as_i64().unwrap();
    w.act(BEN);
    let seen = w.read("/filters");
    assert_eq!(seen[0]["name"], "Urgent");
    assert_eq!(seen[0]["mine"], false);
    assert_eq!(seen[0]["ownerName"], "Anna");
    w.act(ANNA);
    let response = w.app.delete(&format!("/filters/{id}/shares/{share}"));
    w.ok(response);
    w.act(BEN);
    assert_eq!(w.read("/filters"), json!([]));
}

#[test]
fn a_member_who_is_no_administrator_finds_the_people_who_work_here() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", BEN, "member");
    w.member("WEB", MIA, "member");
    let id = w.issue("WEB", "Paint the gate");
    w.app
        .patch(&format!("/issue/{id}"), &json!({"assigneeId": MIA.0}));
    w.act(BEN);
    let found = w.read("/WEB/people");
    let ids: Vec<&str> = found
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|person| person["id"].as_str())
        .collect();
    assert!(ids.contains(&"mia") && ids.contains(&"anna"), "{ids:?}");
}

#[test]
fn members_of_a_group_can_be_chosen_before_they_have_an_issue() {
    let mut w = World::new();
    for at in 0..60 {
        let id = format!("crew{at}");
        w.app.stand_ins().add_person(&id, &format!("Crew {at:02}"));
    }
    w.app.stand_ins().add_person("zoe", "Zoe");
    w.app
        .stand_ins()
        .add_group("builders", "Builders", &["zoe", "mia"]);
    w.project("WEB");
    w.member("WEB", BEN, "viewer");
    w.put(
        "/WEB/members",
        json!({"groupId": "builders", "role": "member"}),
    );
    let names = |found: Value| -> Vec<String> {
        let all = found.as_array().unwrap().iter();
        all.map(|one| one["name"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(
        names(w.read("/WEB/people?q=")),
        ["Anna", "Ben", "Mia", "Zoe"]
    );
    w.act(BEN);
    assert_eq!(names(w.read("/WEB/people?q=zo")), ["Zoe"]);
    assert!(names(w.read("/WEB/people?q=Crew")).is_empty());
    w.act(ANNA);
    let id = w.issue("WEB", "Paint the gate");
    let given = w
        .app
        .patch(&format!("/issue/{id}"), &json!({"assigneeId": "zoe"}));
    w.ok(given);
}

#[test]
fn the_backlog_lists_work_but_not_its_subtasks() {
    let mut w = World::new();
    w.project("WEB");
    let parent = w.issue("WEB", "Paint the gate");
    let subtask = w.named("WEB", "types", "Subtask");
    let made = w.send(
        "/WEB/issues",
        json!({"typeId": subtask, "summary": "Buy paint", "parentId": parent}),
    );
    assert_eq!(made["key"], "WEB-2");
    let listed = w.read("/WEB/backlog");
    let issues = listed["issues"].as_array().unwrap();
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0]["id"], json!(parent));
}

#[test]
fn a_new_member_can_be_chosen_by_members_even_in_a_large_organisation() {
    let mut w = World::new();
    for at in 0..60 {
        w.app
            .stand_ins()
            .add_person(&format!("crew{at}"), &format!("Crew {at:02}"));
    }
    let late = ("zoe", "Zoe");
    w.app.stand_ins().add_person(late.0, late.1);
    w.project("WEB");
    w.member("WEB", BEN, "member");
    w.member("WEB", late, "member");
    w.act(BEN);
    let found = w.read("/WEB/people?q=");
    assert!(!found.as_array().unwrap().is_empty());
    let page = w
        .app
        .visit(acloud::http::Method::Get, "/WEB/backlog", &json!({}));
    let acloud::pages::Answer::Page(screen) = page else {
        panic!("a page");
    };
    assert!(screen.props.contains(r#""name":"Zoe""#));
}

#[test]
fn people_are_looked_up_with_long_words_of_any_script() {
    let mut w = World::new();
    w.project("TEAM");
    let long = "%F0%9F%9B%B6".repeat(50);
    let found = w.read(&format!("/TEAM/candidates?q={long}"));
    assert_eq!(found["people"], json!([]));
    let name = "ж".repeat(90);
    let answer = w
        .app
        .get(&format!("/issues?q=assignee%20%3D%20%22{name}%22"));
    assert!(answer.status < 500, "{}", answer.status);
}
