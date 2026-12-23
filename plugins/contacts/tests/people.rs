use crate::kit::{Kit, card, is_refused};
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn named(name: &str) -> Value {
    json!({"name": name})
}

#[test]
fn a_contact_is_made_shown_changed_and_deleted() {
    let mut kit = Kit::start();
    let id = kit.create(json!({
        "given": "Ada", "family": "Holm", "company": "Harbour Ltd",
        "emails": [{"label": "work", "value": "ada@example.org"}],
        "phones": [{"label": "mobile", "value": "+49 170 1234567"}],
        "birthday": "04-12",
    }));
    let person = kit.person(id);
    assert_eq!(person["fields"]["name"], "Ada Holm");
    assert_eq!(person["fields"]["birthday"], "--04-12");
    let edit = json!({"patch": {"job": "Pilot", "family": "Berg"}, "version": person["version"]});
    assert_eq!(kit.put(&format!("/c/{id}"), edit), Answer::Done);
    let person = kit.person(id);
    assert_eq!(person["fields"]["name"], "Ada Berg");
    assert_eq!(person["fields"]["job"], "Pilot");
    assert_eq!(person["fields"]["company"], "Harbour Ltd");
    kit.put(
        &format!("/c/{id}"),
        json!({"patch": {"name": "Ida Maria Lund"}}),
    );
    let fields = kit.person(id)["fields"].clone();
    assert_eq!(
        (&fields["given"], &fields["family"]),
        (&json!("Ida Maria"), &json!("Lund"))
    );
    assert_eq!(kit.post("/delete", json!({"ids": [id]})), Answer::Done);
    assert_eq!(kit.get(&format!("/c/{id}")), Answer::NotFound);
    assert!(kit.names("/").is_empty());
}

#[test]
fn a_contact_needs_something_to_be_called() {
    let mut kit = Kit::start();
    assert!(is_refused(&kit.post("/c", json!({"fields": {}}))));
    let id = kit.create(json!({"emails": [{"label": "", "value": "ada@example.org"}]}));
    assert_eq!(kit.person(id)["fields"]["name"], "ada@example.org");
}

#[test]
fn the_list_is_sorted_by_first_or_last_name_with_stars_on_top() {
    let mut kit = Kit::start();
    for name in ["Zoë Adler", "Émile Zorn", "Ben Cole", "4 Winds"] {
        kit.create(named(name));
    }
    let star = kit.create(json!({"name": "Mia Moor", "starred": true}));
    assert_eq!(
        kit.names("/"),
        ["Mia Moor", "Ben Cole", "Émile Zorn", "Zoë Adler", "4 Winds"]
    );
    assert_eq!(kit.names("/?view=starred"), ["Mia Moor"]);
    let columns = json!(["email"]);
    kit.put("/prefs", json!({"sort": "last", "columns": columns}));
    assert_eq!(
        kit.names("/"),
        ["Mia Moor", "Zoë Adler", "Ben Cole", "4 Winds", "Émile Zorn"]
    );
    assert_eq!(
        kit.put("/star", json!({"ids": [star], "on": false})),
        Answer::Done
    );
    assert!(kit.names("/?view=starred").is_empty());
}

#[test]
fn search_finds_every_field_without_accents_and_numbers_as_typed() {
    let mut kit = Kit::start();
    kit.create(json!({"name": "Zoë Müller", "company": "Werft Süd", "notes": "plays the oboe"}));
    kit.create(json!({
        "name": "Ben Cole", "nickname": "Benno",
        "phones": [{"label": "mobile", "value": "+49 170 123-4567"}],
        "addresses": [{"label": "home", "city": "Kiel"}],
    }));
    for query in ["zoe", "MULL", "werft+sud", "oboe", "muller+oboe"] {
        assert_eq!(
            kit.names(&format!("/?q={query}")),
            ["Zoë Müller"],
            "{query}"
        );
    }
    for query in ["benno", "kiel", "0170+1234", "%2B49170123", "col"] {
        assert_eq!(kit.names(&format!("/?q={query}")), ["Ben Cole"], "{query}");
    }
    assert!(kit.names("/?q=zoe+kiel").is_empty());
    assert!(kit.names("/?q=100%25").is_empty());
}

