use acloud::db::statement;
use acloud::pages::Answer;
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
        desk.whole(&format!(
            "{path}/versions/{id}/text?path=main.tex&part={{part}}"
        )),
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
        desk.whole(&format!(
            "{path}/versions/{id}/text?path=main.tex&part={{part}}"
        )),
        "Second and late"
    );
    assert_eq!(
        desk.state(project)["files"][desk.entry(project, "main.tex").to_string()],
        "First"
    );
}

#[test]
fn a_version_names_who_says_so_of_themselves_and_nobody_else() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    desk.shared(project, "2", "edit");
    let main = desk.entry(project, "main.tex").to_string();
    let path = format!("/projects/{project}");
    let label = |desk: &mut Desk, words: &str| {
        desk.post(&format!("{path}/versions"), json!({"label": words}));
        desk.data(&format!("{path}/versions"))["versions"][0]["people"].clone()
    };
    label(&mut desk, "Begun");
    let state = json!({"files": {main: "Ben was here"}, "writers": {"3": 1_000_000}});
    desk.ben().stored(project, "2", state);
    desk.ada()
        .post(&format!("{path}/save"), json!({"wrote": false}));
    assert_eq!(label(&mut desk, "First"), json!(["Ben Cole"]));
}

#[test]
fn comments_of_a_deleted_file_come_back_with_it() {
    let mut desk = Desk::start();
    let project = desk.project("article");
    let path = format!("/projects/{project}");
    let sources = desk.entry(project, "sources.bib");
    let remark = json!({"entry": sources, "body": "Which year?", "from": 2, "to": 6, "quote": "x"});
    desk.post(&format!("{path}/remarks"), remark);
    desk.delete(&format!("{path}/entries/{sources}"));
    assert_eq!(desk.props(&path)["remarks"], json!([]));
    let past = desk.data(&format!("{path}/versions"));
    let version = past["versions"][0]["id"].clone();
    let input = json!({"version": version, "path": "sources.bib"});
    assert_eq!(desk.post(&format!("{path}/restore"), input), Answer::Done);
    let back = desk.props(&path)["remarks"][0].clone();
    assert_eq!(back["body"], "Which year?");
    assert_eq!(back["entry"], desk.entry(project, "sources.bib"));
    assert_eq!((&back["from"], &back["to"]), (&json!(2), &json!(6)));
}

#[test]
fn old_versions_get_fewer_and_named_ones_stay() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let main = desk.entry(project, "main.tex").to_string();
    let path = format!("/projects/{project}");
    for at in 0..6 {
        desk.typed(project, "1", json!({main.clone(): format!("Text {at}")}));
        let label = if at == 1 { "Named" } else { "" };
        desk.post(&format!("{path}/versions"), json!({"label": label}));
    }
    let work = || {
        statement(
            "UPDATE version SET made_at = date_trunc('day', now()) - interval '3 days'
             + number * interval '1 minute'",
        )
        .execute()
    };
    desk.app.run(work).expect("time passes");
    desk.app
        .run(|| latex::tidying::thin(project.into()))
        .expect("it is tidied");
    let past = desk.data(&format!("{path}/versions"))["versions"].clone();
    let kept: Vec<_> = past
        .as_array()
        .expect("versions")
        .iter()
        .map(|one| (one["label"].clone(), one["reason"].clone()))
        .collect();
    assert_eq!(
        kept,
        [
            (json!(""), json!("")),
            (json!("Named"), json!("")),
            (json!(""), json!("start"))
        ]
    );
    assert_eq!(desk.count("SELECT count(*) FROM content"), 3);
    let last = &past[0]["id"];
    let text = desk.whole(&format!(
        "{path}/versions/{last}/text?path=main.tex&part={{part}}"
    ));
    assert_eq!(text, "Text 5");
}

#[test]
fn what_was_kept_before_a_deletion_stays_when_versions_get_fewer() {
    let mut desk = Desk::start();
    let project = desk.project("article");
    let path = format!("/projects/{project}");
    let main = desk.entry(project, "main.tex").to_string();
    let sources = desk.entry(project, "sources.bib");
    let words = json!({main.clone(): "Same", sources.to_string(): "Last words"});
    desk.typed(project, "1", words);
    desk.post(&format!("{path}/versions"), json!({"label": ""}));
    desk.delete(&format!("{path}/entries/{sources}"));
    let before = desk.data(&format!("{path}/versions"))["versions"][0]["id"].clone();
    for at in 0..3 {
        desk.typed(project, "1", json!({main.clone(): format!("Text {at}")}));
        desk.post(&format!("{path}/versions"), json!({"label": ""}));
    }
    let work = || {
        statement("UPDATE version SET made_at = date_trunc('day', now()) - interval '40 days'")
            .execute()
    };
    desk.app.run(work).expect("time passes");
    desk.app
        .run(|| latex::tidying::thin(project.into()))
        .expect("it is tidied");
    let at = format!("{path}/versions/{before}/text?path=sources.bib&part={{part}}");
    assert_eq!(desk.whole(&at), "Last words");
}

#[test]
fn a_version_opens_its_pictures_also_after_they_are_deleted() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let path = format!("/projects/{project}");
    desk.send(
        &format!("{path}/files"),
        json!({}),
        "quay.png",
        b"\x89PNG\0",
    );
    desk.post(&format!("{path}/versions"), json!({"label": "With it"}));
    let version = desk.data(&format!("{path}/versions"))["versions"][0]["id"].clone();
    let picture = desk.entry(project, "quay.png");
    desk.delete(&format!("{path}/entries/{picture}"));
    assert_eq!(desk.props(&path)["past"], json!([]));
    let past = desk.props(&format!("{path}?past={version}"))["past"].clone();
    assert_eq!(past.as_array().map(Vec::len), Some(1));
    let other = desk.project("blank");
    let strange = desk.get(&format!("/projects/{other}?past={version}"));
    assert_eq!(strange, Answer::NotFound);
}

#[test]
fn only_the_named_versions_are_listed_when_asked_for() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let main = desk.entry(project, "main.tex").to_string();
    let path = format!("/projects/{project}");
    desk.post(&format!("{path}/versions"), json!({"label": "Sent"}));
    time_passes(&mut desk, project);
    desk.typed(project, "1", json!({main.clone(): "Second"}));
    time_passes(&mut desk, project);
    desk.typed(project, "1", json!({main: "Third"}));
    let all = desk.data(&format!("{path}/versions"));
    assert_eq!(all["versions"].as_array().map(Vec::len), Some(2));
    let named = desk.data(&format!("{path}/versions?named=true"));
    assert_eq!(named["versions"].as_array().map(Vec::len), Some(1));
    assert_eq!(named["versions"][0]["label"], "Sent");
}

#[test]
fn a_text_is_known_again_wherever_its_digest_was_made() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let id = desk.entry(project, "main.tex");
    for text in ["Maß \\ \u{1F30A} 'quay'", "", "\n", "line\r\ttab"] {
        desk.typed(project, "1", json!({id.to_string(): text}));
        let label = json!({"label": "A state"});
        desk.post(&format!("/projects/{project}/versions"), label);
        let here = desk.count(
            "SELECT count(*) FROM entry e JOIN content c ON c.project = e.project AND c.body = e.body
             AND c.digest = md5(e.body) || md5(concat('#', e.body))",
        );
        assert_eq!(here, 1, "{text:?}");
    }
    let all = desk.count("SELECT count(*) FROM content");
    let kinds = desk.count("SELECT count(DISTINCT body) FROM content");
    assert_eq!(all, kinds);
}
