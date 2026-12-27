use crate::kit::{Wiki, text};
use acloud::serde_json::json;

fn harbour(wiki: &mut Wiki) -> i64 {
    let space = wiki.space("team", json!({}));
    let pier = "The pier opens at six. Größe zählt.";
    let one = wiki.page(space, None, "Pier", pier);
    wiki.page(space, None, "Quay", "At six the old quay (north) opens.");
    wiki.page(space, None, "Crane", "Ropes for the pier crane");
    one
}

fn finds(wiki: &mut Wiki, cases: &[(&str, &[&str])]) {
    for (query, expected) in cases {
        let query = query.replace('"', "%22").replace(' ', "+");
        assert_eq!(&wiki.found(&format!("q={query}")), expected, "{query}");
    }
}

#[test]
fn quotes_ask_for_the_very_words() {
    let mut wiki = Wiki::start();
    harbour(&mut wiki);
    finds(
        &mut wiki,
        &[
            ("\"opens at six\"", &["Pier"]),
            ("\"Gr%C3%B6%C3%9Fe z%C3%A4hlt\"", &["Pier"]),
            ("\"opens at si\"", &[]),
            ("\"quay (north)\"", &["Quay"]),
            ("\"rope\"", &[]),
        ],
    );
    let hits = wiki.props("/search?q=%22at+six%22+-old")["hits"].clone();
    assert_eq!(hits[0]["excerpt"], "The pier opens at six. Größe zählt.");
}

#[test]
fn a_search_takes_choices_and_leaves_out_words() {
    let mut wiki = Wiki::start();
    harbour(&mut wiki);
    finds(
        &mut wiki,
        &[
            ("quay OR rope", &["Quay", "Crane"]),
            ("pier rope OR quay", &["Crane"]),
            ("\"opens at\" OR crane", &["Crane", "Pier"]),
            ("six -old", &["Pier"]),
            ("pier NOT \"opens at\"", &["Crane"]),
            ("pier -rop", &["Pier", "Crane"]),
            ("pier -rop*", &["Pier"]),
            ("pier -rope&titles=yes", &["Pier"]),
            ("-old", &[]),
        ],
    );
}

#[test]
fn comments_and_files_follow_the_same_signs() {
    let mut wiki = Wiki::start();
    let page = harbour(&mut wiki);
    let remark = json!({"body": text("Closed on Monday, not on Friday")});
    wiki.post(&format!("/pages/{page}/comments"), remark);
    for (query, expected) in [
        ("%22on+friday%22", 1),
        ("%22friday+on%22", 0),
        ("sunday+OR+friday", 1),
        ("friday+-monday", 0),
    ] {
        let found = wiki.props(&format!("/search?kind=comment&q={query}"));
        assert_eq!(
            found["hits"].as_array().map(Vec::len),
            Some(expected),
            "{query}"
        );
        wiki.props(&format!("/search?kind=file&q={query}"));
    }
}
