#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use acloud::serde_json::{Value, json};
use common::*;

const OWNER: (&str, &str) = ("1", "File Owner");
use projects::exports::api;

#[test]
fn links_show_only_issues_the_reader_may_see() {
    let mut w = World::new();
    w.project("ONE");
    w.project("TWO");
    let one = w.issue("ONE", "here");
    w.issue("TWO", "there");
    let detail = w.send(
        &format!("/issue/{one}/links"),
        json!({"issue": "TWO-1", "kind": "relates"}),
    );
    assert_eq!(detail["links"].as_array().unwrap().len(), 1);
    w.member("ONE", BEN, "viewer");
    w.act(BEN);
    assert_eq!(w.read(&format!("/issue/{one}"))["links"], json!([]));
}

#[test]
fn attachments_resolve_for_each_reader_and_watching_is_personal() {
    let mut w = World::new();
    w.project("ATT");
    w.member("ATT", BEN, "viewer");
    let id = w.issue("ATT", "with file");
    w.app.stand_ins().add_person(OWNER.0, OWNER.1);
    w.member("ATT", OWNER, "member");
    let file = w.app.stand_ins().add_file(None, "plan.txt", b"generated");
    w.act(OWNER);
    let detail = w.send(&format!("/issue/{id}/attachments"), json!({"fileId": file}));
    w.act(ANNA);
    assert_eq!(detail["attachments"][0]["name"], "plan.txt");
    let attachment = detail["attachments"][0]["id"].as_i64().unwrap();
    let missing = w.app.post(
        &format!("/issue/{id}/attachments"),
        &json!({"fileId": "file-999"}),
    );
    assert!(missing.status >= 400);
    w.act(BEN);
    assert_eq!(
        w.app.delete(&format!("/attachment/{attachment}")).status,
        403
    );
    w.put(&format!("/issue/{id}/watch"), json!({"watching": true}));
    w.act(ANNA);
    let response = w.app.delete(&format!("/attachment/{attachment}"));
    w.ok(response);
}

#[test]
fn a_mention_notifies_the_person_who_may_see_the_project() {
    let mut w = World::new();
    w.project("MEN");
    w.member("MEN", BEN, "member");
    let id = w.issue("MEN", "talk");
    let before = w.app.stand_ins().notifications.len();
    w.send(
        &format!("/issue/{id}/comments"),
        json!({"body": doc("please look @Ben and @Mia")}),
    );
    let held = w.app.stand_ins();
    let told: Vec<&String> = held.notifications[before..]
        .iter()
        .flat_map(|(to, _)| to)
        .collect();
    assert!(told.iter().any(|to| *to == "ben"), "{told:?}");
    assert!(told.iter().all(|to| *to != "mia"), "{told:?}");
}

#[test]
fn other_plugins_read_only_what_the_user_may_see() {
    let mut w = World::new();
    w.project("API");
    w.issue("API", "visible to members");
    let keys = vec!["API-1".to_owned(), "API-9".to_owned()];
    let mine = w.app.run(|| api::get_many(keys.clone())).unwrap();
    assert_eq!(mine.len(), 1);
    assert_eq!(mine[0].status, "To Do");
    assert_eq!(mine[0].href, "/API/issues/API-1");
    let made = w
        .app
        .run(|| {
            api::create(api::NewIssue {
                project_key: "API".to_owned(),
                title: "from a mail".to_owned(),
                text: Some("line one\n\nline two".to_owned()),
                file: None,
            })
        })
        .unwrap();
    assert_eq!(made.key, "API-2");
    let found = w
        .app
        .run(|| api::search("mail".to_owned(), None, 10))
        .unwrap();
    assert_eq!(found.items.len(), 1);
    w.act(BEN);
    assert!(w.app.run(|| api::get_many(keys)).unwrap().is_empty());
    assert!(
        w.app
            .run(|| api::search("mail".to_owned(), None, 10))
            .unwrap()
            .items
            .is_empty()
    );
    let refused = w.app.run(|| {
        api::create(api::NewIssue {
            project_key: "API".to_owned(),
            title: "intruder".to_owned(),
            text: None,
            file: None,
        })
    });
    assert!(refused.is_err());
}

#[test]
fn the_home_page_lists_issues_assigned_to_the_user_and_due() {
    let mut w = World::new();
    w.project("HOME");
    let id = w.issue("HOME", "due soon");
    let response = w.app.patch(
        &format!("/issue/{id}"),
        &json!({"assigneeId": "anna", "dueDate": "2027-01-15"}),
    );
    w.ok(response);
    let home: Value = w.read("/");
    assert_eq!(keys(&home["assigned"]), ["HOME-1"]);
    let start = acloud::Timestamp::from_unix_seconds(1_798_000_000);
    let end = acloud::Timestamp::from_unix_seconds(1_801_000_000);
    let agenda = w.app.agenda(start, end).unwrap();
    assert_eq!(agenda.len(), 1);
    assert_eq!(agenda[0].path, "/HOME/issues/HOME-1");
}
