use acloud::serde_json::{Value, json};

use crate::archives::{bring, zipped};
use crate::kit::Wiki;

struct Below {
    wiki: Wiki,
    top: i64,
    theirs: i64,
}

fn a_page_of_ben_below_a_closed_one() -> Below {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit"}));
    let top = wiki.page(space, None, "Wages", "x");
    let theirs = wiki.ben().page(space, Some(top), "Bonus", "x");
    close(&mut wiki, top);
    wiki.ben();
    assert!(wiki.is_closed(top));
    assert!(!wiki.is_closed(theirs));
    Below { wiki, top, theirs }
}

fn close(wiki: &mut Wiki, page: i64) {
    let only = json!({"view": [{"kind": "user", "id": "1"}], "edit": []});
    wiki.ada().put(&format!("/pages/{page}/restrictions"), only);
}

fn hides(told: &Value) {
    assert!(!told.to_string().contains("Wages"), "{told}");
}

#[test]
fn whoever_shares_learns_that_a_page_above_is_closed_but_not_which() {
    let mut below = a_page_of_ben_below_a_closed_one();
    for whom in ["3", "groups/20"] {
        let path = format!("/pages/{}/share/{whom}", below.theirs);
        let door = below.wiki.ben().data(&path);
        hides(&door);
        assert_eq!(door["is_open"], false);
        assert_eq!(door["may_open"], false);
        assert_eq!(door["is_closed_above"], true);
        let seen = below.wiki.ada().data(&path);
        assert_eq!(seen["pages"], json!(["Wages"]));
        assert_eq!(seen["is_closed_above"], false);
    }
}

#[test]
fn a_page_found_does_not_name_the_closed_page_above_it() {
    let mut below = a_page_of_ben_below_a_closed_one();
    for path in ["/find/pages?q=bonus", "/find/places?q=bonus"] {
        let found = below.wiki.ben().data(path);
        assert_eq!(found[0]["title"], "Bonus");
        hides(&found);
        let seen = below.wiki.ada().data(path);
        assert_eq!(seen[0]["above"], "Wages");
    }
}

#[test]
fn a_page_below_a_closed_one_names_it_nowhere() {
    let mut below = a_page_of_ben_below_a_closed_one();
    let (page, top) = (below.theirs, below.top);
    for path in [
        format!("/pages/{page}"),
        format!("/pages/{page}/edit"),
        format!("/pages/{page}/history"),
        format!("/pages/{page}/export"),
        "/search?q=bonus".to_owned(),
        "/spaces/TEAM/pages".to_owned(),
        "/spaces/TEAM/several".to_owned(),
        "/mine".to_owned(),
        "/".to_owned(),
    ] {
        let shown = below.wiki.ben().props(&path);
        hides(&shown);
    }
    hides(
        &below
            .wiki
            .ben()
            .data(&format!("/pages/{page}/restrictions")),
    );
    assert!(below.wiki.ben().is_closed(top));
}

#[test]
fn an_import_no_longer_names_a_page_that_was_closed_to_whoever_brought_it_in() {
    let mut wiki = Wiki::start();
    wiki.space("team", json!({"default_role": "edit"}));
    let zip = zipped(&[("Plan.md", b"# Plan\n\nx".as_slice())]);
    let (path, shown) = bring(wiki.ben(), "TEAM", "notes.zip", &zip);
    let page = shown["made"][0]["id"].as_i64().expect("a page made");
    let owner = format!("/pages/{page}/owner");
    wiki.ada().put(&owner, json!({"person": "1"}));
    close(&mut wiki, page);
    assert!(wiki.ben().is_closed(page));
    assert_eq!(wiki.props(&path)["made"], json!([]));
}
