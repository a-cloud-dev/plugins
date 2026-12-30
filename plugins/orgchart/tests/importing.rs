use acloud::pages::Answer;
use acloud::serde_json::json;

use crate::kit::{COMPANY, Kit, WORKBOOK, holder, reason};

#[test]
fn a_company_of_sixty_is_shown_first_and_then_taken() {
    let mut kit = Kit::start();
    let path = kit.bring("company.csv", COMPANY);
    let preview = kit.preview(&path);
    assert_eq!(
        (&preview["rows"], &preview["added_count"]),
        (&json!(60), &json!(60))
    );
    assert_eq!(preview["problems"], json!([]));
    assert_eq!(kit.places().len(), 0);
    assert_eq!(kit.post(&path, json!({})), Answer::Redirect(path.clone()));
    let all = kit.places();
    assert_eq!(all.len(), 60);
    assert_eq!(
        (all[0].name.as_str(), all[6].name.as_str()),
        ("Mara Lindqvist", "Hanna Petersen")
    );
    assert_eq!(all.iter().filter(|one| one.lead.is_none()).count(), 1);
    assert_eq!(all.iter().filter(|one| one.name.is_empty()).count(), 2);
    assert_eq!(
        kit.lead_of("Omar Haddad").as_deref(),
        Some("Jonas Barkholt")
    );
    let done = kit.preview(&path);
    assert_eq!((&done["taken"], &done["rows"]), (&json!(60), &json!(0)));
    kit.post(&path, json!({}));
    assert_eq!(kit.preview(&path), done);
}

#[test]
fn the_same_file_again_changes_nothing() {
    let mut kit = Kit::start();
    kit.import("company.csv", COMPANY);
    let before = kit.places();
    let path = kit.bring("company.csv", COMPANY);
    let preview = kit.preview(&path);
    assert_eq!(preview["same_count"], 60);
    assert_eq!(
        (&preview["added_count"], &preview["changed_count"]),
        (&json!(0), &json!(0))
    );
    kit.post(&path, json!({}));
    assert_eq!(kit.places(), before);
}

#[test]
fn a_german_workbook_says_the_same_as_the_english_list() {
    let mut kit = Kit::start();
    kit.import("company.csv", COMPANY);
    let path = kit.bring("firma.xlsx", WORKBOOK);
    let preview = kit.preview(&path);
    assert_eq!(preview["changed"], json!([]));
    assert_eq!(preview["same_count"], 60);
}

#[test]
fn an_import_says_what_changes_and_is_taken_back_whole() {
    let mut kit = Kit::start();
    kit.import("company.csv", COMPANY);
    let before = kit.places();
    let list = "E-Mail;Name;Position;Vorgesetzter\r\nomar.haddad@example.org;Omar Haddad;Schichtleiter;Elif Yildirim\r\nneu@example.org;Neu Person;Fahrer;Omar Haddad\r\n";
    let path = kit.bring("neu.csv", list.as_bytes());
    let preview = kit.preview(&path);
    assert_eq!(preview["added"][0]["label"], "Neu Person");
    assert_eq!(
        preview["changed"][0]["differences"],
        json!([
            {"field": "title", "before": "Lead Early Shift", "after": "Schichtleiter"},
            {"field": "lead", "before": "Jonas Barkholt", "after": "Elif Yildirim"}
        ])
    );
    let step = kit.import("neu.csv", list.as_bytes());
    assert_eq!(kit.named("Omar Haddad").department, "Production");
    assert_eq!(kit.places().len(), 61);
    assert_eq!(kit.undo(&step), Answer::Done);
    assert_eq!(kit.places(), before);
}

#[test]
fn problems_are_named_with_their_row_and_the_rest_is_taken() {
    let mut kit = Kit::start();
    let list = "Name,Email,Reports to,Start date\nA One,a@example.org,b@example.org,2020-13-01\nB Two,b@example.org,a@example.org,\nC Three,c@example.org,nobody@example.org,\nD Four,d@example.org,D Four,\nA Again,a@example.org,,\nSam,s1@example.org,,\nSam,s2@example.org,,\nE Five,e@example.org,Sam,\n";
    let path = kit.bring("a.csv", list.as_bytes());
    let preview = kit.preview(&path);
    let problems = preview["problems"].as_array().cloned().unwrap_or_default();
    let kinds: Vec<(i64, &str)> = problems
        .iter()
        .map(|one| {
            (
                one["line"].as_i64().unwrap_or(0),
                one["kind"].as_str().unwrap_or(""),
            )
        })
        .collect();
    assert_eq!(
        kinds,
        [
            (2, "day"),
            (2, "circle"),
            (3, "circle"),
            (4, "unknown"),
            (5, "self"),
            (6, "twice"),
            (9, "several")
        ]
    );
    assert_eq!(kit.post(&path, json!({})), Answer::Redirect(path.clone()));
    assert_eq!(kit.places().len(), 7);
}

