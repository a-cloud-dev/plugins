use crate::kit::{Kit, Right};
use acloud::Subject;
use acloud::pages::Answer;
use acloud::serde_json::json;

fn told(kit: &mut Kit) -> Vec<Subject> {
    std::mem::take(&mut kit.app.stand_ins().changes)
}

#[track_caller]
fn watched(kit: &mut Kit, path: &str) -> Vec<(Subject, Vec<String>)> {
    let Answer::Page(screen) = kit.get(path) else {
        panic!("{path} is no page");
    };
    let watch = screen.watch.into_iter();
    watch.map(|one| (one.about, one.only)).collect()
}

#[test]
fn open_pages_follow_the_changes_of_others() {
    let mut kit = Kit::start();
    let id = kit.create(json!({"name": "Ida Lund"}));
    let book = kit.book();
    kit.share(&book, "2", Right::View);
    told(&mut kit);
    kit.put(&format!("/c/{id}"), json!({"patch": {"job": "Pilot"}}));
    let changed = told(&mut kit);
    assert_eq!(changed.len(), 1);
    kit.ben();
    for (path, part) in [
        ("/", "found"),
        ("/history", "deeds"),
        ("/bin", "events"),
        (&format!("/c/{id}"), "person"),
        (&format!("/?book={book}"), "found"),
    ] {
        let seen = watched(&mut kit, path);
        let held = seen.iter().find(|(about, _)| *about == changed[0]);
        let (_, only) = held.unwrap_or_else(|| panic!("{path} follows nothing"));
        assert_eq!(only, &["frame", part], "{path}");
    }
    assert!(watched(&mut kit, "/books").contains(&(changed[0].clone(), vec!["frame".into()])));
}

#[test]
fn what_is_being_written_is_never_loaded_over() {
    let mut kit = Kit::start();
    let id = kit.create(json!({"name": "Ida Lund"}));
    assert!(watched(&mut kit, &format!("/c/{id}/edit")).is_empty());
    assert!(watched(&mut kit, "/new").is_empty());
}

#[test]
fn who_loses_the_right_or_the_contact_is_told_at_once() {
    let mut kit = Kit::start();
    let id = kit.create(json!({"name": "Ida Lund"}));
    let (book, path) = (kit.book(), format!("/c/{id}"));
    told(&mut kit);
    kit.post(
        &format!("/books/{book}/shares"),
        json!({"kind": "user", "party": "2", "role": "view"}),
    );
    assert_eq!(told(&mut kit).len(), 1);
    assert!(!kit.ben().is_gone(&path));
    let share = kit.ada().props("/books")["frame"]["books"][0]["shares"][0]["id"].clone();
    let share = share.as_str().expect("a share");
    kit.delete(&format!("/books/{book}/shares/{share}"), json!({}));
    assert_eq!(told(&mut kit).len(), 1);
    assert!(kit.ben().is_gone(&path));
    assert_eq!(
        kit.get(&format!("{path}/edit")),
        Answer::Redirect(path.clone())
    );
}
