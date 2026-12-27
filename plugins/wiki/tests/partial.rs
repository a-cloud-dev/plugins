use crate::kit::{Wiki, text};
use acloud::pages::Answer;
use acloud::serde_json::{Map, Value, from_str, json};

fn all(answer: &Answer, path: &str) -> Map<String, Value> {
    let Answer::Page(screen) = answer else {
        panic!("{path} showed {answer:?}");
    };
    from_str(&screen.props).unwrap()
}

fn files(answer: &Answer) -> usize {
    match answer {
        Answer::Page(screen) => screen.files.len(),
        _ => 0,
    }
}

fn a_wiki_with_everything() -> (Wiki, i64, i64) {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit", "colour": "#1a73e8"}));
    let home = wiki.home("TEAM");
    let plan = wiki.page(space, None, "Plan", "harbour");
    let below = wiki.page(space, Some(plan), "Berths", "harbour");
    wiki.put(
        &format!("/pages/{plan}/labels"),
        json!({"labels": ["port"]}),
    );
    wiki.put(
        &format!("/spaces/TEAM/shortcuts/{below}"),
        json!({"on": true}),
    );
    wiki.put(&format!("/pages/{plan}/marks/star"), json!({"on": true}));
    let remark = json!({"body": text("Is six too early?")});
    wiki.post(&format!("/pages/{plan}/comments"), remark);
    wiki.publish(below, "Berths", crate::kit::linked(plan));
    wiki.draft(space, None, "Not yet");
    (wiki, home, plan)
}

#[test]
fn a_property_asked_for_alone_is_the_same_as_in_the_whole_page() {
    let (mut wiki, home, plan) = a_wiki_with_everything();
    let page = |id: i64| format!("/pages/{id}");
    let mut paths = vec![page(home), page(plan), format!("/pages/{plan}/edit")];
    for path in ["/", "/tasks", "/spaces", "/search?q=harb", "/mine"] {
        paths.push(path.to_owned());
    }
    for part in ["pages", "blog", "settings", "files", "trash", "several"] {
        paths.push(format!("/spaces/TEAM/{part}"));
    }
    for path in &paths {
        wiki.get(path);
        let whole = wiki.get(path);
        let props = all(&whole, path);
        for (name, value) in &props {
            let part = wiki.app.visit_only(path, &[name]);
            let found = all(&part, path);
            assert_eq!(found.len(), 1, "{path} {name}");
            assert_eq!(&found[name], value, "{path} {name}");
            assert_eq!(files(&part), files(&whole), "{path} {name}");
        }
    }
}

#[test]
fn whoever_may_not_read_a_page_learns_nothing_from_a_part_of_it() {
    let (mut wiki, _, plan) = a_wiki_with_everything();
    let path = format!("/pages/{plan}");
    let parts = ["page", "doc", "comments", "labels", "children", "backlinks"];
    for part in parts {
        assert_eq!(
            all(&wiki.cleo().app.visit_only(&path, &[part]), &path).len(),
            1
        );
    }
    let only = json!({"view": [{"kind": "user", "id": "1"}], "edit": []});
    wiki.ada().put(&format!("{path}/restrictions"), only);
    for part in parts {
        let found = all(&wiki.cleo().app.visit_only(&path, &[part]), &path);
        assert!(found.is_empty(), "{part}: {found:?}");
    }
}
