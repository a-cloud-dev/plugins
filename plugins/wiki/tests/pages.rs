use crate::kit::{Wiki, is_refused, titles};
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn roots(wiki: &mut Wiki, key: &str) -> Vec<String> {
    let tree = wiki.props(&format!("/spaces/{key}/pages"))["frame"]["tree"].clone();
    let nodes = tree.as_array().cloned().unwrap_or_default();
    titles(&json!(
        nodes
            .into_iter()
            .filter(|node| node["parent"].is_null())
            .collect::<Vec<_>>()
    ))
}

fn state(page: i64, wiki: &mut Wiki, target: &str) -> Answer {
    wiki.put(&format!("/pages/{page}/state"), json!({"state": target}))
}

#[test]
fn the_tree_opens_the_way_to_a_page_and_pages_reorder() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let a = wiki.page(space, None, "A", "a");
    let b = wiki.page(space, None, "B", "b");
    let deep = wiki.page(space, Some(a), "Deep", "d");
    let deeper = wiki.page(space, Some(deep), "Deeper", "e");
    let frame = wiki.props(&format!("/pages/{deeper}"))["frame"].clone();
    assert_eq!(titles(&frame["tree"]), ["Home", "A", "Deep", "Deeper", "B"]);
    assert_eq!(frame["tree"][3]["parent"], json!(deep));
    let crumbs: Vec<&str> = frame["crumbs"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c["label"].as_str())
        .collect();
    assert_eq!(crumbs, ["Space team", "A", "Deep"]);
    let first = json!({"space": space, "before": a});
    assert_eq!(wiki.post(&format!("/pages/{b}/move"), first), Answer::Done);
    assert_eq!(roots(&mut wiki, "TEAM"), ["Home", "B", "A"]);
    let into_itself = json!({"space": space, "parent": deeper});
    assert!(is_refused(
        &wiki.post(&format!("/pages/{a}/move"), into_itself)
    ));
}

#[test]
fn pages_move_with_their_children_only_with_edit_rights_on_both_sides() {
    let mut wiki = Wiki::start();
    let one = wiki.space("one", json!({}));
    let two = wiki.space("two", json!({}));
    let page = wiki.page(one, None, "Guide", "x");
    let child = wiki.page(one, Some(page), "Part", "y");
    wiki.grant("ONE", "user", "2", "edit");
    wiki.grant("TWO", "user", "2", "view");
    let there = json!({"space": two});
    let path = format!("/pages/{page}/move");
    assert_eq!(wiki.ben().post(&path, there.clone()), Answer::Denied);
    wiki.ada().grant("TWO", "user", "2", "edit");
    assert_eq!(wiki.ben().post(&path, there), Answer::Done);
    assert_eq!(roots(&mut wiki, "ONE"), ["Home"]);
    assert_eq!(roots(&mut wiki, "TWO"), ["Home", "Guide"]);
    assert_eq!(
        wiki.props(&format!("/pages/{child}"))["frame"]["space"]["key"],
        "TWO"
    );
}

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
fn trash_and_archive_take_the_subtree_along_and_restore_brings_it_back() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let top = wiki.page(space, None, "Top", "harbour");
    let middle = wiki.page(space, Some(top), "Middle", "harbour");
    let low = wiki.page(space, Some(middle), "Low", "harbour");
    assert_eq!(state(low, &mut wiki, "trashed"), Answer::Done);
    assert_eq!(state(middle, &mut wiki, "archived"), Answer::Done);
    assert_eq!(state(top, &mut wiki, "trashed"), Answer::Done);
    assert!(wiki.found("q=harbour").is_empty());
    assert_eq!(wiki.titles("/spaces/TEAM/trash", "trashed"), ["Top", "Low"]);
    assert_eq!(wiki.titles("/spaces/TEAM/trash", "archived"), ["Middle"]);
    assert_eq!(state(middle, &mut wiki, "current"), Answer::Done);
    assert_eq!(roots(&mut wiki, "TEAM"), ["Home", "Middle"]);
    assert_eq!(state(top, &mut wiki, "current"), Answer::Done);
    assert_eq!(wiki.found("q=harbour").len(), 2);
    let home = wiki.home("TEAM");
    assert!(is_refused(&state(home, &mut wiki, "trashed")));
}

