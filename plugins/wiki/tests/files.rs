use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use crate::archives::{fetch, unzipped};
use crate::kit::Wiki;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n1234567890";

fn put(wiki: &mut Wiki, page: i64, name: &str, kind: &str, bytes: &[u8]) -> String {
    let real = wiki.app.stand_ins().attach(name, kind, bytes);
    wiki.post(&format!("/pages/{page}/attachments"), json!({}));
    real.id
}

fn is_kept(wiki: &mut Wiki, blob: &str) -> bool {
    let held = wiki.app.stand_ins();
    held.blob(blob).is_some_and(|(_, kept)| kept)
}

fn files(wiki: &mut Wiki, page: i64) -> Value {
    wiki.props(&format!("/pages/{page}"))["attachments"].clone()
}

#[test]
fn a_file_of_the_same_name_becomes_a_new_version_of_it() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit"}));
    let page = wiki.page(space, None, "Plan", "x");
    let first = put(&mut wiki, page, "pier.txt", "text/plain", b"berth one");
    put(&mut wiki, page, "map.txt", "text/plain", b"a map");
    let second = put(wiki.ben(), page, "pier.txt", "text/plain", b"berth two");
    let third = put(wiki.ada(), page, "pier.txt", "text/plain", b"berth three");
    let shown = files(&mut wiki, page);
    let names: Vec<&str> = shown
        .as_array()
        .expect("a list")
        .iter()
        .filter_map(|one| one["name"].as_str())
        .collect();
    assert_eq!(names, ["map.txt", "pier.txt"]);
    let plan = &shown[1];
    assert_eq!(plan["size"], 11);
    let sizes: Vec<&Value> = plan["older"]
        .as_array()
        .expect("older ones")
        .iter()
        .map(|one| &one["size"])
        .collect();
    assert_eq!(sizes, [9, 9]);
    assert_eq!(plan["older"][0]["person"]["name"], "Ben Cole");
    let copy = json!({"space": space, "children": false});
    wiki.post(&format!("/pages/{page}/copy"), copy);
    let out = unzipped(fetch(&mut wiki, "/spaces/TEAM/export", "markdown"));
    let plans: Vec<&Vec<u8>> = out
        .iter()
        .filter(|one| one.0 == format!("files/{page}/pier.txt"))
        .map(|one| &one.1)
        .collect();
    assert_eq!(plans, [b"berth three"]);
    let of_page = out
        .iter()
        .filter(|one| one.0.starts_with(&format!("files/{page}/")));
    assert_eq!(of_page.count(), 2);

    let one = plan["older"][1]["id"].clone();
    assert_eq!(wiki.delete(&format!("/attachments/{one}")), Answer::Done);
    assert_eq!(files(&mut wiki, page)[1]["older"][0]["size"], 9);
    let all = plan["id"].clone();
    assert_eq!(wiki.delete(&format!("/attachments/{all}")), Answer::Done);
    assert_eq!(files(&mut wiki, page).as_array().map(Vec::len), Some(1));
    for blob in [&first, &second, &third] {
        assert!(is_kept(&mut wiki, blob), "the copy still holds them");
    }
    let copied = wiki.found("q=pier.txt");
    assert_eq!(copied.len(), 1, "{copied:?}");
}

#[test]
fn a_cover_shows_the_newest_version_and_pasted_pictures_stay_apart() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Plan", "x");
    put(&mut wiki, page, "quay.png", "image/png", PNG);
    let id = files(&mut wiki, page)[0]["id"].clone();
    wiki.put(
        &format!("/pages/{page}/look"),
        json!({"emoji": "", "cover": format!("attachment:{id}"), "wide": false}),
    );
    let before = wiki.props(&format!("/pages/{page}"))["page"]["cover"].clone();
    assert_eq!(before, format!("attachment:{id}"));
    put(&mut wiki, page, "quay.png", "image/png", PNG);
    let shown = wiki.props(&format!("/pages/{page}"));
    let now = shown["attachments"][0]["id"].clone();
    assert_ne!(now, id);
    assert_eq!(shown["page"]["cover"], format!("attachment:{now}"));

    let one = wiki.app.stand_ins().attach("image.png", "image/png", PNG);
    let two = wiki.app.stand_ins().attach("image.png", "image/png", PNG);
    let picture = |blob: &str| json!({"type": "paragraph", "content": [{"type": "image", "attrs": {"src": format!("upload:{blob}")}}]});
    let doc = json!({"type": "doc", "content": [picture(&one.id), picture(&two.id)]});
    wiki.publish(page, "Plan", doc);
    let shown = files(&mut wiki, page);
    assert_eq!(shown.as_array().map(Vec::len), Some(3), "{shown}");
}

