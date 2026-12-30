use std::fmt::Write;

use acloud::pages::Answer;
use acloud::serde_json::json;

use crate::kit::Kit;

const PEOPLE: usize = 5000;
const MOST_CALLS: u32 = 300;
const MOST_ANSWER: usize = 1024 * 1024;

fn list(count: usize) -> String {
    let mut text = String::from("name,email,title,department,manager\n");
    for at in 0..count {
        let lead = if at == 0 {
            String::new()
        } else {
            format!("p{}@example.org", (at - 1) / 7)
        };
        let line = format!(
            "Person {at} Example,p{at}@example.org,Title {},Department {},{lead}",
            at % 90,
            at % 40
        );
        writeln!(text, "{line}").expect("written");
    }
    text
}

#[test]
fn five_thousand_people_fit_the_limits_of_the_cloud() {
    let mut kit = Kit::start();
    kit.import("big.csv", list(PEOPLE).as_bytes());
    kit.app
        .run_jobs()
        .expect("the search is brought up to date");
    let found = kit.app.stand_ins().finds("2", "seat-4000");
    assert!(found, "the search knows everybody");
    kit.ada();
    let path = kit.at("");
    let before = kit.app.platform_calls();
    let Answer::Page(screen) = kit.get(&path) else {
        panic!("the chart is shown")
    };
    let calls = kit.app.platform_calls() - before;
    assert!(
        screen.props.len() < MOST_ANSWER / 2,
        "{}",
        screen.props.len()
    );
    assert!(calls < MOST_CALLS, "{calls}");
    let all = kit.places();
    assert_eq!(all.len(), PEOPLE);
    let (last, first) = (all[PEOPLE - 1].id, all[1].id);
    let step = kit.changed(last, json!({"lead": first}));
    assert_eq!(kit.named("Person 4999 Example").lead, Some(first));
    assert_eq!(kit.undo(&step), Answer::Done);
}
