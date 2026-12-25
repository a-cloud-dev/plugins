use crate::kit::Kit;
use acloud::Result;
use acloud::serde_json::{Value, json};
use contacts::api::api::{self, Person};

fn wrote(kit: &mut Kit, to: &[(&str, &str)]) -> Result<()> {
    let to = to.iter().map(|(name, address)| Person {
        name: (*name).to_owned(),
        address: (*address).to_owned(),
    });
    let to = to.collect();
    kit.app.run(|| api::wrote(to))
}

fn heard(kit: &mut Kit, from: &str, text: &str) {
    let told = kit.app.run(|| api::heard(from.to_owned(), text.to_owned()));
    told.expect("a mail is heard of");
}

fn people(kit: &mut Kit, path: &str) -> Vec<(String, u64)> {
    let circle = kit.props(path)["circle"].clone();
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
    let both = [("Mira", "MIRA@example.com"), ("", "tom@example.com")];
    assert_eq!(kit.props("/")["frame"]["has_written"], false);
    wrote(&mut kit, &both).expect("told");
    assert_eq!(kit.props("/")["frame"]["has_written"], true);
    wrote(
        &mut kit,
        &[("", "mira.holm@example.net"), ("Odd", "no address")],
    )
    .expect("told");
    heard(&mut kit, "news@example.com", "Call +49 1555 0012345");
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
    kit.ben();
    assert!(people(&mut kit, "/others").is_empty());
    assert!(people(&mut kit, "/often").is_empty());
    kit.ada();
    let crowd = vec![("", "tom@example.com"); 501];
    assert!(wrote(&mut kit, &crowd).is_err());
}

#[test]
fn a_name_once_known_stays_and_the_most_written_to_come_first() {
    let mut kit = Kit::start();
    wrote(&mut kit, &[("Tom Berg", "tom@example.com")]).expect("told");
    wrote(
        &mut kit,
        &[("", "tom@example.com"), ("Lina", "lina@example.com")],
    )
    .expect("told");
    let shown = kit.props("/others")["circle"]["people"].clone();
    let row = |at: usize| (shown[at]["name"].clone(), shown[at]["count"].clone());
    assert_eq!(row(0), (json!("Tom Berg"), json!(2)));
    assert_eq!(row(1), (json!("Lina"), json!(1)));
}

#[test]
fn who_has_no_name_yet_is_shown_by_the_name_they_would_be_saved_under() {
    let mut kit = Kit::start();
    wrote(&mut kit, &[("", "tom_van.berg@example.com")]).expect("told");
    let shown = kit.props("/others")["circle"]["people"].clone();
    assert_eq!(shown[0]["name"], "Tom Van Berg");
    kit.post("/many", json!({"text": " <tom_van.berg@example.com>"}));
    assert!(people(&mut kit, "/others").is_empty());
    assert!(kit.id("Tom Van Berg") > 0);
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
    let (first, second) = ("mira@boat.example", "mira@choir.example");
    wrote(&mut kit, &[("Holm Mira", first), ("Holm Mira", second)]).expect("told");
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
    heard(
        &mut kit,
        "mira@example.com",
        "Hello\n\nMira\nMobile: +49 1555 0012345\nTel. 030 5550 1234",
    );
    heard(
        &mut kit,
        "tom@example.com",
        "To mira@example.com\nMobile: +49 1555 0077777",
    );
    let path = format!("/c/{id}/numbers");
    let numbers = kit.data(&path);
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
    assert_eq!(kit.data(&path), json!([]));
    heard(&mut kit, "mira@example.com", "Short, without a number");
    heard(&mut kit, "MIRA@example.com", "Mira\nTel. 030 5550 7777");
    assert_eq!(
        kit.data(&path),
        json!([{"label": "work", "value": "030 5550 7777"}])
    );
    let other = kit.ben().get(&path);
    assert_eq!(other, acloud::pages::Answer::NotFound);
}
