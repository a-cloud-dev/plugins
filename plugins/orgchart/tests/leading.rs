use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use postgres::{Config, NoTls};

use crate::kit::{Kit, holder, reason, value};

struct Part {
    kit: Kit,
    top: i64,
    ben: i64,
    under: i64,
    beside: i64,
    other: i64,
}

fn part() -> Part {
    let mut kit = Kit::start();
    let top = kit.person("Mara Lindqvist", "Director", None);
    let ben = kit.account("2", "Lead Mechanics", Some(top));
    let under = kit.person("Omar Haddad", "Engineer", Some(ben));
    let beside = kit.person("Selma Aydin", "Engineer", Some(ben));
    let other = kit.person("Elif Yildirim", "Head of Sales", Some(top));
    kit.settle(true, true, &[]);
    kit.ben();
    Part {
        kit,
        top,
        ben,
        under,
        beside,
        other,
    }
}

impl Part {
    #[track_caller]
    fn refused(&mut self, seat: i64, patch: Value) {
        reason(self.kit.change(seat, patch));
    }

    fn held(&mut self, seat: i64) -> Value {
        self.kit.card(seat)["holders"].clone()
    }
}

#[test]
fn a_lead_corrects_phone_place_and_order_in_their_part() {
    let mut at = part();
    let mut held = at.held(at.under);
    held[0]["phone"] = json!("12 34");
    held[0]["place"] = json!("Kiel");
    at.kit.changed(at.under, json!({"holders": held}));
    assert_eq!(at.kit.card(at.under)["holders"][0]["phone"], "12 34");
    at.kit.changed(at.under, json!({"lead": at.beside}));
    assert_eq!(at.kit.named("Omar Haddad").lead, Some(at.beside));
    at.kit.changed(
        at.under,
        json!({"lead": at.ben, "deputy": at.beside, "second": at.beside}),
    );
}

#[test]
fn a_lead_gives_nobody_a_position_title_department_or_role() {
    let mut at = part();
    let mut account = holder("");
    account["person"] = json!("3");
    let held = at.held(at.under);
    let mut renamed = held.clone();
    renamed[0]["name"] = json!("Somebody Else");
    let mut addressed = held.clone();
    addressed[0]["address"] = json!("ben.cole@example.org");
    for patch in [
        json!({"title": "Senior"}),
        json!({"department": "Board"}),
        json!({"roles": ["May order"]}),
        json!({"holders": [account]}),
        json!({"holders": [holder("Till Horvat")]}),
        json!({"holders": []}),
        json!({"holders": renamed}),
        json!({"holders": addressed}),
    ] {
        at.refused(at.under, patch);
    }
    let path = at.kit.at("/seats");
    let input = json!({"patch": {"title": "Trainee", "lead": at.under}});
    reason(at.kit.post(&path, input));
    let path = at.kit.at(&format!("/seats/{}", at.under));
    reason(at.kit.delete(&path, json!({})));
}

#[test]
fn a_lead_reaches_nothing_outside_their_part() {
    let mut at = part();
    at.refused(at.other, json!({"place": "Kiel"}));
    at.refused(at.ben, json!({"place": "Kiel"}));
    at.refused(at.under, json!({"lead": at.other}));
    at.refused(at.under, json!({"lead": 0}));
    at.refused(at.other, json!({"lead": at.ben}));
    for field in ["second", "deputy"] {
        at.refused(at.under, json!({field: at.other}));
        at.refused(at.under, json!({field: at.top}));
    }
}

#[test]
fn a_lead_undoes_nothing_they_could_not_do() {
    let mut at = part();
    let step = at.kit.ada().changed(at.under, json!({"title": "Senior"}));
    reason(at.kit.ben().undo(&step));
    assert_eq!(at.kit.named("Omar Haddad").title, "Senior");
}

#[test]
fn a_lead_sees_the_changes_of_their_own_part_only() {
    let mut at = part();
    at.kit.ada().changed(at.under, json!({"title": "Senior"}));
    at.kit.changed(at.other, json!({"title": "Secret plan"}));
    at.kit.import(
        "all.csv",
        b"name,place\nOmar Haddad,Kiel\nElif Yildirim,Bonn\n",
    );
    let path = at.kit.at("/changes");
    let shown = at.kit.ben().props(&path);
    let steps = shown["steps"]["steps"].as_array().expect("steps").clone();
    let text = shown["steps"].to_string();
    assert!(text.contains("Senior") && text.contains("Kiel"), "{text}");
    assert!(!text.contains("Secret") && !text.contains("Bonn"), "{text}");
    assert_eq!(steps[0]["count"], 1);
    assert_eq!(at.kit.cleo().get(&path), Answer::NotFound);
    assert_eq!(
        at.kit.get(&format!("{path}/earlier?before=99999")),
        Answer::NotFound
    );
}

#[test]
fn a_right_taken_away_while_waiting_counts() {
    let mut at = part();
    let mut place: Config = std::env::var("DATABASE_URL")
        .expect("a database")
        .parse()
        .expect("an address");
    place.dbname(at.kit.app.database_name());
    let chart = at.kit.chart;
    let mut taker = place.connect(NoTls).expect("a second connection");
    taker
        .batch_execute(&format!(
            "BEGIN; UPDATE chart SET leads_edit = false WHERE id = {chart}"
        ))
        .expect("the switch is turned off");
    let waits = std::thread::spawn(move || {
        let mut watcher = place.connect(NoTls).expect("a third connection");
        let asked = "SELECT count(*) FROM pg_stat_activity WHERE wait_event_type = 'Lock'
            AND datname = current_database()";
        while watcher
            .query_one(asked, &[])
            .expect("asked")
            .get::<_, i64>(0)
            == 0
        {
            std::thread::yield_now();
        }
        taker.batch_execute("COMMIT").expect("committed");
    });
    let answer = at.kit.change(at.under, json!({"lead": at.beside}));
    waits.join().expect("the other side is done");
    reason(answer);
    assert_eq!(at.kit.named("Omar Haddad").lead, Some(at.ben));
}

#[test]
fn a_waiting_change_is_called_off_by_its_author_or_an_editor() {
    let mut at = part();
    let path = at.kit.at(&format!("/seats/{}", at.under));
    let plan = json!({"patch": {"lead": at.beside}, "day": "2199-01-01"});
    let row = |answer: Answer| value(answer)["planned"].as_i64().expect("a plan");
    let of_ada = row(at.kit.ada().put(&path, plan.clone()));
    let of_ben = row(at.kit.ben().put(&path, plan));
    let [ada, ben] = [of_ada, of_ben].map(|id| at.kit.at(&format!("/planned/{id}")));
    reason(at.kit.delete(&ada, json!({})));
    assert_eq!(at.kit.delete(&ben, json!({})), Answer::Done);
    assert_eq!(at.kit.ada().delete(&ada, json!({})), Answer::Done);
}
