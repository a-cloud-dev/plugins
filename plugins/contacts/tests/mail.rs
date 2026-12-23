use crate::kit::Kit;
use acloud::mail::Draft;
use acloud::serde_json::{Value, json};

fn writes(kit: &mut Kit, to: &[&str], subject: &str) {
    kit.app
        .run(|| {
            let mut draft = Draft::from("1@example.org").subject(subject).text("Hello");
            for one in to {
                draft = draft.to(*one);
            }
            draft.send(subject)
        })
        .expect("the mail leaves");
    kit.app.stand_ins().mail.send_waiting();
}

fn people(kit: &mut Kit, path: &str) -> Vec<(String, u64)> {
    let circle = kit.props(path)["circle"].clone();
    assert_eq!(circle["known"], true);
    let rows = circle["people"].as_array().cloned().unwrap_or_default();
    rows.iter()
        .map(|one| {
            let address = one["address"].as_str().unwrap_or_default().to_owned();
            (address, one["count"].as_u64().unwrap_or_default())
        })
        .collect()
}

fn mira(kit: &mut Kit) -> i64 {
    let emails = json!([
        {"label": "home", "value": "Mira@example.com"},
        {"label": "work", "value": "mira.holm@example.net"},
    ]);
    kit.create(json!({"name": "Mira Holm", "given": "Mira", "family": "Holm", "emails": emails}))
}

#[test]
fn who_one_writes_to_is_frequent_or_another_contact() {
    let mut kit = Kit::start();
    let id = mira(&mut kit);
    writes(&mut kit, &["mira@example.com", "tom@example.com"], "Tide");
    writes(&mut kit, &["mira.holm@example.net"], "Boat");
    kit.app
        .stand_ins()
        .mail
        .receive("1", "news@example.com", "Offers", "Buy");
    let often = kit.props("/often")["circle"]["people"].clone();
    assert_eq!(often[0]["contact"], id);
    assert_eq!(often[0]["name"], "Mira Holm");
    assert_eq!(often[0]["count"], 2);
    assert_eq!(often.as_array().map(Vec::len), Some(1));
    assert_eq!(
        people(&mut kit, "/others"),
        [("tom@example.com".to_owned(), 1)]
    );
    kit.post("/many", json!({"text": "Tom Berg <tom@example.com>"}));
    assert!(people(&mut kit, "/others").is_empty());
    assert_eq!(people(&mut kit, "/often").len(), 2);
}

#[test]
fn the_last_mails_with_a_person_are_found_and_stay_with_their_owner() {
    let mut kit = Kit::start();
    let id = mira(&mut kit);
    writes(&mut kit, &["mira.holm@example.net"], "Boat");
    kit.app
        .stand_ins()
        .mail
        .receive("1", "mira@example.com", "Re: Tide", "At noon");
    kit.app
        .stand_ins()
        .mail
        .receive("1", "tom@example.com", "Rope", "Red");
    let subjects = |found: &Value| {
        let rows = found.as_array().cloned().unwrap_or_default();
        let mut all: Vec<String> = rows
            .iter()
            .map(|one| one["subject"].as_str().unwrap_or_default().to_owned())
            .collect();
        all.sort();
        all
    };
    let found = kit.data(&format!("/c/{id}/mail"))["letters"].clone();
    assert_eq!(subjects(&found), ["Boat", "Re: Tide"]);
    let other = kit.ben().get(&format!("/c/{id}/mail"));
    assert_eq!(other, acloud::pages::Answer::NotFound);
}

#[test]
fn a_label_gives_the_addresses_of_its_contacts_only() {
    let mut kit = Kit::start();
    let id = mira(&mut kit);
    kit.post("/many", json!({"text": "Tom Berg <tom@example.com>"}));
    kit.put("/labels/apply", json!({"ids": [id], "add": ["Choir"]}));
    assert_eq!(
        kit.data("/addresses?label=Choir"),
        json!(["Mira@example.com"])
    );
    let tom = kit.id("Tom Berg");
    let both = format!("/addresses?ids={id},{tom}");
    assert_eq!(
        kit.data(&both),
        json!(["Mira@example.com", "tom@example.com"])
    );
    assert_eq!(kit.ben().data(&both), json!([]));
}

#[test]
fn an_address_missing_at_a_saved_contact_is_suggested_added_and_dismissed() {
    let mut kit = Kit::start();
    let id = mira(&mut kit);
    let to = |address: &str| format!("Holm Mira <{address}>");
    let (first, second) = ("mira@boat.example", "mira@choir.example");
    writes(&mut kit, &[&to(first), &to(second)], "Tide");
    let suits = |kit: &mut Kit| {
        let people = kit.props("/others")["circle"]["people"].clone();
        let rows = people.as_array().cloned().unwrap_or_default();
        let mut found: Vec<(String, Value)> = rows
            .iter()
            .map(|one| {
                let address = one["address"].as_str().unwrap_or_default();
                (address.to_owned(), one["suits"]["id"].clone())
            })
            .collect();
        found.sort_by(|a, b| a.0.cmp(&b.0));
        found
    };
    let both = [
        (first.to_owned(), json!(id)),
        (second.to_owned(), json!(id)),
    ];
    assert_eq!(suits(&mut kit), both);
    let detail = |address: &str| json!({"id": id, "address": address});
    assert_eq!(
        kit.ben().post("/details", detail(first)),
        acloud::pages::Answer::Denied
    );
    kit.ada().post("/details", detail(first));
    kit.post("/details/dismiss", detail(second));
    assert_eq!(suits(&mut kit), [(second.to_owned(), Value::Null)]);
    let emails = kit.person(id)["fields"]["emails"].clone();
    assert_eq!(emails[2], json!({"label": "other", "value": first}));
    assert_eq!(emails.as_array().map(Vec::len), Some(3));
}

#[test]
fn a_number_under_a_mail_of_a_person_is_suggested_added_and_dismissed() {
    let mut kit = Kit::start();
    let id = mira(&mut kit);
    let receive = |kit: &mut Kit, from: &str, text: &str| {
        kit.app.stand_ins().mail.receive("1", from, "Tide", text);
    };
    receive(
        &mut kit,
        "mira@example.com",
        "Hello\n\nMira\nMobile: +49 1555 0012345\nTel. 030 5550 1234",
    );
    receive(
        &mut kit,
        "tom@example.com",
        "To mira@example.com\nMobile: +49 1555 0077777",
    );
    let path = format!("/c/{id}/mail");
    let numbers = kit.data(&path)["numbers"].clone();
    assert_eq!(
        numbers,
        json!([{"label": "mobile", "value": "+49 1555 0012345"}, {"label": "work", "value": "030 5550 1234"}])
    );
    kit.post(
        "/details",
        json!({"id": id, "address": "+49 1555 0012345", "label": "mobile"}),
    );
    assert_eq!(
        kit.person(id)["fields"]["phones"],
        json!([{"label": "mobile", "value": "+49 1555 0012345"}])
    );
    kit.post(
        "/details/dismiss",
        json!({"id": id, "address": "030 5550 1234"}),
    );
    assert_eq!(kit.data(&path)["numbers"], json!([]));
}
