use crate::kit::Wiki;
use acloud::serde_json::json;

#[test]
fn an_assistant_finds_and_reads_only_what_the_person_may() {
    let mut wiki = Wiki::start();
    let open = wiki.space("team", json!({"default_role": "view"}));
    let closed = wiki.space("boss", json!({}));
    let page = wiki.page(open, None, "Mooring", "Two people hold the rope");
    let secret = wiki.page(closed, None, "Mooring fees", "rope costs");
    let found = wiki
        .app
        .tool("find_wiki_pages", &json!({"words": "rope"}))
        .unwrap();
    assert!(found.text.contains("Mooring fees"));
    wiki.ben();
    let spaces = wiki.app.tool("list_wiki_spaces", &json!({})).unwrap();
    assert_eq!(spaces.text, "TEAM: Space team");
    let found = wiki
        .app
        .tool("find_wiki_pages", &json!({"words": "rope"}))
        .unwrap();
    assert!(found.text.starts_with("Mooring (") && !found.text.contains("fees"));
    let read = wiki
        .app
        .tool("read_wiki_page", &json!({"page": page}))
        .unwrap();
    assert_eq!(read.text, "# Mooring\n\nTwo people hold the rope\n");
    assert!(
        wiki.app
            .tool("read_wiki_page", &json!({"page": secret}))
            .is_err()
    );
    let draft = json!({"space": "TEAM", "title": "X", "text": "y"});
    assert!(wiki.app.tool("draft_wiki_page", &draft).is_err());
}

#[test]
fn an_assistant_drafts_a_page_that_nobody_else_sees_and_comments() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit"}));
    let page = wiki.page(space, None, "Plan", "x");
    let input =
        json!({"space": "TEAM", "title": "Tides", "text": "## Low\n\n- [ ] look", "below": page});
    let made = wiki.app.tool("draft_wiki_page", &input).unwrap();
    let words = made.text.split("/pages/").nth(1).unwrap();
    let new: i64 = words.trim_end_matches("/edit").parse().unwrap();
    let draft = wiki.props(&format!("/pages/{new}/edit"))["draft"].clone();
    assert_eq!(draft["title"], "Tides");
    assert_eq!(draft["doc"]["content"][0]["type"], "heading");
    assert_eq!(draft["doc"]["content"][1]["attrs"]["list"]["text"], "☐");
    assert!(wiki.ben().is_closed(new));
    let input = json!({"page": page, "text": "Good **plan**"});
    wiki.app.tool("comment_on_wiki_page", &input).unwrap();
    let shown = wiki.ada().props(&format!("/pages/{page}"));
    assert_eq!(shown["comments"][0]["author"]["name"], "Ben Cole");
    let nothing = json!({"page": page, "text": " "});
    assert!(wiki.app.tool("comment_on_wiki_page", &nothing).is_err());
}
