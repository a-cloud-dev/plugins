use super::replay::{package_text, part_names, replay_url, revision, world};
use super::*;

fn xlsx() -> Vec<u8> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read(root.join("../crates/office/tests/corpus/xlsx/format01.xlsx"))
        .expect("corpus xlsx")
}

fn cell_op(id: &str, cell: &str, input: &str) -> Value {
    json!({"clientOpId": id, "baseSeq": 0, "command": "cell.set", "params": {"cell": cell, "input": input, "@at": {"sheet": "Sheet1", "ranges": cell, "active": cell}}})
}

fn pptx() -> Vec<u8> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read(root.join("../crates/office/tests/corpus/pptx/font-color.pptx"))
        .expect("corpus pptx")
}

fn slide_op(id: &str, command: &str, params: Value) -> Value {
    let mut params = params;
    params["@at"] = json!({"slide": null, "slides": [], "shapes": []});
    json!({"clientOpId": id, "baseSeq": 0, "command": command, "params": params})
}

struct Replayed {
    original: Vec<u8>,
    stored: Vec<u8>,
}

async fn submit(server: &mut Running, file: i64, epoch: Option<i64>, op: Value) -> i64 {
    let (_, hello) = open_at(server, file).await;
    let epoch = epoch.unwrap_or_else(|| hello["epoch"].as_i64().expect("epoch"));
    let conn = hello["you"]["connection"]
        .as_str()
        .expect("conn")
        .to_owned();
    assert_eq!(post_ops(server, file, &conn, epoch, &[op]).await.0, 200);
    epoch
}

async fn replay_two_authors(name: &str, content: Vec<u8>, first: Value, second: Value) -> Replayed {
    let mut w = world(name, content).await;
    share(&mut w.server, w.folder, "bob", "editor").await;
    let file = w.file;
    let url = format!("/files/{file}/content");
    let original = w.server.send_reply(Request::get(&url)).await.bytes;
    let epoch = submit(&mut w.server, file, None, first).await;
    sign_in(&mut w.server, "bob").await;
    submit(&mut w.server, file, Some(epoch), second).await;
    let revision = revision(&mut w.server, file).await;
    let (status, stored) = w
        .server
        .send(Request::post(&replay_url(file, epoch, 2, &revision)))
        .await;
    assert_eq!(status, 200, "{stored}");
    Replayed {
        original,
        stored: w.server.send_reply(Request::get(&url)).await.bytes,
    }
}

fn keeps_every_part(done: &Replayed) {
    assert_eq!(&done.stored[..2], b"PK");
    assert_ne!(done.stored, done.original);
    let (before, after) = (part_names(&done.original), part_names(&done.stored));
    assert!(
        before.iter().all(|name| after.contains(name)),
        "{before:?} vs {after:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_workbook_checkpoint_replays_both_authors_on_the_original_package() {
    let done = replay_two_authors(
        "sheet.xlsx",
        xlsx(),
        cell_op("r1", "F7", "alpha-cell"),
        cell_op("b1", "G7", "beta-cell"),
    )
    .await;
    keeps_every_part(&done);
    let cells = package_text(&done.stored, "xl/");
    assert!(cells.contains("alpha-cell") && cells.contains("beta-cell"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_deck_checkpoint_replays_both_authors_on_the_original_package() {
    let done = replay_two_authors(
        "deck.pptx",
        pptx(),
        slide_op("r1", "slide.notes", json!({"text": "alpha-notes"})),
        slide_op("b1", "slide.new", json!({})),
    )
    .await;
    keeps_every_part(&done);
    let slides = part_names(&done.stored)
        .iter()
        .filter(|name| name.starts_with("ppt/slides/slide") && name.ends_with(".xml"))
        .count();
    assert_eq!(
        slides, 2,
        "the original slide and the one the second author added"
    );
}
