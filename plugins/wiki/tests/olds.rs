use crate::archives::{bring, id_of, zipped};
use crate::kit::Wiki;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\x03\xc0\0\0\x01\xe0";

fn object(class: &str, id: &str, rest: &str) -> String {
    format!("<object class=\"{class}\"><id name=\"id\">{id}</id>{rest}</object>")
}

fn text(name: &str, value: &str) -> String {
    format!("<property name=\"{name}\"><![CDATA[{value}]]></property>")
}

fn points(name: &str, id: &str) -> String {
    format!("<property name=\"{name}\"><id name=\"id\">{id}</id></property>")
}

fn body(page: &str, words: &str) -> String {
    let rest = text("body", words) + &points("content", page);
    object("BodyContent", &format!("9{page}"), &rest)
}

fn old(id: &str, number: usize, person: &str) -> String {
    let rest = [
        text("title", "Tide plan"),
        points("originalVersion", "1"),
        format!("<property name=\"version\">{number}</property>"),
        text(
            "lastModificationDate",
            &format!("2024-03-{number:02} 08:30:00.000"),
        ),
        format!(
            "<property name=\"lastModifier\" class=\"ConfluenceUserImpl\"><id name=\"key\">{person}</id></property>"
        ),
        text("versionComment", &format!("note {number}")),
    ];
    let picture = "<ac:image><ri:attachment ri:filename=\"pier.png\" /></ac:image>";
    object("Page", id, &rest.concat()) + &body(id, &format!("<p>words {number}</p>{picture}"))
}

fn archive(olds: &str) -> Vec<u8> {
    let user = "<object class=\"ConfluenceUserImpl\"><id name=\"key\">k1</id><property name=\"name\">tom.reed</property></object>";
    let file = text("title", "pier.png") + &text("contentType", "image/png");
    let file = file + "<property name=\"version\">1</property>" + &points("containerContent", "1");
    let parts = [
        olds.to_owned(),
        object("Page", "1", &text("title", "Tide plan")),
        body("1", "<p>words now</p>"),
        object("Attachment", "55", &file),
        user.to_owned(),
    ];
    let xml = format!("<hibernate-generic>{}</hibernate-generic>", parts.concat());
    zipped(&[
        ("entities.xml", xml.as_bytes()),
        ("attachments/1/55/1", PNG),
    ])
}

fn versions(wiki: &mut Wiki, page: i64) -> Vec<Value> {
    let shown = wiki.props(&format!("/pages/{page}/history"));
    shown["versions"].as_array().expect("versions").clone()
}

#[test]
fn the_old_versions_of_confluence_come_along_with_day_and_name() {
    let mut wiki = Wiki::start();
    wiki.space("team", json!({"default_role": "edit"}));
    let olds = old("12", 2, "557058:0f1e2d3c-aaaa") + &old("11", 1, "k1");
    let (_, shown) = bring(&mut wiki, "TEAM", "export.zip", &archive(&olds));
    assert_eq!(
        (&shown["state"], &shown["problems"]),
        (&json!("done"), &json!([]))
    );
    let page = id_of(&mut wiki, "Tide plan");
    let all = versions(&mut wiki, page);
    let told = |one: &Value| (one["number"].clone(), one["origin"].clone());
    let all_told: Vec<(Value, Value)> = all.iter().map(told).collect();
    let expected = [
        (json!(3), json!(null)),
        (json!(2), json!("")),
        (json!(1), json!("tom.reed")),
    ];
    assert_eq!(all_told, expected);
    assert_eq!(all[2]["summary"], "note 1");
    let day = all[2]["created_at"].as_str().expect("a day");
    assert!(day.starts_with("2024-03-01T08:30"), "{day}");
    let first = wiki.props(&format!("/pages/{page}/history?show=1"))["shown"].clone();
    assert!(first["doc"].to_string().contains("words 1"));
    assert_eq!(first["images"].as_array().map(Vec::len), Some(1), "{first}");
    let now = wiki.props(&format!("/pages/{page}"));
    assert!(now["doc"].to_string().contains("words now"));
    assert_eq!(now["page"]["version"], 3);
    let back = wiki.post(&format!("/pages/{page}/versions/1/restore"), json!({}));
    assert!(
        matches!(back, Answer::Redirect(_) | Answer::Done),
        "{back:?}"
    );
    let now = wiki.props(&format!("/pages/{page}"))["doc"].to_string();
    assert!(now.contains("words 1"));
}

#[test]
fn only_the_newest_twenty_old_versions_come_along_and_the_report_says_so() {
    let mut wiki = Wiki::start();
    wiki.space("team", json!({}));
    let olds = (1..=25).map(|number| old(&format!("1{number:02}"), number, "k1"));
    let olds: String = olds.collect();
    let (_, shown) = bring(&mut wiki, "TEAM", "export.zip", &archive(&olds));
    assert_eq!(shown["problems"][0]["kind"], "versions", "{shown}");
    let page = id_of(&mut wiki, "Tide plan");
    let all = versions(&mut wiki, page);
    assert_eq!(all.len(), 21);
    assert_eq!(
        (&all[1]["summary"], &all[20]["summary"]),
        (&json!("note 25"), &json!("note 6"))
    );
}

#[test]
fn a_note_never_passes_for_an_imported_or_restored_version() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit"}));
    let page = wiki.page(space, None, "Rota", "x");
    let notes = [
        "imported:tom.reed\nmine",
        " restored:imported:tom.reed\nmine",
    ];
    for note in notes {
        let shown = wiki.props(&format!("/pages/{page}"));
        let input = json!({"title": "Rota", "doc": shown["doc"], "summary": note});
        let answer = wiki.ben().post(&format!("/pages/{page}/publish"), input);
        assert!(!crate::kit::is_refused(&answer), "{answer:?}");
        let newest = versions(&mut wiki, page)[0].clone();
        assert_eq!(newest["summary"], "tom.reed\nmine");
        assert_eq!(newest["origin"], Value::Null);
        assert_eq!(newest["restored"], Value::Null);
        assert_eq!(newest["author"]["id"], "2");
    }
}
