use crate::archives::{bring, fetch};
use crate::kit::{Wiki, is_refused, paragraph, titles};
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn shown(wiki: &mut Wiki, path: &str) -> Vec<String> {
    titles(&wiki.props(path)["frame"]["shortcuts"])
}

fn set(wiki: &mut Wiki, page: i64, input: Value) -> Answer {
    let path = format!("/spaces/TEAM/shortcuts/{page}");
    wiki.app.visit(acloud::http::Method::Put, &path, &input)
}

#[test]
fn shortcuts_of_a_space_stand_in_their_order_and_follow_the_title() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let other = wiki.space("crew", json!({}));
    let rules = wiki.page(space, None, "Rules", "x");
    let radio = wiki.page(space, None, "Radio", "x");
    let rota = wiki.page(other, None, "Rota", "x");
    for page in [rules, radio, rota, radio] {
        wiki.put(
            &format!("/spaces/TEAM/shortcuts/{page}"),
            json!({"on": true}),
        );
    }
    let path = format!("/pages/{rules}");
    assert_eq!(shown(&mut wiki, &path), ["Rules", "Rota", "Radio"]);
    set(&mut wiki, radio, json!({"on": true, "before": rules}));
    assert_eq!(
        shown(&mut wiki, "/spaces/TEAM/pages"),
        ["Radio", "Rules", "Rota"]
    );
    let doc = json!({"type": "doc", "content": [paragraph("x")]});
    wiki.publish(rota, "Watch list", doc);
    set(&mut wiki, rules, json!({"on": false}));
    assert_eq!(shown(&mut wiki, &path), ["Radio", "Watch list"]);
    assert!(shown(&mut wiki, &format!("/pages/{rota}")).is_empty());
    wiki.put(
        &format!("/pages/{radio}/state"),
        json!({"state": "trashed"}),
    );
    assert_eq!(shown(&mut wiki, &path), ["Watch list"]);
    wiki.put(
        &format!("/pages/{radio}/state"),
        json!({"state": "current"}),
    );
    assert_eq!(shown(&mut wiki, &path), ["Radio", "Watch list"]);
}

#[test]
fn only_an_admin_sets_shortcuts_and_nobody_sees_one_to_a_closed_page() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit"}));
    let closed = wiki.page(space, None, "Wages", "x");
    let open = wiki.page(space, None, "Rules", "x");
    let only = json!({"view": [{"kind": "user", "id": "1"}], "edit": []});
    wiki.put(&format!("/pages/{closed}/restrictions"), only);
    for page in [closed, open] {
        set(&mut wiki, page, json!({"on": true}));
    }
    let draft = wiki.draft(space, None, "Half");
    assert!(is_refused(&set(&mut wiki, draft, json!({"on": true}))));
    let path = format!("/pages/{open}");
    assert_eq!(shown(&mut wiki, &path), ["Wages", "Rules"]);
    wiki.ben();
    assert_eq!(shown(&mut wiki, &path), ["Rules"]);
    let answer = set(&mut wiki, open, json!({"on": false}));
    assert!(matches!(answer, Answer::Denied));
    assert_eq!(shown(&mut wiki, &path), ["Rules"]);
}

#[test]
fn a_space_holds_twenty_shortcuts_and_a_strange_page_is_not_found() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let mine = wiki.ben().space("own", json!({}));
    let strange = wiki.page(mine, None, "Private plan", "x");
    wiki.ada();
    let answer = set(&mut wiki, strange, json!({"on": true}));
    assert!(matches!(answer, Answer::NotFound));
    let pages: Vec<i64> = (0..21)
        .map(|n| wiki.page(space, None, &format!("P{n}"), "x"))
        .collect();
    for page in &pages[..20] {
        assert!(!is_refused(&set(&mut wiki, *page, json!({"on": true}))));
    }
    assert!(is_refused(&set(&mut wiki, pages[20], json!({"on": true}))));
    let moved = json!({"on": true, "before": pages[0]});
    assert!(!is_refused(&set(&mut wiki, pages[19], moved)));
    assert_eq!(shown(&mut wiki, "/spaces/TEAM/pages")[..2], ["P19", "P0"]);
}

#[test]
fn an_archive_of_a_space_keeps_its_shortcuts_for_an_admin() {
    for form in ["markdown", "html"] {
        let mut wiki = Wiki::start();
        let space = wiki.space("team", json!({}));
        let titles = ["Rules", "Radio", "Rota"];
        let pages = titles.map(|title| wiki.page(space, None, title, "x"));
        for page in [pages[2], pages[0]] {
            set(&mut wiki, page, json!({"on": true}));
        }
        let bytes = fetch(&mut wiki, "/spaces/TEAM/export", form);
        let there = wiki.space("copy", json!({"default_role": "edit"}));
        let own = wiki.page(there, None, "Own", "x");
        wiki.put(
            &format!("/spaces/COPY/shortcuts/{own}"),
            json!({"on": true}),
        );
        wiki.ben();
        bring(&mut wiki, "COPY", "harbour.zip", &bytes);
        assert_eq!(shown(&mut wiki, "/spaces/COPY/pages"), ["Own"], "{form}");
        wiki.ada();
        bring(&mut wiki, "COPY", "harbour.zip", &bytes);
        let all = shown(&mut wiki, "/spaces/COPY/pages");
        assert_eq!(all, ["Own", "Rota", "Rules"], "{form}");
    }
}
