use acloud::db;
use acloud::http::Method;
use acloud::notifications::Notification;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};

use crate::common::*;

const BACK: &str = "/PIER/issues";
const ROWS: i64 = 450;
const EARLIER: &str = r#"UPDATE "import_run" SET "created_at" = "created_at" - 60"#;

fn world(role: &str) -> World {
    let mut w = World::new();
    w.project("PIER");
    w.member("PIER", BEN, role);
    w
}

fn listed(titles: &str, cells: impl Fn(i64) -> String) -> String {
    let rows: String = (1..=ROWS)
        .map(|n| format!("PIER-{n},Rope {n},{}\n", cells(n)))
        .collect();
    format!("Issue key,Summary,{titles}\n{rows}")
}

fn begin(w: &mut World, file: &str, part: Value) -> Value {
    w.app
        .stand_ins()
        .attach("pier.csv", "text/csv", file.as_bytes());
    let answer = w.app.visit(Method::Post, "/PIER/import", &part);
    assert!(matches!(answer, Answer::Data(_)), "{answer:?}");
    shown(w)["id"].clone()
}

fn shown(w: &mut World) -> Value {
    let Answer::Page(screen) = w.app.visit(Method::Get, BACK, &json!({})) else {
        panic!("not a page");
    };
    from_str::<Value>(&screen.props).unwrap()["importing"].clone()
}

fn change(w: &mut World, id: &Value, word: &str) {
    let body = json!({"word": word, "back": BACK});
    w.app
        .visit(Method::Post, &format!("/PIER/import/{id}"), &body);
}

fn step(w: &mut World, id: &Value, from: usize) {
    let input = json!({"run": id, "from": from}).to_string();
    w.app.run_job("carry_import", &input).unwrap();
}

fn a_minute_later(w: &mut World) {
    w.app
        .run(|| db::statement(EARLIER).execute().map(drop))
        .unwrap();
}

fn notices(w: &mut World) -> Vec<(Vec<String>, Notification)> {
    let held = w.app.stand_ins();
    let sent = held.notifications.iter();
    sent.filter(|(_, one)| one.kind.starts_with("import"))
        .cloned()
        .collect()
}

fn argument<'a>(notice: &'a Notification, name: &str) -> &'a str {
    let mut held = notice.arguments.iter();
    held.find(|(held, _)| held == name).unwrap().1.as_str()
}

#[test]
fn times_of_others_come_only_while_the_person_still_manages_the_project() {
    let mut w = world("admin");
    w.member("PIER", MIA, "member");
    w.act(BEN);
    let file = listed("Log Work", |_| {
        "knots;01/Mar/25 9:00 AM;Mia;3600".to_owned()
    });
    let id = begin(&mut w, &file, json!({}));
    step(&mut w, &id, 0);
    change(&mut w, &id, "stop");
    w.act(ANNA);
    w.member("PIER", BEN, "member");
    w.act(BEN);
    change(&mut w, &id, "resume");
    w.app.run_jobs().unwrap();
    assert_eq!(shown(&mut w)["created"], ROWS);
    let person = |w: &mut World, n: i64| {
        w.read(&format!("/PIER/issues/PIER-{n}"))["worklogs"][0]["userId"].clone()
    };
    assert_eq!(person(&mut w, 1), MIA.0);
    assert_eq!(person(&mut w, ROWS), BEN.0);
}

#[test]
fn a_security_level_taken_away_in_the_middle_counts_at_once() {
    let mut w = world("member");
    let secret = w.issue("PIER", "Secret");
    let level = |id: Value, people: &[&str]| json!({"action": "setSecurity", "level": {"id": id, "name": "Board", "people": people}});
    w.send("/PIER/config", level(Value::Null, &["anna", "ben"]));
    let board = w.named("PIER", "security", "Board");
    let answer = w
        .app
        .patch(&format!("/issue/{secret}"), &json!({"securityId": board}));
    w.ok(answer);
    w.act(BEN);
    let rows: String = (2..=ROWS).map(|n| format!("PIER-{n},Rope {n}\n")).collect();
    let file = format!("Issue key,Summary\n{rows}PIER-1,Secret\n");
    let id = begin(&mut w, &file, json!({}));
    step(&mut w, &id, 0);
    w.act(ANNA);
    w.send("/PIER/config", level(json!(board), &["anna"]));
    w.act(BEN);
    w.app.run_jobs().unwrap();
    let done = shown(&mut w);
    assert_eq!(done["state"], "done", "{done}");
    assert_eq!(
        (&done["known"], &done["created"]),
        (&json!(0), &json!(ROWS)),
        "{done}"
    );
    let secrets = |w: &mut World| w.found("summary ~ Secret").len();
    assert_eq!(secrets(&mut w), 1);
    w.act(ANNA);
    assert_eq!(secrets(&mut w), 2);
}

