use crate::kit::{Wiki, is_refused, paragraph};
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn heading(words: &str) -> Value {
    json!({"type": "heading", "attrs": {"level": 2}, "content": [{"type": "text", "text": words}]})
}

fn text(parts: &[Value]) -> Value {
    json!({"type": "doc", "content": parts})
}

fn rules(title: &str, rule: &str) -> Value {
    let parts = [
        paragraph("Before all"),
        heading(title),
        paragraph(rule),
        heading("Wages"),
        paragraph("other words"),
    ];
    text(&parts)
}

fn shows(page: i64) -> Value {
    text(&[json!({"type": "appBlock", "attrs": {"key": format!("excerpt:{page}")}})])
}

fn shown(wiki: &mut Wiki, page: i64) -> Value {
    wiki.props(&format!("/pages/{page}"))["blocks"][0].clone()
}

fn choose(wiki: &mut Wiki, page: i64, section: Value) -> Answer {
    wiki.put(
        &format!("/pages/{page}/excerpt"),
        json!({"section": section}),
    )
}

#[test]
fn a_page_shows_one_section_of_another_and_follows_it() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let source = wiki.page(space, None, "Rules", "x");
    let hub = wiki.page(space, None, "Hub", "y");
    wiki.publish(source, "Rules", rules("Safety", "Wear a helmet"));
    wiki.publish(hub, "Hub", shows(source));
    assert_eq!(shown(&mut wiki, hub)["is_there"], false);
    assert!(is_refused(&choose(&mut wiki, source, json!("Nothing"))));
    assert_eq!(choose(&mut wiki, source, json!("Safety")), Answer::Done);
    let found = shown(&mut wiki, hub);
    assert_eq!(found["doc"]["content"].as_array().unwrap().len(), 1);
    assert!(found["doc"].to_string().contains("Wear a helmet"));
    assert_eq!(found["name"], "Rules");
    wiki.publish(source, "Rules", rules("On the quay", "Wear a vest"));
    assert!(shown(&mut wiki, hub)["doc"].to_string().contains("vest"));
    let sections = wiki.data(&format!("/pages/{source}/excerpt"));
    assert_eq!(sections["chosen"], "On the quay");
    assert_eq!(sections["all"], json!(["On the quay", "Wages"]));
    choose(&mut wiki, source, json!(""));
    assert!(shown(&mut wiki, hub)["doc"].to_string().contains("Before"));
    let edit = wiki.props(&format!("/pages/{hub}/edit"));
    let offer = json!({"key": format!("excerpt:{source}"), "name": "Rules"});
    assert!(edit["offers"].as_array().unwrap().contains(&offer));
    let back = wiki.props(&format!("/pages/{source}"))["backlinks"].clone();
    assert_eq!(back[0]["title"], "Hub");
    choose(&mut wiki, source, json!(null));
    assert_eq!(shown(&mut wiki, hub)["is_there"], false);
}

#[test]
fn an_excerpt_is_shown_and_chosen_only_by_those_who_may() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "view"}));
    let source = wiki.page(space, None, "Rules", "x");
    let hub = wiki.page(space, None, "Hub", "y");
    wiki.publish(source, "Rules", rules("Safety", "secret rule"));
    wiki.publish(hub, "Hub", shows(source));
    choose(&mut wiki, source, json!("Safety"));
    assert!(shown(wiki.ben(), hub).to_string().contains("secret rule"));
    let answer = choose(&mut wiki, source, json!("Wages"));
    assert!(matches!(answer, Answer::Denied), "{answer:?}");
    let answer = wiki.get(&format!("/pages/{source}/excerpt"));
    assert!(!matches!(answer, Answer::Data(_)));
    let only = json!({"view": [{"kind": "user", "id": "1"}], "edit": []});
    wiki.ada()
        .put(&format!("/pages/{source}/restrictions"), only);
    let hidden = shown(wiki.ben(), hub);
    assert_eq!(hidden["is_there"], false);
    assert!(!hidden.to_string().contains("Rules"));
}

#[test]
fn a_copied_branch_shows_its_own_excerpts() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let hub = wiki.page(space, None, "Hub", "y");
    let source = wiki.page(space, Some(hub), "Rules", "x");
    wiki.publish(source, "Rules", rules("Safety", "Wear a helmet"));
    choose(&mut wiki, source, json!("Safety"));
    wiki.publish(hub, "Hub", shows(source));
    let input = json!({"space": space, "children": true});
    let Answer::Redirect(to) = wiki.post(&format!("/pages/{hub}/copy"), input) else {
        panic!("the copy opens");
    };
    let found = wiki.props(&to)["blocks"][0].clone();
    assert_ne!(found["key"], json!(format!("excerpt:{source}")));
    assert!(found["doc"].to_string().contains("Wear a helmet"));
}
