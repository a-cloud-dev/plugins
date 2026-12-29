use acloud::db::statement;
use acloud::serde_json::json;

use crate::kit::Desk;

fn time_passes(desk: &mut Desk, project: i64) {
    let work = || {
        statement("UPDATE project SET changed_at = changed_at - interval '1 hour' WHERE id = $1")
            .bind(project)
            .execute()?;
        statement("UPDATE version SET made_at = made_at - interval '1 hour' WHERE project = $1")
            .bind(project)
            .execute()
    };
    desk.app.run(work).expect("time passes");
}

#[test]
fn a_pause_makes_a_version_that_says_who_wrote() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let main = desk.entry(project, "main.tex").to_string();
    let path = format!("/projects/{project}");
    desk.typed(project, "1", json!({main.clone(): "First"}));
    desk.typed(project, "1", json!({main.clone(): "First and more"}));
    assert_eq!(
        desk.data(&format!("{path}/versions"))["versions"]
            .as_array()
            .map(Vec::len),
        Some(1)
    );
    time_passes(&mut desk, project);
    desk.typed(project, "1", json!({main: "Second"}));
    let past = desk.data(&format!("{path}/versions"));
    assert_eq!(past["versions"].as_array().map(Vec::len), Some(2));
    assert_eq!(past["versions"][0]["people"], json!(["Ada Berg"]));
    let id = past["versions"][0]["id"].clone();
    assert_eq!(
        desk.data(&format!("{path}/versions/{id}/text?path=main.tex")),
        "First and more"
    );
}

#[test]
fn one_file_or_everything_comes_back() {
    let mut desk = Desk::start();
    let project = desk.project("article");
    let path = format!("/projects/{project}");
    let main = desk.entry(project, "main.tex");
    desk.post(
        &format!("{path}/versions"),
        json!({"label": "Before the holidays"}),
    );
    let past = desk.data(&format!("{path}/versions"));
    let version = past["versions"][0]["id"].clone();
    assert_eq!(past["versions"][0]["label"], "Before the holidays");
    let before = desk.state(project)["files"][main.to_string()].clone();

    desk.typed(project, "1", json!({main.to_string(): "Spoiled"}));
    let sources = desk.entry(project, "sources.bib");
    desk.delete(&format!("{path}/entries/{sources}"));
    desk.post(
        &format!("{path}/restore"),
        json!({"version": version, "path": "sources.bib"}),
    );
    assert_eq!(desk.paths(project), ["main.tex", "sources.bib"]);
    assert_eq!(desk.state(project)["files"][main.to_string()], "Spoiled");

    desk.post(&format!("{path}/entries"), json!({"path": "later.tex"}));
    desk.post(&format!("{path}/restore"), json!({"version": version}));
    assert_eq!(desk.paths(project), ["main.tex", "sources.bib"]);
    let main = desk.entry(project, "main.tex");
    assert_eq!(desk.state(project)["files"][main.to_string()], before);
}

#[test]
fn a_version_tells_which_files_changed() {
    let mut desk = Desk::start();
    let project = desk.project("article");
    let path = format!("/projects/{project}");
    let main = desk.entry(project, "main.tex");
    desk.post(&format!("{path}/versions"), json!({"label": "One"}));
    let one = desk.data(&format!("{path}/versions"))["versions"][0]["id"].clone();
    desk.typed(project, "1", json!({main.to_string(): "Second"}));
    let sources = desk.entry(project, "sources.bib");
    desk.delete(&format!("{path}/entries/{sources}"));
    desk.post(&format!("{path}/entries"), json!({"path": "notes.tex"}));

    let since = desk.data(&format!("{path}/versions/{one}/changes"));
    let expected = json!([
        {"path": "main.tex", "kind": "text", "what": "changed"},
        {"path": "notes.tex", "kind": "text", "what": "added"},
        {"path": "sources.bib", "kind": "text", "what": "removed"},
    ]);
    assert_eq!(since["changes"], expected);

    desk.post(&format!("{path}/versions"), json!({"label": "Two"}));
    let past = desk.data(&format!("{path}/versions"))["versions"].clone();
    let two = past[0]["id"].clone();
    let inside = desk.data(&format!("{path}/versions/{two}/changes?own=true"));
    assert_eq!(inside["before"], past[1]["id"]);
    assert_eq!(
        inside["changes"],
        json!([
            {"path": "notes.tex", "kind": "text", "what": "added"},
            {"path": "sources.bib", "kind": "text", "what": "removed"},
        ])
    );
    let first = desk.data(&format!("{path}/versions/{one}/changes?own=true"));
    assert_eq!(first["before"], json!(null));
}

#[test]
fn words_that_came_too_late_become_a_version_of_their_own() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let main = desk.entry(project, "main.tex").to_string();
    let path = format!("/projects/{project}");
    desk.typed(project, "1", json!({main.clone(): "First"}));
    desk.post(&format!("{path}/versions"), json!({"label": "Good"}));
    let good = desk.data(&format!("{path}/versions"))["versions"][0]["id"].clone();
    desk.typed(project, "1", json!({main: "Second"}));
    desk.post(&format!("{path}/restore"), json!({"version": good}));

    let left = format!("{path}/late");
    desk.post(&left, json!({"path": "main.tex", "text": "Second"}));
    let count = |desk: &mut Desk| {
        let past = desk.data(&format!("{path}/versions"));
        past["versions"].as_array().map_or(0, Vec::len)
    };
    let before = count(&mut desk);
    let late = json!({"path": "main.tex", "text": "Second and ", "more": true});
    desk.post(&left, late);
    let made = desk.data(&format!("{path}/versions"))["versions"][0].clone();
    let rest = json!({"path": "main.tex", "text": "late", "after": made["id"]});
    desk.post(&left, rest);
    assert_eq!(count(&mut desk), before + 1);
    assert_eq!(made["reason"], "left");
    let id = &made["id"];
    assert_eq!(
        desk.data(&format!("{path}/versions/{id}/text?path=main.tex")),
        "Second and late"
    );
    assert_eq!(
        desk.state(project)["files"][desk.entry(project, "main.tex").to_string()],
        "First"
    );
}

#[test]
fn a_version_names_who_wrote_not_who_stored() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let main = desk.entry(project, "main.tex").to_string();
    let path = format!("/projects/{project}");
    let state = |words: &str, writers| json!({"files": {main.clone(): words}, "writers": writers});
    desk.stored(project, "1", state("Ben was here", json!({"2": 1_000_000})));
    desk.post(&format!("{path}/versions"), json!({"label": "First"}));
    let past = desk.data(&format!("{path}/versions"));
    assert_eq!(past["versions"][0]["people"], json!(["Ben Cole"]));
}
