use acloud::prelude::Timestamp;

use super::{Address, Fields, Labeled, Node, Patch, apply, fields, new_card, parse};

const PHONE: &str = "BEGIN:VCARD\r\nVERSION:3.0\r\nPRODID:-//Example//Phone 9//EN\r\n\
N:Berg;Ada;Maria;Dr.;\r\nFN:Dr. Ada Maria Berg\r\nORG:Harbour Ltd;Piers;Night\r\n\
item1.EMAIL;type=INTERNET;type=pref:ada@example.org\r\nitem1.X-ABLabel:Boat\r\n\
TEL;type=CELL;type=VOICE;type=pref:+49 170 1234567\r\n\
item2.ADR;type=HOME:;;Quay 1\\, left;Kiel;;24103;Germany\r\nitem2.X-ABADR:de\r\n\
BDAY;X-APPLE-OMIT-YEAR=1604:1604-04-12\r\n\
item3.X-ABDATE;type=pref:2011-09-03\r\nitem3.X-ABLabel:_$!<Anniversary>!$_\r\n\
item4.X-ABRELATEDNAMES;type=pref:Ben\r\nitem4.X-ABLabel:_$!<Spouse>!$_\r\n\
CATEGORIES:Crew,starred\r\nX-SOCIALPROFILE;type=mastodon:https://social.example/ada\r\n\
NOTE:first line\\nsecond\\; line that is long enough to be folded over more than\r\n  one line\r\n\
UID:one\r\nEND:VCARD\r\n";

fn card() -> Node {
    parse(PHONE).expect("a card")
}

fn now() -> Timestamp {
    Timestamp::from_unix_seconds(1_800_000_000)
}

fn lines_gone(before: &str, after: &str) -> Vec<String> {
    let kept: Vec<&str> = after.lines().collect();
    let gone = before.lines().filter(|line| !kept.contains(line));
    gone.map(str::to_owned).collect()
}

#[test]
fn a_card_of_a_phone_is_understood() {
    let found = fields(&card());
    assert_eq!(found.given, "Ada");
    assert_eq!(found.department, "Piers");
    assert_eq!(found.emails, [Labeled::new("Boat", "ada@example.org")]);
    assert_eq!(found.phones, [Labeled::new("mobile", "+49 170 1234567")]);
    assert_eq!(found.addresses[0].street, "Quay 1, left");
    assert_eq!(found.birthday, "--04-12");
    assert_eq!(found.dates, [Labeled::new("anniversary", "2011-09-03")]);
    assert_eq!(found.relations, [Labeled::new("spouse", "Ben")]);
    assert_eq!(found.labels, ["Crew"]);
    assert!(found.starred);
    assert!(found.notes.starts_with("first line\nsecond; line"));
}

#[test]
fn a_card_is_written_as_it_was_read() {
    assert_eq!(card().render(), PHONE);
}

#[test]
fn saving_all_fields_again_changes_nothing_but_the_stamp() {
    let mut node = card();
    let same = fields(&node);
    apply(&mut node, same.into(), now()).expect("saved");
    assert_eq!(lines_gone(PHONE, &node.render()), Vec::<String>::new());
}

#[test]
fn a_change_touches_only_its_own_line() {
    let mut node = card();
    let patch = Patch {
        phones: Some(vec![
            Labeled::new("mobile", "+49 170 1234567"),
            Labeled::new("Sea radio", "4711"),
        ]),
        ..Patch::default()
    };
    apply(&mut node, patch, now()).expect("saved");
    let written = node.render();
    assert_eq!(lines_gone(PHONE, &written), Vec::<String>::new());
    let again = fields(&parse(&written).expect("a card"));
    assert_eq!(again.phones[1], Labeled::new("Sea radio", "4711"));
}

#[test]
fn a_new_first_value_really_comes_first() {
    let mut node = card();
    let wanted = vec![
        Labeled::new("work", "+49 431 1"),
        Labeled::new("mobile", "+49 170 1234567"),
    ];
    let patch = Patch {
        phones: Some(wanted.clone()),
        ..Patch::default()
    };
    apply(&mut node, patch, now()).expect("saved");
    assert_eq!(fields(&node).phones, wanted);
}

#[test]
fn a_new_name_changes_the_shown_name_and_keeps_the_third_unit() {
    let mut node = card();
    let patch = Patch {
        family: Some("Holm".to_owned()),
        company: Some("Pilots".to_owned()),
        ..Patch::default()
    };
    apply(&mut node, patch, now()).expect("saved");
    let written = node.render();
    assert!(written.contains("FN:Dr. Ada Maria Holm\r\n"));
    assert!(written.contains("ORG:Pilots;Piers;Night\r\n"));
}

#[test]
fn a_new_card_holds_every_field() {
    let wanted = Fields {
        given: "Cleo".to_owned(),
        family: "Diaz".to_owned(),
        name: "Cleo Diaz".to_owned(),
        phonetic_given: "Klio".to_owned(),
        file_as: "Radio Diaz".to_owned(),
        department: "Radio".to_owned(),
        emails: vec![
            Labeled::new("work", "c@example.org"),
            Labeled::new("Old, one", "old@example.org"),
        ],
        addresses: vec![Address {
            label: "home".to_owned(),
            extended: "Flat 2".to_owned(),
            city: "Oslo".to_owned(),
            ..Address::default()
        }],
        sites: vec![Labeled::new("blog", "https://example.org/a;b")],
        chats: vec![Labeled::new("matrix", "@cleo:example.org")],
        birthday: "--02-29".to_owned(),
        dates: vec![Labeled::new("First day", "--03-01")],
        relations: vec![
            Labeled::new("manager", "Ada"),
            Labeled::new("Neighbour", "Ben"),
        ],
        custom: vec![Labeled::new("Boat; name", "Möwe")],
        notes: "a\nb".to_owned(),
        labels: vec!["Crew, night".to_owned()],
        starred: true,
        ..Fields::default()
    };
    let node = new_card("two", wanted.clone(), now()).expect("a card");
    let read = parse(&node.render()).expect("a card");
    assert_eq!(fields(&read), wanted);
}

#[test]
fn a_name_alone_is_split_and_a_company_is_not() {
    let named = |name: &str, company: &str| {
        let start = Fields {
            name: name.to_owned(),
            company: company.to_owned(),
            ..Fields::default()
        };
        fields(&new_card("x", start, now()).expect("a card"))
    };
    assert_eq!(named("Ada Maria Berg", "").family, "Berg");
    let company = named("", "Harbour Ltd");
    assert_eq!(
        (company.name.as_str(), company.given.as_str()),
        ("Harbour Ltd", "")
    );
    assert!(new_card("x", Fields::default(), now()).is_err());
}

#[test]
fn broken_text_is_refused() {
    for text in [
        "",
        "hello",
        "BEGIN:VCARD\r\nFN:x\r\n",
        "BEGIN:VEVENT\r\nEND:VEVENT\r\n",
    ] {
        assert!(parse(text).is_err(), "{text}");
    }
}
