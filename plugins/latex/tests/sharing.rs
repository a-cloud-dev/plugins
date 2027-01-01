use acloud::pages::Answer;
use acloud::serde_json::json;

use crate::kit::Desk;

#[test]
fn a_project_is_seen_by_nobody_else_until_it_is_shared() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let path = format!("/projects/{project}");
    assert_eq!(desk.ben().props("/")["projects"], json!([]));
    assert!(!matches!(desk.get(&path), Answer::Page(_)));
    desk.ada().put(
        &format!("{path}/sharing"),
        json!({"id": "user:2", "role": "view"}),
    );
    let shown = desk.ben().props(&path);
    assert_eq!(shown["role"], "view");
    assert_eq!(shown["sharing"], json!(null));
}

#[test]
fn each_role_does_what_its_name_says() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let main = desk.entry(project, "main.tex");
    let path = format!("/projects/{project}");
    let remark = json!({"entry": main, "body": "Why?", "from": 0, "to": 4, "quote": "\\doc"});
    let file = |name: &str| json!({"path": name});
    for (role, may_comment, may_edit) in [
        ("view", false, false),
        ("comment", true, false),
        ("edit", true, true),
    ] {
        let answer = desk.ada().put(
            &format!("{path}/sharing"),
            json!({"id": "user:2", "role": role}),
        );
        assert_eq!(answer, Answer::Done);
        desk.ben();
        assert_eq!(
            desk.post(&format!("{path}/remarks"), remark.clone()) == Answer::Done,
            may_comment,
            "{role}"
        );
        assert_eq!(
            desk.post(&format!("{path}/entries"), file("a.tex")) == Answer::Done,
            may_edit,
            "{role}"
        );
        assert_ne!(
            desk.put(
                &format!("{path}/sharing"),
                json!({"id": "user:3", "role": "edit"})
            ),
            Answer::Done
        );
        assert_ne!(
            desk.put(&format!("{path}/trashed"), json!({"on": true})),
            Answer::Done
        );
    }
    desk.ada()
        .put(&format!("{path}/sharing"), json!({"id": "user:2"}));
    assert!(!matches!(desk.ben().get(&path), Answer::Page(_)));
}

#[test]
fn the_owner_sees_who_has_access() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let path = format!("/projects/{project}");
    desk.put(
        &format!("{path}/sharing"),
        json!({"id": "user:2", "role": "comment"}),
    );
    desk.put(
        &format!("{path}/sharing"),
        json!({"id": "everyone", "role": "view"}),
    );
    let sharing = desk.props(&path)["sharing"].clone();
    assert_eq!(sharing["owner"]["title"], "Ada Berg");
    let mut held: Vec<_> = sharing["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .map(|one| format!("{} {}", one["title"], one["role"]))
        .collect();
    held.sort();
    assert_eq!(
        held,
        ["\"Ben Cole\" \"comment\"", "\"Everybody here\" \"view\""]
    );
}
