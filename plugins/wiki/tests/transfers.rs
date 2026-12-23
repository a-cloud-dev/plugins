mod kit;

use std::io::{Cursor, Read, Write};

use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use kit::{Wiki, is_refused, paragraph, stored};
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nnot much of a picture";

fn zipped(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in files {
        writer
            .start_file(*name, SimpleFileOptions::default())
            .expect("a new file");
        writer.write_all(bytes).expect("written");
    }
    writer.finish().expect("finished").into_inner()
}

fn unzipped(bytes: Vec<u8>) -> Vec<(String, Vec<u8>)> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).expect("a good archive");
    let mut all = Vec::new();
    for at in 0..archive.len() {
        let mut file = archive.by_index(at).expect("a file");
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).expect("its checksum is right");
        all.push((file.name().expect("a name").into_owned(), bytes));
    }
    all
}

fn moved_to(answer: &Answer) -> String {
    match answer {
        Answer::Redirect(to) => to.clone(),
        other => panic!("not started: {other:?}"),
    }
}

fn bring(wiki: &mut Wiki, key: &str, name: &str, bytes: &[u8]) -> (String, Value) {
    wiki.app.stand_ins().attach(name, "application/zip", bytes);
    let to = moved_to(&wiki.post(&format!("/spaces/{key}/import"), json!({})));
    wiki.app.run_jobs().expect("the jobs run");
    let shown = wiki.props(&to);
    (to, shown)
}

fn fetch(wiki: &mut Wiki, path: &str, form: &str) -> Vec<u8> {
    let to = moved_to(&wiki.post(path, json!({"form": form})));
    wiki.app.run_jobs().expect("the jobs run");
    let Answer::Page(page) = wiki.get(&to) else {
        panic!("the transfer is shown");
    };
    let blob = stored(
        page.files
            .first()
            .unwrap_or_else(|| panic!("no file: {}", page.props)),
    );
    wiki.app.stand_ins().blob(&blob).expect("kept").0.to_vec()
}

fn outline(wiki: &mut Wiki, key: &str) -> Vec<String> {
    let tree = wiki.props(&format!("/spaces/{key}/pages"))["frame"]["tree"].clone();
    let rows = tree.as_array().expect("a tree").clone();
    rows.iter()
        .map(|row| row["title"].as_str().unwrap_or_default().to_owned())
        .collect()
}

fn id_of(wiki: &mut Wiki, title: &str) -> i64 {
    let hits = wiki.props(&format!("/search?q={}", title.replace(' ', "%20")))["hits"].clone();
    let hits = hits.as_array().expect("hits").clone();
    let found = hits.iter().find(|hit| hit["title"] == title);
    found.unwrap_or_else(|| panic!("{title} is missing"))["id"]
        .as_i64()
        .expect("an id")
}

fn full_page(target: i64, blob: &str) -> Value {
    json!({"type": "doc", "content": [
        {"type": "heading", "attrs": {"level": 1, "styleId": "Heading1"}, "content": [{"type": "text", "text": "Rules"}]},
        {"type": "paragraph", "content": [
            {"type": "text", "text": "the plan", "marks": [{"type": "link", "attrs": {"href": format!("/apps/wiki/pages/{target}")}}]},
            {"type": "image", "attrs": {"src": format!("upload:{blob}"), "alt": "pier"}}]},
        {"type": "panel", "attrs": {"kind": "warning"}, "content": [paragraph("Wind")]},
        {"type": "paragraph", "attrs": {"list": {"numId": null, "level": 0, "kind": "bullet", "format": "bullet", "text": "☑"}}, "content": [{"type": "text", "text": "Ropes"}]}
    ]})
}

fn harbour(wiki: &mut Wiki) -> (i64, i64) {
    let space = wiki.space("team", json!({}));
    let home = wiki.home("TEAM");
    let plan = wiki.page(space, Some(home), "Berth / plan", "Two ships");
    let rules = wiki.draft(space, Some(plan), "Mooring rules");
    let blob = wiki.app.stand_ins().attach("pier.png", "image/png", PNG);
    let blob = blob.id;
    let doc = full_page(plan, &blob);
    kit::save(wiki, rules, "Mooring rules", doc.clone());
    wiki.publish(rules, "Mooring rules", doc);
    wiki.put(
        &format!("/pages/{rules}/labels"),
        json!({"labels": ["safety", "crew"]}),
    );
    wiki.put(
        &format!("/pages/{rules}/look"),
        json!({"emoji": "⚓", "cover": ""}),
    );
    (plan, rules)
}

