use crate::archives::{bring, fetch, outline, zipped};
use crate::kit::{Wiki, is_refused, text, titles};
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn id_in(answer: &Answer) -> i64 {
    let Answer::Redirect(to) = answer else {
        panic!("nothing was made: {answer:?}");
    };
    let id = to.trim_start_matches("/pages/").trim_end_matches("/edit");
    id.parse().expect("an id")
}

fn post(wiki: &mut Wiki, space: i64, title: &str) -> i64 {
    let input = json!({"space": space, "title": title, "post": true});
    let id = id_in(&wiki.post("/pages", input));
    wiki.publish(id, title, text("The new crane is here"));
    id
}

fn blog(wiki: &mut Wiki, key: &str) -> Value {
    wiki.props(&format!("/spaces/{key}/blog"))
}

#[test]
fn a_long_blog_is_read_in_parts() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    for number in 0..23 {
        post(&mut wiki, space, &format!("Crane {number}"));
    }
    let first = blog(&mut wiki, "TEAM");
    assert_eq!(titles(&first["posts"]).len(), 20);
    let last = wiki.props("/spaces/TEAM/blog?page=1");
    assert_eq!(titles(&last["posts"]), ["Crane 2", "Crane 1", "Crane 0"]);
    let part = json!({"page": 1, "from": 21, "to": 23, "total": 23});
    assert_eq!(last["part"], part);
}

#[test]
fn posts_stand_in_the_blog_by_day_and_not_in_the_tree() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let first = post(&mut wiki, space, "Crane");
    post(&mut wiki, space, "Ferry");
    let draft = json!({"space": space, "title": "Not yet", "post": true});
    wiki.post("/pages", draft);

    let shown = blog(&mut wiki, "TEAM");
    assert_eq!(titles(&shown["posts"]), ["Ferry", "Crane"]);
    assert_eq!(titles(&shown["drafts"]), ["Not yet"]);
    assert_eq!(shown["posts"][0]["is_new"], false);
    assert_eq!(outline(&mut wiki, "TEAM"), ["Home"]);
    let page = wiki.props(&format!("/pages/{first}"));
    assert_eq!(page["frame"]["post"], true);
    assert!(page["page"]["posted_at"].is_string());

    let day = shown["posts"][1]["posted_at"].clone();
    wiki.publish(first, "Crane 2", text("It works"));
    let shown = blog(&mut wiki, "TEAM");
    assert_eq!(titles(&shown["posts"]), ["Ferry", "Crane 2"]);
    assert_eq!(shown["posts"][1]["posted_at"], day);
}

#[test]
fn others_see_new_posts_marked_but_no_drafts_and_nothing_restricted() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "view");
    post(&mut wiki, space, "Crane");
    let second = post(&mut wiki, space, "Ferry");
    let draft = json!({"space": space, "title": "Not yet", "post": true});
    wiki.post("/pages", draft);

    let shown = blog(wiki.ben(), "TEAM");
    assert_eq!(titles(&shown["posts"]), ["Ferry", "Crane"]);
    assert_eq!(shown["drafts"], json!([]));
    assert_eq!(shown["posts"][0]["is_new"], true);
    wiki.ben().get(&format!("/pages/{second}"));
    assert_eq!(blog(wiki.ben(), "TEAM")["posts"][0]["is_new"], false);
    assert_eq!(wiki.cleo().get("/spaces/TEAM/blog"), Answer::NotFound);

    let only_ada = json!({"view": [{"kind": "user", "id": "1"}]});
    let answer = wiki
        .ada()
        .put(&format!("/pages/{second}/restrictions"), only_ada);
    assert_eq!(answer, Answer::Done);
    assert_eq!(titles(&blog(wiki.ben(), "TEAM")["posts"]), ["Crane"]);
}

