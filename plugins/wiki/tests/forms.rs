use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Wiki, is_refused, text};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n1234567890";

fn picture(blob: &str) -> Value {
    json!({"type": "doc", "content": [
        {"type": "paragraph", "content": [{"type": "image", "attrs": {"src": format!("upload:{blob}")}}]}
    ]})
}

fn own(wiki: &mut Wiki) -> i64 {
    let rows = wiki.props("/spaces/TEAM/settings")["templates"].clone();
    rows[0]["custom"].as_i64().expect("an own template")
}

fn is_kept(wiki: &mut Wiki, blob: &str) -> bool {
    let held = wiki.app.stand_ins();
    held.blob(blob).is_some_and(|(_, kept)| kept)
}

#[test]
fn a_template_is_written_and_changed_without_a_page() {
    let mut wiki = Wiki::start();
    wiki.space("team", json!({}));
    let new = wiki.props("/spaces/TEAM/template");
    assert_eq!(new["id"], Value::Null);
    let blank = json!({"title": " ", "emoji": "", "doc": text("Agenda")});
    assert!(is_refused(&wiki.post("/spaces/TEAM/template", blank)));
    let first =
        json!({"title": "Round", "description": "Mondays", "emoji": "⚓", "doc": text("Agenda")});
    let home = Answer::Redirect("/spaces/TEAM/settings?part=templates".to_owned());
    assert_eq!(wiki.post("/spaces/TEAM/template", first), home);
    let id = own(&mut wiki);
    let path = format!("/spaces/TEAM/templates/{id}");
    let shown = wiki.props(&format!("{path}/edit"));
    assert_eq!(shown["doc"], text("Agenda"));
    let seen = shown["seen"].clone();
    let mut next =
        json!({"title": "Round", "emoji": "", "doc": text("Agenda and tide"), "seen": seen});
    assert_eq!(wiki.put(&path, next.clone()), home);
    let other = json!({"title": "Round", "emoji": "", "doc": text("Mine"), "seen": seen});
    assert!(is_refused(&wiki.put(&path, other)));
    let kept = wiki.data(&format!("/spaces/TEAM/templates/custom:{id}"));
    assert_eq!(kept["doc"], text("Agenda and tide"));
    next["doc"] = text("Mine");
    next["force"] = json!(true);
    assert_eq!(wiki.put(&path, next.clone()), home);
    wiki.grant("TEAM", "user", "2", "comment");
    assert_eq!(wiki.ben().put(&path, next.clone()), Answer::Denied);
    assert_eq!(wiki.get(&format!("{path}/edit")), Answer::Denied);
    assert_eq!(wiki.get("/spaces/TEAM/template"), Answer::Denied);
    assert_eq!(wiki.post("/spaces/TEAM/template", next), Answer::Denied);
}

#[test]
fn a_template_keeps_its_pictures_when_the_page_is_gone() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Plan", "x");
    let real = wiki.app.stand_ins().attach("map.png", "image/png", PNG);
    wiki.publish(page, "Plan", picture(&real.id));
    wiki.post(&format!("/pages/{page}/template"), json!({"title": "Plan"}));
    let attached = wiki.props(&format!("/pages/{page}"))["attachments"][0]["id"].clone();
    assert_eq!(
        wiki.delete(&format!("/attachments/{attached}")),
        Answer::Done
    );
    assert!(is_kept(&mut wiki, &real.id));
    let id = own(&mut wiki);
    let source = |shown: &Value| shown["doc"]["content"][0]["content"][0]["attrs"]["src"].clone();
    let preview = wiki.data(&format!("/spaces/TEAM/templates/custom:{id}"));
    assert!(
        source(&preview)
            .as_str()
            .is_some_and(|text| text.starts_with("data:image/png"))
    );

    let new = wiki.draft(space, None, "");
    let choice = json!({"template": format!("custom:{id}"), "values": {}});
    wiki.post(&format!("/pages/{new}/start"), choice);
    let edit = wiki.props(&format!("/pages/{new}/edit"));
    assert_eq!(edit["images"][0]["src"], format!("upload:{}", real.id));
    let path = format!("/spaces/TEAM/templates/{id}");
    assert_eq!(wiki.delete(&path), Answer::Done);
    assert!(is_kept(&mut wiki, &real.id));
}

#[test]
fn a_picture_leaves_with_the_last_template_that_shows_it() {
    let mut wiki = Wiki::start();
    wiki.space("team", json!({}));
    let real = wiki.app.stand_ins().attach("map.png", "image/png", PNG);
    let input = json!({"title": "Plan", "emoji": "", "doc": picture(&real.id)});
    wiki.post("/spaces/TEAM/template", input);
    assert!(is_kept(&mut wiki, &real.id));
    let id = own(&mut wiki);
    let path = format!("/spaces/TEAM/templates/{id}");
    let shown = wiki.props(&format!("{path}/edit"));
    assert_eq!(shown["images"].as_array().map(Vec::len), Some(1));
    let bare = json!({"title": "Plan", "emoji": "", "doc": text("words"), "seen": shown["seen"]});
    wiki.put(&path, bare);
    assert!(!is_kept(&mut wiki, &real.id));
}
