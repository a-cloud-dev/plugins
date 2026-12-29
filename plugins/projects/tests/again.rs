use acloud::serde_json::{Value, json};

use crate::common::jira::{Row, export, row, with, written};
use crate::common::*;

fn preview(w: &mut World, file: &str) -> Value {
    w.send("/PIER/import/columns", json!({"csv": file}))
}

fn brought(w: &mut World, file: &str) -> Value {
    w.send("/PIER/import", json!({"csv": file, "statuses": true}))
}

fn world() -> World {
    let mut w = World::new();
    w.project("PIER");
    w.member("PIER", BEN, "member");
    w
}

#[test]
fn the_same_file_brings_nothing_a_second_time_and_only_what_is_new_a_third() {
    let mut w = world();
    let first = brought(&mut w, &export());
    assert_eq!((&first["created"], &first["known"]), (&json!(3), &json!(0)));
    let ahead = preview(&mut w, &export());
    assert_eq!((&ahead["known"], &ahead["notes"]), (&json!(3), &json!([])));
    let again = brought(&mut w, &export());
    assert_eq!((&again["created"], &again["known"]), (&json!(0), &json!(3)));
    assert_eq!(w.found("project = PIER").len(), 3);
    let shown = w.read("/PIER/issues/PIER-2");
    assert_eq!(shown["links"].as_array().unwrap().len(), 1);

    let more = with(row(9, "Task", "Added later"), &[("Parent", "PIER-1")]);
    let line = written(&[more]);
    let grown = format!("{}{}\n", export(), line.lines().nth(1).unwrap());
    let third = brought(&mut w, &grown);
    assert_eq!((&third["created"], &third["known"]), (&json!(1), &json!(3)));
    assert_eq!(w.found("parent = PIER-1 AND key = PIER-9").len(), 1);
    let next = w.issue("PIER", "Next");
    assert_eq!(w.read(&format!("/issue/{next}"))["issue"]["key"], "PIER-10");
}

#[test]
fn issues_with_new_numbers_are_known_by_their_old_key() {
    let mut w = world();
    w.issue("PIER", "Here before");
    let first = brought(&mut w, &export());
    assert_eq!(first["created"], 3, "{first}");
    let again = brought(&mut w, &export());
    assert_eq!((&again["created"], &again["known"]), (&json!(0), &json!(3)));
    assert_eq!(w.found("project = PIER").len(), 4);
}

#[test]
fn an_issue_a_person_may_not_see_is_not_told_as_known() {
    let mut w = world();
    let level = json!({"action": "setSecurity", "level": {"name": "Board", "people": ["anna"]}});
    w.send("/PIER/config", level);
    let level = w.named("PIER", "security", "Board");
    let file = written(&[with(row(1, "Task", "Secret"), &[("Reporter", "Zoe")])]);
    brought(&mut w, &file);
    let id = w.read("/PIER/issues/PIER-1")["issue"]["id"].clone();
    let address = format!("/issue/{id}");
    let answer = w.app.patch(&address, &json!({"securityId": level}));
    w.ok(answer);
    assert_eq!(preview(&mut w, &file)["known"], 1);
    w.act(BEN);
    assert_eq!(preview(&mut w, &file)["known"], 0);
}

#[test]
fn a_row_that_stands_twice_counts_once_and_the_numbers_stay() {
    let mut w = world();
    let twice = [
        row(4, "Task", "Rope"),
        row(5, "Task", "Buoy"),
        row(4, "Task", "Rope"),
        row(6, "Task", ""),
    ];
    let file = written(&twice);
    let ahead = preview(&mut w, &file);
    assert_eq!(ahead["notes"], json!([]), "{ahead}");
    let told = |found: &Value| -> Vec<(u64, String)> {
        let failed = found["failed"].as_array().unwrap().iter();
        failed
            .map(|one| {
                let message = one["message"].as_str().unwrap().to_owned();
                (one["row"].as_u64().unwrap(), message)
            })
            .collect()
    };
    let expected = vec![
        (
            4,
            "PIER-4 stands in the file twice, the first row counts.".to_owned(),
        ),
        (5, "The title is missing.".to_owned()),
    ];
    assert_eq!(told(&ahead), expected);
    let done = brought(&mut w, &file);
    assert_eq!(told(&done), expected);
    assert_eq!(
        w.found("project = PIER ORDER BY key ASC"),
        ["PIER-4", "PIER-5"]
    );
}

#[test]
fn a_very_long_title_is_cut_and_stands_whole_in_the_description() {
    let mut w = world();
    let long = format!("{}end", "Größe ".repeat(60));
    let done = brought(&mut w, &written(&[row(1, "Task", &long)]));
    assert_eq!(done["created"], 1, "{done}");
    let note = done["notes"][0]["message"].as_str().unwrap();
    assert!(note.contains("longer than 255"), "{done}");
    let shown = w.read("/PIER/issues/PIER-1");
    let title = shown["issue"]["summary"].as_str().unwrap();
    assert!(title.chars().count() <= 255 && title.ends_with('…'));
    assert_eq!(
        shown["description"]["content"][0]["content"][0]["text"],
        long
    );
}

#[test]
fn unknown_statuses_go_where_they_are_sent() {
    let mut w = world();
    let waiting = |key| with(row(key, "Task", "Wait"), &[("Status", "Waiting for wind")]);
    let rows: [Row; 2] = [waiting(1), with(waiting(2), &[("Status", "Parked")])];
    let file = written(&rows);
    let todo = w.named("PIER", "statuses", "To Do");
    let progress = w.named("PIER", "statuses", "In Progress");
    let ahead = preview(&mut w, &file);
    let asked =
        json!([{"name": "Waiting for wind", "status": todo}, {"name": "Parked", "status": todo}]);
    assert_eq!(ahead["statuses"], asked);
    let stages = json!([{"name": "Waiting for wind", "status": progress}]);
    let body = json!({"csv": file, "statuses": true, "stages": stages});
    let done = w.send("/PIER/import", body);
    assert_eq!(done["notes"], json!([]), "{done}");
    assert_eq!(w.found("status = \"In Progress\""), ["PIER-1"]);
    assert_eq!(w.found("status = Parked"), ["PIER-2"]);
    let wrong = json!({"csv": file, "stages": [{"name": "Parked", "status": 999_999}]});
    assert_eq!(w.app.post("/PIER/import", &wrong).status, 422);
}