#[test]
fn a_post_never_gets_into_the_tree_but_a_copy_of_it_can() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let other = wiki.space("crew", json!({}));
    let home = wiki.home("TEAM");
    let one = post(&mut wiki, space, "Crane");

    let below = json!({"space": space, "parent": one, "title": "x"});
    assert!(is_refused(&wiki.post("/pages", below)));
    let under = json!({"space": space, "parent": home});
    assert!(is_refused(
        &wiki.post(&format!("/pages/{one}/move"), under.clone())
    ));
    assert!(is_refused(
        &wiki.put(&format!("/pages/{one}/home"), json!({}))
    ));

    let there = json!({"space": other});
    assert_eq!(
        wiki.post(&format!("/pages/{one}/move"), there.clone()),
        Answer::Done
    );
    assert_eq!(titles(&blog(&mut wiki, "CREW")["posts"]), ["Crane"]);
    assert_eq!(blog(&mut wiki, "TEAM")["posts"], json!([]));

    wiki.post(&format!("/pages/{one}/copy"), there);
    assert_eq!(
        blog(&mut wiki, "CREW")["posts"].as_array().map(Vec::len),
        Some(2)
    );
    let page = id_in(&wiki.post(&format!("/pages/{one}/copy"), under));
    let page = wiki.props(&format!("/pages/{page}"));
    assert_eq!(page["frame"]["post"], false);
    assert_eq!(page["frame"]["tree"][1]["parent"], home);

    for state in ["trashed", "current"] {
        wiki.put(&format!("/pages/{one}/state"), json!({"state": state}));
    }
    assert_eq!(outline(&mut wiki, "CREW"), ["Home"]);
    assert_eq!(
        blog(&mut wiki, "CREW")["posts"].as_array().map(Vec::len),
        Some(2)
    );
}

#[test]
fn posts_leave_and_come_back_with_their_day() {
    for form in ["markdown", "html"] {
        let mut wiki = Wiki::start();
        let space = wiki.space("team", json!({}));
        post(&mut wiki, space, "Crane");
        let day = blog(&mut wiki, "TEAM")["posts"][0]["posted_at"].clone();
        let bytes = fetch(&mut wiki, "/spaces/TEAM/export", form);
        wiki.space("copy", json!({}));
        let (_, shown) = bring(&mut wiki, "COPY", "space.zip", &bytes);
        assert_eq!(shown["problems"], json!([]));
        let shown = blog(&mut wiki, "COPY");
        assert_eq!(titles(&shown["posts"]), ["Crane"], "{form}");
        assert_eq!(shown["posts"][0]["posted_at"], day);
        assert!(!outline(&mut wiki, "COPY").contains(&"Crane".to_owned()));
    }
}

#[test]
fn blog_posts_of_confluence_keep_their_day() {
    let mut wiki = Wiki::start();
    wiki.space("team", json!({}));
    let entities = r#"<?xml version="1.0"?><hibernate-generic>
<object class="Page"><id name="id">1</id><property name="title">Harbour</property><property name="contentStatus">current</property></object>
<object class="BlogPost"><id name="id">2</id><property name="title">New ferry</property><property name="creationDate">2024-03-01 10:11:12.000</property><property name="contentStatus">current</property></object>
<object class="BodyContent"><id name="id">3</id><property name="body"><![CDATA[<p>She sails</p>]]></property><property name="content" class="BlogPost"><id name="id">2</id></property></object>
</hibernate-generic>"#;
    let bytes = zipped(&[("entities.xml", entities.as_bytes())]);
    bring(&mut wiki, "TEAM", "export.zip", &bytes);
    let shown = blog(&mut wiki, "TEAM");
    assert_eq!(titles(&shown["posts"]), ["New ferry"]);
    let day = shown["posts"][0]["posted_at"].as_str().expect("a day");
    assert!(day.starts_with("2024-03-01T10:11:12"), "{day}");
    assert!(outline(&mut wiki, "TEAM").contains(&"Harbour".to_owned()));
}

#[test]
fn the_day_of_a_post_is_set_by_hand_but_never_ahead() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "view");
    let old = post(&mut wiki, space, "Old crane");
    post(&mut wiki, space, "Crane");
    let at = format!("/pages/{old}/posted");
    let day = json!({"at": "2024-03-01T10:00:00Z"});
    assert_eq!(wiki.ben().put(&at, day.clone()), Answer::Denied);
    assert_eq!(wiki.ada().put(&at, day.clone()), Answer::Done);
    let shown = blog(&mut wiki, "TEAM");
    assert_eq!(titles(&shown["posts"]), ["Crane", "Old crane"]);
    assert_eq!(shown["posts"][1]["posted_at"], "2024-03-01T10:00:00Z");
    let ahead = json!({"at": "2999-01-01T10:00:00Z"});
    assert!(is_refused(&wiki.put(&at, ahead)));
    let page = wiki.page(space, None, "Plan", "one");
    let answer = wiki.put(&format!("/pages/{page}/posted"), day);
    assert_eq!(answer, Answer::NotFound);
}
