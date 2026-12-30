use std::fmt::Write;

use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Kit, holder, reason};
use crate::reading::{cell, row, workbook};

const MOST_OF_A_PAGE: usize = 1 << 20;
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
fn the_own_list_of_five_thousand_people_comes_back_from_excel() {
    let mut kit = Kit::start();
    kit.import("big.csv", list(PEOPLE).as_bytes());
    let own = kit.list();
    let book = workbook(|to| {
        for (at, line) in (1..).zip(own.trim_start_matches('\u{feff}').lines()) {
            let columns = (b'A'..).map(char::from).zip(line.split(','));
            let cells: String = columns
                .filter(|(_, words)| !words.is_empty())
                .map(|(column, words)| cell(&format!("{column}{at}"), words))
                .collect();
            to.write_all(row(at, &cells).as_bytes()).expect("written");
        }
    });
    let path = kit.bring("own.xlsx", &book);
    let preview = kit.preview(&path);
    assert_eq!(
        (&preview["same_count"], &preview["problem_count"]),
        (&json!(PEOPLE), &json!(0))
    );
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

fn longest(lines: std::ops::Range<usize>) -> String {
    let mut text = String::from("name;email;title;department;place;phone;roles;manager\n");
    let long = |start: &str, at: usize, most: usize| {
        let mut word = format!("{start} {at} ");
        while word.chars().count() < most {
            word.push('x');
        }
        word
    };
    for at in lines {
        let roles: Vec<String> = (0..10).map(|role| long("R", role, 58)).collect();
        let lead = if at == 0 {
            String::new()
        } else {
            format!("p{}@example.org", (at - 1) / 7)
        };
        let [name, title, department, place, phone] =
            [("N", 100), ("T", 120), ("D", 120), ("P", 120), ("4", 50)]
                .map(|(start, most)| long(start, at, most));
        let roles = roles.join(",");
        writeln!(
            text,
            "{name};p{at}@example.org;{title};{department};{place};{phone};{roles};{lead}"
        )
        .expect("written");
    }
    text
}

fn crowd(at: usize) -> Value {
    let all = (0..20).map(|one| {
        let mut held = holder(&format!("{at} {one} {}", "\"".repeat(90)));
        held["address"] = json!("\"".repeat(200));
        held["phone"] = json!("\"".repeat(50));
        held["place"] = json!("\"".repeat(120));
        held
    });
    all.collect()
}

#[test]
fn the_longest_entries_fit_the_limits_of_the_cloud() {
    let mut kit = Kit::start();
    for start in (0..PEOPLE).step_by(PEOPLE / 4) {
        let list = longest(start..start + PEOPLE / 4);
        kit.import("long.csv", list.as_bytes());
    }
    let all = kit.places();
    assert_eq!(all.len(), PEOPLE);
    let lead = all[0].id;
    assert_eq!(kit.card(lead)["roles"].as_array().map(Vec::len), Some(10));
    let roles: Vec<String> = (0..10)
        .map(|at| format!("{at}{}", "\"".repeat(59)))
        .collect();
    let seats: Vec<i64> = (0..60)
        .map(|at| {
            let title = format!("{at} {}", "\"".repeat(110));
            kit.add(json!({"title": title, "lead": lead, "roles": roles, "holders": crowd(at)}))
        })
        .collect();
    for seat in &seats {
        kit.changed(*seat, json!({"department": "\"".repeat(120)}));
    }
    assert_eq!(
        kit.card(seats[0])["holders"].as_array().map(Vec::len),
        Some(20)
    );
    assert_eq!(kit.places().len(), PEOPLE + seats.len());
    for show in ["", "/export", "/changes"] {
        let path = kit.at(show);
        let size = kit.props(&path).to_string().len();
        assert!(size < MOST_OF_A_PAGE, "{show}: {size}");
    }
    let path = kit.at("/changes");
    let mut seen = 0;
    let mut steps = kit.props(&path)["steps"].clone();
    loop {
        seen += steps["steps"].as_array().map_or(0, Vec::len);
        let Some(next) = steps["next"].as_i64() else {
            break;
        };
        steps = crate::kit::value(kit.get(&format!("{path}/earlier?before={next}")));
    }
    assert_eq!(seen, 124);
    kit.app
        .run_jobs()
        .expect("the search is brought up to date");
    let mut after = None;
    loop {
        let batch = kit.app.search_entries(after, 1000).expect("entries");
        let size: usize = batch
            .entries
            .iter()
            .map(|one| one.title.len() + one.text.len())
            .sum();
        assert!(size < MOST_ANSWER, "{size}");
        assert!(batch.entries.iter().all(|one| one.title.len() <= 300));
        after = batch.next;
        if after.is_none() {
            break;
        }
    }
}

#[test]
fn a_list_with_more_text_than_one_request_can_take_is_refused_in_words() {
    let mut kit = Kit::start();
    let path = kit.at("/import");
    let list = longest(0..PEOPLE);
    kit.app
        .stand_ins()
        .attach("long.csv", "text/csv", list.as_bytes());
    let why = reason(kit.post(&path, json!({})));
    assert!(why.contains("in parts"), "{why}");
}

#[test]
fn a_chart_takes_no_more_text_than_it_can_show() {
    let mut kit = Kit::start();
    let seat = kit.person("Mara Lindqvist", "Director", None);
    kit.app
        .run(|| {
            acloud::db::statement(
                r#"UPDATE "seat" SET "department" = $2 || $2 || $2 || $2 || $2 || $2 || $2 || $2 WHERE "id" = $1"#,
            )
            .bind(seat)
            .bind("x".repeat(900_000))
            .execute()
        })
        .expect("a chart full of text");
    let path = kit.at("/seats");
    let input = json!({"patch": {"title": "Driver"}});
    let why = reason(kit.post(&path, input));
    assert!(why.contains("full"), "{why}");
}

#[test]
fn many_long_changes_that_wait_fit_one_page() {
    let mut kit = Kit::start();
    let seat = kit.add(json!({"title": "Desk", "holders": crowd(0)}));
    let path = kit.at(&format!("/seats/{seat}"));
    for at in 0..200 {
        let patch = json!({"title": format!("{at} {}", "\"".repeat(110)), "department": "\"".repeat(120),
            "place": "\"".repeat(120), "holders": crowd(at + 1)});
        kit.put(&path, json!({"patch": patch, "day": "2199-01-01"}));
    }
    let path = kit.at("/changes");
    let shown = kit.props(&path);
    assert_eq!(shown["ahead"].as_array().map(Vec::len), Some(200));
    let size = shown.to_string().len();
    assert!(size < MOST_OF_A_PAGE, "{size}");
}
