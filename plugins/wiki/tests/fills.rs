use crate::archives::{bring, fetch};
use crate::kit::{Wiki, is_refused, mention, paragraph};
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

const LABEL: &str = "label:k:fc:che";

fn with(keys: &[&str]) -> Value {
    let blocks = keys
        .iter()
        .map(|key| json!({"type": "appBlock", "attrs": {"key": key}}));
    json!({"type": "doc", "content": blocks.collect::<Vec<_>>()})
}

fn links(fill: &Value) -> Vec<&str> {
    let links = fill["links"].as_array().unwrap().iter();
    links.map(|one| one["title"].as_str().unwrap()).collect()
}

fn block<'a>(props: &'a Value, key: &str) -> &'a Value {
    let mut found = props["blocks"].as_array().unwrap().iter();
    found.find(|one| one["key"] == key).unwrap()
}

fn todo(words: &str) -> Value {
    let mut line = mention(1)["content"][0].clone();
    line["attrs"] = json!({"list": {"level": 0, "kind": "bullet", "text": "☐"}});
    line["content"][0]["text"] = json!(words);
    json!({"type": "doc", "content": [line]})
}

fn hub(wiki: &mut Wiki) -> (i64, i64, i64) {
    let space = wiki.space("team", json!({"default_role": "view"}));
    let hub = wiki.page(space, None, "Hub", "start");
    let open = wiki.page(space, Some(hub), "Berths", "Pier B is free");
    let hidden = wiki.page(space, Some(hub), "Wages", "secret sum");
    for page in [open, hidden] {
        let labels = json!({"labels": ["küche"]});
        wiki.put(&format!("/pages/{page}/labels"), labels);
    }
    wiki.publish(open, "Berths", todo("paint "));
    let only = json!({"view": [{"kind": "user", "id": "1"}], "edit": []});
    wiki.put(&format!("/pages/{hidden}/restrictions"), only);
    let (shown, closed) = (format!("include:{open}"), format!("include:{hidden}"));
    let keys = ["children", "tasks", "recent", LABEL, &shown, &closed];
    wiki.publish(hub, "Hub", with(&keys));
    (hub, open, hidden)
}

#[test]
fn blocks_show_pages_labels_and_tasks() {
    let mut wiki = Wiki::start();
    let (hub, open, _) = hub(&mut wiki);
    let ada = wiki.props(&format!("/pages/{hub}"));
    assert_eq!(links(block(&ada, "children")), ["Berths", "Wages"]);
    assert_eq!(links(block(&ada, LABEL)), ["Berths", "Wages"]);
    assert_eq!(block(&ada, LABEL)["name"], "küche");
    assert_eq!(block(&ada, "tasks")["links"][0]["title"], "paint");
    assert_eq!(
        block(&ada, "tasks")["links"][0]["note"],
        "Berths · Ada Berg"
    );
    let source = wiki.props(&format!("/pages/{open}"));
    assert_eq!(source["backlinks"][0]["title"], "Hub");
}

#[test]
fn blocks_hide_what_their_reader_may_not_see() {
    let mut wiki = Wiki::start();
    let (hub, open, hidden) = hub(&mut wiki);
    let ben = wiki.ben().props(&format!("/pages/{hub}"));
    assert_eq!(links(block(&ben, "children")), ["Berths"]);
    assert_eq!(links(block(&ben, LABEL)), ["Berths"]);
    assert_eq!(links(block(&ben, "recent")), ["Berths", "🏠 Home"]);
    let closed = format!("include:{hidden}");
    assert!(
        block(&ben, &format!("include:{open}"))["doc"]
            .to_string()
            .contains("paint")
    );
    assert_eq!(block(&ben, &closed)["is_there"], false);
    assert!(!ben.to_string().contains("secret sum"));
    let asked = wiki.data(&format!(
        "/pages/{hub}/blocks?keys=children,nonsense,{closed}"
    ));
    assert_eq!(asked.as_array().unwrap().len(), 2);
    let answer = wiki.get(&format!("/pages/{hidden}/blocks?keys=children"));
    assert!(!matches!(answer, Answer::Data(_)));
}

