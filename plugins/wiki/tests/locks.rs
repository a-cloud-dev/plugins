use crate::archives::{bring, fetch, id_of, outline, zipped};
use crate::kit::{Wiki, titles};
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn page(id: u8, title: &str, parent: &str) -> String {
    format!(
        "<object class=\"Page\"><id name=\"id\">{id}</id><property name=\"title\">{title}</property><property name=\"parent\" class=\"Page\"><id name=\"id\">{parent}</id></property></object>
         <object class=\"BodyContent\"><id name=\"id\">9{id}</id><property name=\"body\"><![CDATA[<p>words of {title}</p>]]></property><property name=\"content\" class=\"Page\"><id name=\"id\">{id}</id></property></object>"
    )
}

fn lock(page: u8, kind: &str) -> String {
    format!(
        "<object class=\"ContentPermissionSet\"><id name=\"id\">7{page}</id><property name=\"type\"><![CDATA[{kind}]]></property>
         <property name=\"owningContent\" class=\"Page\"><id name=\"id\">{page}</id></property>
         <collection name=\"contentPermissions\"><element class=\"ContentPermission\"><id name=\"id\">8{page}</id></element></collection></object>"
    )
}

fn told(shown: &Value) -> Vec<(String, String)> {
    let word = |one: &Value, name: &str| one[name].as_str().unwrap_or_default().to_owned();
    let all = shown["problems"].as_array().expect("a list").iter();
    all.map(|one| (word(one, "kind"), word(one, "title")))
        .collect()
}

fn locked(kinds: &[(&str, &str)]) -> Vec<(String, String)> {
    let all = kinds.iter();
    all.map(|(kind, title)| ((*kind).to_owned(), (*title).to_owned()))
        .collect()
}

fn refused(wiki: &mut Wiki, path: &str) -> bool {
    !matches!(wiki.get(path), Answer::Page(page) if page.name == "WikiPageView")
}

#[test]
fn a_page_restricted_in_confluence_stays_closed_after_the_import() {
    let mut wiki = Wiki::start();
    wiki.space("team", json!({"default_role": "edit"}));
    let parts = [
        page(1, "Harbour", ""),
        page(2, "Wages", "1"),
        page(3, "Bonus", "2"),
        page(4, "Rules", "1"),
        lock(2, "View"),
        lock(4, "Edit"),
        lock(1, "Share"),
    ];
    let xml = format!("<hibernate-generic>{}</hibernate-generic>", parts.concat());
    let bytes = zipped(&[("entities.xml", xml.as_bytes())]);
    let (_, shown) = bring(wiki.ben(), "TEAM", "export.zip", &bytes);
    assert_eq!(shown["state"], "done", "{shown}");
    let expected = locked(&[("locked_edit", "Rules"), ("locked", "Wages")]);
    assert_eq!(told(&shown), expected);
    let bonus = id_of(&mut wiki, "Bonus");
    let rules = id_of(&mut wiki, "Rules");
    wiki.cleo();
    assert_eq!(outline(&mut wiki, "TEAM"), ["Home", "Harbour"]);
    assert!(refused(&mut wiki, &format!("/pages/{bonus}")));
    let hits = wiki.props("/search?q=words")["hits"].clone();
    assert_eq!(titles(&hits).len(), 2, "{hits}");
    let role = wiki.props(&format!("/pages/{rules}"))["page"]["role"].clone();
    assert_eq!(role, "comment");
    wiki.ada().props(&format!("/pages/{bonus}"));
    let wages = id_of(&mut wiki, "Wages");
    let cleo = json!({"view": [{"kind": "user", "id": "3"}], "edit": []});
    let path = format!("/pages/{wages}/restrictions");
    assert_eq!(wiki.ben().put(&path, cleo), Answer::Done);
    wiki.cleo().props(&format!("/pages/{bonus}"));
}

