use crate::kit::{Kit, card, is_refused};
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn import(kit: &mut Kit, name: &str, text: &str, label: &str) -> Value {
    kit.app
        .stand_ins()
        .attach(name, "text/plain", text.as_bytes());
    let Answer::Redirect(path) = kit.post("/import", json!({"label": label})) else {
        panic!("not taken")
    };
    for _ in 0..40 {
        let report = kit.props(&path)["report"].clone();
        if report["done"] == true {
            return report;
        }
        assert_eq!(kit.post(&format!("{path}/next"), json!({})), Answer::Done);
    }
    panic!("never done")
}

fn exported(kit: &mut Kit, wanted: Value) -> String {
    let Answer::Redirect(path) = kit.post("/export", wanted) else {
        panic!("not begun")
    };
    while kit.props(&path)["state"]["done"] == false {
        assert_eq!(kit.post(&format!("{path}/next"), json!({})), Answer::Done);
    }
    let Answer::Page(screen) = kit.get(&path) else {
        panic!("no page")
    };
    let acloud::pages::FileSource::Blob(id) = &screen.files[0].source else {
        panic!("no blob")
    };
    let held = kit.app.stand_ins();
    let (bytes, kept) = held.blob(id).expect("a file");
    assert!(kept, "a file that is not kept cannot be downloaded");
    String::from_utf8(bytes.to_vec()).expect("text")
}

#[test]
fn duplicates_are_suggested_and_merged_without_loss() {
    let mut kit = Kit::start();
    kit.phone_adds(
        "a",
        &card(
            "a",
            "Ida Lund",
            "EMAIL:ida@example.org\nTEL:0151 1234567\nX-RING:bells",
        ),
    );
    kit.phone_adds(
        "b",
        &card(
            "b",
            "I. Lund",
            "EMAIL:IDA@example.org\nORG:Werft\nNOTE:oboe\nX-BOAT:Gull",
        ),
    );
    kit.phone_adds(
        "c",
        &card("c", "Lund Ida", "TEL:+49 151 1234567\nCATEGORIES:Crew"),
    );
    kit.phone_adds("d", &card("d", "Ben Cole", ""));
    let found = kit.props("/merge")["suggestions"].clone();
    assert_eq!(found["total"], 1);
    let ids: Vec<Value> = found["groups"][0]["members"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| one["id"].clone())
        .collect();
    assert_eq!(ids.len(), 3);
    assert_eq!(kit.post("/merge", json!({"ids": ids})), Answer::Done);
    assert_eq!(kit.names("/").len(), 2);
    let id = kit.id("Ida Lund");
    let fields = kit.person(id)["fields"].clone();
    assert_eq!(fields["company"], "Werft");
    assert_eq!(fields["notes"], "oboe");
    assert_eq!(fields["labels"], json!(["Crew"]));
    assert_eq!(fields["emails"].as_array().map(Vec::len), Some(1));
    assert_eq!(fields["phones"].as_array().map(Vec::len), Some(1));
    let book = kit.book();
    let stored = kit.stored(&book).join("");
    assert!(stored.contains("X-RING:bells") && stored.contains("X-BOAT:Gull"));
    let step = kit.props("/")["frame"]["undo"]["step"].clone();
    kit.post("/undo", json!({"step": step}));
    assert_eq!(kit.names("/").len(), 4);
}

#[test]
fn a_suggestion_can_be_put_aside_and_brought_back() {
    let mut kit = Kit::start();
    let one = kit.create(json!({"name": "Ida Lund"}));
    let two = kit.create(json!({"name": "ida lund"}));
    let total = |kit: &mut Kit| kit.props("/merge")["suggestions"]["total"].clone();
    let dismissed = |kit: &mut Kit| kit.props("/merge")["suggestions"]["dismissed"].clone();
    assert_eq!(total(&mut kit), 1);
    kit.post("/merge/dismiss", json!({"ids": [one, two]}));
    assert_eq!(total(&mut kit), 0);
    assert_eq!(dismissed(&mut kit), true);
    kit.delete("/merge/dismiss", json!({}));
    assert_eq!(total(&mut kit), 1);
    kit.post("/merge/all", json!({}));
    assert_eq!(kit.names("/").len(), 1);
    assert_eq!(dismissed(&mut kit), false);
}

