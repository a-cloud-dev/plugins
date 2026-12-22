use super::replay::{docx_world, part_names, replay_url, revision};
use super::*;

async fn replay_one(w: &mut World, path: &std::path::Path) -> Vec<String> {
    let name = path
        .file_name()
        .expect("name")
        .to_string_lossy()
        .into_owned();
    let original = std::fs::read(path).expect("read");
    let upload = Request::new(
        "PUT",
        &format!("/files?parentId={}&name=c-{name}", w.folder),
    )
    .header("content-type", "application/octet-stream")
    .header("accept", "application/json")
    .bytes(original.clone());
    let (status, body) = w.server.send(upload).await;
    assert_eq!(status, 201, "{name}: {body}");
    let file = json_of(&body)["id"].as_i64().expect("file");
    let (_, hello) = open_at(&mut w.server, file).await;
    let epoch = hello["epoch"].as_i64().expect("epoch");
    let conn = hello["you"]["connection"]
        .as_str()
        .expect("conn")
        .to_owned();
    let op = json!({"clientOpId": "m1", "baseSeq": 0, "command": "text.insert", "params": {"text": "QQEDITEDQQ"}});
    let posted = post_ops(&mut w.server, file, &conn, epoch, &[op]).await;
    let rev = revision(&mut w.server, file).await;
    let (status, stored) = w
        .server
        .send(Request::post(&replay_url(file, epoch, 1, &rev)))
        .await;
    let mut problems = Vec::new();
    if posted.0 != 200 || status != 200 {
        problems.push(format!("ops {} replay {status} {stored}", posted.0));
        return problems;
    }
    let saved = w
        .server
        .send_reply(Request::get(&format!("/files/{file}/content")))
        .await
        .bytes;
    let before = part_names(&original);
    let after = part_names(&saved);
    if !before.iter().all(|n| after.contains(n)) {
        problems.push(format!("parts lost: {before:?} vs {after:?}"));
    }
    let package = acloud_office::Package::open(saved, acloud_office::Limits::STANDARD);
    let body = package.and_then(|mut p| p.read_text("word/document.xml"));
    if !body.is_ok_and(|xml| xml.contains("QQEDITEDQQ")) {
        problems.push("the edit is not in word/document.xml".into());
    }
    problems
}

#[tokio::test(flavor = "multi_thread")]
async fn every_corpus_document_replays_through_the_child_and_keeps_its_parts_and_the_edit() {
    let mut w = docx_world().await;
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/office/tests/corpus/docx");
    let mut files: Vec<_> = std::fs::read_dir(root)
        .expect("corpus")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "docx"))
        .collect();
    files.sort();
    let (mut checked, mut failures) = (0, Vec::new());
    for path in files {
        let problems = replay_one(&mut w, &path).await;
        if problems.is_empty() {
            checked += 1
        } else {
            failures.push(format!("{}: {problems:?}", path.display()))
        }
    }
    eprintln!(
        "CORPUS replay: {checked} pass, {} fail {failures:?}",
        failures.len()
    );
    assert!(failures.is_empty(), "{failures:?}");
}
