use crate::common::*;
use acloud::serde_json::json;
use calendar::contacts::Person;

const CARA: &str = "cara@outside.example";
const DAN: &str = "dan@outside.example";

#[test]
fn guests_are_offered_from_here_from_mail_and_as_written() {
    let mut w = World::new();

    let here = w.read("/guests?q=ben");
    assert_eq!(
        (&here[0]["kind"], &here[0]["id"]),
        (&json!("user"), &json!(BEN.0))
    );
    let written = w.read(&format!("/guests?q={DAN}"));
    assert_eq!(
        (&written[0]["kind"], &written[0]["address"]),
        (&json!("mail"), &json!(DAN))
    );
    assert!(w.read("/guests?q=dan@").as_array().unwrap().is_empty());
    assert_eq!(w.page("/")["me"]["mail"], "anna@example.org");
}

#[test]
fn guests_from_outside_are_offered_again_only_to_who_invited_them() {
    let mut w = World::new();
    let mut fields = with_guests(&mut w, "Planning", &[CARA]);
    fields["participants"][CARA]["name"] = json!("Cara Moss");
    let calendar = w.own();
    w.create(&calendar, fields.clone(), json!([]));
    fields["participants"][CARA]["name"] = json!(CARA);
    w.create(&calendar, fields, json!([]));
    let found = w.read("/guests?q=CAR");
    assert_eq!(
        (&found[0]["address"], &found[0]["name"]),
        (&json!(CARA), &json!("Cara Moss"))
    );
    assert!(w.sent().iter().all(|mail| mail.to == [CARA]));
    assert!(w.read("/guests?q=%25").as_array().unwrap().is_empty());
    w.act(BEN);
    assert!(w.read("/guests?q=car").as_array().unwrap().is_empty());
}

fn contacts(w: &mut World, found: &'static [(&'static str, &'static str)]) {
    let people = move |(words, _): (String, u32)| {
        assert!(!words.is_empty());
        let all = found.iter().map(|(name, address)| Person {
            name: (*name).to_owned(),
            address: (*address).to_owned(),
        });
        Ok(all.collect::<Vec<_>>())
    };
    w.app.stand_ins().peer("contacts::find", people);
}

#[test]
fn people_from_contacts_are_offered_once_and_whoever_is_here_as_a_person() {
    let mut w = World::new();
    let mut fields = with_guests(&mut w, "Planning", &[CARA]);
    fields["participants"][CARA]["name"] = json!("Cara");
    let calendar = w.own();
    w.create(&calendar, fields, json!([]));
    for (who, address) in [(ANNA, "anna@example.org"), (BEN, "ben@example.org")] {
        w.app.stand_ins().confirm_address(who.0, address);
    }
    contacts(
        &mut w,
        &[
            ("Cara Moss", CARA),
            ("Benny", "ben@example.org"),
            ("Myself", "anna@example.org"),
            ("No address", "nothing"),
        ],
    );

    let found = w.read("/guests?q=car");

    let seen: Vec<(&str, &str)> = found
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (one["kind"].as_str().unwrap(), one["name"].as_str().unwrap()))
        .collect();
    assert_eq!(seen, [("mail", "Cara Moss"), ("user", BEN.1)]);
    assert_eq!(found[1]["id"], BEN.0);
}

#[test]
fn guests_are_offered_without_contacts_too() {
    let mut w = World::new();
    let refuse = |_: (String, u32)| Err::<Vec<Person>, _>(acloud::Error::denied());
    w.app.stand_ins().peer("contacts::find", refuse);
    assert_eq!(w.read("/guests?q=ben")[0]["id"], BEN.0);
}