#[test]
fn chosen_contacts_are_merged_with_the_chosen_name() {
    let mut kit = Kit::start();
    let one = kit.create(json!({"name": "Ida Lund", "job": "Cook"}));
    let two = kit
        .create(json!({"name": "Ida Holm", "job": "Pilot", "notes": "much longer than the other"}));
    let group = kit.props(&format!("/merge/chosen?ids={one},{two}"))["group"].clone();
    assert_eq!(group["members"][0]["id"], two);
    let choice = json!({"ids": [one, two], "keep": two, "choose": {"name": one, "job": one}});
    assert_eq!(
        kit.post("/merge/chosen", choice),
        Answer::Redirect(format!("/c/{two}"))
    );
    let fields = kit.person(two)["fields"].clone();
    assert_eq!(
        (&fields["name"], &fields["job"]),
        (&json!("Ida Lund"), &json!("Cook"))
    );
    assert!(is_refused(&kit.get(&format!("/merge/chosen?ids={two}"))));
}

#[test]
fn a_phone_number_many_share_joins_nobody() {
    let mut kit = Kit::start();
    for name in ["A A", "B B", "C C", "D D", "E E", "F F", "G G"] {
        kit.create(json!({"name": name, "phones": [{"label": "work", "value": "0431 1234567"}]}));
    }
    assert_eq!(kit.props("/merge")["suggestions"]["total"], 0);
}

#[test]
fn a_file_of_cards_is_taken_once_with_a_report() {
    let mut kit = Kit::start();
    let text = [
        card("a", "Ida Lund", ""),
        card("b", "Ben Cole", ""),
        "BEGIN:VCARD\r\nVERSION:3.0\r\nTEL:\r\nEND:VCARD\r\n".to_owned(),
        "BEGIN:VCARD\r\nbroken\r\nEND:VCARD\r\n".to_owned(),
    ]
    .concat();
    let report = import(&mut kit, "people.vcf", &text, "Imported");
    assert_eq!(
        (&report["created"], &report["skipped"]),
        (&json!(2), &json!(0))
    );
    assert_eq!(report["failed"], json!(["3:nameless", "4:unreadable"]));
    assert_eq!(kit.names("/?label=Imported").len(), 2);
    let report = import(&mut kit, "people.vcf", &text, "");
    assert_eq!(
        (&report["created"], &report["skipped"]),
        (&json!(0), &json!(2))
    );
}

#[test]
fn a_table_is_taken_and_given_back() {
    let mut kit = Kit::start();
    let text = "First Name,Last Name,Phone 1 - Label,Phone 1 - Value,Labels\n\
                Ida,Lund,Mobile,0151 1234567,Crew ::: * myContacts\n,,,,\n";
    let report = import(&mut kit, "contacts.csv", text, "");
    assert_eq!(report["created"], 1);
    let google = exported(&mut kit, json!({"format": "google"}));
    assert!(google.contains("Ida,,Lund"), "{google}");
    assert!(google.contains("Mobile,0151 1234567"));
    let outlook = exported(&mut kit, json!({"format": "outlook", "label": "Crew"}));
    assert!(outlook.contains("0151 1234567"));
    let id = kit.id("Ida Lund");
    let cards = exported(&mut kit, json!({"ids": [id]}));
    assert_eq!(cards.matches("BEGIN:VCARD").count(), 1);
}

#[test]
fn an_unknown_file_is_refused_at_the_field() {
    let mut kit = Kit::start();
    kit.app.stand_ins().attach("x.txt", "text/plain", b"hello");
    let answer = kit.post("/import", json!({}));
    assert!(
        matches!(&answer, Answer::Invalid(why) if why[0].0 == "files"),
        "{answer:?}"
    );
}

#[test]
fn a_long_import_goes_on_in_steps_and_can_be_undone() {
    let mut kit = Kit::start();
    let rows: Vec<String> = (0..450).map(|n| format!("P{n:03},Berg")).collect();
    let text = format!("First Name,Last Name\n{}\n", rows.join("\n"));
    let report = import(&mut kit, "many.csv", &text, "");
    assert_eq!(report["created"], 450);
    assert_eq!(kit.props("/")["found"]["total"], 450);
    kit.post("/undo", json!({"step": report["step"]}));
    assert_eq!(kit.props("/")["found"]["total"], 0);
}

#[test]
fn birthdays_are_on_the_home_page_and_for_other_plugins() {
    let mut kit = Kit::start();
    kit.create(json!({"name": "Ida Lund", "birthday": "1980-04-12"}));
    kit.create(json!({"name": "Ben Cole", "birthday": "--04-13"}));
    kit.names("/");
    let found = kit
        .app
        .run(|| contacts::api::api::birthdays("2026-04-01".to_owned(), "2026-04-30".to_owned()))
        .expect("birthdays");
    let days: Vec<_> = found
        .iter()
        .map(|one| (one.date.as_str(), one.age))
        .collect();
    assert_eq!(days, [("2026-04-12", Some(46)), ("2026-04-13", None)]);
}

