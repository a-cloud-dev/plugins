use crate::kit::{Wiki, is_refused, paragraph, text, titles};
use acloud::Timestamp;
use acloud::db::statement;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

#[test]
fn search_finds_titles_and_texts_by_their_beginning_and_ranks_titles_first() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.page(space, None, "Harbour rules", "ships and cranes");
    wiki.page(
        space,
        None,
        "Arrivals",
        "The harbour opens at six. Größe zählt.",
    );
    assert_eq!(wiki.found("q=harb"), ["Harbour rules", "Arrivals"]);
    assert_eq!(wiki.found("q=harb+ship"), ["Harbour rules"]);
    assert_eq!(wiki.found("q=gr%C3%B6%C3%9Fe"), ["Arrivals"]);
    assert!(wiki.found("q=arbour").is_empty());
    assert!(wiki.found("q=").is_empty());
    assert!(wiki.found("q=opens&titles=yes").is_empty());
    assert_eq!(wiki.found("q=harb&titles=yes"), ["Harbour rules"]);
    let hits = wiki.props("/search?q=opens")["hits"].clone();
    assert!(
        hits[0]["excerpt"]
            .as_str()
            .unwrap()
            .contains("harbour opens")
    );
}

#[test]
fn search_stays_below_a_page_and_knows_the_names_of_files() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let top = wiki.page(space, None, "Top", "harbour");
    let middle = wiki.page(space, Some(top), "Middle", "harbour");
    wiki.page(space, Some(middle), "Low", "harbour");
    assert_eq!(wiki.found("q=harbour").len(), 3);
    let below = wiki.found(&format!("q=harbour&under={top}"));
    assert_eq!(below.len(), 2);
    assert!(!below.contains(&"Top".to_owned()));
    assert_eq!(wiki.found(&format!("under={middle}")), ["Low"]);
    let props = wiki.props(&format!("/search?under={middle}"));
    assert_eq!(props["place"]["title"], "Middle");
    wiki.app
        .stand_ins()
        .attach("Tide-table.pdf", "application/pdf", b"%PDF-1.4");
    wiki.post(&format!("/pages/{middle}/attachments"), json!({}));
    assert_eq!(wiki.found("q=tide"), ["Middle"]);
    assert_eq!(wiki.found("q=tide harbour"), ["Middle"]);
    assert_eq!(
        wiki.props("/search?q=tide")["hits"][0]["file"],
        "Tide-table.pdf"
    );
    assert!(wiki.found("q=tide&titles=yes").is_empty());
    let files = wiki.props("/search?q=tide&kind=file")["hits"].clone();
    assert_eq!(files[0]["file"], "Tide-table.pdf");
    assert_eq!(wiki.found("kind=file&author=me"), ["Middle"]);
    assert!(wiki.found("q=harbour&kind=file").is_empty());
}

#[test]
fn search_filters_and_ignores_trash_and_drafts() {
    let mut wiki = Wiki::start();
    let one = wiki.space("one", json!({}));
    let two = wiki.space("two", json!({}));
    wiki.grant("ONE", "user", "2", "edit");
    let first = wiki.page(one, None, "First", "harbour");
    wiki.page(two, None, "Second", "harbour");
    wiki.ben().page(one, None, "Third", "harbour");
    let gone = wiki.ada().page(one, None, "Gone", "harbour");
    wiki.put(&format!("/pages/{gone}/state"), json!({"state": "trashed"}));
    wiki.draft(one, None, "harbour draft");
    wiki.put(
        &format!("/pages/{first}/labels"),
        json!({"labels": ["port"]}),
    );
    assert_eq!(wiki.found("q=harbour").len(), 3);
    assert_eq!(wiki.found("q=harbour&space=TWO"), ["Second"]);
    assert_eq!(wiki.found("q=harbour&label=port"), ["First"]);
    assert_eq!(wiki.found("label=port"), ["First"]);
    assert_eq!(wiki.found("q=harbour&author=2"), ["Third"]);
    assert_eq!(wiki.ben().found("author=me"), ["Third"]);
    assert_eq!(wiki.props("/search")["editors"][0]["id"], "1");
    wiki.cleo();
    assert_eq!(wiki.props("/search")["editors"], json!([]));
    wiki.ada();
    assert_eq!(wiki.found("q=harbour&days=7").len(), 3);
}

#[test]
fn a_changed_page_is_found_by_its_new_words_only() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Plan", "anchor");
    wiki.publish(page, "Plan", text("lighthouse"));
    assert!(wiki.found("q=anchor").is_empty());
    assert_eq!(wiki.found("q=lighthouse"), ["Plan"]);
    let entry = wiki.app.stand_ins().search[&page.to_string()].clone();
    assert_eq!(
        (entry.title.as_str(), entry.text.as_str()),
        ("Plan", "lighthouse")
    );
}

#[test]
fn the_whole_index_can_be_read_again() -> acloud::Result<()> {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    for at in 0..5 {
        wiki.page(space, None, &format!("Page {at}"), "x");
    }
    let mut after = None;
    let mut seen = 0;
    loop {
        let batch = wiki.app.search_entries(after, 2)?;
        seen += batch.entries.len();
        after = batch.next;
        if after.is_none() {
            break;
        }
    }
    assert_eq!(seen, 6);
    Ok(())
}

