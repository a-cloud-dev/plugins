use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::Desk;

const TIDES: &str = "% mine\n@string{x = {Tides}}\n@book{berg2020,\n  title = {Tides {and} Quays},\n  author = {Berg, Lea},\n}\n@misc{other, title={Ships}}\n@misc{broken, title={Tides";

fn with_sources(desk: &mut Desk, body: &str) -> i64 {
    let project = desk.project("article");
    let list = desk.entry(project, "sources.bib");
    desk.typed(project, "1", json!({ list.to_string(): body }));
    desk.post(&format!("/projects/{project}/save"), json!({"wrote": true}));
    project
}

fn keys(answer: &Value) -> Vec<String> {
    let all = answer.as_array().expect("a list");
    let entry = |one: &Value| one["entry"].as_str().unwrap_or_default().to_owned();
    all.iter().map(entry).collect()
}

#[test]
fn sources_come_from_every_other_project_one_may_open_and_no_other() {
    let mut desk = Desk::start();
    let open = with_sources(&mut desk, TIDES);
    let closed = with_sources(&mut desk, "@book{secret, title={Tides of Ada}}");
    let here = desk.project("blank");
    let asked = |project: i64| format!("/projects/{project}/sources?q=tides");
    let mine = keys(&desk.data(&asked(here)));
    assert_eq!(mine.len(), 2, "{mine:?}");
    assert!(
        keys(&desk.data(&asked(closed)))
            .iter()
            .all(|one| !one.contains("secret"))
    );

    desk.shared(open, "2", "view");
    let bens = desk.ben().project("blank");
    let found = desk.data(&asked(bens));
    assert_eq!(keys(&found).len(), 1, "{found}");
    assert!(keys(&found)[0].starts_with("@book{berg2020,"));
    assert!(keys(&found)[0].ends_with("Lea},\n}"));
    let none = desk.data(&format!("/projects/{bens}/sources?q=ti"));
    assert_eq!(none, json!([]));
    assert_eq!(desk.get(&asked(closed)), Answer::NotFound);

    desk.ada()
        .put(&format!("/projects/{open}/trashed"), json!({"on": true}));
    desk.ben();
    assert_eq!(desk.data(&asked(bens)), json!([]));
}

#[test]
fn long_lists_and_broken_ones_do_not_end_the_search() {
    let mut desk = Desk::start();
    let filler = "  note = {quiet water},\n".repeat(30_000);
    let long = format!("% {filler}\n@book{{long2020, title={{Tides}}}}\n");
    with_sources(&mut desk, &long);
    let broken = format!(
        "@book{{first, title={{Tides}}}}\n{}",
        "@a{\n".repeat(20_000)
    );
    with_sources(&mut desk, &broken);
    with_sources(&mut desk, "@book{last, title={Tides}}");
    let here = desk.project("blank");
    let found = keys(&desk.data(&format!("/projects/{here}/sources?q=tides")));
    assert_eq!(found.len(), 3, "{found:?}");
}
