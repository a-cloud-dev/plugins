use crate::kit::{Wiki, text, titles};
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
fn words_inside_files_are_found_by_those_who_may_see_the_page() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Papers", "see below");
    let body = "<w:document><w:body><w:p><w:r><w:t>The bollard near the lock is cracked</w:t></w:r></w:p></w:body></w:document>";
    let word = crate::archives::zipped(&[("word/document.xml", body.as_bytes())]);
    let files: [(&str, &[u8]); 3] = [
        ("report.docx", &word),
        ("prices.csv", b"rope;12\nfender;80"),
        ("broken.docx", b"no archive"),
    ];
    for (name, bytes) in files {
        wiki.app
            .stand_ins()
            .attach(name, "application/octet-stream", bytes);
        wiki.post(&format!("/pages/{page}/attachments"), json!({}));
    }
    wiki.app.run_jobs().expect("the files are read");
    let hits = wiki.props("/search?q=crack lock")["hits"].clone();
    assert_eq!(hits[0]["file"], "report.docx");
    assert_eq!(hits[0]["title"], "Papers");
    assert!(
        hits[0]["excerpt"]
            .as_str()
            .is_some_and(|text| text.contains("cracked"))
    );
    assert_eq!(wiki.found("q=fender&kind=file"), ["Papers"]);
    assert_eq!(wiki.found("q=report cracked&kind=file"), ["Papers"]);
    assert_eq!(wiki.found("kind=file").len(), 3);
    assert!(wiki.found("q=crack&titles=yes").is_empty());
    assert!(wiki.ben().found("q=crack").is_empty());
    let shown = wiki.ada().props(&format!("/pages/{page}"));
    let id = shown["attachments"][0]["id"].clone();
    wiki.delete(&format!("/attachments/{id}"));
    assert!(wiki.found("q=crack").is_empty());
}

#[test]
fn words_in_workbooks_slides_and_open_documents_are_found() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Papers", "see below");
    let shared = "<sst><si><r><t>Mooring </t></r><r><t>rope</t></r><rPh><t>aid</t></rPh></si><si><t>Quay wall</t></si></sst>";
    let sheet = r#"<worksheet><sheetData><row><c t="s"><v>1</v></c><c><v>4711</v></c></row><row><c t="s"><v>0</v></c><c t="inlineStr"><is><t>tarred</t></is></c></row></sheetData></worksheet>"#;
    let names = r#"<workbook><sheets><sheet name="Winter stock"/></sheets></workbook>"#;
    let slide =
        "<p:sld><a:p><a:r><a:t>Dredging</a:t></a:r><a:r><a:t> plan</a:t></a:r></a:p></p:sld>";
    let notes = "<p:notes><a:p><a:r><a:t>Mention the sandbank</a:t></a:r></a:p></p:notes>";
    let open = "<office:document-content><text:p>Ferry<text:s/>timetable</text:p></office:document-content>";
    let packed = |parts: &[(&str, &str)]| {
        let parts: Vec<(&str, &[u8])> = parts
            .iter()
            .map(|(name, text)| (*name, text.as_bytes()))
            .collect();
        crate::archives::zipped(&parts)
    };
    let files = [
        (
            "stock.xlsx",
            packed(&[
                ("xl/sharedStrings.xml", shared),
                ("xl/worksheets/sheet1.xml", sheet),
                ("xl/workbook.xml", names),
            ]),
        ),
        (
            "Talk.PPTX",
            packed(&[
                ("ppt/slides/slide1.xml", slide),
                ("ppt/notesSlides/notesSlide1.xml", notes),
            ]),
        ),
        ("ferry.odt", packed(&[("content.xml", open)])),
        ("broken.xlsx", b"no archive".to_vec()),
    ];
    for (name, bytes) in &files {
        wiki.app
            .stand_ins()
            .attach(name, "application/octet-stream", bytes);
        wiki.post(&format!("/pages/{page}/attachments"), json!({}));
    }
    wiki.app.run_jobs().expect("the files are read");
    for (words, file) in [
        ("mooring rope tarred", "stock.xlsx"),
        ("quay 4711", "stock.xlsx"),
        ("winter stock", "stock.xlsx"),
        ("dredging plan", "Talk.PPTX"),
        ("sandbank", "Talk.PPTX"),
        ("ferry timetable", "ferry.odt"),
    ] {
        let hits = wiki.props(&format!("/search?q={words}&kind=file"))["hits"].clone();
        assert_eq!(hits[0]["file"], file, "{words}");
    }
    assert!(wiki.found("q=aid&kind=file").is_empty());
}
