use crate::common::*;
use crate::editing::{accepted, append, epoch, setup};
use acloud_core::Error;
use acloud_core::editing::{Editing, Limits, NewOp, Role, Signal, Since};
use acloud_core::files::Permissions;
use serde_json::{Value, json};
use sqlx::PgPool;
use std::time::Duration;

#[sqlx::test]
async fn size_batch_depth_and_command_limits_are_enforced(db: PgPool) {
    let s = setup(db).await;
    let epoch = epoch(&s).await;
    let editing = &s.w.cloud.editing;
    let big = NewOp {
        params: json!({ "t": "x".repeat(300_000) }),
        ..append("big", 0, "")
    };
    assert!(matches!(
        editing.submit(s.ann, s.file, "a", epoch, vec![big]).await,
        Err(Error::Invalid { .. })
    ));
    let many = (0..101).map(|n| append(&n.to_string(), 0, "x")).collect();
    assert!(matches!(
        editing.submit(s.ann, s.file, "a", epoch, many).await,
        Err(Error::Invalid { .. })
    ));
    let mut deep: Value = json!(1);
    for _ in 0..70 {
        deep = json!([deep]);
    }
    let nested = NewOp {
        params: deep,
        ..append("deep", 0, "")
    };
    assert!(matches!(
        editing
            .submit(s.ann, s.file, "a", epoch, vec![nested])
            .await,
        Err(Error::Invalid { .. })
    ));
    let bad = NewOp {
        command: "drop table".to_owned(),
        ..append("c", 0, "")
    };
    assert!(matches!(
        editing.submit(s.ann, s.file, "a", epoch, vec![bad]).await,
        Err(Error::Invalid { .. })
    ));
    assert!(matches!(
        editing.submit(s.ann, s.file, "a", epoch, vec![]).await,
        Err(Error::Invalid { .. })
    ));
}

#[sqlx::test]
async fn the_rate_per_user_and_the_log_length_are_limited(db: PgPool) {
    let s = setup(db).await;
    let limits = Limits {
        ops_burst: 5.0,
        ops_per_second: 0.1,
        max_log_ops: 3,
        ..Limits::default()
    };
    let editing = Editing::new(
        s.w.db.clone(),
        s.w.cloud.files.clone(),
        s.w.cloud.iam.clone(),
    )
    .with_limits(limits);
    let etag = etag(&s.w, s.ann, s.file).await;
    let epoch = editing.sync(s.file, &etag).await.unwrap().epoch;
    for n in 0..3 {
        editing
            .submit(
                s.ann,
                s.file,
                "a",
                epoch,
                vec![append(&n.to_string(), n, "x")],
            )
            .await
            .unwrap();
    }
    let full = editing
        .submit(s.ann, s.file, "a", epoch, vec![append("4", 3, "x")])
        .await;
    assert!(matches!(full, Err(Error::Invalid { reason, .. }) if reason == "log_full"));
    let burst = (0..6).map(|n| append(&format!("b{n}"), 3, "x")).collect();
    assert!(matches!(
        editing.submit(s.ann, s.file, "a", epoch, burst).await,
        Err(Error::Throttled)
    ));
    assert!(editing.retry_after_ms(s.ann, s.file, 6) > 0);
}

