use super::replay::{docx_world, replay_url, revision, typed};
use super::*;
use std::path::Path;

async fn set_quota(server: &mut Running, quota: Option<i64>) {
    let request = Request::new("PUT", "/admin/users/1").json(&json!({
        "displayName": "Root", "email": null, "isAdmin": true,
        "isDisabled": false, "quotaBytes": quota
    }));
    assert_eq!(server.send(request).await.0, 302);
}

async fn lock(server: &mut Running) {
    let (_, body) = server
        .send(Request::post("/account/apps").json(&json!({"name": "lock"})))
        .await;
    let secret = json_of(&body)["secret"]
        .as_str()
        .expect("secret")
        .to_owned();
    let request = Request::new("LOCK", "/remote.php/dav/files/root/Team/notes.docx")
        .header("authorization", running::basic("root", &secret))
        .header("content-type", "application/xml")
        .header("timeout", "Second-600")
        .body("<?xml version=\"1.0\"?><d:lockinfo xmlns:d=\"DAV:\"><d:lockscope><d:exclusive/></d:lockscope><d:locktype><d:write/></d:locktype><d:owner>root</d:owner></d:lockinfo>");
    assert_eq!(server.send(request).await.0, 200);
}

async fn replay_as(w: &mut World, login: &str, epoch: i64, revision: &str) -> u16 {
    sign_in(&mut w.server, login).await;
    let url = replay_url(w.file, epoch, 1, revision);
    w.server.send(Request::post(&url)).await.0
}

#[tokio::test(flavor = "multi_thread")]
async fn a_checkpoint_of_a_stranger_a_full_quota_a_lock_or_a_revoked_share_stores_nothing() {
    let mut w = docx_world().await;
    let file = w.file;
    let (_, hello) = open_at(&mut w.server, file).await;
    let epoch = hello["epoch"].as_i64().expect("epoch");
    let conn = hello["you"]["connection"]
        .as_str()
        .expect("conn")
        .to_owned();
    let op = typed("s1", "QQSAVEDQQ");
    assert_eq!(
        post_ops(&mut w.server, file, &conn, epoch, &[op]).await.0,
        200
    );
    let rev = revision(&mut w.server, file).await;
    let share_id = share(&mut w.server, w.folder, "bob", "editor").await;

    assert_eq!(
        replay_as(&mut w, "carol", epoch, &rev).await,
        404,
        "a stranger"
    );

    sign_in(&mut w.server, "root").await;
    set_quota(&mut w.server, Some(1)).await;
    assert_eq!(
        replay_as(&mut w, "bob", epoch, &rev).await,
        507,
        "over quota"
    );
    sign_in(&mut w.server, "root").await;
    set_quota(&mut w.server, None).await;

    lock(&mut w.server).await;
    assert_eq!(
        replay_as(&mut w, "bob", epoch, &rev).await,
        423,
        "locked by root"
    );

    sign_in(&mut w.server, "root").await;
    let revoke = Request::new("DELETE", &format!("/shares/{share_id}"));
    assert_eq!(w.server.send(revoke).await.0, 204);
    assert_eq!(
        replay_as(&mut w, "bob", epoch, &rev).await,
        404,
        "a revoked share"
    );

    sign_in(&mut w.server, "root").await;
    assert_eq!(
        revision(&mut w.server, file).await,
        rev,
        "nothing was stored"
    );
    let content = Request::get(&format!("/files/{file}/content"));
    let bytes = w.server.send_reply(content).await.bytes;
    assert!(!String::from_utf8_lossy(&bytes).contains("QQSAVEDQQ"));
}

fn lo_report() -> Vec<u8> {
    std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../crates/office/tests/corpus/docx/lo-report.docx"),
    )
    .expect("corpus")
}

async fn revoke(w: &mut World, share_id: i64) {
    sign_in(&mut w.server, "root").await;
    let request = Request::new("DELETE", &format!("/shares/{share_id}"));
    assert_eq!(w.server.send(request).await.0, 204);
}

