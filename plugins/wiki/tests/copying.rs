use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Wiki, titles};

#[test]
fn copying_takes_children_labels_and_files_along() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Guide", "x");
    wiki.page(space, Some(page), "Part", "y");
    wiki.draft(space, Some(page), "Unfinished");
    wiki.put(
        &format!("/pages/{page}/labels"),
        json!({"labels": ["How To", "#ops"]}),
    );
    wiki.app.stand_ins().attach("map.txt", "text/plain", b"map");
    assert_eq!(
        wiki.post(&format!("/pages/{page}/attachments"), json!({})),
        Answer::Done
    );
    let input = json!({"space": space, "children": true});
    let Answer::Redirect(to) = wiki.post(&format!("/pages/{page}/copy"), input) else {
        panic!("the copy opens");
    };
    let copy = wiki.props(&to);
    assert_eq!(copy["page"]["title"], "Copy of Guide");
    assert_eq!(copy["labels"], json!(["how-to", "ops"]));
    assert_eq!(copy["attachments"][0]["name"], "map.txt");
    assert_eq!(titles(&copy["children"]), ["Part"]);
}

#[test]
fn a_branch_is_copied_with_other_words_in_its_titles() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Harbour 2026", "x");
    wiki.page(space, Some(page), "Budget 2026", "y");
    wiki.page(space, Some(page), "2026", "z");
    let mut copied = |more: Value| {
        let mut input = json!({"space": space, "children": true});
        for (name, value) in more.as_object().into_iter().flatten() {
            input[name] = value.clone();
        }
        let Answer::Redirect(to) = wiki.post(&format!("/pages/{page}/copy"), input) else {
            panic!("the copy opens");
        };
        let copy = wiki.props(&to);
        let title = copy["page"]["title"].as_str().unwrap().to_owned();
        (title, titles(&copy["children"]))
    };
    let (title, below) = copied(json!({"find": "2026", "with": "2027"}));
    assert_eq!(
        (title.as_str(), below),
        (
            "Harbour 2027",
            vec!["Budget 2027".to_owned(), "2027".to_owned()]
        )
    );
    let (title, below) = copied(json!({"start": "Draft:", "find": "2026"}));
    assert_eq!(
        (title.as_str(), below),
        (
            "Draft: Harbour",
            vec!["Draft: Budget".to_owned(), "Draft:".to_owned()]
        )
    );
    let (title, below) = copied(json!({"find": "2026"}));
    assert_eq!(
        (title.as_str(), below),
        ("Harbour", vec!["Budget".to_owned(), "2026".to_owned()])
    );
    let (title, _) = copied(json!({"find": "nowhere", "with": "x"}));
    assert_eq!(title, "Copy of Harbour 2026");
}

#[test]
fn links_inside_a_copied_branch_lead_to_the_copies() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let far = wiki.page(space, None, "Far", "f");
    let top = wiki.page(space, None, "Plan 2026", "x");
    let part = wiki.page(space, Some(top), "Part 2026", "y");
    let link = |words: &str, to: &str| {
        json!({"type": "text", "text": words, "marks": [
            {"type": "link", "attrs": {"href": format!("/apps/wiki/pages/{to}")}}
        ]})
    };
    let body = |top: i64, part: i64, title: &str| {
        json!({"type": "doc", "content": [
            {"type": "paragraph", "content": [
                link(title, &part.to_string()),
                link("see there", &format!("{part}#ropes")),
                link("Far", &far.to_string()),
                link("back", &top.to_string())
            ]},
            {"type": "appBlock", "attrs": {"key": format!("include:{part}")}}
        ]})
    };
    wiki.publish(top, "Plan 2026", body(top, part, "Part 2026"));
    let input =
        json!({"space": space, "parent": top, "children": true, "find": "2026", "with": "2027"});
    let Answer::Redirect(to) = wiki.post(&format!("/pages/{top}/copy"), input) else {
        panic!("the copy opens");
    };
    let copy = wiki.props(&to);
    assert_eq!(titles(&copy["children"]), ["Part 2027"]);
    let new = copy["page"]["id"].as_i64().unwrap();
    let below = copy["children"][0]["id"].as_i64().unwrap();
    assert_eq!(copy["doc"], body(new, below, "Part 2027"));
    let old = wiki.props(&format!("/pages/{top}"));
    assert_eq!(old["doc"], body(top, part, "Part 2026"));
    assert_eq!(titles(&old["children"]), ["Part 2026", "Plan 2027"]);
    let shown = wiki.props(&format!("/pages/{below}"));
    assert_eq!(shown["backlinks"][0]["title"], "Plan 2027");
}
