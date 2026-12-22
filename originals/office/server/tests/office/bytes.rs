use super::*;

fn put_bytes(id: i64, revision: &str, bytes: Vec<u8>) -> Request {
    Request::new(
        "PUT",
        &format!("/office/{id}/bytes?revision={revision}&checkpoint=1"),
    )
    .header("content-type", "application/octet-stream")
    .bytes(bytes)
}

async fn make_member(server: &Running, name: &str) {
    let made = command(&server.environment)
        .args([
            "user:create",
            name,
            "--display-name",
            name,
            "--password",
            PASSWORD,
        ])
        .status()
        .expect("user:create");
    assert!(made.success());
}

async fn content(server: &mut Running, id: i64) -> Vec<u8> {
    let reply = server
        .send_reply(Request::get(&format!("/files/{id}/content")))
        .await;
    assert_eq!(reply.status, 200);
    reply.bytes
}

#[tokio::test(flavor = "multi_thread")]
async fn bytes_written_by_the_browser_engine_become_a_version_only_when_the_converter_opens_them() {
    let mut server = setup_root().await;
    let root = root_id(&mut server).await;
    let id = create_office(&mut server, root, "document", "Engine").await;
    let revision = editor(&mut server, id).await["revision"]
        .as_str()
        .expect("revision")
        .to_owned();
    let before = versions(&mut server, id).await;

    let (status, refused) = server
        .send(put_bytes(
            id,
            &revision,
            b"PK\x03\x04 not a package".to_vec(),
        ))
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(editor(&mut server, id).await["revision"], revision);

    let file = corpus("docx/lo-report.docx");
    let (status, saved) = server.send(put_bytes(id, &revision, file.clone())).await;
    assert_eq!(status, 200, "{saved}");
    let saved = json_of(&saved);
    assert_ne!(saved["revision"], revision);
    assert_eq!(content(&mut server, id).await, file);
    assert!(versions(&mut server, id).await > before);

    let (status, _) = server.send(put_bytes(id, &revision, file)).await;
    assert_eq!(status, 409, "a stale revision is a conflict");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stranger_cannot_write_bytes_into_somebody_elses_file() {
    let mut server = setup_root().await;
    make_member(&server, "carol").await;
    let root = root_id(&mut server).await;
    let id = create_office(&mut server, root, "document", "Private").await;
    let revision = editor(&mut server, id).await["revision"]
        .as_str()
        .expect("revision")
        .to_owned();
    sign_in(&mut server, "carol").await;
    let (status, _) = server
        .send(put_bytes(id, &revision, corpus("docx/lo-report.docx")))
        .await;
    assert_eq!(status, 404);
}
