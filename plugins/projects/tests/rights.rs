#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use acloud::serde_json::{Value, json};
use common::{ANNA, BEN, MIA, World, doc};

fn rights(comment: i32, others: i32) -> Value {
    json!({"rights": {"comment": comment, "sprints": others, "archive": others, "remove": others}})
}

#[test]
fn a_project_says_which_role_may_do_what() {
    let mut w = World::new();
    w.project("RGT");
    w.member("RGT", BEN, "member");
    w.member("RGT", MIA, "viewer");
    let (one, two) = (w.issue("RGT", "One"), w.issue("RGT", "Two"));
    let sprint = w.send("/RGT/sprints", json!({}))["id"].as_i64().unwrap();
    w.send(&format!("/issue/{two}/move"), json!({"sprintId": sprint}));
    let comment = json!({"body": doc("Seen from the pier")});
    let start = json!({"startsAt": 1_800_000_000, "endsAt": 1_801_209_600});
    let said = format!("/issue/{one}/comments");
    let begun = format!("/sprint/{sprint}/start");
    let archived = json!({"archived": true});

    w.act(MIA);
    assert_eq!(w.app.post(&said, &comment).status, 403);
    w.act(BEN);
    assert_eq!(w.app.post(&begun, &start).status, 403);
    assert_eq!(w.app.delete(&format!("/issue/{one}")).status, 403);
    assert_eq!(w.app.patch(&format!("/issue/{one}"), &archived).status, 403);
    assert_eq!(w.app.put("/RGT", &rights(1, 2)).status, 403);

    w.act(ANNA);
    assert_eq!(w.app.put("/RGT", &rights(2, 1)).status, 422);
    let changed = w.app.put("/RGT", &rights(1, 2));
    w.ok(changed);

    w.act(MIA);
    w.send(&said, comment.clone());
    let foreign = json!({"body": doc("Hidden"), "audience": 2});
    assert_eq!(w.app.post(&said, &foreign).status, 422);
    assert_eq!(w.app.post(&begun, &start).status, 403);
    assert_eq!(w.app.delete(&format!("/issue/{one}")).status, 403);
    w.act(BEN);
    w.send(&begun, start);
    let archive = w.app.patch(&format!("/issue/{two}"), &archived);
    w.ok(archive);
    assert_eq!(w.app.delete(&format!("/issue/{one}")).status, 204);
    w.act(("zoe", "Zoe"));
    assert_eq!(
        w.app
            .post(&format!("/issue/{two}/comments"), &comment)
            .status,
        404
    );
}