#[test]
fn names_that_begin_with_the_words_come_first() {
    let mut kit = Kit::start();
    kit.create(json!({"name": "Aaron Adler", "notes": "friend of Cole"}));
    kit.create(named("Nicole Zander"));
    kit.create(named("Ben Cole"));
    assert_eq!(
        kit.names("/?q=cole"),
        ["Ben Cole", "Nicole Zander", "Aaron Adler"]
    );
}

#[test]
fn what_a_phone_changes_is_there_at_the_next_visit() {
    let mut kit = Kit::start();
    kit.names("/");
    kit.phone_adds(
        "p1",
        &card("p1", "Ida Lund", "TEL;TYPE=CELL:0151 1\nX-RING:bells"),
    );
    assert_eq!(kit.names("/"), ["Ida Lund"]);
    kit.phone_changes("p1", |text| Some(text.replace("Ida Lund", "Ida Holm")));
    assert_eq!(kit.names("/"), ["Ida Holm"]);
    let id = kit.id("Ida Holm");
    kit.put(&format!("/c/{id}"), json!({"patch": {"job": "Cook"}}));
    let book = kit.book();
    let stored = kit.stored(&book).remove(0);
    assert!(stored.contains("X-RING:bells"), "{stored}");
    assert!(stored.contains("TEL;TYPE=CELL:0151 1"));
    kit.phone_changes("p1", |_| None);
    assert!(kit.names("/").is_empty());
}

#[test]
fn two_changes_at_once_meet_only_when_they_touch_the_same_field() {
    let mut kit = Kit::start();
    let id = kit.create(json!({"name": "Ida Lund", "job": "Cook"}));
    let seen = kit.person(id)["version"].clone();
    let path = format!("/c/{id}");
    assert_eq!(
        kit.put(&path, json!({"patch": {"job": "Pilot"}, "version": seen})),
        Answer::Done
    );
    assert_eq!(
        kit.put(
            &path,
            json!({"patch": {"company": "Werft"}, "version": seen})
        ),
        Answer::Done
    );
    let clash = json!({"patch": {"job": "Baker"}, "version": seen});
    assert_eq!(
        kit.put(&path, clash),
        Answer::Invalid(vec![("conflict".to_owned(), "job".to_owned())])
    );
    let forced = json!({"patch": {"job": "Baker"}, "version": seen, "force": true});
    assert_eq!(kit.put(&path, forced), Answer::Done);
    let fields = kit.person(id)["fields"].clone();
    assert_eq!(
        (&fields["job"], &fields["company"]),
        (&json!("Baker"), &json!("Werft"))
    );
}

#[test]
fn a_photo_is_kept_shown_and_removed() {
    const DOT: &str =
        "data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7";
    let mut kit = Kit::start();
    let answer = kit.post("/c", json!({"fields": {"name": "Ida Lund"}, "photo": DOT}));
    assert!(matches!(answer, Answer::Data(_)), "{answer:?}");
    let id = kit.id("Ida Lund");
    let path = format!("/c/{id}");
    let Answer::Page(screen) = kit.get(&path) else {
        panic!("no page")
    };
    assert_eq!(screen.files.len(), 1);
    let Answer::Page(list) = kit.get("/") else {
        panic!("no page")
    };
    assert_eq!(list.files[0].key, format!("photo-{id}"));
    kit.put(&path, json!({"patch": {"job": "Cook"}}));
    let book = kit.book();
    assert!(kit.stored(&book)[0].contains("PHOTO"));
    assert!(is_refused(
        &kit.put(&path, json!({"photo": "data:text/html;base64,PGI+"}))
    ));
    assert_eq!(kit.put(&path, json!({"photo": ""})), Answer::Done);
    assert_eq!(kit.person(id)["photo"], false);
    assert!(!kit.stored(&book)[0].contains("PHOTO"));
}

#[test]
fn many_people_are_written_down_at_once() {
    let mut kit = Kit::start();
    let text = "Ida Lund <ida@example.org>\nBen Cole, 0170 1234567\n\nmia.moor@example.org";
    let answer = kit.post("/many", json!({"text": text, "labels": ["Crew"]}));
    assert_eq!(answer, Answer::Done);
    assert_eq!(
        kit.names("/?label=Crew"),
        ["Ben Cole", "Ida Lund", "Mia Moor"]
    );
    assert!(is_refused(&kit.post("/many", json!({"text": " \n"}))));
}