#[sqlx::test]
async fn a_checkpoint_moves_the_base_and_keeps_late_reconnects_possible(db: PgPool) {
    let s = setup(db).await;
    let epoch = epoch(&s).await;
    let editing = &s.w.cloud.editing;
    accepted(
        &s,
        s.ann,
        "a",
        epoch,
        (0..3).map(|n| append(&n.to_string(), 0, "x")).collect(),
    )
    .await;
    let state = editing.state(s.file).await.unwrap().unwrap();
    assert_eq!(editing.snapshot_due(&state), None, "recent and few ops");
    let mut idle = state.clone();
    idle.last_op_at -= 60;
    assert_eq!(editing.snapshot_due(&idle), Some(3));
    let revision = etag(&s.w, s.ann, s.file).await;
    let mark = editing
        .begin_checkpoint(s.file, epoch, 2, &revision)
        .await
        .unwrap();
    assert!(matches!(
        editing.begin_checkpoint(s.file, epoch, 2, &revision).await,
        Err(Error::Locked)
    ));
    let root = root_id(&s.w, s.ann).await;
    let _ = root;
    let new_etag = {
        let blob =
            s.w.cloud
                .files
                .blobs()
                .store(
                    futures_util::stream::iter([Ok::<_, std::io::Error>(bytes::Bytes::from("v2"))]),
                    None,
                )
                .await
                .unwrap();
        let session = acloud_core::files::Session {
            is_checkpoint: true,
            window_seconds: 900,
        };
        s.w.cloud
            .files
            .save_node(s.ann, s.file, blob, &revision, session)
            .await
            .unwrap()
            .entry
            .node
            .etag
    };
    let during = editing.sync(s.file, &new_etag).await.unwrap();
    assert_eq!(
        during.epoch, epoch,
        "the writer's own version is not an external write"
    );
    editing
        .attach_checkpoint(s.file, mark, &new_etag)
        .await
        .unwrap();
    let state = editing.state(s.file).await.unwrap().unwrap();
    assert_eq!(
        (state.base_seq, state.head, state.base_etag.as_str()),
        (2, 3, new_etag.as_str())
    );
    assert!(
        matches!(editing.since(s.file, epoch, 0, 10).await.unwrap(), Since::Ops(ops) if ops.len() == 3)
    );
    assert_eq!(editing.sync(s.file, &new_etag).await.unwrap().epoch, epoch);
    let out_of_range = editing.begin_checkpoint(s.file, epoch, 9, &new_etag).await;
    assert!(matches!(out_of_range, Err(Error::Invalid { .. })));
}

#[sqlx::test]
async fn presence_is_per_file_server_named_and_capped(db: PgPool) {
    let s = setup(db).await;
    share_with(&s.w, s.ann, s.file, s.bob, Permissions::VIEWER).await;
    let root = root_id(&s.w, s.ann).await;
    let other = file(&s.w, s.ann, root, "other.docx", "y").await.node.id;
    let editing = &s.w.cloud.editing;
    let ann = editing.join(s.ann, s.file, "c1", Role::Edit).await.unwrap();
    let bob = editing.join(s.bob, s.file, "c2", Role::View).await.unwrap();
    editing.join(s.ann, other, "c3", Role::Edit).await.unwrap();
    assert_eq!(ann.name, "ann");
    assert_eq!(ann.color, acloud_core::editing::color_of(s.file, s.ann));
    assert_eq!(bob.role, Role::View);
    assert!(
        matches!(
            editing.join(s.bob, s.file, "c1", Role::Edit).await,
            Err(Error::Forbidden)
        ),
        "no taking over a connection"
    );
    editing
        .set_focus(
            s.bob,
            s.file,
            "c2",
            Some(&json!({"unit": "p1", "range": [1, 2], "typing": false})),
        )
        .await
        .unwrap();
    let roster = editing.roster(s.file).await.unwrap();
    assert_eq!(
        roster
            .iter()
            .map(|m| m.connection.as_str())
            .collect::<Vec<_>>(),
        ["c1", "c2"]
    );
    assert!(roster[1].focus.is_some());
    let huge = json!({"unit": "x".repeat(2000)});
    assert!(matches!(
        editing.set_focus(s.bob, s.file, "c2", Some(&huge)).await,
        Err(Error::Invalid { .. })
    ));
    editing.leave(s.file, "c1").await.unwrap();
    assert_eq!(editing.roster(s.file).await.unwrap().len(), 1);
    assert_eq!(editing.roster(other).await.unwrap().len(), 1);
}