#[test]
fn a_space_leaves_as_an_archive_and_comes_back_whole() {
    for form in ["markdown", "html"] {
        let mut wiki = Wiki::start();
        harbour(&mut wiki);
        let bytes = fetch(&mut wiki, "/spaces/TEAM/export", form);
        let files = unzipped(bytes.clone());
        let end = if form == "html" { "html" } else { "md" };
        let wanted = format!("Home/Berth _ plan/Mooring rules.{end}");
        let found = files.iter().find(|(name, _)| *name == wanted);
        let names: Vec<&String> = files.iter().map(|(name, _)| name).collect();
        let (_, text) = found.unwrap_or_else(|| panic!("{wanted} is not in {names:?}"));
        let text = String::from_utf8_lossy(text);
        assert!(
            text.contains(&format!("../../Home/Berth%20_%20plan.{end}")),
            "{text}"
        );
        assert!(
            files
                .iter()
                .any(|(name, bytes)| name.ends_with("/pier.png") && bytes == PNG)
        );

        wiki.space("copy", json!({}));
        let (_, shown) = bring(&mut wiki, "COPY", "space.zip", &bytes);
        assert_eq!(
            (&shown["state"], &shown["done"]),
            (&json!("done"), &json!(3)),
            "{shown}"
        );
        assert_eq!(shown["problems"], json!([]));
        assert_eq!(shown["made"].as_array().map(Vec::len), Some(1));
        let hits = wiki.props("/search?q=Mooring%20rules&space=COPY")["hits"].clone();
        let copy = hits
            .as_array()
            .expect("hits")
            .iter()
            .map(|hit| hit["id"].as_i64().unwrap_or(0))
            .max()
            .expect("a copy");
        let page = wiki.props(&format!("/pages/{copy}"));
        assert_eq!(page["page"]["title"], "Mooring rules");
        assert_eq!(page["page"]["emoji"], "⚓");
        assert_eq!(page["labels"], json!(["crew", "safety"]));
        assert_eq!(page["attachments"][0]["name"], "pier.png");
        let doc = page["doc"].to_string();
        for part in ["\"warning\"", "☑", "upload:", "\"level\":1"] {
            assert!(doc.contains(part), "{form}: {part} is missing in {doc}");
        }
        let crumbs = page["frame"]["crumbs"].as_array().expect("crumbs").clone();
        let above = crumbs.last().expect("a page above");
        let path = above["path"].as_str().expect("a path");
        assert!(
            doc.contains(&format!("/apps/wiki{path}\"")),
            "the link leads to the copy: {doc}"
        );
    }
}

#[test]
fn only_a_branch_and_only_visible_pages_leave() {
    let mut wiki = Wiki::start();
    let (plan, rules) = harbour(&mut wiki);
    wiki.grant("TEAM", "user", "2", "view");
    let space = wiki.props("/spaces/TEAM/pages")["frame"]["space"]["id"].clone();
    wiki.draft(space.as_i64().expect("an id"), Some(plan), "Unfinished");
    let names: Vec<String> = unzipped(fetch(
        &mut wiki,
        &format!("/pages/{plan}/export"),
        "markdown",
    ))
    .into_iter()
    .map(|(name, _)| name)
    .collect();
    assert_eq!(
        names,
        [
            "Berth _ plan.md".to_owned(),
            format!("files/{rules}/pier.png"),
            "Berth _ plan/Mooring rules.md".to_owned()
        ]
    );

    let to = moved_to(
        &wiki
            .ben()
            .post("/spaces/TEAM/export", json!({"form": "html"})),
    );
    assert_eq!(wiki.ada().get(&to), Answer::NotFound);
}

#[test]
fn a_right_that_was_taken_away_stops_the_work() {
    let mut wiki = Wiki::start();
    wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "edit");
    let bytes = zipped(&[("a.md", b"# A")]);
    wiki.app
        .stand_ins()
        .attach("a.zip", "application/zip", &bytes);
    let to = moved_to(&wiki.ben().post("/spaces/TEAM/import", json!({})));
    wiki.ada().grant("TEAM", "user", "2", "view");
    wiki.app.run_jobs().expect("the jobs run");
    let shown = wiki.ben().props(&to);
    assert_eq!(
        (&shown["state"], &shown["problems"][0]["kind"]),
        (&json!("failed"), &json!("rights"))
    );
    wiki.app
        .stand_ins()
        .attach("a.zip", "application/zip", &bytes);
    let refused = wiki.ben().post("/spaces/TEAM/import", json!({}));
    assert!(!matches!(refused, Answer::Redirect(_)), "{refused:?}");
    assert_eq!(outline(wiki.ada(), "TEAM"), ["Home"]);
}

