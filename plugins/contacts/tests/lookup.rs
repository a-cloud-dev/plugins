use crate::kit::{Kit, Right, card};
use acloud::ErrorKind;
use acloud::serde_json::json;
use contacts::api::api;

fn found(kit: &mut Kit, words: &str) -> Vec<(String, String)> {
    let words = words.to_owned();
    let people = kit.app.run(|| api::find(words, 10)).expect("people");
    people
        .into_iter()
        .map(|one| (one.name, one.address))
        .collect()
}

fn addresses(kit: &mut Kit, words: &str) -> Vec<String> {
    found(kit, words).into_iter().map(|one| one.1).collect()
}

fn known(kit: &mut Kit, asked: &[&str]) -> Vec<String> {
    let asked = asked.iter().map(|one| (*one).to_owned()).collect();
    kit.app.run(|| api::known(asked)).expect("addresses")
}

fn person(name: &str, addresses: &[&str]) -> acloud::serde_json::Value {
    let (given, family) = name.split_once(' ').unwrap_or((name, ""));
    let emails: Vec<_> = addresses
        .iter()
        .map(|one| json!({"label": "home", "value": one}))
        .collect();
    json!({"name": name, "given": given, "family": family, "emails": emails})
}

#[test]
fn other_plugins_find_people_with_every_address_best_first() {
    let mut kit = Kit::start();
    kit.create(person(
        "Mira Holm",
        &["Mira@Example.com", "holm@example.net"],
    ));
    kit.create(person("Jörg Miró", &["jm@example.com"]));
    kit.create(person("Tom Berg", &["admiral@example.com"]));
    kit.create(person("Mira Nomail", &[]));
    kit.create(person("Mira Twice", &["MIRA@example.com"]));
    assert_eq!(
        addresses(&mut kit, "mir"),
        [
            "Mira@Example.com",
            "holm@example.net",
            "jm@example.com",
            "admiral@example.com"
        ]
    );
    assert_eq!(
        found(&mut kit, "jorg"),
        [("Jörg Miró".to_owned(), "jm@example.com".to_owned())]
    );
    assert_eq!(
        addresses(&mut kit, "holm mira"),
        ["Mira@Example.com", "holm@example.net"]
    );
    assert_eq!(addresses(&mut kit, "holm@")[0], "holm@example.net");
    assert!(found(&mut kit, "  ").is_empty() && found(&mut kit, "nobody").is_empty());
    let lines: Vec<String> = (0..70).map(|n| format!("Ada{n} Miller")).collect();
    let many = lines
        .iter()
        .map(|name| format!("{name} <{}@example.org>", name.replace(' ', ".")));
    kit.post(
        "/many",
        json!({"text": many.collect::<Vec<_>>().join("\n")}),
    );
    assert_eq!(addresses(&mut kit, "mir")[0], "Mira@Example.com");
    assert_eq!(addresses(&mut kit, "mi")[0], "Mira@Example.com");
    let two = kit.app.run(|| api::find("mir".to_owned(), 2));
    assert_eq!(two.expect("people").len(), 2);
}

#[test]
fn other_plugins_learn_which_addresses_stand_in_a_book() {
    let mut kit = Kit::start();
    kit.create(person(
        "Mira Holm",
        &["Mira@Example.com", "holm@example.net"],
    ));
    kit.create(person("Jo Moller", &["m\u{f6}ller@example.com"]));
    let asked = [
        "mira@example.com",
        "HOLM@example.net",
        "moller@example.com",
        "tom@example.com",
        "",
    ];
    assert_eq!(
        known(&mut kit, &asked),
        ["mira@example.com", "HOLM@example.net"]
    );
    assert!(known(&mut kit, &[]).is_empty());
    let many = vec!["a@example.com".to_owned(); 51];
    let refused = kit.app.run(|| api::known(many)).map(drop);
    assert_eq!(refused.map_err(|e| e.kind()), Err(ErrorKind::Invalid));
}

#[test]
fn other_plugins_see_only_what_the_person_may_see() {
    let mut kit = Kit::start();
    kit.create(person("Mira Holm", &["mira@example.com"]));
    let secret = "EMAIL:secret@example.com\nCLASS:PRIVATE";
    kit.phone_adds("s1", &card("s1", "Mira Secret", secret));
    let book = kit.book();
    assert_eq!(addresses(&mut kit, "mira").len(), 2);
    assert!(addresses(kit.ben(), "mira").is_empty());
    assert!(known(kit.ben(), &["mira@example.com"]).is_empty());
    let share = kit.ada().share(&book, "2", Right::View);
    assert_eq!(addresses(kit.ben(), "mira"), ["mira@example.com"]);
    let both = ["mira@example.com", "secret@example.com"];
    assert_eq!(known(kit.ben(), &both), ["mira@example.com"]);
    kit.ada()
        .delete(&format!("/books/{book}/shares/{share}"), json!({}));
    assert!(addresses(kit.ben(), "mira").is_empty());
}

#[test]
fn a_card_from_a_phone_is_found_before_contacts_was_ever_opened() {
    let mut kit = Kit::start();
    kit.phone_adds("p1", &card("p1", "Lina Wolf", "EMAIL:lina@example.com"));
    assert_eq!(addresses(&mut kit, "lina"), ["lina@example.com"]);
    kit.phone_adds("p2", &card("p2", "Linus Falk", "EMAIL:linus@example.com"));
    assert_eq!(known(&mut kit, &["linus@example.com"]).len(), 1);
}

#[test]
fn whom_one_writes_to_is_suggested_first_saved_or_not() {
    let mut kit = Kit::start();
    kit.create(person("Mira Adler", &["adler@example.com"]));
    kit.create(person("Mira Holm", &["Holm@Example.com"]));
    let mut wrote = |name: &str, address: &str| {
        let (name, address) = (name.to_owned(), address.to_owned());
        let to = vec![api::Person { name, address }];
        kit.app.run(|| api::wrote(to)).expect("noted");
    };
    for _ in 0..3 {
        wrote("Holm, M.", "holm@example.com");
    }
    wrote("Mira Zimmer", "zimmer@example.net");
    wrote("", "tom@example.net");
    assert_eq!(
        addresses(&mut kit, "mira"),
        [
            "Holm@Example.com",
            "zimmer@example.net",
            "adler@example.com"
        ]
    );
    assert_eq!(addresses(&mut kit, "tom"), ["tom@example.net"]);
    let first = found(&mut kit, "").remove(0);
    assert_eq!(
        first,
        ("Mira Holm".to_owned(), "holm@example.com".to_owned())
    );
    assert_eq!(found(&mut kit, "").len(), 3);
    assert!(found(kit.ben(), "").is_empty() && found(kit.ben(), "tom").is_empty());
}
