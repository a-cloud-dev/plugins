use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::Desk;

fn shared(desk: &mut Desk) -> (i64, String) {
    let project = desk.project("blank");
    let main = desk.entry(project, "main.tex").to_string();
    desk.typed(
        project,
        "1",
        json!({main.clone(): "The old quay is closed."}),
    );
    desk.put(
        &format!("/projects/{project}/sharing"),
        json!({"id": "user:2", "role": "comment"}),
    );
    (project, main)
}

fn remarks(desk: &mut Desk, project: i64) -> Value {
    desk.props(&format!("/projects/{project}"))["remarks"].clone()
}

#[test]
fn a_comment_stays_at_its_words_and_takes_answers() {
    let mut desk = Desk::start();
    let (project, main) = shared(&mut desk);
    let path = format!("/projects/{project}/remarks");
    let entry: i64 = main.parse().expect("an id");
    desk.ben().post(
        &path,
        json!({"entry": entry, "body": "Which one?", "from": 8, "to": 12, "quote": "quay"}),
    );
    let first = remarks(&mut desk, project)[0]["id"].clone();
    desk.ada()
        .post(&path, json!({"parent": first, "body": "The northern one"}));
    desk.typed(
        project,
        "1",
        json!({main: "Since May the old quay is closed."}),
    );
    let found = remarks(&mut desk, project);
    assert_eq!(
        (&found[0]["from"], &found[0]["to"]),
        (&json!(18), &json!(22))
    );
    assert_eq!(found[1]["parent"], first);
    assert_eq!(found[0]["name"], "Ben Cole");
    desk.put(&format!("{path}/{first}"), json!({"state": "resolved"}));
    assert_eq!(remarks(&mut desk, project)[0]["state"], "resolved");
}

#[test]
fn a_suggestion_is_accepted_by_who_may_edit() {
    let mut desk = Desk::start();
    let (project, main) = shared(&mut desk);
    let path = format!("/projects/{project}/remarks");
    let entry: i64 = main.parse().expect("an id");
    desk.ben().post(
        &path,
        json!({"entry": entry, "put": "new", "from": 4, "to": 7, "quote": "old"}),
    );
    let change = remarks(&mut desk, project)[0].clone();
    assert_eq!(
        (&change["kind"], &change["put"]),
        (&json!("change"), &json!("new"))
    );
    let one = format!("{path}/{}", change["id"]);
    assert_ne!(desk.put(&one, json!({"state": "accepted"})), Answer::Done);
    assert_eq!(
        desk.ada().put(&one, json!({"state": "accepted"})),
        Answer::Done
    );
    assert_eq!(remarks(&mut desk, project), json!([]));
    assert_ne!(
        desk.ada().put(&one, json!({"state": "refused"})),
        Answer::Done
    );
}

#[test]
fn only_its_writer_changes_a_comment() {
    let mut desk = Desk::start();
    let (project, main) = shared(&mut desk);
    let path = format!("/projects/{project}/remarks");
    let entry: i64 = main.parse().expect("an id");
    desk.post(
        &path,
        json!({"entry": entry, "body": "Mine", "from": 0, "to": 3, "quote": "The"}),
    );
    let one = format!("{path}/{}", remarks(&mut desk, project)[0]["id"]);
    assert_ne!(desk.ben().put(&one, json!({"body": "Yours"})), Answer::Done);
    assert_ne!(desk.delete(&one), Answer::Done);
    assert_eq!(
        desk.ada().put(&one, json!({"body": "Still mine"})),
        Answer::Done
    );
    assert_eq!(desk.delete(&one), Answer::Done);
}

#[test]
fn a_saved_room_closes_what_it_carries() {
    let mut desk = Desk::start();
    let (project, main) = shared(&mut desk);
    let path = format!("/projects/{project}/remarks");
    let entry: i64 = main.parse().expect("an id");
    let suggest = json!({"entry": entry, "put": "new", "from": 4, "to": 7, "quote": "old"});
    desk.ben().post(&path, suggest);
    let id = remarks(&mut desk, project)[0]["id"].to_string();
    let files = json!({main: "The new quay is closed."});
    desk.ada()
        .decided(project, files.clone(), json!({id.clone(): true}));
    assert_eq!(remarks(&mut desk, project), json!([]));
    desk.decided(project, files, json!({id.clone(): false}));
    assert_eq!(remarks(&mut desk, project)[0]["state"], "open");
    let one = format!("{path}/{id}");
    assert_eq!(desk.put(&one, json!({"state": "refused"})), Answer::Done);
    assert_eq!(desk.put(&one, json!({"state": "open"})), Answer::Done);
    assert_eq!(remarks(&mut desk, project)[0]["state"], "open");
}

#[test]
fn an_open_suggestion_is_rewritten_by_its_author_only() {
    let mut desk = Desk::start();
    let (project, main) = shared(&mut desk);
    let path = format!("/projects/{project}/remarks");
    let entry: i64 = main.parse().expect("an id");
    desk.ben().post(
        &path,
        json!({"entry": entry, "put": "new", "from": 4, "to": 7, "quote": "old"}),
    );
    let one = format!("{path}/{}", remarks(&mut desk, project)[0]["id"]);
    let more = json!({"put": "new quay", "from": 4, "to": 12, "quote": "old quay"});
    assert_ne!(desk.ada().put(&one, more.clone()), Answer::Done);
    assert_eq!(desk.ben().put(&one, more.clone()), Answer::Done);
    let kept = remarks(&mut desk, project)[0].clone();
    assert_eq!(
        (&kept["put"], &kept["quote"], &kept["to"]),
        (&json!("new quay"), &json!("old quay"), &json!(12))
    );
    desk.ada().put(&one, json!({"state": "refused"}));
    assert_ne!(desk.ben().put(&one, more), Answer::Done);
}

#[test]
fn a_suggestion_fits_into_one_sending_of_the_room() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let entry = desk.entry(project, "main.tex");
    let path = format!("/projects/{project}/remarks");
    let of = |put: String| json!({"entry": entry, "put": put, "from": 4, "to": 7, "quote": "old"});
    let fits = desk.post(&path, of("x".repeat(40_000)));
    assert!(!matches!(fits, Answer::Invalid(_)), "{fits:?}");
    for long in ["x".repeat(46_000), "\\".repeat(23_000), "\n".repeat(16_000)] {
        let refused = desk.post(&path, of(long));
        assert!(matches!(refused, Answer::Invalid(_)), "{refused:?}");
    }
}
