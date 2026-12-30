use acloud::pages::Answer;
use acloud::serde_json::json;

use crate::kit::Desk;

#[test]
fn a_new_project_starts_from_a_template_and_is_listed() {
    let mut desk = Desk::start();
    let project = desk.project("thesis");
    assert_eq!(
        desk.paths(project),
        [
            "chapters",
            "chapters/introduction.tex",
            "chapters/method.tex",
            "main.tex",
            "sources.bib"
        ]
    );
    let shown = desk.props(&format!("/projects/{project}"));
    assert_eq!(shown["main"], "main.tex");
    assert_eq!(shown["role"], "owner");
    let list = desk.props("/");
    assert_eq!(list["projects"][0]["title"], "Harbour");
    assert_eq!(list["projects"][0]["is_mine"], true);
}

#[test]
fn every_template_exists_in_both_languages() {
    let mut desk = Desk::start();
    for template in ["blank", "article", "slides", "thesis", "letter", "sheet"] {
        desk.app.set_language("en");
        let english = desk.project(template);
        desk.app.set_language("de");
        let german = desk.project(template);
        assert_eq!(desk.paths(english), desk.paths(german));
        assert_ne!(
            desk.state(english)["files"]
                .as_object()
                .expect("files")
                .values()
                .next(),
            desk.state(german)["files"]
                .as_object()
                .expect("files")
                .values()
                .next()
        );
    }
}

#[test]
fn files_are_added_renamed_and_removed() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let path = format!("/projects/{project}/entries");
    let made = desk.post(&path, json!({"path": "parts/one.tex", "text": "One"}));
    assert_eq!(made, Answer::Done);
    assert_eq!(desk.paths(project), ["main.tex", "parts", "parts/one.tex"]);
    let folder = desk.entry(project, "parts");
    desk.put(&format!("{path}/{folder}"), json!({"path": "chapters"}));
    assert_eq!(
        desk.paths(project),
        ["chapters", "chapters/one.tex", "main.tex"]
    );
    let folder = desk.entry(project, "chapters");
    desk.delete(&format!("{path}/{folder}"));
    assert_eq!(desk.paths(project), ["main.tex"]);
}

#[test]
fn a_name_is_taken_once_and_a_folder_does_not_go_into_itself() {
    let mut desk = Desk::start();
    let project = desk.project("thesis");
    let path = format!("/projects/{project}/entries");
    let again = desk.post(&path, json!({"path": "main.tex"}));
    assert!(
        matches!(again, Answer::Failed | Answer::Invalid(_)),
        "{again:?}"
    );
    let folder = desk.entry(project, "chapters");
    let inside = desk.put(
        &format!("{path}/{folder}"),
        json!({"path": "chapters/chapters"}),
    );
    assert_ne!(inside, Answer::Done);
}

#[test]
fn the_main_file_follows_its_folder() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let main = desk.entry(project, "main.tex");
    desk.put(
        &format!("/projects/{project}/entries/{main}"),
        json!({"path": "text/paper.tex"}),
    );
    assert_eq!(
        desk.props(&format!("/projects/{project}"))["main"],
        "text/paper.tex"
    );
    let folder = desk.entry(project, "text");
    desk.put(
        &format!("/projects/{project}/entries/{folder}"),
        json!({"path": "src"}),
    );
    assert_eq!(
        desk.props(&format!("/projects/{project}"))["main"],
        "src/paper.tex"
    );
}

#[test]
fn an_uploaded_picture_is_a_file_and_an_uploaded_text_can_be_edited() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    desk.app
        .stand_ins()
        .attach("quay.png", "image/png", b"\x89PNG\r\n\x1a\nrest");
    desk.app
        .stand_ins()
        .attach("more.tex", "text/x-tex", b"M\xfcnchen");
    let answer = desk.post(
        &format!("/projects/{project}/files"),
        json!({"folder": "figures"}),
    );
    assert_eq!(Desk::answered(&answer), json!([]));
    let shown = desk.props(&format!("/projects/{project}"));
    let kinds: Vec<_> = shown["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .map(|one| (one["path"].clone(), one["kind"].clone()))
        .collect();
    assert_eq!(
        kinds,
        [
            (json!("figures"), json!("folder")),
            (json!("figures/more.tex"), json!("text")),
            (json!("figures/quay.png"), json!("file")),
            (json!("main.tex"), json!("text")),
        ]
    );
}

#[test]
fn a_project_goes_to_the_trash_before_it_is_deleted() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let path = format!("/projects/{project}");
    assert_ne!(desk.delete(&path), Answer::Redirect("/".to_owned()));
    desk.put(&format!("{path}/trashed"), json!({"on": true}));
    assert_eq!(desk.props("/")["projects"][0]["trashed"], true);
    assert_eq!(desk.delete(&path), Answer::Redirect("/".to_owned()));
    assert_eq!(desk.props("/")["projects"], json!([]));
}

#[test]
fn a_copy_stands_for_itself() {
    let mut desk = Desk::start();
    let project = desk.project("article");
    let answer = desk.post(
        &format!("/projects/{project}/copy"),
        json!({"title": "Second"}),
    );
    let copy = Desk::made(&answer);
    assert_eq!(desk.paths(copy), desk.paths(project));
    let main = desk.entry(copy, "main.tex");
    desk.delete(&format!("/projects/{copy}/entries/{main}"));
    assert!(desk.paths(project).contains(&"main.tex".to_owned()));
}

#[test]
fn the_text_of_a_file_is_read_by_who_may_see_the_project() {
    let mut desk = Desk::start();
    let project = desk.project("article");
    let sources = desk.entry(project, "sources.bib");
    let path = format!("/projects/{project}/entries/{sources}");
    let text = desk.data(&path);
    assert!(
        text["text"]
            .as_str()
            .is_some_and(|body| body.contains("knuth1984"))
    );
    assert!(!matches!(desk.ben().get(&path), Answer::Data(_)));
}

#[test]
fn the_rich_view_is_the_choice_of_each_person() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let path = format!("/projects/{project}");
    assert_eq!(desk.props(&path)["is_rich"], false);
    desk.put("/rich", json!({"on": true}));
    desk.put("/rich", json!({"on": true}));
    assert_eq!(desk.props(&path)["is_rich"], true);
    desk.ben();
    let own = desk.project("blank");
    assert_eq!(desk.props(&format!("/projects/{own}"))["is_rich"], false);
}