#[test]
fn an_address_of_an_account_brings_the_account() {
    let mut kit = Kit::start();
    let list = "Vorname,Nachname,E-Mail,Rolle\nBenjamin,Cole,BEN.COLE@example.org,Mechaniker\n";
    kit.import("a.csv", list.as_bytes());
    let seat = kit.named("Ben Cole").id;
    assert_eq!(kit.card(seat)["holders"][0]["person"], "2");
    assert_eq!(kit.card(seat)["title"], "Mechaniker");
    let path = kit.bring("a.csv", list.as_bytes());
    assert_eq!(kit.preview(&path)["same_count"], 1);
}

#[test]
fn old_encodings_and_numbers_as_leads_are_read() {
    let mut kit = Kit::start();
    let list = b"Personalnummer;Name;Vorgesetzten-ID;Ort;Eintritt\n7;J\xfcrgen K\xe4fer;;K\xf6ln;01.02.2020\n8;Ida Thorsen;7;;\n";
    kit.import("alt.csv", list);
    assert_eq!(kit.lead_of("Ida Thorsen").as_deref(), Some("Jürgen Käfer"));
    let top = kit.named("Jürgen Käfer");
    assert_eq!(top.place, "Köln");
    assert_eq!(kit.card(top.id)["holders"][0]["since"], "2020-02-01");
}

#[test]
fn what_is_no_list_is_refused_in_words() {
    let mut kit = Kit::start();
    let path = kit.at("/import");
    let mut why = |name: &str, content: &[u8]| {
        kit.app.stand_ins().attach(name, "text/csv", content);
        reason(kit.post(&path, json!({})))
    };
    assert!(why("a.csv", b"red,green\n1,2\n").contains("has to be the name"));
    assert!(why("a.xlsx", b"PK\x03\x04 broken").contains("neither a CSV nor an Excel"));
    assert!(why("empty.csv", b"").contains("has to be the name"));
    let long = format!("name\n{}", "a\n".repeat(10_001));
    assert!(why("long.csv", long.as_bytes()).contains("6,000 rows"));
}