#[test]
fn pages_are_deleted_for_good_only_from_the_trash() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Top", "x");
    let blob = wiki.app.stand_ins().attach("a.txt", "text/plain", b"a");
    wiki.post(&format!("/pages/{page}/attachments"), json!({}));
    let path = format!("/pages/{page}");
    assert!(is_refused(&wiki.delete(&path)));
    state(page, &mut wiki, "trashed");
    wiki.grant("TEAM", "user", "2", "view");
    assert_eq!(wiki.ben().delete(&path), Answer::Denied);
    assert_eq!(wiki.ada().delete(&path), Answer::Done);
    assert!(wiki.is_closed(page));
    let kept = wiki.app.stand_ins().blob(&blob.id).map(|(_, kept)| kept);
    assert_ne!(kept, Some(true));
}

#[test]
fn old_trash_is_emptied_every_day() -> acloud::Result<()> {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let old = wiki.page(space, None, "Old", "x");
    wiki.page(space, Some(old), "Below", "x");
    let new = wiki.page(space, None, "New", "x");
    state(old, &mut wiki, "trashed");
    state(new, &mut wiki, "trashed");
    wiki.app.run(|| {
        acloud::db::statement(
            "UPDATE wiki_page SET state_at = state_at - interval '31 days' WHERE title IN ('Old', 'Below')",
        )
        .execute()
    })?;
    wiki.app.run_job("empty_trash", "")?;
    assert_eq!(wiki.titles("/spaces/TEAM/trash", "trashed"), ["New"]);
    assert!(wiki.is_closed(old));
    Ok(())
}

#[test]
fn the_look_and_marks_of_a_page_are_kept() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Plan", "x");
    let path = format!("/pages/{page}");
    let on = json!({"on": true});
    let put =
        |wiki: &mut Wiki, what: &str, input: Value| wiki.put(&format!("{path}/{what}"), input);
    let look = json!({"emoji": "⚓", "cover": "sky"});
    assert_eq!(put(&mut wiki, "look", look), Answer::Done);
    let foreign = json!({"emoji": "", "cover": "attachment:9"});
    assert!(is_refused(&put(&mut wiki, "look", foreign)));
    assert_eq!(put(&mut wiki, "marks/star", on.clone()), Answer::Done);
    assert_eq!(put(&mut wiki, "marks/watch", on), Answer::Done);
    wiki.grant("TEAM", "user", "2", "view");
    let seen = wiki.ben().props(&path);
    assert_eq!(seen["page"]["emoji"], "⚓");
    assert_eq!(seen["page"]["starred"], false);
    let mine = wiki.ada().props(&path);
    assert_eq!(mine["page"]["starred"], true);
    assert_eq!(mine["page"]["watching"], true);
    let home = wiki.props("/");
    assert_eq!(titles(&home["starred"]), ["Plan"]);
    assert_eq!(titles(&home["visited"]), ["Plan"]);
}

#[test]
fn reactions_count_once_per_person_and_labels_have_a_limit() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Plan", "x");
    wiki.grant("TEAM", "user", "2", "view");
    let path = format!("/pages/{page}");
    let reaction = format!("{path}/reaction");
    let like = json!({"emoji": "👍", "on": true});
    assert_eq!(wiki.ada().put(&reaction, like.clone()), Answer::Done);
    assert_eq!(wiki.ada().put(&reaction, like.clone()), Answer::Done);
    let other = json!({"emoji": "x", "on": true});
    assert!(is_refused(&wiki.ada().put(&reaction, other)));
    let many: Vec<String> = (0..21).map(|at| format!("l{at}")).collect();
    let labels = json!({"labels": many});
    assert!(is_refused(&wiki.put(&format!("{path}/labels"), labels)));
    assert_eq!(wiki.ben().put(&reaction, like), Answer::Done);
    assert_eq!(
        wiki.ben().props(&path)["reactions"][0],
        json!({"emoji": "👍", "count": 2, "mine": true})
    );
}

#[test]
fn a_page_becomes_the_home_page_and_moving_it_away_clears_it() {
    let mut wiki = Wiki::start();
    let one = wiki.space("one", json!({}));
    let two = wiki.space("two", json!({}));
    let page = wiki.page(one, None, "Start", "x");
    assert_eq!(
        wiki.put(&format!("/pages/{page}/home"), json!({})),
        Answer::Done
    );
    assert_eq!(wiki.home("ONE"), page);
    wiki.post(&format!("/pages/{page}/move"), json!({"space": two}));
    let answer = wiki.get("/spaces/ONE");
    assert_eq!(answer, Answer::Redirect("/spaces/ONE/pages".to_owned()));
}