#[tokio::test(flavor = "multi_thread")]
async fn bytes_written_through_the_engine_route_follow_the_same_rights() {
    let mut w = docx_world().await;
    let file = w.file;
    let rev = revision(&mut w.server, file).await;
    let put = || {
        Request::new(
            "PUT",
            &format!("/office/{file}/bytes?revision={rev}&checkpoint=1"),
        )
        .header("content-type", "application/octet-stream")
        .bytes(lo_report())
    };
    sign_in(&mut w.server, "carol").await;
    assert_eq!(w.server.send(put()).await.0, 404, "a stranger");

    sign_in(&mut w.server, "root").await;
    let viewing = share(&mut w.server, w.folder, "bob", "viewer").await;
    sign_in(&mut w.server, "bob").await;
    let (status, _) = w.server.send(put()).await;
    assert!(status == 403 || status == 404, "a viewer: {status}");
    revoke(&mut w, viewing).await;

    let editing = share(&mut w.server, w.folder, "bob", "editor").await;
    set_quota(&mut w.server, Some(1)).await;
    sign_in(&mut w.server, "bob").await;
    assert_eq!(w.server.send(put()).await.0, 507, "over quota");
    sign_in(&mut w.server, "root").await;
    set_quota(&mut w.server, None).await;
    lock(&mut w.server).await;
    sign_in(&mut w.server, "bob").await;
    assert_eq!(w.server.send(put()).await.0, 423, "locked by somebody else");

    revoke(&mut w, editing).await;
    sign_in(&mut w.server, "bob").await;
    assert_eq!(w.server.send(put()).await.0, 404, "a revoked share");
    sign_in(&mut w.server, "root").await;
    assert_eq!(
        revision(&mut w.server, file).await,
        rev,
        "nothing was stored"
    );
}

fn with_macro(bytes: &[u8]) -> Vec<u8> {
    let mut package = acloud_office::Package::open(bytes.to_vec(), acloud_office::Limits::STANDARD)
        .expect("package");
    package
        .set("word/vbaProject.bin", b"fake macro bytes".to_vec())
        .expect("set");
    package.write().expect("write")
}

async fn upload_named(w: &mut World, name: &str, bytes: Vec<u8>) -> i64 {
    let upload = Request::new("PUT", &format!("/files?parentId={}&name={name}", w.folder))
        .header("content-type", "application/octet-stream")
        .header("accept", "application/json")
        .bytes(bytes);
    let (status, body) = w.server.send(upload).await;
    assert_eq!(status, 201, "{body}");
    json_of(&body)["id"].as_i64().expect("file")
}

#[tokio::test(flavor = "multi_thread")]
async fn a_macro_document_keeps_its_macro_through_a_checkpoint() {
    let mut w = docx_world().await;
    let original = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../crates/office/tests/corpus/docx/blk-paras-and-tables.docx"),
    )
    .expect("corpus");
    let id = upload_named(&mut w, "macro.docm", with_macro(&original)).await;
    let (_, hello) = open_at(&mut w.server, id).await;
    let epoch = hello["epoch"].as_i64().expect("epoch");
    let conn = hello["you"]["connection"]
        .as_str()
        .expect("conn")
        .to_owned();
    let posted = post_ops(&mut w.server, id, &conn, epoch, &[typed("m1", "QQMACROQQ")]).await;
    assert_eq!(posted.0, 200);
    let rev = revision(&mut w.server, id).await;
    let (status, body) = w
        .server
        .send(Request::post(&replay_url(id, epoch, 1, &rev)))
        .await;
    assert_eq!(status, 200, "{body}");
    let saved = w
        .server
        .send_reply(Request::get(&format!("/files/{id}/content")))
        .await
        .bytes;
    assert!(super::replay::part_names(&saved).contains(&"word/vbaProject.bin".to_owned()));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_macro_in_a_file_that_is_not_macro_enabled_opens_read_only_and_is_never_replayed() {
    let mut w = docx_world().await;
    let original = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../crates/office/tests/corpus/docx/blk-paras-and-tables.docx"),
    )
    .expect("corpus");
    let id = upload_named(&mut w, "renamed.docx", with_macro(&original)).await;
    let (status, html) = w.server.send(Request::get(&format!("/office/{id}"))).await;
    assert_eq!(status, 200);
    assert_eq!(
        page_props(&html)["editor"]["readOnly"]["code"],
        "cannot_keep"
    );
    let (_, hello) = open_at(&mut w.server, id).await;
    let epoch = hello["epoch"].as_i64().expect("epoch");
    let conn = hello["you"]["connection"]
        .as_str()
        .expect("conn")
        .to_owned();
    let posted = post_ops(&mut w.server, id, &conn, epoch, &[typed("m1", "QQ")]).await;
    assert_eq!(posted.0, 200);
    let rev = revision(&mut w.server, id).await;
    let url = replay_url(id, epoch, 1, &rev);
    assert_eq!(w.server.send(Request::post(&url)).await.0, 403);
    assert_eq!(revision(&mut w.server, id).await, rev, "nothing was stored");
    let saved = w
        .server
        .send_reply(Request::get(&format!("/files/{id}/content")))
        .await
        .bytes;
    assert!(super::replay::part_names(&saved).contains(&"word/vbaProject.bin".to_owned()));
}