#[test]
fn an_included_page_brings_no_blocks_of_its_own_and_not_itself() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let one = wiki.page(space, None, "One", "x");
    let two = wiki.page(space, None, "Two", "y");
    let mut doc = with(&[&format!("include:{one}")]);
    doc["content"]
        .as_array_mut()
        .unwrap()
        .push(paragraph("tail"));
    wiki.publish(two, "Two", doc);
    wiki.publish(
        one,
        "One",
        with(&[&format!("include:{two}"), &format!("include:{one}")]),
    );
    let shown = wiki.props(&format!("/pages/{one}"));
    let inside = &block(&shown, &format!("include:{two}"))["doc"]["content"];
    assert_eq!(inside.as_array().unwrap().len(), 1);
    assert_eq!(block(&shown, &format!("include:{one}"))["is_there"], false);
}

#[test]
fn an_old_list_of_child_pages_becomes_a_block_and_a_wrong_key_is_refused() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Hub", "x");
    let old = json!({"type": "doc", "content": [{"type": "paragraph", "content": [
        {"type": "text", "text": "Child pages", "marks": [{"type": "link", "attrs": {"href": "/apps/wiki/children"}}]}
    ]}]});
    wiki.publish(page, "Hub", old);
    let shown = wiki.props(&format!("/pages/{page}"));
    assert_eq!(shown["doc"], with(&["children"]));
    assert_eq!(block(&shown, "children")["is_there"], true);
    let input = json!({"title": "Hub", "doc": with(&["a b"]), "expected": 1});
    assert!(is_refused(
        &wiki.post(&format!("/pages/{page}/publish"), input)
    ));
}

#[test]
fn the_editor_offers_labels_and_pages_as_blocks() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let one = wiki.page(space, None, "One", "x");
    let two = wiki.page(space, None, "Two", "y");
    wiki.put(
        &format!("/pages/{one}/labels"),
        json!({"labels": ["crane"]}),
    );
    let three = wiki.page(space, None, "Three", "z");
    wiki.props(&format!("/pages/{one}"));
    let edit = wiki.props(&format!("/pages/{two}/edit"));
    let offers = edit["offers"].as_array().unwrap();
    assert!(offers.contains(&json!({"key": "label:crane", "name": "crane"})));
    assert!(offers.contains(&json!({"key": format!("include:{one}"), "name": "One"})));
    let never_read = json!({"key": format!("include:{three}"), "name": "Three"});
    assert_eq!(offers.iter().filter(|one| **one == never_read).count(), 1);
}

#[test]
fn an_archive_keeps_its_blocks_and_links_to_an_included_page() {
    for form in ["markdown", "html"] {
        let mut wiki = Wiki::start();
        let space = wiki.space("team", json!({}));
        let one = wiki.page(space, None, "One", "x");
        let two = wiki.page(space, None, "Two", "y");
        let keys = ["children", "tasks", LABEL, &format!("include:{one}")];
        wiki.publish(two, "Two", with(&keys));
        let bytes = fetch(&mut wiki, "/spaces/TEAM/export", form);
        wiki.space("copy", json!({}));
        let (_, shown) = bring(&mut wiki, "COPY", "space.zip", &bytes);
        assert_eq!(shown["problems"], json!([]), "{shown}");
        let hits = wiki.props("/search?q=Two&space=COPY")["hits"].clone();
        let copies = hits.as_array().unwrap().iter();
        let copy = copies.filter_map(|hit| hit["id"].as_i64()).max().unwrap();
        let doc = wiki.props(&format!("/pages/{copy}"))["doc"].clone();
        let blocks = doc["content"].as_array().unwrap();
        for (at, key) in keys[..3].iter().enumerate() {
            assert_eq!(blocks[at]["attrs"]["key"], *key, "{form} {doc}");
        }
        assert_eq!(blocks[3]["content"][0]["text"], "One", "{form} {doc}");
        assert!(blocks[3].to_string().contains("/apps/wiki/pages/"));
    }
}