#[test]
fn templates_make_pages_and_belong_to_one_space() {
    let mut wiki = Wiki::start();
    let one = wiki.space("one", json!({}));
    let two = wiki.space("two", json!({}));
    let list = wiki.data("/spaces/ONE/templates");
    assert_eq!(list.as_array().map(Vec::len), Some(24));
    let shown = wiki.data("/spaces/ONE/templates/builtin:incident");
    assert_eq!(shown["title"], "Incident");
    let german = wiki.data("/spaces/ONE/templates/builtin:incident?language=de");
    assert_eq!(german["title"], "Störung");
    let foreign = wiki.ben().get("/spaces/ONE/templates/builtin:incident");
    assert_eq!(foreign, Answer::NotFound);
    wiki.ada();
    for entry in list.as_array().unwrap() {
        let input = json!({"space": one, "template": entry["id"]});
        assert!(matches!(wiki.post("/pages", input), Answer::Redirect(_)));
    }
    let page = wiki.page(one, None, "Weekly", "agenda");
    let named = json!({"title": "Weekly notes", "description": "Every Monday"});
    assert_eq!(
        wiki.post(&format!("/pages/{page}/template"), named),
        Answer::Done
    );
    let id = wiki.props("/spaces/ONE/settings")["templates"][0]["custom"]
        .as_i64()
        .unwrap();
    let foreign = json!({"space": two, "template": format!("custom:{id}")});
    assert_eq!(wiki.post("/pages", foreign), Answer::NotFound);
    let path = format!("/spaces/ONE/templates/{id}");
    wiki.grant("ONE", "user", "2", "comment");
    let new = json!({"title": "Standup", "emoji": "", "doc": crate::kit::text("x"), "force": true});
    assert_eq!(wiki.ben().put(&path, new.clone()), Answer::Denied);
    assert!(matches!(wiki.ada().put(&path, new), Answer::Redirect(_)));
    assert_eq!(wiki.data("/spaces/ONE/templates")[24]["title"], "Standup");
    assert_eq!(wiki.delete(&path), Answer::Done);
}

#[test]
fn a_page_and_a_space_are_exported_in_tree_order() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Plan <1>", "a * b");
    wiki.page(space, Some(page), "Part", "y");
    wiki.draft(space, None, "Secret draft");
    let content = |wiki: &mut Wiki, path: &str, key: &str| {
        let Answer::Page(screen) = wiki.get(path) else {
            panic!("an export is shown");
        };
        let file = screen
            .files
            .iter()
            .find(|file| file.key == key)
            .expect("the file");
        let (bytes, is_kept) = {
            let held = wiki.app.stand_ins();
            let (bytes, is_kept) = held.blob(&crate::kit::stored(file)).expect("stored");
            (bytes.to_vec(), is_kept)
        };
        assert!(
            is_kept,
            "a file that is not kept is gone before it is fetched"
        );
        let text = String::from_utf8(bytes).unwrap();
        let work = json!({"files": [crate::kit::stored(file)]}).to_string();
        wiki.app.run_job("release_files", &work).unwrap();
        assert!(
            wiki.app
                .stand_ins()
                .blob(&crate::kit::stored(file))
                .is_none_or(|(_, is_kept)| !is_kept)
        );
        text
    };
    let one = content(&mut wiki, &format!("/pages/{page}/export"), "markdown");
    assert_eq!(one, "# Plan <1>\n\na \\* b\n\n");
    let all = content(&mut wiki, "/spaces/TEAM/export/1", "html");
    let at = |text: &str| all.find(text).unwrap_or(usize::MAX);
    assert!(at("Home") < at("Plan &lt;1&gt;") && at("Plan &lt;1&gt;</h1>") < at("<h1>Part"));
    assert!(!all.contains("Secret draft"));
    let home = all.split("<h1>Plan").next().unwrap_or_default();
    assert!(home.contains("Child pages</h4><ul><li><a href=\"/apps/wiki/pages/"));
}

