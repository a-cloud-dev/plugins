use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::archives::{bring, id_of, zipped};
use crate::kit::{Wiki, is_refused, text};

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

fn say(wiki: &mut Wiki, page: i64, words: &str, parent: Option<i64>) -> i64 {
    let input = json!({"body": text(words), "parent": parent});
    wiki.post(&format!("/pages/{page}/comments"), input);
    let shown = remarks(wiki, page);
    let ids = shown.iter().filter_map(|one| one["id"].as_i64());
    ids.max().expect("a comment")
}

fn remarks(wiki: &mut Wiki, page: i64) -> Vec<Value> {
    let shown = wiki.props(&format!("/pages/{page}"));
    shown["comments"].as_array().expect("comments").clone()
}

fn a_page(wiki: &mut Wiki) -> i64 {
    let space = wiki.space("team", json!({"default_role": "comment"}));
    wiki.page(space, None, "Tide table", "x")
}

#[test]
fn any_short_sign_is_a_reaction_and_the_first_one_given_stands_first() {
    let mut wiki = Wiki::start();
    let page = a_page(&mut wiki);
    let one = say(&mut wiki, page, "High water at six", None);
    for path in [format!("/pages/{page}"), format!("/comments/{one}")] {
        let react = |wiki: &mut Wiki, sign: &str, given: bool| {
            wiki.put(
                &format!("{path}/reaction"),
                json!({"sign": sign, "given": given}),
            )
        };
        assert_eq!(react(wiki.ada(), "🦑", true), Answer::Done);
        assert_eq!(react(wiki.ben(), "👩‍👩‍👧‍👦", true), Answer::Done);
        assert_eq!(react(&mut wiki, "🦑", true), Answer::Done);
        for wrong in ["", " ", "ok", "schön", "🦑\n🦑", "🦑 🦑", &"🦑".repeat(33)] {
            assert!(is_refused(&react(&mut wiki, wrong, true)), "{wrong:?}");
        }
        assert_eq!(react(&mut wiki, "👩‍👩‍👧‍👦", false), Answer::Done);
        for right in ["🇩🇪", "ℹ️", "1️⃣", "❤️"] {
            assert_eq!(react(&mut wiki, right, true), Answer::Done, "{right}");
            assert_eq!(react(&mut wiki, right, false), Answer::Done, "{right}");
        }
        let shown = wiki.props(&format!("/pages/{page}"));
        let given = match path.starts_with("/pages") {
            true => &shown["reactions"],
            false => &shown["comments"][0]["reactions"],
        };
        let expected =
            json!([{"sign": "🦑", "count": 2, "mine": true, "people": ["Ada Berg", "Ben Cole"]}]);
        assert_eq!(given, &expected);
    }
}

#[test]
fn more_than_fifty_different_signs_are_refused_but_joining_one_is_not() {
    let mut wiki = Wiki::start();
    let page = a_page(&mut wiki);
    let path = format!("/pages/{page}/reaction");
    let signs: Vec<char> = ('🌍'..).take(50).collect();
    for sign in &signs {
        let sign = json!({"sign": sign, "given": true});
        assert_eq!(wiki.put(&path, sign), Answer::Done);
    }
    let one_more = json!({"sign": "🦑", "given": true});
    assert!(is_refused(&wiki.put(&path, one_more)));
    let joined = json!({"sign": signs[7], "given": true});
    assert_eq!(wiki.ben().put(&path, joined), Answer::Done);
}

#[test]
fn a_deleted_comment_comes_back_with_its_answers_for_whoever_deleted_it() {
    let mut wiki = Wiki::start();
    let page = a_page(&mut wiki);
    wiki.ben();
    let first = say(&mut wiki, page, "Is the gate open?", None);
    wiki.cleo();
    let old = say(&mut wiki, page, "No", Some(first));
    let answer = say(&mut wiki, page, "Yes", Some(first));
    assert_eq!(wiki.delete(&format!("/comments/{old}")), Answer::Done);
    let at = format!("/comments/{first}");
    let back = format!("{at}/back");
    assert_eq!(wiki.ada().delete(&at), Answer::Done);
    assert!(remarks(&mut wiki, page).is_empty());
    assert!(wiki.found("q=gate&comments=true").is_empty());
    let reply = json!({"body": text("late"), "parent": first});
    let path = format!("/pages/{page}/comments");
    assert_eq!(wiki.post(&path, reply), Answer::NotFound);
    assert_eq!(
        wiki.put(&at, json!({"body": text("other")})),
        Answer::NotFound
    );
    assert_eq!(wiki.ben().post(&back, json!({})), Answer::NotFound);
    assert_eq!(wiki.ada().post(&back, json!({})), Answer::Done);
    let shown = remarks(&mut wiki, page);
    let ids: Vec<_> = shown.iter().map(|one| one["id"].as_i64()).collect();
    assert_eq!(ids, [Some(first), Some(answer)]);
}

#[test]
fn an_answer_does_not_come_back_when_its_question_is_gone() {
    let mut wiki = Wiki::start();
    let page = a_page(&mut wiki);
    let first = say(&mut wiki, page, "Open?", None);
    let answer = say(&mut wiki, page, "Yes", Some(first));
    wiki.delete(&format!("/comments/{answer}"));
    wiki.delete(&format!("/comments/{first}"));
    let back = format!("/comments/{answer}/back");
    assert_eq!(wiki.post(&back, json!({})), Answer::NotFound);
}