#[test]
fn one_notice_tells_that_a_long_import_is_done() {
    let mut w = world("member");
    w.act(BEN);
    begin(&mut w, &listed("Labels", |_| String::new()), json!({}));
    w.app.run_jobs().unwrap();
    assert_eq!(notices(&mut w).len(), 0);

    let mut w = world("member");
    w.act(BEN);
    let id = begin(&mut w, &listed("Labels", |_| String::new()), json!({}));
    step(&mut w, &id, 0);
    change(&mut w, &id, "stop");
    a_minute_later(&mut w);
    w.app.run_jobs().unwrap();
    assert_eq!(notices(&mut w).len(), 0);
    change(&mut w, &id, "resume");
    w.app.run_jobs().unwrap();
    let told = notices(&mut w);
    assert_eq!(told.len(), 1, "{told:?}");
    let (to, notice) = &told[0];
    assert_eq!(
        (to.as_slice(), notice.path.as_str()),
        (&["ben".to_owned()][..], BACK)
    );
    assert_eq!(notice.kind, "import_done");
    assert_eq!(argument(notice, "file"), "pier.csv");
    assert_eq!(argument(notice, "count"), "450 issues");
}

#[test]
fn a_failed_import_is_told_to_whoever_still_sees_the_project() {
    for (role, expected) in [("viewer", 1), ("", 0)] {
        let mut w = world("member");
        w.act(BEN);
        w.app.set_language("de");
        let id = begin(&mut w, &listed("Labels", |_| String::new()), json!({}));
        step(&mut w, &id, 0);
        w.act(ANNA);
        match role {
            "" => {
                let members = w.read("/PIER/members");
                let mut members = members.as_array().unwrap().iter();
                let ben = members.find(|one| one["userId"] == "ben").unwrap();
                let gone = w.app.delete(&format!("/PIER/members/{}", ben["id"]));
                w.ok(gone);
            }
            role => w.member("PIER", BEN, role),
        }
        step(&mut w, &id, 200);
        let told = notices(&mut w);
        assert_eq!(told.len(), expected, "{told:?}");
        for (_, notice) in told {
            assert_eq!(notice.kind, "import_failed");
            assert!(argument(&notice, "reason").starts_with("Du darfst"));
        }
    }
}

#[test]
fn what_is_missing_stands_in_one_line_for_each_kind() {
    let mut w = world("member");
    w.act(BEN);
    let file = listed("Sprint,Assignee,Components", |n| {
        let quay = if n == 7 { "Quay" } else { "" };
        format!("Week {:02},Guest {},{quay}", n % 17, n % 2)
    });
    begin(&mut w, &file, json!({}));
    w.app.run_jobs().unwrap();
    let done = shown(&mut w);
    let told: Vec<(u64, u64, &str)> = done["notes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            let number = |name: &str| one[name].as_u64().unwrap();
            (number("row"), number("n"), one["message"].as_str().unwrap())
        })
        .collect();
    assert_eq!(told.len(), 3, "{told:?}");
    let has = |row, n, message| assert!(told.contains(&(row, n, message)), "{message}: {told:?}");
    has(
        2,
        449,
        "Sprints the project does not have were left out: “Week 01”, “Week 02”, “Week 03”, “Week 04”, “Week 05” and 12 more.",
    );
    has(
        2,
        449,
        "People who are not members were left out: “Guest 1”, “Guest 0”.",
    );
    has(
        8,
        0,
        "Components the project does not have were left out: “Quay”.",
    );
}
