use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::archives::{bring, id_of, zipped};
use crate::kit::{Wiki, text};

const PEOPLE: &str = r#"<?xml version="1.0"?><hibernate-generic>
<object class="ConfluenceUserImpl"><id name="key">k1</id><property name="name">mara.lind</property><property name="email">mara@example.com</property></object>
<object class="ConfluenceUserImpl"><id name="key">k2</id><property name="name">557058:1f0c-77aa</property></object>
<object class="Page"><id name="id">11</id><property name="title">Harbour</property><property name="contentStatus">current</property></object>
<object class="BodyContent"><id name="id">1</id><property name="body"><![CDATA[<p>Ask <ac:link><ri:user ri:userkey="k1" /></ac:link> or <ac:link><ri:user ri:account-id="k2" /></ac:link></p>]]></property><property name="content" class="Page"><id name="id">11</id></property></object>"#;

fn remark(id: u32, parent: Option<u32>, day: u32, body: &str) -> String {
    let above = parent.map_or(String::new(), |parent| {
        format!(r#"<property name="parent" class="Comment"><id name="id">{parent}</id></property>"#)
    });
    let person = if id == 21 { "k2" } else { "k1" };
    format!(
        r#"<object class="BodyContent"><id name="id">9{id}</id><property name="body"><![CDATA[{body}]]></property><property name="content" class="Comment"><id name="id">{id}</id></property></object>
<object class="Comment"><id name="id">{id}</id>{above}<property name="containerContent" class="Page"><id name="id">11</id></property><property name="creator" class="ConfluenceUserImpl"><id name="key">{person}</id></property><property name="creationDate">2024-03-{day:02} 10:11:12.000</property><property name="contentStatus">current</property></object>"#
    )
}

fn property(id: u32, name: &str, value: &str) -> String {
    format!(
        r#"<object class="ContentProperty"><id name="id">7{id}</id><property name="name">{name}</property><property name="stringValue">{value}</property><property name="content" class="Comment"><id name="id">{id}</id></property></object>"#
    )
}

fn import(wiki: &mut Wiki, objects: &str) -> Value {
    wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "view");
    let xml = format!("{PEOPLE}{objects}</hibernate-generic>");
    let (_, shown) = bring(
        wiki,
        "TEAM",
        "export.zip",
        &zipped(&[("entities.xml", xml.as_bytes())]),
    );
    assert_eq!(shown["state"], "done", "{shown}");
    let page = id_of(wiki, "Harbour");
    wiki.props(&format!("/pages/{page}"))
}

#[test]
fn comments_of_confluence_keep_their_person_day_and_thread() {
    let mut wiki = Wiki::start();
    let objects = [
        remark(22, Some(21), 5, "<p>Yes</p>"),
        remark(20, None, 1, "<p>Is it <strong>open</strong>?</p>"),
        remark(
            21,
            Some(20),
            3,
            "<p>Ask <ac:link><ri:user ri:userkey=\"k1\" /></ac:link></p>",
        ),
        remark(23, None, 7, "<p>Done</p>"),
        property(20, "inline-original-selection", "the gate"),
        property(23, "status", "resolved"),
    ];
    let page = import(&mut wiki, &objects.concat());
    let words = page["doc"].to_string();
    assert!(
        words.contains("@mara.lind") && words.contains("@…"),
        "{words}"
    );
    assert!(!words.contains("import:") && !words.contains("557058"));

    let shown = page["comments"].as_array().expect("comments").clone();
    let names: Vec<&Value> = shown.iter().map(|one| &one["origin"]).collect();
    assert_eq!(names, ["mara.lind", "", "mara.lind", "mara.lind"]);
    let first = &shown[0]["id"];
    assert_eq!(shown[0]["quote"], "the gate");
    assert_eq!((&shown[1]["parent"], &shown[2]["parent"]), (first, first));
    assert!(shown[1]["body"].to_string().contains("@mara.lind"));
    assert_eq!(shown[0]["created_at"], "2024-03-01T10:11:12Z");
    assert_eq!(shown[0]["resolved_at"], Value::Null);
    assert_eq!(shown[3]["resolved_at"], "2024-03-07T10:11:12Z");
    assert_eq!(shown[3]["resolved_by"], Value::Null);
    assert!(wiki.notified().is_empty());
}

#[test]
fn nobody_changes_the_words_of_an_imported_comment_but_an_admin_deletes_it() {
    let mut wiki = Wiki::start();
    let page = import(&mut wiki, &remark(20, None, 1, "<p>One</p>"));
    let one = &page["comments"][0];
    assert_eq!(one["mine"], false);
    let at = format!("/comments/{}", one["id"]);
    let other = json!({"body": text("other")});
    assert_eq!(wiki.ada().put(&at, other), Answer::Denied);
    assert_eq!(wiki.ben().delete(&at), Answer::Denied);
    assert_eq!(wiki.ada().delete(&at), Answer::Done);
}

#[test]
fn many_and_very_long_comments_all_come_along() {
    let mut wiki = Wiki::start();
    let many: String = (100..350)
        .map(|id| remark(id, None, 1 + id % 28, "<p>Fine</p>"))
        .collect();
    let long = format!("<p>{}</p>", "wind and water ".repeat(2000));
    let page = import(&mut wiki, &(many + &remark(20, None, 28, &long)));
    let shown = page["comments"].as_array().expect("comments");
    assert_eq!(shown.len(), 251);
    let longest = shown.iter().map(|one| one["body"].to_string().len()).max();
    assert!(longest.is_some_and(|size| size > 8000 && size < 10_000));
}
