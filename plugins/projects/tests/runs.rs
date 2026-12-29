use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};

use crate::common::jira::{export, row, with, written};
use crate::common::*;

const BACK: &str = "/PIER/issues";

fn begun(w: &mut World, file: &[u8], part: &Value) -> Answer {
    w.app.stand_ins().attach("pier.csv", "text/csv", file);
    w.app.visit(Method::Post, "/PIER/import", part)
}

fn shown(w: &mut World) -> Value {
    let Answer::Page(screen) = w.app.visit(Method::Get, BACK, &json!({})) else {
        panic!("not a page");
    };
    from_str::<Value>(&screen.props).unwrap()["importing"].clone()
}

fn change(w: &mut World, id: &Value, word: &str) -> Answer {
    let body = json!({"word": word, "back": BACK});
    w.app
        .visit(Method::Post, &format!("/PIER/import/{id}"), &body)
}

fn step(w: &mut World, id: &Value, from: usize) {
    let input = json!({"run": id, "from": from}).to_string();
    w.app.run_job("carry_import", &input).unwrap();
}

fn many() -> String {
    let rows: String = (1..=450)
        .map(|n| {
            format!(
                "PIER-{n},Rope {n},{}\n",
                if n == 450 { "PIER-1" } else { "" }
            )
        })
        .collect();
    format!("Issue key,Summary,Outward issue link (Blocks)\n{rows}")
}

fn world() -> World {
    let mut w = World::new();
    w.project("PIER");
    w.member("PIER", BEN, "member");
    w
}

#[test]
fn an_import_goes_on_without_its_person_and_waits_with_the_result() {
    let mut w = world();
    let zoe = json!({"statuses": true, "people": [{"name": "Zoe", "id": BEN.0}]});
    let file = export().replace("PIER-3,10403,Bug", "PIER-3,10403,Spike");
    let answer = begun(&mut w, file.as_bytes(), &zoe);
    assert!(matches!(answer, Answer::Data(_)), "{answer:?}");
    let first = shown(&mut w);
    assert_eq!(
        (&first["state"], &first["total"]),
        (&json!("running"), &json!(3))
    );
    w.app.run_jobs().unwrap();
    let done = shown(&mut w);
    let counts = (&done["state"], &done["created"], &done["done"]);
    assert_eq!(counts, (&json!("done"), &json!(3), &json!(3)), "{done}");
    assert_eq!(w.found("reporter = ben AND parent = PIER-1").len(), 2);
    assert_eq!(w.found("type = Spike"), ["PIER-3"]);
    let links = w.read("/PIER/issues/PIER-2")["links"].clone();
    assert_eq!(links.as_array().unwrap().len(), 1);

    w.act(BEN);
    assert_eq!(shown(&mut w), Value::Null);
    assert!(matches!(
        change(&mut w, &done["id"], "close"),
        Answer::NotFound
    ));
    w.act(ANNA);
    change(&mut w, &done["id"], "close");
    assert_eq!(shown(&mut w), Value::Null);
}

#[test]
fn a_stopped_import_goes_on_where_it_was_and_brings_nothing_twice() {
    let mut w = world();
    begun(&mut w, many().as_bytes(), &json!({}));
    let id = shown(&mut w)["id"].clone();
    step(&mut w, &id, 0);
    step(&mut w, &id, 0);
    let half = shown(&mut w);
    assert_eq!(
        (&half["done"], &half["created"]),
        (&json!(200), &json!(200))
    );
    let second = begun(&mut w, many().as_bytes(), &json!({}));
    assert!(!matches!(second, Answer::Data(_)), "{second:?}");
    change(&mut w, &id, "stop");
    w.app.run_jobs().unwrap();
    let stopped = shown(&mut w);
    assert_eq!(
        (&stopped["state"], &stopped["done"]),
        (&json!("stopped"), &json!(200))
    );
    change(&mut w, &id, "resume");
    w.app.run_jobs().unwrap();
    let done = shown(&mut w);
    assert_eq!(
        (&done["state"], &done["created"]),
        (&json!("done"), &json!(450))
    );
    let links = w.read("/PIER/issues/PIER-450")["links"].clone();
    assert_eq!(links[0]["other"], "PIER-1");

    begun(&mut w, many().as_bytes(), &json!({}));
    w.app.run_jobs().unwrap();
    let again = shown(&mut w);
    assert_eq!(
        (&again["created"], &again["known"]),
        (&json!(0), &json!(450))
    );
    let next = w.issue("PIER", "Next");
    assert_eq!(
        w.read(&format!("/issue/{next}"))["issue"]["key"],
        "PIER-451"
    );
}

#[test]
fn whoever_loses_the_right_in_the_middle_is_told_in_their_language() {
    let mut w = world();
    w.act(BEN);
    w.app.set_language("de");
    begun(&mut w, many().as_bytes(), &json!({}));
    let id = shown(&mut w)["id"].clone();
    step(&mut w, &id, 0);
    w.act(ANNA);
    w.member("PIER", BEN, "viewer");
    step(&mut w, &id, 200);
    w.member("PIER", BEN, "member");
    w.act(BEN);
    let failed = shown(&mut w);
    assert_eq!(
        (&failed["state"], &failed["created"]),
        (&json!("failed"), &json!(200))
    );
    let reason = failed["reason"].as_str().unwrap();
    assert!(reason.starts_with("Du darfst"), "{reason}");
}

#[test]
fn remarks_are_gathered_and_viewers_import_nothing() {
    let mut w = world();
    let by_zoe = |key| with(row(key, "Task", "Rope"), &[("Assignee", "Zoe")]);
    let file = written(&[by_zoe(1), by_zoe(2), by_zoe(3)]);
    begun(&mut w, file.as_bytes(), &json!({}));
    w.app.run_jobs().unwrap();
    let done = shown(&mut w);
    let notes = done["notes"].as_array().unwrap();
    assert_eq!(notes.len(), 1, "{done}");
    assert_eq!((&notes[0]["row"], &notes[0]["n"]), (&json!(2), &json!(2)));
    w.member("PIER", MIA, "viewer");
    w.act(MIA);
    let refused = begun(&mut w, file.as_bytes(), &json!({}));
    assert!(matches!(refused, Answer::Denied), "{refused:?}");
    assert_eq!(shown(&mut w), Value::Null);
}