#[test]
fn the_page_of_the_day_is_told_who_has_a_birthday() {
    let mut kit = Kit::start();
    let id = kit.create(json!({"name": "Ida Lund", "birthday": "1980-04-12"}));
    kit.create(json!({"name": "Ben Cole", "birthday": "--04-13"}));
    let time = |text: &str| text.parse::<acloud::Timestamp>().expect("a time");
    let (start, end) = (time("2026-04-12T00:00:00Z"), time("2026-04-13T00:00:00Z"));
    let day = kit.app.agenda(start, end).expect("an agenda");
    let shown: Vec<_> = day
        .iter()
        .map(|one| (one.title.as_str(), one.detail.as_str(), one.path.clone()))
        .collect();
    assert_eq!(
        shown,
        [("Ida Lund", "Birthday, turns 46", format!("/c/{id}"))]
    );
}

#[test]
fn the_day_is_the_one_at_the_place_of_the_person() {
    let mut kit = Kit::start();
    kit.create(json!({"name": "Ida Lund", "birthday": "1980-04-12"}));
    kit.create(json!({"name": "Ben Cole", "birthday": "--04-13"}));
    kit.create(json!({"name": "Eve Holm", "birthday": "--04-14"}));
    let time = |text: &str| text.parse::<acloud::Timestamp>().expect("a time");
    let mut asked = |start: &str, end: &str| {
        let day = kit.app.agenda(time(start), time(end)).expect("an agenda");
        day.into_iter()
            .map(|one| (one.title, one.starts_at))
            .collect::<Vec<_>>()
    };

    for (place, start, end) in [
        ("Auckland", "2026-04-12T11:00:00Z", "2026-04-13T11:00:00Z"),
        ("Berlin", "2026-04-12T22:00:00Z", "2026-04-13T22:00:00Z"),
        ("London", "2026-04-13T00:00:00Z", "2026-04-14T00:00:00Z"),
        ("Honolulu", "2026-04-13T10:00:00Z", "2026-04-14T10:00:00Z"),
    ] {
        assert_eq!(
            asked(start, end),
            [("Ben Cole".to_owned(), None)],
            "{place}"
        );
    }
    let two = asked("2026-04-12T22:00:00Z", "2026-04-14T22:00:00Z");
    let begins: Vec<_> = two
        .iter()
        .map(|one| one.1.map(|at| at.to_string()))
        .collect();
    assert_eq!(two.len(), 2);
    assert_eq!(begins[1], Some(time("2026-04-13T22:00:00Z").to_string()));
}

#[test]
fn a_large_export_is_made_in_steps_and_loses_nothing() {
    let mut kit = Kit::start();
    let mut text = "First Name,E-mail 1 - Value,Phone 1 - Value\r\n".to_owned();
    for n in 0..2100 {
        text += &format!("Pia{n:04},pia{n}@example.org,555{n:05}\r\n");
    }
    import(&mut kit, "people.csv", &text, "");
    let last = kit.props("/?page=20")["found"]["rows"][99]["id"].clone();
    let version = kit.props(&format!("/c/{last}/edit"))["person"]["version"].clone();
    let more = json!([{"label": "home", "value": "a@example.org"}, {"label": "work", "value": "b@example.org"}]);
    kit.put(
        &format!("/c/{last}"),
        json!({"patch": {"emails": more, "notes": "two\nlines, \"said\""}, "version": version}),
    );
    let google = exported(&mut kit, json!({"format": "google"}));
    let mut rows = csv::Reader::from_reader(google.trim_start_matches('\u{feff}').as_bytes());
    let head = rows.headers().expect("a head").clone();
    let at = |name: &str| head.iter().position(|one| one == name).expect("a column");
    let (mail, second, phone, notes) = (
        at("E-mail 1 - Value"),
        at("E-mail 2 - Value"),
        at("Phone 1 - Value"),
        at("Notes"),
    );
    let all: Vec<csv::StringRecord> = rows.records().map(|row| row.expect("a row")).collect();
    assert_eq!(all.len(), 2100);
    assert_eq!(
        (&all[5][0], &all[5][mail], &all[5][phone]),
        ("Pia0005", "pia5@example.org", "55500005")
    );
    let changed = all.iter().find(|row| !row[second].is_empty()).expect("one");
    assert_eq!(
        (&changed[second], &changed[notes]),
        ("b@example.org", "two\nlines, \"said\"")
    );
    let cards = exported(&mut kit, json!({}));
    assert_eq!(cards.matches("BEGIN:VCARD").count(), 2100);
}

