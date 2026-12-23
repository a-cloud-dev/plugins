use crate::kit::{Wiki, text, titles};
use acloud::Timestamp;
use acloud::pages::Answer;
use acloud::serde_json::json;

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