#[test]
fn a_file_left_lying_is_let_go_after_a_day() {
    let mut kit = Kit::start();
    let path = kit.bring("company.csv", COMPANY);
    kit.app.run_job("tidy", "").expect("the job runs");
    assert_eq!(kit.ada().preview(&path)["rows"], 60);
    let aged = kit.app.run(|| {
        acloud::db::statement(r#"UPDATE "import" SET "made_at" = now() - interval '2 days'"#)
            .execute()
    });
    aged.expect("aged");
    kit.app.run_job("tidy", "").expect("the job runs");
    assert_eq!(kit.ada().get(&path), Answer::NotFound);
}

#[test]
fn a_workbook_is_read_once_and_kept_as_a_plain_table() {
    let mut kit = Kit::start();
    kit.bring("firma.xlsx", WORKBOOK);
    let kept: acloud::Result<Vec<u8>> = kit.app.run(|| {
        let row: Option<(String,)> =
            acloud::db::statement(r#"SELECT "blob" FROM "import""#).one()?;
        acloud::blobs::get(&row.unwrap_or_default().0)?.bytes()
    });
    let kept = kept.expect("the table");
    assert!(!kept.starts_with(b"PK") && kept.contains(&b','));
}

#[test]
fn a_row_never_lands_on_another_account_of_the_same_name() {
    let mut kit = Kit::start();
    let seat = kit.account("2", "Mechanic", None);
    kit.app.stand_ins().add_person("5", "Ben Cole");
    kit.app
        .stand_ins()
        .confirm_address("5", "other.cole@example.org");
    kit.import(
        "a.csv",
        b"name,email,title\nBen Cole,other.cole@example.org,Driver\nBen Cole,third.cole@example.org,Cook\n",
    );
    let card = kit.card(seat);
    assert_eq!(
        (&card["title"], &card["holders"][0]["person"]),
        (&json!("Mechanic"), &json!("2"))
    );
    let titles: Vec<String> = kit.places().into_iter().map(|one| one.title).collect();
    assert_eq!(titles, ["Mechanic", "Driver", "Cook"]);
}

#[test]
fn an_address_typed_by_hand_does_not_hand_a_position_to_its_true_owner() {
    let mut kit = Kit::start();
    let mut one = holder("");
    one["person"] = json!("3");
    one["address"] = json!("ben.cole@example.org");
    let seat = kit.add(json!({"title": "Clerk", "holders": [one]}));
    kit.import(
        "a.csv",
        b"name,email,title\nBen Cole,ben.cole@example.org,Driver\n",
    );
    assert_eq!(kit.card(seat)["holders"][0]["person"], "3");
    assert_eq!(kit.named("Ben Cole").title, "Driver");
}

#[test]
fn open_positions_are_matched_one_to_one() {
    let mut kit = Kit::start();
    let list = b"name,title,department\n,Clerk,Sales\n,Clerk,Sales\n,Clerk,Sales\n";
    kit.import("a.csv", list);
    assert_eq!(kit.places().len(), 3);
    let path = kit.bring("a.csv", list);
    let preview = kit.preview(&path);
    assert_eq!(
        (&preview["same_count"], &preview["problem_count"]),
        (&json!(3), &json!(0))
    );
}

#[test]
fn somebody_who_left_does_not_come_back_beside_their_old_position() {
    let mut kit = Kit::start();
    let list =
        b"name,email,title,department\nBen Cole,ben.cole@example.org,Clerk,Sales\n,,Clerk,Sales\n";
    kit.import("a.csv", list);
    let seat = kit.named("Ben Cole").id;
    kit.changed(seat, json!({"holders": []}));
    kit.import("a.csv", list);
    let all = kit.places();
    assert_eq!(all.len(), 2);
    assert_eq!(all.iter().filter(|one| one.name == "Ben Cole").count(), 1);
}

const BEN: &[u8] =
    b"name,email,title,phone\nBen Cole,b.cole@elsewhere.example,Head of Store,12 34\n";

#[test]
fn an_account_added_by_hand_is_named_before_it_is_doubled() {
    let mut kit = Kit::start();
    let seat = kit.account("2", "Store", None);
    let path = kit.bring("list.csv", BEN);
    let preview = kit.preview(&path);
    assert_eq!(preview["added_count"], 1);
    let double = &preview["doubles"][0];
    assert_eq!(
        (
            &double["line"],
            &double["name"],
            &double["title"],
            &double["joined"]
        ),
        (
            &json!(2),
            &json!("Ben Cole"),
            &json!("Store"),
            &json!(false)
        )
    );
    let same = format!("{path}/same");
    let joined = kit.put(&same, json!({"line": 2, "joined": true}));
    assert_eq!(joined, Answer::Redirect(path.clone()));
    let preview = kit.preview(&path);
    assert_eq!(
        (
            &preview["added_count"],
            &preview["changed_count"],
            &preview["doubles"][0]["joined"]
        ),
        (&json!(0), &json!(1), &json!(true))
    );
    kit.post(&path, json!({}));
    let card = kit.card(seat);
    assert_eq!(
        (kit.places().len(), &card["title"]),
        (1, &json!("Head of Store"))
    );
    let held = card["holders"].as_array().expect("people");
    assert_eq!(
        (held.len(), &held[0]["person"], &held[0]["phone"]),
        (1, &json!("2"), &json!("12 34"))
    );
    let again = kit.bring("list.csv", BEN);
    let preview = kit.preview(&again);
    assert_eq!(
        (&preview["same_count"], &preview["doubles"]),
        (&json!(1), &json!([]))
    );
}

#[test]
fn who_is_told_apart_stays_apart() {
    let mut kit = Kit::start();
    kit.account("2", "Store", None);
    let path = kit.bring("list.csv", BEN);
    let same = format!("{path}/same");
    kit.put(&same, json!({"line": null, "joined": true}));
    kit.put(&same, json!({"line": 2, "joined": false}));
    assert_eq!(kit.preview(&path)["added_count"], 1);
    kit.post(&path, json!({}));
    assert_eq!(kit.places().len(), 2);
}

#[test]
fn two_accounts_of_one_name_are_never_offered_as_one() {
    let mut kit = Kit::start();
    kit.app.stand_ins().add_person("5", "Ben Cole");
    kit.app
        .stand_ins()
        .confirm_address("5", "other.ben@example.org");
    kit.account("2", "Store", None);
    let path = kit.bring("list.csv", b"name,email\nBen Cole,other.ben@example.org\n");
    let preview = kit.preview(&path);
    assert_eq!(
        (&preview["added_count"], &preview["doubles"]),
        (&json!(1), &json!([]))
    );
    let line = format!("{path}/same");
    kit.put(&line, json!({"line": 2, "joined": true}));
    assert_eq!(kit.preview(&path)["added_count"], 1);
}

#[test]
fn a_joined_person_who_left_the_chart_meanwhile_is_new_again() {
    let mut kit = Kit::start();
    let seat = kit.account("2", "Store", None);
    let path = kit.bring("list.csv", BEN);
    let same = format!("{path}/same");
    kit.put(&same, json!({"line": 2, "joined": true}));
    kit.changed(seat, json!({"holders": [holder("Emil Strand")]}));
    assert_eq!(kit.preview(&path)["added_count"], 1);
    kit.post(&path, json!({}));
    assert_eq!(kit.named("Emil Strand").title, "Store");
}