#[test]
fn a_web_export_of_confluence_is_brought_in() {
    let mut wiki = Wiki::start();
    wiki.space("team", json!({}));
    let index = r#"<html><body><div class="pageSection"><ul><li><a href="Harbour_1.html">Harbour</a><ul><li><a href="Moor-and-more_2.html">Moor &amp; more</a></li></ul></li></ul></div></body></html>"#;
    let harbour = r#"<html><head><title>HAR : Harbour</title></head><body><div id="main-content"><p>See <a href="Moor-and-more_2.html">this</a></p></div></body></html>"#;
    let moor = r##"<html><body><div id="breadcrumb-section"><a href="index.html">x</a></div><div id="main-content"><p><span class="confluence-embedded-file-wrapper"><img src="attachments/2/77.png?width=20" data-linked-resource-default-alias="pier.png"></span></p></div>
        <div class="pageSection"><h2 id="attachments">Attachments:</h2><div class="greybox"><img src="images/icons/bullet_blue.gif"> <a href="attachments/2/77.png">pier.png</a> (image/png)<br/><a href="attachments/2/78.pdf">Tide table.pdf</a> (application/pdf)</div></div></body></html>"##;
    let bytes = zipped(&[
        ("HAR/index.html", index.as_bytes()),
        ("HAR/Harbour_1.html", harbour.as_bytes()),
        ("HAR/Moor-and-more_2.html", moor.as_bytes()),
        ("HAR/attachments/2/77.png", PNG),
        ("HAR/attachments/2/78.pdf", b"%PDF"),
        ("HAR/images/icons/bullet_blue.gif", b"GIF89a"),
    ]);
    let (to, shown) = bring(&mut wiki, "TEAM", "HAR.zip", &bytes);
    assert_eq!(
        (&shown["state"], &shown["problems"]),
        (&json!("done"), &json!([])),
        "{shown}"
    );
    let moor = id_of(&mut wiki, "Moor & more");
    let page = wiki.props(&format!("/pages/{moor}"));
    let names: Vec<&str> = page["attachments"]
        .as_array()
        .expect("files")
        .iter()
        .filter_map(|one| one["name"].as_str())
        .collect();
    assert_eq!(names, ["pier.png", "Tide table.pdf"]);
    assert!(page["doc"].to_string().contains("upload:"));
    let harbour = id_of(&mut wiki, "Harbour");
    assert!(
        wiki.props(&format!("/pages/{harbour}"))["doc"]
            .to_string()
            .contains(&format!("/apps/wiki/pages/{moor}"))
    );

    assert_eq!(moved_to(&wiki.delete(&format!("{to}/pages"))), to);
    assert_eq!(outline(&mut wiki, "TEAM"), ["Home"]);
}

const ENTITIES: &str = r#"<?xml version="1.0" encoding="UTF-8"?><hibernate-generic>
<object class="Page" package="com.atlassian.confluence.pages"><id name="id">11</id><property name="title"><![CDATA[Harbour]]></property><property name="contentStatus"><![CDATA[current]]></property></object>
<object class="Page" package="com.atlassian.confluence.pages"><id name="id">12</id><property name="title"><![CDATA[Night duty]]></property><property name="parent" class="Page"><id name="id">11</id></property><property name="contentStatus"><![CDATA[current]]></property></object>
<object class="BodyContent"><id name="id">1</id><property name="body"><![CDATA[<p>Go to <ac:link><ri:page ri:content-title="Night duty" /></ac:link></p>]]></property><property name="content" class="Page"><id name="id">11</id></property></object>
<object class="BodyContent"><id name="id">2</id><property name="body"><![CDATA[<ac:structured-macro ac:name="tip"><ac:rich-text-body><p>Bring a lamp</p></ac:rich-text-body></ac:structured-macro><ac:image><ri:attachment ri:filename="pier.png" /></ac:image><ac:structured-macro ac:name="jira"><ac:parameter ac:name="key">X-1</ac:parameter></ac:structured-macro><ac:image><ri:attachment ri:filename="lost.png" /></ac:image><p>Ask <ac:link><ri:user ri:account-id="7" /></ac:link></p>]]></property><property name="content" class="Page"><id name="id">12</id></property></object>
<object class="Attachment"><id name="id">55</id><property name="title"><![CDATA[pier.png]]></property><property name="contentType"><![CDATA[image/png]]></property><property name="version">3</property><property name="containerContent" class="Page"><id name="id">12</id></property></object>
<object class="Label"><id name="id">70</id><property name="name"><![CDATA[Night]]></property><property name="namespace"><![CDATA[global]]></property></object>
<object class="Labelling"><id name="id">71</id><property name="label" class="Label"><id name="id">70</id></property><property name="content" class="Page"><id name="id">12</id></property></object>
</hibernate-generic>"#;