#[sqlx::test]
async fn two_replicas_deliver_the_same_ops(db: PgPool) {
    let s = setup(db).await;
    let replica = Editing::new(
        s.w.db.clone(),
        s.w.cloud.files.clone(),
        s.w.cloud.iam.clone(),
    );
    let mut here = s.w.cloud.editing.subscribe().await.unwrap();
    let mut there = replica.subscribe().await.unwrap();
    let epoch = epoch(&s).await;
    accepted(&s, s.ann, "a", epoch, vec![append("1", 0, "x")]).await;
    for signals in [&mut here, &mut there] {
        let got = tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                if let Signal::Op { seq, file_id, .. } = signals.next().await {
                    return (file_id, seq);
                }
            }
        })
        .await
        .unwrap();
        assert_eq!(got, (s.file, 1));
    }
}

#[sqlx::test]
#[ignore = "a measurement, run by hand with --ignored --nocapture"]
async fn measure_sequenced_ops_per_second(db: PgPool) {
    let s = setup(db).await;
    let limits = Limits {
        ops_burst: 1e9,
        ops_per_second: 1e9,
        max_log_ops: i64::MAX,
        ..Limits::default()
    };
    let editing = Editing::new(
        s.w.db.clone(),
        s.w.cloud.files.clone(),
        s.w.cloud.iam.clone(),
    )
    .with_limits(limits);
    let etag = etag(&s.w, s.ann, s.file).await;
    let epoch = editing.sync(s.file, &etag).await.unwrap().epoch;
    for (clients, batch) in [(1_usize, 1_usize), (8, 1), (8, 20)] {
        let started = std::time::Instant::now();
        let mut tasks = Vec::new();
        for client in 0..clients {
            let editing = editing.clone();
            let (user, file) = (s.ann, s.file);
            tasks.push(tokio::spawn(async move {
                for round in 0..(400 / batch) {
                    let ops = (0..batch)
                        .map(|n| append(&format!("{clients}-{batch}-{client}-{round}-{n}"), 0, "x"))
                        .collect();
                    editing.submit(user, file, "m", epoch, ops).await.unwrap();
                }
            }));
        }
        for task in tasks {
            task.await.unwrap();
        }
        let total = clients * (400 / batch) * batch;
        println!(
            "clients {clients} batch {batch}: {:.0} ops/s",
            total as f64 / started.elapsed().as_secs_f64()
        );
    }
}

#[sqlx::test]
async fn adopting_a_save_starts_a_new_epoch_on_it_once_and_is_idempotent(db: PgPool) {
    let s = setup(db).await;
    let epoch = epoch(&s).await;
    let editing = &s.w.cloud.editing;
    accepted(
        &s,
        s.ann,
        "a",
        epoch,
        vec![append("0", 0, "x"), append("1", 0, "y")],
    )
    .await;
    let revision = etag(&s.w, s.ann, s.file).await;
    let blob =
        s.w.cloud
            .files
            .blobs()
            .store(
                futures_util::stream::iter([Ok::<_, std::io::Error>(bytes::Bytes::from("v2"))]),
                None,
            )
            .await
            .unwrap();
    let session = acloud_core::files::Session {
        is_checkpoint: false,
        window_seconds: 900,
    };
    let saved =
        s.w.cloud
            .files
            .save_node(s.ann, s.file, blob, &revision, session)
            .await
            .unwrap()
            .entry
            .node
            .etag;
    let adopted = editing.adopt(s.file, &saved).await.unwrap().unwrap();
    assert_eq!(
        (
            adopted.epoch,
            adopted.head,
            adopted.base_seq,
            adopted.base_etag.as_str()
        ),
        (epoch + 1, 0, 0, saved.as_str())
    );
    assert!(
        matches!(editing.since(s.file, epoch + 1, 0, 10).await.unwrap(), Since::Ops(ops) if ops.is_empty())
    );
    let again = editing.adopt(s.file, &saved).await.unwrap().unwrap();
    assert_eq!(again.epoch, epoch + 1, "the same version is adopted once");
    assert_eq!(editing.sync(s.file, &saved).await.unwrap().epoch, epoch + 1);
}
