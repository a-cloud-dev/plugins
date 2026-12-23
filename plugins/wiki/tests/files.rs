use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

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