#[test]
fn an_archive_of_a_space_says_which_pages_were_restricted() {
    for form in ["markdown", "html"] {
        let mut wiki = Wiki::start();
        let space = wiki.space("team", json!({}));
        let wages = wiki.page(space, None, "Wages", "x");
        wiki.page(space, Some(wages), "Bonus", "y");
        let only = json!({"view": [{"kind": "user", "id": "3"}], "edit": []});
        wiki.put(&format!("/pages/{wages}/restrictions"), only);
        let bytes = fetch(&mut wiki, "/spaces/TEAM/export", form);
        wiki.space("copy", json!({"default_role": "view"}));
        let (_, shown) = bring(&mut wiki, "COPY", "space.zip", &bytes);
        assert_eq!(told(&shown), locked(&[("locked", "Wages")]), "{form}");
        let seen = outline(wiki.ben(), "COPY");
        assert!(!seen.contains(&"Wages".to_owned()), "{form} {seen:?}");
        assert!(!seen.contains(&"Bonus".to_owned()), "{form} {seen:?}");
    }
}

#[test]
fn a_copy_is_read_by_no_more_people_than_its_source() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit"}));
    let office = wiki.page(space, None, "Office", "x");
    let wages = wiki.page(space, Some(office), "Wages", "y");
    wiki.page(space, Some(wages), "Bonus", "z");
    let lock = |wiki: &mut Wiki, page: i64, person: &str| {
        let only = json!({"view": [{"kind": "user", "id": person}], "edit": []});
        wiki.put(&format!("/pages/{page}/restrictions"), only);
    };
    let copy = |wiki: &mut Wiki, page: i64| {
        let input = json!({"space": space, "children": true});
        let answer = wiki.post(&format!("/pages/{page}/copy"), input);
        crate::archives::moved_to(&answer)
    };
    lock(&mut wiki, office, "2");
    let to = copy(wiki.ben(), wages);
    let below = wiki.props(&to)["children"][0]["id"].clone();
    assert!(refused(wiki.cleo(), &to));
    assert!(refused(&mut wiki, &format!("/pages/{below}")));
    lock(wiki.ada(), wages, "2");
    let to = copy(wiki.ada(), wages);
    assert!(refused(wiki.ben(), &to));
    lock(wiki.ada(), office, "2");
    let to = copy(wiki.ada(), office);
    assert!(!refused(wiki.ben(), &to));
    assert!(refused(wiki.cleo(), &to));
}

#[test]
fn a_page_pulled_out_of_a_closed_branch_stays_closed() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit"}));
    let office = wiki.page(space, None, "Office", "x");
    let wages = wiki.page(space, Some(office), "Wages", "y");
    let bonus = wiki.page(space, Some(wages), "Bonus", "z");
    let crew = wiki.page(space, None, "Crew", "x");
    for (page, person) in [(office, "2"), (crew, "3")] {
        let only = json!({"view": [{"kind": "user", "id": person}], "edit": []});
        wiki.put(&format!("/pages/{page}/restrictions"), only);
    }
    let wages_at = format!("/pages/{wages}");
    let bonus_at = format!("/pages/{bonus}");
    let to = |wiki: &mut Wiki, place: Value| {
        let answer = wiki.post(&format!("{wages_at}/move"), place);
        assert!(!crate::kit::is_refused(&answer), "{answer:?}");
    };
    to(wiki.ben(), json!({"space": space}));
    assert!(refused(wiki.cleo(), &wages_at));
    assert!(refused(&mut wiki, &bonus_at));
    assert!(!refused(wiki.ben(), &bonus_at));
    let all = json!({"view": [], "edit": []});
    wiki.put(&format!("{wages_at}/restrictions"), all);
    assert!(!refused(wiki.cleo(), &bonus_at));
    to(wiki.ada(), json!({"space": space, "parent": office}));
    to(&mut wiki, json!({"space": space, "parent": crew}));
    assert!(!refused(wiki.cleo(), &bonus_at));
    assert!(refused(wiki.ben(), &bonus_at));
}
