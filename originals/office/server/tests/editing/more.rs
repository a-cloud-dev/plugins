use super::*;

#[tokio::test(flavor = "multi_thread")]
async fn a_revoked_share_closes_the_stream_and_rejects_ops() {
    let mut w = world().await;
    let share_id = share(&mut w.server, w.folder, "bob", "editor").await;
    let file = w.file;
    sign_in(&mut w.server, "bob").await;
    let (mut stream, hello) = open_at(&mut w.server, file).await;
    let epoch = hello["epoch"].as_i64().expect("epoch");
    let conn = hello["you"]["connection"]
        .as_str()
        .expect("conn")
        .to_owned();
    assert_eq!(
        post_ops(&mut w.server, file, &conn, epoch, &[append("1", 0, "x")])
            .await
            .0,
        200
    );

    sign_in(&mut w.server, "root").await;
    assert_eq!(
        w.server
            .send(Request::new("DELETE", &format!("/shares/{share_id}")))
            .await
            .0,
        204
    );
    stream.until("revoked").await;
    sign_in(&mut w.server, "bob").await;
    assert_eq!(
        post_ops(&mut w.server, file, &conn, epoch, &[append("2", 1, "y")])
            .await
            .0,
        404
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_edit_share_downgraded_to_view_sends_a_role_event() {
    let mut w = world().await;
    let share_id = share(&mut w.server, w.folder, "bob", "editor").await;
    let file = w.file;
    sign_in(&mut w.server, "bob").await;
    let (mut stream, hello) = open_at(&mut w.server, file).await;
    let epoch = hello["epoch"].as_i64().expect("epoch");
    sign_in(&mut w.server, "root").await;
    let terms = json!({"role": "viewer", "expiresAt": null, "password": {"kind": "keep"}});
    let reply = w
        .server
        .send(Request::new("PUT", &format!("/shares/{share_id}")).json(&terms))
        .await;
    assert!(reply.0 < 300, "{}", reply.1);
    assert_eq!(stream.until("role").await["permission"], "view");
    sign_in(&mut w.server, "bob").await;
    assert_eq!(
        post_ops(&mut w.server, file, "x", epoch, &[append("1", 0, "x")])
            .await
            .0,
        403
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn reconnecting_with_since_replays_the_missed_ops_and_a_stale_epoch_resets() {
    let mut w = world().await;
    let file = w.file;
    let (stream, hello) = open_at(&mut w.server, file).await;
    drop(stream);
    let epoch = hello["epoch"].as_i64().expect("epoch");
    let ops = [
        append("1", 0, "a"),
        append("2", 0, "b"),
        append("3", 0, "c"),
    ];
    let (status, done) = post_ops(&mut w.server, file, "x", epoch, &ops).await;
    assert_eq!(status, 200, "{done}");
    assert_eq!(done["head"], 3);
    let mut again = Stream::open(
        &w.server,
        &format!("/editing/{file}/stream?since=1&epoch={epoch}"),
    )
    .await;
    again.until("hello").await;
    let first = again.until("op").await;
    let second = again.until("op").await;
    assert_eq!(
        (first["seq"].as_i64(), second["seq"].as_i64()),
        (Some(2), Some(3))
    );
    let mut stale = Stream::open(
        &w.server,
        &format!("/editing/{file}/stream?since=1&epoch={}", epoch + 5),
    )
    .await;
    assert_eq!(stale.until("reset").await["epoch"], epoch);
    let (status, body) =
        post_ops(&mut w.server, file, "x", epoch + 5, &[append("9", 0, "z")]).await;
    assert_eq!((status, body["message"].as_str()), (409, Some("reset")));
}

#[tokio::test(flavor = "multi_thread")]
async fn op_events_carry_the_base_seq_live_and_on_catch_up() {
    let mut w = world().await;
    let file = w.file;
    let (mut live, hello) = open_at(&mut w.server, file).await;
    let epoch = hello["epoch"].as_i64().expect("epoch");
    let conn = hello["you"]["connection"]
        .as_str()
        .expect("conn")
        .to_owned();
    let ops = [
        append("1", 0, "a"),
        append("2", 1, "b"),
        append("3", 1, "c"),
    ];
    assert_eq!(
        post_ops(&mut w.server, file, &conn, epoch, &ops).await.0,
        200
    );
    let mut seen = Vec::new();
    for _ in 0..3 {
        let op = live.until("op").await;
        seen.push((op["seq"].as_i64(), op["baseSeq"].as_i64()));
    }
    assert_eq!(
        seen,
        [(Some(1), Some(0)), (Some(2), Some(1)), (Some(3), Some(1))]
    );
    let mut again = Stream::open(
        &w.server,
        &format!("/editing/{file}/stream?since=0&epoch={epoch}"),
    )
    .await;
    again.until("hello").await;
    let mut caught = Vec::new();
    for _ in 0..3 {
        let op = again.until("op").await;
        caught.push((op["seq"].as_i64(), op["baseSeq"].as_i64()));
    }
    assert_eq!(caught, seen);
}

#[tokio::test(flavor = "multi_thread")]
async fn limits_answer_413_422_and_429_with_a_retry_hint() {
    let mut w = world().await;
    let file = w.file;
    let (_, hello) = open_at(&mut w.server, file).await;
    let epoch = hello["epoch"].as_i64().expect("epoch");
    let big = json!({"clientOpId": "big", "baseSeq": 0, "command": "t", "params": {"t": "x".repeat(300_000)}});
    assert_eq!(
        post_ops(&mut w.server, file, "x", epoch, &[big]).await.0,
        422
    );
    let huge = Request::post(&format!("/editing/{file}/presence"))
        .json(&json!({"connection": "x", "focus": {"unit": "u", "range": "x".repeat(3000), "typing": false}}));
    assert_eq!(w.server.send(huge).await.0, 413);
    let batch: Vec<Value> = (0..100).map(|n| append(&format!("a{n}"), 0, "x")).collect();
    let mut last = 200;
    for round in 0..4 {
        let renamed: Vec<Value> = batch
            .iter()
            .enumerate()
            .map(|(n, op)| {
                let mut op = op.clone();
                op["clientOpId"] = json!(format!("r{round}-{n}"));
                op
            })
            .collect();
        last = post_ops(&mut w.server, file, "x", epoch, &renamed).await.0;
        if last == 429 {
            break;
        }
    }
    assert_eq!(last, 429);
    let reply = w
        .server
        .send_reply(
            Request::post(&format!("/editing/{file}/ops"))
                .json(&json!({"connection": "x", "epoch": epoch, "ops": batch})),
        )
        .await;
    assert_eq!(reply.status, 429);
    assert!(reply.header("retry-after").is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_checkpoint_stores_a_file_version_and_moves_the_log_base() {
    let mut w = world().await;
    let file = w.file;
    let (_, hello) = open_at(&mut w.server, file).await;
    let epoch = hello["epoch"].as_i64().expect("epoch");
    post_ops(
        &mut w.server,
        file,
        "x",
        epoch,
        &[append("1", 0, "a"), append("2", 0, "b")],
    )
    .await;
    let (_, body) = w
        .server
        .send(Request::get(&format!("/files/{file}")).header("accept", "application/json"))
        .await;
    let revision = json_of(&body)["etag"].as_str().expect("etag").to_owned();
    let url = format!("/editing/{file}/checkpoint?epoch={epoch}&upToSeq=2&revision={revision}");
    let (status, stored) = w
        .server
        .send(Request::new("PUT", &url).bytes(b"checkpointed".to_vec()))
        .await;
    assert_eq!(status, 200, "{stored}");
    let stored = json_of(&stored);
    assert_eq!(stored["upToSeq"], 2);
    let (_, content) = w
        .server
        .send(Request::get(&format!("/files/{file}/content")))
        .await;
    assert_eq!(content, "checkpointed");
    let (status, _) = w
        .server
        .send(Request::new("PUT", &url).bytes(b"again".to_vec()))
        .await;
    assert_eq!(status, 409, "the old revision is stale now");
    let mut stream = Stream::open(
        &w.server,
        &format!(
            "/editing/{file}/stream?revision={}",
            stored["revision"].as_str().expect("rev")
        ),
    )
    .await;
    let hello = stream.until("hello").await;
    assert_eq!(
        (hello["baseSeq"].as_i64(), hello["epoch"].as_i64()),
        (Some(2), Some(epoch))
    );
}