#[test]
fn long_lists_have_pages_and_letters() {
    let mut kit = Kit::start();
    let lines: Vec<String> = (0..200)
        .map(|n| format!("{}{n:03} Berg", if n < 120 { "Anna" } else { "Mia" }))
        .collect();
    kit.post("/many", json!({"text": lines.join("\n")}));
    let found = kit.props("/?page=1")["found"].clone();
    assert_eq!(found["total"], 200);
    assert_eq!(found["pages"], 2);
    assert_eq!(found["rows"][0]["name"], "Anna100 Berg");
    assert_eq!(
        found["letters"],
        json!([{"letter": "A", "page": 0}, {"letter": "M", "page": 1}])
    );
    assert_eq!(kit.data("/ids?q=mia").as_array().map(Vec::len), Some(80));
}

#[test]
fn stored_counts_follow_every_change() {
    let mut kit = Kit::start();
    let lines: Vec<String> = (0..101).map(|n| format!("Anna{n:03} Berg")).collect();
    kit.post("/many", json!({"text": lines.join("\n")}));
    let zoe = kit.create(json!({"given": "Zoe", "family": "Quist", "labels": ["Crew"]}));
    let letters = |kit: &mut Kit| {
        let found = kit.props("/")["found"]["letters"].clone();
        let found = found.as_array().cloned().unwrap_or_default();
        let names = found.iter().map(|one| one["letter"].to_string());
        names.collect::<Vec<_>>().join("")
    };
    let crew = |kit: &mut Kit| kit.props("/")["frame"]["labels"][0]["count"].clone();
    assert_eq!(
        (letters(&mut kit), crew(&mut kit)),
        ("\"A\"\"Z\"".to_owned(), json!(1))
    );
    kit.put("/star", json!({"ids": [zoe], "on": true}));
    assert_eq!(letters(&mut kit), "\"A\"");
    kit.put("/star", json!({"ids": [zoe], "on": false}));
    assert_eq!(letters(&mut kit), "\"A\"\"Z\"");
    let version = kit.props(&format!("/c/{zoe}/edit"))["person"]["version"].clone();
    let patch = json!({"given": "Mona", "labels": []});
    kit.put(
        &format!("/c/{zoe}"),
        json!({"patch": patch, "version": version}),
    );
    assert_eq!(letters(&mut kit), "\"A\"\"M\"");
    assert_eq!(kit.props("/")["frame"]["total"], 102);
    kit.post("/delete", json!({"ids": [zoe]}));
    assert_eq!(letters(&mut kit), "\"A\"");
    let step = kit.props("/")["frame"]["undo"]["step"].clone();
    kit.post("/undo", json!({"step": step}));
    assert_eq!(letters(&mut kit), "\"A\"\"M\"");
    assert_eq!(kit.props("/")["frame"]["total"], 102);
}

#[test]
fn a_contact_is_sorted_as_it_is_filed_and_columns_keep_their_order() {
    let mut kit = Kit::start();
    for name in ["Mona Reed", "Zoe Ames"] {
        kit.post("/many", json!({"text": name}));
    }
    assert_eq!(kit.names("/"), ["Mona Reed", "Zoe Ames"]);
    let id = kit.id("Zoe Ames");
    kit.put(
        &format!("/c/{id}"),
        json!({"patch": {"file_as": "Boat house"}}),
    );
    assert_eq!(kit.names("/"), ["Zoe Ames", "Mona Reed"]);
    assert_eq!(kit.names("/?q=boat"), ["Zoe Ames"]);
    let wanted = json!(["city", "email"]);
    let prefs = json!({"sort": "last", "columns": ["city", "email", "city", "wrong"]});
    kit.put("/prefs", prefs);
    assert_eq!(kit.props("/")["frame"]["prefs"]["columns"], wanted);
    assert_eq!(kit.names("/"), ["Zoe Ames", "Mona Reed"]);
}