#[test]
fn a_deleted_file_waits_in_the_trash_and_comes_back() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "comment"}));
    let page = wiki.page(space, None, "Plan", "x");
    put(&mut wiki, page, "pier.txt", "text/plain", b"berth one");
    put(&mut wiki, page, "pier.txt", "text/plain", b"berth two!");
    let id = files(&mut wiki, page)[0]["id"].clone();
    let path = format!("/attachments/{id}");
    let refused = wiki.delete(&format!("{path}/purge"));
    assert_eq!(refused, Answer::NotFound);
    assert_eq!(wiki.delete(&path), Answer::Done);
    assert_eq!(files(&mut wiki, page), json!([]));
    assert!(wiki.found("q=pier").is_empty());
    let shown = wiki.props("/spaces/TEAM/trash")["files"].clone();
    assert_eq!(shown.as_array().map(Vec::len), Some(1));
    assert_eq!(
        (&shown[0]["name"], &shown[0]["older"]),
        (&json!("pier.txt"), &json!(1))
    );

    put(&mut wiki, page, "pier.txt", "text/plain", b"berth three");
    let restore = format!("{path}/restore");
    assert_eq!(wiki.ben().put(&restore, json!({})), Answer::Denied);
    assert_eq!(wiki.ada().put(&restore, json!({})), Answer::Done);
    let back = files(&mut wiki, page);
    assert_eq!(back.as_array().map(Vec::len), Some(1));
    assert_eq!(back[0]["size"], 11);
    assert_eq!(back[0]["older"].as_array().map(Vec::len), Some(2));
}

#[test]
fn a_picture_in_the_text_follows_the_newest_version_of_its_file() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Plan", "x");
    let old = wiki.app.stand_ins().attach("quay.png", "image/png", PNG);
    let doc = json!({"type": "doc", "content": [{"type": "paragraph", "content": [{"type": "image", "attrs": {"src": format!("upload:{}", old.id), "width": 100, "height": 50}}]}]});
    wiki.publish(page, "Plan", doc);
    let newer = [PNG, b"newer"].concat();
    let new = put(&mut wiki, page, "quay.png", "image/png", &newer);
    let shown = wiki.props(&format!("/pages/{page}"));
    let source = &shown["doc"]["content"][0]["content"][0]["attrs"]["src"];
    assert_eq!(source, &json!(format!("upload:{new}")));
    let Answer::Page(export) = wiki.get(&format!("/pages/{page}/export")) else {
        panic!("an export is shown");
    };
    let html = export.files.iter().find(|file| file.key == "html");
    let blob = crate::kit::stored(html.expect("the web page"));
    let held = wiki.app.stand_ins();
    let text = String::from_utf8(held.blob(&blob).expect("stored").0.to_vec()).expect("text");
    assert!(text.contains(&STANDARD.encode(&newer)), "{text}");
    drop(held);
    let id = shown["attachments"][0]["id"].clone();
    wiki.delete(&format!("/attachments/{id}"));
    wiki.put(&format!("/attachments/{id}/restore"), json!({}));
    let shown = wiki.props(&format!("/pages/{page}"));
    let source = &shown["doc"]["content"][0]["content"][0]["attrs"]["src"];
    assert_eq!(source, &json!(format!("upload:{new}")));
}