#[test]
fn the_start_page_of_the_cloud_names_recent_pages_only_to_those_who_may_see_them()
-> acloud::Result<()> {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.page(space, None, "Plan", "x");
    let day = std::time::Duration::from_secs(86_400);
    let (start, end) = (Timestamp::now().minus(day), Timestamp::now().plus(day));
    wiki.grant("TEAM", "user", "2", "view");
    assert!(wiki.app.agenda(start, end)?.is_empty());
    assert_eq!(wiki.ben().app.agenda(start, end)?[0].title, "Plan");
    assert!(wiki.cleo().app.agenda(start, end)?.is_empty());
    Ok(())
}

#[test]
fn page_and_people_pickers_answer_by_name() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.page(space, None, "Harbour rules", "x");
    assert_eq!(titles(&wiki.data("/find/pages?q=RULE")), ["Harbour rules"]);
    let other = wiki.space("crew", json!({}));
    wiki.page(other, None, "Rules", "x");
    wiki.page(other, None, "Rules for night watch", "x");
    let near = |space: i64| format!("/find/pages?q=rules&near={space}");
    assert_eq!(
        titles(&wiki.data(&near(space))),
        ["Rules", "Harbour rules", "Rules for night watch"]
    );
    assert_eq!(
        titles(&wiki.data(&near(other))),
        ["Rules", "Rules for night watch", "Harbour rules"]
    );
    let people = wiki.data("/find/people?q=ben");
    assert_eq!(people[0]["name"], "Ben Cole");
    wiki.app
        .stand_ins()
        .confirm_address("3", "cleo@example.org");
    let written = wiki.data("/find/people?q=Cleo@example.org");
    assert_eq!(&written[0]["id"], "3");
    assert_eq!(wiki.data("/find/people?q=nobody@example.org"), json!([]));
    assert!(matches!(wiki.get("/nowhere"), Answer::NotFound));
}

#[test]
fn several_labels_and_people_and_the_kind_narrow_a_search() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit"}));
    let quay = wiki.page(space, None, "Quay", "harbour");
    let crane = wiki.ben().page(space, None, "Crane", "harbour");
    wiki.cleo().page(space, None, "Ferry", "harbour");
    let input = json!({"space": space, "title": "News", "post": true});
    let Answer::Redirect(to) = wiki.ada().post("/pages", input) else {
        panic!("the post was not made");
    };
    let news = to.trim_start_matches("/pages/").trim_end_matches("/edit");
    wiki.publish(
        news.parse().expect("an id"),
        "News",
        crate::kit::text("harbour"),
    );
    for (page, label) in [(quay, "north"), (crane, "south")] {
        let path = format!("/pages/{page}/labels");
        wiki.put(&path, json!({"labels": [label]}));
    }
    let mut found = |query: &str| {
        let mut titles = wiki.ada().found(query);
        titles.sort();
        titles
    };
    assert_eq!(found("q=harbour&label=north,south"), ["Crane", "Quay"]);
    assert_eq!(found("label=south"), ["Crane"]);
    assert_eq!(found("q=harbour&author=2,3"), ["Crane", "Ferry"]);
    assert_eq!(found("q=harbour&author=me,2"), ["Crane", "News", "Quay"]);
    assert_eq!(found("kind=post"), ["News"]);
    assert_eq!(found("q=harbour&kind=page"), ["Crane", "Ferry", "Quay"]);
    assert_eq!(found("q=harbour&author=2&label=north"), Vec::<&str>::new());
}

fn hits(wiki: &mut Wiki, query: &str) -> Vec<Value> {
    let found = wiki.props(&format!("/search?{query}"))["hits"].clone();
    found.as_array().cloned().unwrap_or_default()
}

fn discussed(wiki: &mut Wiki) -> i64 {
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "comment");
    let page = wiki.page(space, None, "Berth", "calm");
    let path = format!("/pages/{page}/comments");
    let broken = json!({"body": text("The lantern (broken) hangs low")});
    assert_eq!(wiki.ben().post(&path, broken), Answer::Done);
    let ropes = json!({"body": text("A paragraph about ropes")});
    assert_eq!(wiki.ada().post(&path, ropes), Answer::Done);
    page
}

#[test]
fn comments_are_found_by_the_beginning_of_their_words() {
    let mut wiki = Wiki::start();
    let page = discussed(&mut wiki);
    let found = hits(&mut wiki, "q=broken%20lant");
    assert_eq!(found[0]["excerpt"], "The lantern (broken) hangs low");
    assert_eq!(found[0]["id"], page);
    assert!(found[0]["comment"].is_i64());
    let counted = [
        ("q=antern", 0),
        ("q=paragraph", 1),
        ("q=lantern&kind=page", 0),
        ("kind=comment", 2),
        ("kind=comment&author=2", 1),
        ("kind=comment&space=OTHER", 0),
    ];
    for (query, count) in counted {
        assert_eq!(hits(&mut wiki, query).len(), count, "{query}");
    }
    assert_eq!(wiki.props("/search?q=lantern")["few"], true);
    assert_eq!(wiki.props("/search?kind=comment")["few"], false);
    let forms = wiki.data("/search/forms?q=lantern&kind=comment");
    assert_eq!(forms, json!([]));
}