fn comment_op(id: &str, text: &str, from: u32, to: u32) -> Value {
    let at = |off: u32| json!({"story": "body", "path": [1], "off": off});
    json!({"clientOpId": id, "baseSeq": 0, "command": "review.newComment",
        "params": {"text": text, "@at": {"anchor": at(from), "focus": at(to)}}})
}

#[tokio::test(flavor = "multi_thread")]
async fn comments_of_two_users_are_saved_under_their_display_names() {
    let mut w = docx_world().await;
    let file = w.file;
    share(&mut w.server, w.folder, "bob", "editor").await;
    let (_, hello) = open_at(&mut w.server, file).await;
    let epoch = hello["epoch"].as_i64().expect("epoch");
    let root_conn = hello["you"]["connection"]
        .as_str()
        .expect("conn")
        .to_owned();
    let ops = [comment_op("r1", "From Root", 0, 3)];
    assert_eq!(
        post_ops(&mut w.server, file, &root_conn, epoch, &ops)
            .await
            .0,
        200
    );
    sign_in(&mut w.server, "bob").await;
    let (_, bob_hello) = open_at(&mut w.server, file).await;
    let bob_conn = bob_hello["you"]["connection"]
        .as_str()
        .expect("conn")
        .to_owned();
    let ops = [comment_op("b1", "From Bob", 4, 7)];
    assert_eq!(
        post_ops(&mut w.server, file, &bob_conn, epoch, &ops)
            .await
            .0,
        200
    );
    let rev = revision(&mut w.server, file).await;
    let url = replay_url(file, epoch, 2, &rev);
    let (status, body) = w.server.send(Request::post(&url)).await;
    assert_eq!(status, 200, "{body}");
    let saved = w
        .server
        .send_reply(Request::get(&format!("/files/{file}/content")))
        .await
        .bytes;
    let package = acloud_office::Package::open(saved, acloud_office::Limits::STANDARD);
    let comments = package
        .expect("package")
        .read_text("word/comments.xml")
        .expect("comments part");
    let by = |name: &str, text: &str| {
        comments
            .split("<w:comment ")
            .any(|c| c.contains(&format!(r#"w:author="{name}""#)) && c.contains(text))
    };
    assert!(by("Root", "From Root"), "{comments}");
    assert!(by("bob", "From Bob"), "{comments}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_bytes_save_with_a_connection_adopts_the_new_version_as_the_base_of_a_new_epoch() {
    let mut w = docx_world().await;
    let file = w.file;
    let (mut stream, hello) = open_at(&mut w.server, file).await;
    let epoch = hello["epoch"].as_i64().expect("epoch");
    let conn = hello["you"]["connection"]
        .as_str()
        .expect("conn")
        .to_owned();
    let rev = revision(&mut w.server, file).await;
    let put = |revision: &str, connection: &str| {
        Request::new(
            "PUT",
            &format!("/office/{file}/bytes?revision={revision}&checkpoint=0{connection}"),
        )
        .header("content-type", "application/octet-stream")
        .header("accept", "application/json")
        .bytes(lo_report())
    };
    let (status, body) = w
        .server
        .send(put(&rev, &format!("&connection={conn}")))
        .await;
    assert_eq!(status, 200, "{body}");
    let saved = json_of(&body);
    assert_eq!(saved["adopted"]["epoch"], epoch + 1);
    assert_eq!(saved["adopted"]["head"], 0);
    assert_eq!(saved["adopted"]["baseSeq"], 0);
    let reset = stream.until("reset").await;
    assert_eq!(reset["epoch"], epoch + 1);
    let next = saved["revision"].as_str().expect("revision").to_owned();
    let (status, body) = w.server.send(put(&next, "")).await;
    assert_eq!(status, 200, "{body}");
    assert!(
        json_of(&body).get("adopted").is_none(),
        "no connection, no adoption"
    );
}