#[test]
fn a_page_shows_the_latest_posts_and_the_tasks_that_are_late() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "view"}));
    let page = wiki.page(space, None, "Plan", "x");
    let due = |words: &str, day: &str| {
        let mut line = todo(words)["content"][0].clone();
        let mark = json!({"type": "due", "attrs": {"date": day}});
        line["content"].as_array_mut().unwrap().push(mark);
        line
    };
    let lines = [due("old ", "2020-01-05"), due("far ", "2090-01-05")];
    wiki.publish(page, "Plan", json!({"type": "doc", "content": lines}));
    for (title, view) in [
        ("Gate news", json!([])),
        ("Wage news", json!([{"kind": "user", "id": "1"}])),
    ] {
        let answer = wiki.post(
            "/pages",
            json!({"space": space, "title": title, "template": "", "post": true}),
        );
        let Answer::Redirect(to) = answer else {
            panic!("no draft")
        };
        let post: i64 = to.split('/').nth(2).unwrap().parse().unwrap();
        wiki.publish(
            post,
            title,
            json!({"type": "doc", "content": [paragraph("x")]}),
        );
        wiki.put(
            &format!("/pages/{post}/restrictions"),
            json!({"view": view, "edit": []}),
        );
    }
    let hub = wiki.page(space, None, "Hub", "x");
    wiki.publish(hub, "Hub", with(&["posts", "late", "tasks"]));
    let ada = wiki.props(&format!("/pages/{hub}"));
    assert_eq!(links(block(&ada, "late")), ["old"]);
    assert_eq!(links(block(&ada, "tasks")).len(), 2);
    assert_eq!(links(block(&ada, "posts")), ["Wage news", "Gate news"]);
    let ben = wiki.ben().props(&format!("/pages/{hub}"));
    assert_eq!(links(block(&ben, "posts")), ["Gate news"]);
}

#[test]
fn tasks_are_gathered_from_the_pages_below_and_from_those_with_a_label() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "view"}));
    let hub = wiki.page(space, None, "Meetings", "start");
    let year = wiki.page(space, Some(hub), "2026", "x");
    let deep = wiki.page(space, Some(year), "June", "x");
    let closed = wiki.page(space, Some(year), "Wages", "x");
    let beside = wiki.page(space, None, "Beside", "x");
    let tasks = [(deep, "paint "), (closed, "raise "), (beside, "sweep ")];
    for (page, words) in tasks {
        wiki.publish(page, "Notes", todo(words));
    }
    for page in [beside, closed] {
        let labels = json!({"labels": ["küche"]});
        wiki.put(&format!("/pages/{page}/labels"), labels);
    }
    let only = json!({"view": [{"kind": "user", "id": "1"}], "edit": []});
    wiki.put(&format!("/pages/{closed}/restrictions"), only);
    let named = "todo:k:fc:che";
    wiki.publish(hub, "Meetings", with(&["below", named]));
    let ada = wiki.props(&format!("/pages/{hub}"));
    let mut found = links(block(&ada, "below"));
    found.sort_unstable();
    assert_eq!(found, ["paint", "raise"]);
    assert_eq!(block(&ada, named)["name"], "küche");
    let offers = wiki.props(&format!("/pages/{hub}/edit"))["offers"].clone();
    let offered = json!({"key": named, "name": "küche"});
    assert!(offers.as_array().unwrap().contains(&offered));
    let ben = wiki.ben().props(&format!("/pages/{hub}"));
    assert_eq!(links(block(&ben, "below")), ["paint"]);
    assert_eq!(links(block(&ben, named)), ["sweep"]);
    let home = wiki.ada().data("/find/pages?q=Home")[0]["id"].clone();
    let input = json!({"title": "Home", "doc": with(&["below"]), "expected": 1});
    wiki.post(&format!("/pages/{home}/publish"), input);
    let shown = wiki.ben().props(&format!("/pages/{home}"));
    let mut whole = links(block(&shown, "below"));
    whole.sort_unstable();
    assert_eq!(whole, ["paint", "sweep"]);
}

#[test]
fn a_new_home_page_lists_the_pages_that_came_with_the_space() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"starter": "team"}));
    let home = wiki.home("TEAM");
    let front = ["Meeting notes", "Decisions", "Goals"];
    let bare = |fill: &Value| -> Vec<String> {
        let words = links(fill).into_iter();
        words
            .map(|title| title.split_once(' ').unwrap().1.to_owned())
            .collect()
    };
    let shown = wiki.props(&format!("/pages/{home}"));
    assert_eq!(bare(block(&shown, "children")), front);
    wiki.page(space, None, "🧭 Beside", "a page next to the home page");
    let shown = wiki.props(&format!("/pages/{home}"));
    assert_eq!(bare(block(&shown, "children"))[3], "Beside");
}