#[test]
fn files_leave_the_trash_after_thirty_days() -> acloud::Result<()> {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Plan", "x");
    let old = put(&mut wiki, page, "old.txt", "text/plain", b"berth one");
    let new = put(&mut wiki, page, "young.txt", "text/plain", b"berth two");
    let shown = files(&mut wiki, page);
    for one in shown.as_array().into_iter().flatten() {
        wiki.delete(&format!("/attachments/{}", one["id"]));
    }
    wiki.app.run(|| {
        acloud::db::statement(
            "UPDATE attachment SET deleted_at = deleted_at - interval '31 days' WHERE name = 'old.txt'",
        )
        .execute()
    })?;
    wiki.app.run_job("empty_trash", "")?;
    let left = wiki.props("/spaces/TEAM/trash")["files"].clone();
    assert_eq!(left.as_array().map(Vec::len), Some(1));
    assert_eq!(left[0]["name"], "young.txt");
    assert!(!is_kept(&mut wiki, &old) && is_kept(&mut wiki, &new));
    Ok(())
}

#[test]
fn a_file_deleted_for_good_takes_its_versions_along() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Plan", "x");
    let first = put(&mut wiki, page, "pier.txt", "text/plain", b"berth one");
    let second = put(&mut wiki, page, "pier.txt", "text/plain", b"berth two");
    let path = format!("/attachments/{}", files(&mut wiki, page)[0]["id"]);
    wiki.delete(&path);
    assert!(is_kept(&mut wiki, &first) && is_kept(&mut wiki, &second));
    assert_eq!(wiki.delete(&format!("{path}/purge")), Answer::Done);
    assert!(!is_kept(&mut wiki, &first) && !is_kept(&mut wiki, &second));
    assert_eq!(wiki.props("/spaces/TEAM/trash")["files"], json!([]));
}

#[test]
fn all_files_of_a_space_stand_in_one_list_without_those_on_closed_pages() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit"}));
    let other = wiki.space("crew", json!({}));
    let plan = wiki.page(space, None, "Plan", "x");
    let wages = wiki.page(space, None, "Wages", "x");
    let away = wiki.page(other, None, "Away", "x");
    put(
        &mut wiki,
        plan,
        "tides.txt",
        "text/plain",
        b"high water at noon",
    );
    put(&mut wiki, plan, "Berths.txt", "text/plain", b"old");
    put(&mut wiki, plan, "Berths.txt", "text/plain", b"newer");
    put(&mut wiki, plan, "pier.png", "image/png", PNG);
    put(
        &mut wiki,
        wages,
        "wages.txt",
        "text/plain",
        b"a secret list",
    );
    put(&mut wiki, away, "away.txt", "text/plain", b"x");
    let only = json!({"view": [{"kind": "user", "id": "1"}], "edit": []});
    wiki.put(&format!("/pages/{wages}/restrictions"), only);
    let listed = |wiki: &mut Wiki, query: &str| {
        let shown = wiki.props(&format!("/spaces/TEAM/files{query}"));
        let files = shown["files"].as_array().expect("files").clone();
        let names = files.iter().filter_map(|one| one["file"]["name"].as_str());
        let names: Vec<String> = names.map(str::to_owned).collect();
        (names, shown["count"].clone(), shown["size"].clone())
    };
    let (names, count, _) = listed(&mut wiki, "");
    assert_eq!(names, ["wages.txt", "pier.png", "Berths.txt", "tides.txt"]);
    assert_eq!(count, 4);
    wiki.ben();
    let (names, count, size) = listed(&mut wiki, "?sort=name");
    assert_eq!(names, ["Berths.txt", "pier.png", "tides.txt"]);
    assert_eq!((count, size), (json!(3), json!(18 + 5 + PNG.len())));
    let (names, ..) = listed(&mut wiki, "?sort=size&kind=document");
    assert_eq!(names, ["tides.txt", "Berths.txt"]);
    assert_eq!(listed(&mut wiki, "?kind=picture").0, ["pier.png"]);
    assert_eq!(listed(&mut wiki, "?q=BERTH").0, ["Berths.txt"]);
    assert!(listed(&mut wiki, "?q=wages").0.is_empty());
    wiki.put(&format!("/pages/{plan}/state"), json!({"state": "trashed"}));
    assert!(listed(&mut wiki, "").0.is_empty());
}