#[test]
fn the_tree_holds_the_way_to_the_page_and_the_branches_opened_before() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let a = wiki.page(space, None, "A", "a");
    let b = wiki.page(space, None, "B", "b");
    let under = wiki.page(space, Some(a), "Under A", "x");
    wiki.page(space, Some(under), "Deep", "x");
    wiki.page(space, Some(b), "Under B", "y");
    let tree = |wiki: &mut Wiki, path: &str| wiki.props(path)["frame"]["tree"].clone();
    let shown = tree(&mut wiki, &format!("/pages/{under}"));
    assert_eq!(titles(&shown), ["Home", "A", "Under A", "Deep", "B"]);
    assert_eq!(shown[2]["parent"], json!(a));
    let plain = tree(&mut wiki, "/spaces/TEAM/pages");
    assert_eq!(titles(&plain), ["Home", "A", "B"]);
    let Answer::Data(below) = wiki.put(&format!("/pages/{b}/open"), json!({})) else {
        panic!("no branch");
    };
    assert!(below.contains("Under B") && !below.contains("Under A"));
    let later = tree(&mut wiki, "/spaces/TEAM/pages");
    assert_eq!(titles(&later), ["Home", "A", "B", "Under B"]);
}

#[test]
fn a_new_page_opens_empty_and_takes_a_template_until_it_is_published() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let empty = json!({"space": space, "parent": null, "title": "", "template": ""});
    let Answer::Redirect(path) = wiki.post("/pages", empty) else {
        panic!("no new page");
    };
    let page = path.trim_end_matches("/edit").to_owned();
    let list = wiki.data("/spaces/TEAM/templates");
    let choice = json!({"template": list[0]["id"]});
    wiki.post(&format!("{page}/start"), choice.clone());
    let text = wiki.props(&path)["draft"]["doc"].to_string();
    assert!(text.contains("heading"));
    let publication = json!({"title": "T", "doc": crate::kit::text("x"), "expected": 0, "summary": "", "quiet": true});
    wiki.post(&format!("{page}/publish"), publication);
    assert!(is_refused(&wiki.post(&format!("{page}/start"), choice)));
}

#[test]
fn the_overview_shows_what_others_changed_since_the_last_visit_and_nothing_else() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit"}));
    assert_eq!(wiki.props("/")["begun"], false);
    let page = wiki.page(space, None, "Plan", "one");
    assert_eq!(wiki.props("/")["begun"], true);
    let news = |wiki: &mut Wiki| wiki.ben().props("/")["feed"].clone();
    let is_plan = |row: &Value| row["title"] == "Plan";
    let first = news(&mut wiki);
    let row = first.as_array().unwrap().iter().find(|row| is_plan(row));
    assert_eq!(row.unwrap()["seen"], json!(null));
    let seen = wiki.ben().props(&format!("/pages/{page}?comments=true"));
    assert_eq!(seen["commenting"], true);
    assert!(!news(&mut wiki).as_array().unwrap().iter().any(is_plan));
    wiki.ada().publish(page, "Plan", crate::kit::text("two"));
    let again = news(&mut wiki)[0].clone();
    assert_eq!((&again["seen"], &again["version"]), (&json!(1), &json!(2)));
    assert_eq!(again["editor"], "Ada Berg");
    wiki.ben()
        .props(&format!("/pages/{page}/history?from=1&to=2"));
    assert!(!news(&mut wiki).as_array().unwrap().iter().any(is_plan));
    assert_eq!(wiki.ada().props("/")["feed"], json!([]));
}

#[test]
fn known_labels_of_a_space_are_only_for_those_who_see_it() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Plan", "one");
    wiki.put(
        &format!("/pages/{page}/labels"),
        json!({"labels": ["quay"]}),
    );
    assert_eq!(wiki.data("/spaces/TEAM/labels"), json!(["quay"]));
    let other = wiki.space("crew", json!({}));
    for title in ["One", "Two"] {
        let page = wiki.page(other, None, title, "x");
        let labels = json!({"labels": ["berth", "quay"]});
        wiki.put(&format!("/pages/{page}/labels"), labels);
    }
    assert_eq!(wiki.data("/spaces/TEAM/labels"), json!(["quay", "berth"]));
    let foreign = wiki.ben().get("/spaces/TEAM/labels");
    assert!(!matches!(foreign, Answer::Data(_)));
}