#[test]
fn an_xml_export_of_confluence_is_brought_in() {
    let mut wiki = Wiki::start();
    wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "view");
    let bytes = zipped(&[
        ("entities.xml", ENTITIES.as_bytes()),
        ("attachments/12/55/3", PNG),
    ]);
    let (_, shown) = bring(&mut wiki, "TEAM", "export.zip", &bytes);
    assert_eq!(
        (&shown["state"], &shown["form"]),
        (&json!("done"), &json!("xml")),
        "{shown}"
    );
    let problems: Vec<String> = shown["problems"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|one| format!("{}: {} {}", one["kind"], one["title"], one["detail"]))
        .collect();
    assert_eq!(
        problems,
        [
            "\"person\": \"Night duty\" \"@\"",
            "\"left_out\": \"Night duty\" \"jira\"",
            "\"file\": \"Night duty\" \"lost.png\""
        ]
    );
    let night = id_of(&mut wiki, "Night duty");
    let page = wiki.props(&format!("/pages/{night}"));
    assert_eq!(page["labels"], json!(["night"]));
    assert_eq!(page["attachments"][0]["name"], "pier.png");
    let doc = page["doc"].to_string();
    assert!(doc.contains("\"success\"") && doc.contains("upload:") && doc.contains("lost.png"));
    let harbour = id_of(&mut wiki, "Harbour");
    assert!(
        wiki.props(&format!("/pages/{harbour}"))["doc"]
            .to_string()
            .contains(&format!("/apps/wiki/pages/{night}"))
    );
    assert!(wiki.notified().is_empty());
    assert!(
        kit::titles(&wiki.ben().props("/")["news"])
            .iter()
            .all(|title| title == "Home")
    );
}

#[test]
fn a_page_that_is_too_long_goes_on_below() {
    let mut wiki = Wiki::start();
    wiki.space("team", json!({}));
    let text = "A line about ships and tides and ropes.\n\n".repeat(6000);
    let bytes = zipped(&[
        ("Log.md", text.as_bytes()),
        ("Log/Day.md", b"[up](../Log.md) [out](javascript:x)"),
    ]);
    let (_, shown) = bring(&mut wiki, "TEAM", "log.zip", &bytes);
    assert_eq!(shown["problems"][0]["kind"], "split", "{shown}");
    let more = id_of(&mut wiki, "Log (2)");
    let log = id_of(&mut wiki, "Log");
    let crumbs = wiki.props(&format!("/pages/{more}"))["frame"]["crumbs"].clone();
    assert_eq!(crumbs[1]["path"], format!("/pages/{log}"));
    let answer = kit::save(&mut wiki, log, "Log", kit::text("short"));
    assert!(!is_refused(&answer));
}

#[test]
fn what_is_no_archive_or_holds_no_pages_is_named() {
    let mut wiki = Wiki::start();
    wiki.space("team", json!({}));
    let nothing = zipped(&[("a.jpg", b"x")]);
    for (bytes, why) in [
        (&b"no zip at all"[..], "unreadable"),
        (&nothing[..], "unknown"),
    ] {
        let (to, shown) = bring(&mut wiki, "TEAM", "x.zip", bytes);
        assert_eq!(
            (&shown["state"], &shown["problems"][0]["kind"]),
            (&json!("failed"), &json!(why))
        );
        assert_eq!(wiki.ben().get(&to), Answer::NotFound);
        wiki.ada();
    }
    wiki.app
        .stand_ins()
        .attach("a.zip", "application/zip", &nothing);
    wiki.app.stand_ins().attach("b.md", "text/markdown", b"# B");
    assert!(is_refused(&wiki.post("/spaces/TEAM/import", json!({}))));
}

#[test]
fn a_very_large_export_is_unpacked_in_steps() {
    let mut wiki = Wiki::start();
    wiki.space("team", json!({}));
    let mut filler = String::new();
    while filler.len() < 18 * 1024 * 1024 {
        filler.push_str(&format!(
            "<p>{} knots at pier {}</p>\n",
            filler.len() * 7919 % 1009,
            filler.len() % 97
        ));
    }
    let old = format!(
        "<object class=\"BodyContent\"><id name=\"id\">900</id><property name=\"body\"><![CDATA[{filler}]]></property></object>\n<object class=\"Page\"><id name=\"id\">11</id>"
    );
    let xml = ENTITIES.replacen(
        "<object class=\"Page\" package=\"com.atlassian.confluence.pages\"><id name=\"id\">11</id>",
        &old,
        1,
    );
    let bytes = zipped(&[
        ("entities.xml", xml.as_bytes()),
        ("attachments/12/55/3", PNG),
    ]);
    let (_, shown) = bring(&mut wiki, "TEAM", "export.zip", &bytes);
    assert_eq!(
        (&shown["state"], &shown["done"]),
        (&json!("done"), &json!(2)),
        "{shown}"
    );
    let night = id_of(&mut wiki, "Night duty");
    assert_eq!(
        wiki.props(&format!("/pages/{night}"))["attachments"][0]["name"],
        "pier.png"
    );
}