fn pictured(at: usize) -> String {
    format!(
        "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:pic-{at}\r\nFN:Pic Person{at}\r\nPHOTO;ENCODING=b;TYPE=JPEG:/9j/4AAQ{}{at:04}\r\nEND:VCARD\r\n",
        "Qk3a".repeat(30_000)
    )
}

#[test]
fn a_file_is_read_in_pieces_and_large_pictures_are_no_obstacle() {
    let mut kit = Kit::start();
    let file: String = (0..30).map(pictured).collect();
    let report = import(&mut kit, "pictures.vcf", &file, "Pictures");
    assert_eq!(report["created"], 30);
    let many: String = (0..260)
        .map(|at| format!("begin:vcard\nVERSION:3.0\nFN:Small Person{at}\nend:vcard\nleft over\n"))
        .collect();
    let report = import(&mut kit, "small.vcf", &many, "");
    assert_eq!(
        (&report["created"], &report["skipped"]),
        (&json!(260), &json!(0))
    );
    let again = import(&mut kit, "small.vcf", &many, "");
    assert_eq!(
        (&again["created"], &again["skipped"]),
        (&json!(0), &json!(260))
    );
}

#[test]
fn a_large_selection_goes_on_until_all_is_done_and_is_undone_at_once() {
    let mut kit = Kit::start();
    let file: String = (0..60).map(pictured).collect();
    assert_eq!(import(&mut kit, "all.vcf", &file, "Crew")["created"], 60);
    let ids = kit.data("/ids");
    let labels = json!({"ids": ids, "add": ["Choir"]});
    assert!(kit.whole(Method::Put, "/labels/apply", labels) > 1);
    let total = |kit: &mut Kit, path: &str| kit.props(path)["found"]["total"].clone();
    assert_eq!(total(&mut kit, "/?label=Choir"), 60);
    let deeds = kit.props("/history")["deeds"]["rows"].clone();
    assert_eq!(
        (&deeds[0]["action"], &deeds[0]["count"]),
        (&json!("labelled"), &json!(60))
    );
    let undo = json!({"step": deeds[0]["step"]});
    assert!(kit.whole(Method::Post, "/undo", undo) > 1);
    assert_eq!(total(&mut kit, "/?label=Choir"), 0);
    assert_eq!(total(&mut kit, "/?label=Crew"), 60);
    let name = json!({"from": "Crew", "name": "Sailors"});
    assert!(kit.whole(Method::Put, "/labels", name) > 1);
    assert_eq!(total(&mut kit, "/?label=Sailors"), 60);
    kit.whole(Method::Delete, "/labels", json!({"name": "Sailors"}));
    assert_eq!(total(&mut kit, "/?label=Sailors"), 0);
    kit.whole(Method::Post, "/delete", json!({"ids": ids}));
    assert_eq!(total(&mut kit, "/"), 0);
}

#[test]
fn a_step_of_somebody_else_is_never_continued() {
    let mut kit = Kit::start();
    let id = kit.create(json!({"given": "Tilda"}));
    kit.put("/star", json!({"ids": [id], "on": true}));
    let step = kit.props("/history")["deeds"]["rows"][0]["step"].clone();
    let mine = kit.ben().create(json!({"given": "Olaf"}));
    kit.put("/star", json!({"ids": [mine], "on": true, "step": step}));
    let own = kit.props("/history")["deeds"]["rows"][0]["step"].clone();
    assert_ne!(own, step);
}

#[test]
fn a_long_table_is_read_in_pieces() {
    let mut kit = Kit::start();
    let rows: String = (0..230)
        .map(|at| format!("Table,Person{at},\"First line\nsecond line, {at}\"\n"))
        .collect();
    let file = format!("First Name,Last Name,Notes\n{rows}");
    assert_eq!(import(&mut kit, "long.csv", &file, "")["created"], 230);
    let last = kit.props("/?q=Person229")["found"]["rows"][0]["id"].as_i64();
    let notes = kit.person(last.expect("a contact"))["fields"]["notes"].clone();
    assert_eq!(notes, "First line\nsecond line, 229");
}
