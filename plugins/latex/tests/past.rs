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