#[test]
fn comments_are_found_only_by_those_who_see_the_page() {
    let mut wiki = Wiki::start();
    let page = discussed(&mut wiki);
    assert!(hits(wiki.cleo(), "q=lantern").is_empty());
    assert_eq!(hits(wiki.ben(), "q=lantern").len(), 1);
    let closed = json!({"view": [{"kind": "user", "id": "1"}], "edit": []});
    let path = format!("/pages/{page}/restrictions");
    assert_eq!(wiki.ada().put(&path, closed), Answer::Done);
    assert!(hits(wiki.ben(), "q=lantern").is_empty());
    assert!(hits(wiki.ben(), "kind=comment").is_empty());
    assert_eq!(hits(wiki.ada(), "kind=comment").len(), 2);
}

#[test]
fn comments_from_before_the_search_are_learnt_at_night() {
    let mut wiki = Wiki::start();
    discussed(&mut wiki);
    let old = "UPDATE comment SET said = NULL, words = NULL";
    assert_eq!(wiki.app.run(|| statement(old).execute()).unwrap(), 2);
    assert!(hits(&mut wiki, "kind=comment").is_empty());
    wiki.app.run_job("learn_comments", "null").unwrap();
    assert_eq!(hits(&mut wiki, "q=broken%20lant").len(), 1);
}

#[test]
fn a_page_is_offered_only_places_it_may_move_to() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit"}));
    let quay = wiki.page(space, None, "Quay", "x");
    let crane = wiki.page(space, Some(quay), "Crane", "x");
    wiki.page(space, Some(crane), "Winch", "x");
    let closed = wiki.page(space, None, "Closed", "x");
    let post = json!({"space": space, "title": "News", "post": true});
    wiki.post("/pages", post);
    let read_only = wiki.space("read", json!({"default_role": "view"}));
    wiki.page(read_only, None, "Rules", "x");
    let only_ada = json!({"edit": [{"kind": "user", "id": "1"}]});
    wiki.put(&format!("/pages/{closed}/restrictions"), only_ada);
    let path = format!("/find/places?q=&near={space}&moving={crane}");
    let mut own = titles(&wiki.data(&path));
    own.sort();
    assert_eq!(own, ["Closed", "Home", "Home", "Quay", "Rules"]);
    let offered = wiki.ben().data(&path);
    let mut offered = titles(&offered);
    offered.sort();
    assert_eq!(offered, ["Home", "Quay"]);
    let all = wiki.ben().data("/find/places?q=winch");
    assert_eq!(
        (&all[0]["title"], &all[0]["above"]),
        (&json!("Winch"), &json!("Crane"))
    );
}

fn walk(wiki: &mut Wiki, query: &str) -> Vec<String> {
    let first = wiki.props(&format!("/search?{query}"));
    let mut found = titles(&first["hits"]);
    let mut more = first["more"] == true;
    while more {
        let next = wiki.data(&format!("/search/more?{query}&from={}", found.len()));
        found.extend(titles(&next["hits"]));
        more = next["more"] == true;
    }
    found
}

#[test]
fn a_long_list_of_hits_goes_on_to_the_end_without_a_page_twice() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    for number in 0..120 {
        wiki.page(space, None, &format!("Quay {number}"), "harbour");
    }
    for query in ["q=quay", "q=harbour", "space=TEAM&q="] {
        let mut found = walk(&mut wiki, query);
        found.retain(|title| title.starts_with("Quay"));
        assert_eq!(found.len(), 120, "{query}");
        found.sort();
        found.dedup();
        assert_eq!(found.len(), 120, "{query}");
    }
    wiki.ben();
    assert_eq!(wiki.data("/search/more?q=quay&from=50")["hits"], json!([]));
    assert_eq!(wiki.data("/search/more?q=quay&from=-7")["hits"], json!([]));
}

#[test]
fn a_very_long_page_is_kept_and_found_by_its_last_word() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.draft(space, None, "Log book");
    let many = |line: usize| {
        let words: Vec<String> = (0..95).map(|n| format!("w{line}n{n} an")).collect();
        words.join(" ")
    };
    let body = |lines: usize| {
        let mut lines: Vec<Value> = (0..lines)
            .map(|n| paragraph(&format!("{n:05} {}", many(n))))
            .collect();
        lines.push(paragraph("zenith"));
        json!({"type": "doc", "content": lines})
    };
    let long = body(213);
    assert!(long.to_string().len() > 200_000);
    wiki.publish(page, "Log book", long);
    assert_eq!(wiki.found("q=zenith"), ["Log book"]);
    let input = json!({"title": "Log book", "doc": body(250)});
    assert!(is_refused(
        &wiki.post(&format!("/pages/{page}/publish"), input)
    ));
}
