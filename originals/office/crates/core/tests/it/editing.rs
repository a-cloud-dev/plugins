use std::time::Duration;

use crate::common::*;
use acloud_core::Error;
use acloud_core::editing::{NewOp, Role, Signal, Since, Submit};
use acloud_core::files::Permissions;
use serde_json::json;
use sqlx::PgPool;

pub struct Setup {
    pub w: World,
    pub ann: i64,
    pub bob: i64,
    pub cat: i64,
    pub file: i64,
}

pub async fn setup(db: PgPool) -> Setup {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let bob = user(&w, "bob").await;
    let cat = user(&w, "cat").await;
    let root = root_id(&w, ann).await;
    let file = file(&w, ann, root, "a.docx", "x").await.node.id;
    Setup {
        w,
        ann,
        bob,
        cat,
        file,
    }
}

pub fn append(id: &str, base: i64, text: &str) -> NewOp {
    NewOp {
        client_op_id: id.to_owned(),
        base_seq: base,
        command: "text.append".to_owned(),
        params: json!({ "text": text }),
    }
}

pub async fn epoch(s: &Setup) -> i64 {
    let etag = etag(&s.w, s.ann, s.file).await;
    s.w.cloud.editing.sync(s.file, &etag).await.unwrap().epoch
}

pub async fn accepted(s: &Setup, user: i64, conn: &str, epoch: i64, ops: Vec<NewOp>) -> Vec<i64> {
    let submitted =
        s.w.cloud
            .editing
            .submit(user, s.file, conn, epoch, ops)
            .await
            .unwrap();
    assert!(
        matches!(submitted, Submit::Accepted(_)),
        "not accepted: {submitted:?}"
    );
    let Submit::Accepted(done) = submitted else {
        return Vec::new();
    };
    done.acks.into_iter().map(|(_, seq)| seq).collect()
}

pub async fn replay(s: &Setup, epoch: i64) -> String {
    let since =
        s.w.cloud
            .editing
            .since(s.file, epoch, 0, 10_000)
            .await
            .unwrap();
    assert!(matches!(since, Since::Ops(_)), "stale");
    let Since::Ops(ops) = since else {
        return String::new();
    };
    ops.iter()
        .map(|op| op.params["text"].as_str().unwrap().to_owned())
        .collect()
}

#[sqlx::test]
async fn concurrent_submits_get_unique_gap_free_seqs(db: PgPool) {
    let s = setup(db).await;
    share_with(&s.w, s.ann, s.file, s.bob, Permissions::EDITOR).await;
    let epoch = epoch(&s).await;
    let mut tasks = Vec::new();
    for client in 0..50 {
        let editing = s.w.cloud.editing.clone();
        let (user, file) = if client % 2 == 0 {
            (s.ann, s.file)
        } else {
            (s.bob, s.file)
        };
        tasks.push(tokio::spawn(async move {
            let ops = (0..3)
                .map(|n| append(&format!("{client}-{n}"), 0, "x"))
                .collect();
            match editing
                .submit(user, file, &format!("c{client}"), epoch, ops)
                .await
            {
                Ok(Submit::Accepted(done)) => done.acks,
                other => panic!("{other:?}"),
            }
        }));
    }
    let mut seqs = Vec::new();
    for task in tasks {
        let acks = task.await.unwrap();
        let own: Vec<i64> = acks.iter().map(|(_, seq)| *seq).collect();
        assert!(
            own.windows(2).all(|pair| pair[0] < pair[1]),
            "a batch keeps its order"
        );
        seqs.extend(own);
    }
    seqs.sort_unstable();
    assert_eq!(seqs, (1..=150).collect::<Vec<i64>>());
}

#[sqlx::test]
async fn two_clients_converge_on_the_server_order(db: PgPool) {
    let s = setup(db).await;
    share_with(&s.w, s.ann, s.file, s.bob, Permissions::EDITOR).await;
    let epoch = epoch(&s).await;
    accepted(&s, s.ann, "a", epoch, vec![append("a1", 0, "A1 ")]).await;
    accepted(&s, s.bob, "b", epoch, vec![append("b1", 0, "B1 ")]).await;
    accepted(&s, s.ann, "a", epoch, vec![append("a2", 1, "A2 ")]).await;
    accepted(&s, s.bob, "b", epoch, vec![append("b2", 3, "B2 ")]).await;
    let for_ann = replay(&s, epoch).await;
    let for_bob = replay(&s, epoch).await;
    assert_eq!(for_ann, "A1 B1 A2 B2 ");
    assert_eq!(for_ann, for_bob);
}

#[sqlx::test]
async fn viewers_cannot_submit_and_strangers_see_nothing(db: PgPool) {
    let s = setup(db).await;
    share_with(&s.w, s.ann, s.file, s.bob, Permissions::VIEWER).await;
    let epoch = epoch(&s).await;
    let editing = &s.w.cloud.editing;
    let viewer = editing
        .submit(s.bob, s.file, "b", epoch, vec![append("x", 0, "no")])
        .await;
    assert!(matches!(viewer, Err(Error::Forbidden)));
    let stranger = editing
        .submit(s.cat, s.file, "c", epoch, vec![append("x", 0, "no")])
        .await;
    assert!(matches!(stranger, Err(Error::NotFound)));
    assert!(matches!(
        editing.access(s.cat, s.file).await,
        Err(Error::NotFound)
    ));
    assert!(matches!(
        editing.set_focus(s.cat, s.file, "c", None).await,
        Err(Error::NotFound)
    ));
    let view = editing.access(s.bob, s.file).await.unwrap();
    assert_eq!(view.role, Role::View);
    assert_eq!(replay(&s, epoch).await, "");
}

#[sqlx::test]
async fn a_revoked_share_stops_access_and_announces_itself(db: PgPool) {
    let s = setup(db).await;
    let share = share_with(&s.w, s.ann, s.file, s.bob, Permissions::EDITOR).await;
    let epoch = epoch(&s).await;
    let mut signals = s.w.cloud.editing.subscribe().await.unwrap();
    accepted(&s, s.bob, "b", epoch, vec![append("1", 0, "x")]).await;
    s.w.cloud.shares.delete(s.ann, share.id).await.unwrap();
    let mut saw_permissions = false;
    while let Ok(signal) = tokio::time::timeout(Duration::from_secs(5), signals.next()).await {
        if signal == Signal::Permissions {
            saw_permissions = true;
            break;
        }
    }
    assert!(saw_permissions);
    let after =
        s.w.cloud
            .editing
            .submit(s.bob, s.file, "b", epoch, vec![append("2", 1, "y")])
            .await;
    assert!(matches!(after, Err(Error::NotFound)));
}

#[sqlx::test]
async fn retries_are_idempotent_and_catch_up_replays_only_the_missed_ops(db: PgPool) {
    let s = setup(db).await;
    let epoch = epoch(&s).await;
    let first = accepted(
        &s,
        s.ann,
        "a",
        epoch,
        vec![append("1", 0, "a"), append("2", 0, "b")],
    )
    .await;
    let again = accepted(
        &s,
        s.ann,
        "a2",
        epoch,
        vec![append("2", 0, "b"), append("3", 2, "c")],
    )
    .await;
    assert_eq!(first, [1, 2]);
    assert_eq!(again, [2, 3]);
    let Since::Ops(missed) =
        s.w.cloud
            .editing
            .since(s.file, epoch, 1, 100)
            .await
            .unwrap()
    else {
        panic!("stale")
    };
    assert_eq!(missed.iter().map(|op| op.seq).collect::<Vec<_>>(), [2, 3]);
    assert!(matches!(
        s.w.cloud
            .editing
            .since(s.file, epoch, 9, 100)
            .await
            .unwrap(),
        Since::Stale
    ));
    let ahead =
        s.w.cloud
            .editing
            .submit(s.ann, s.file, "a", epoch, vec![append("9", 50, "z")])
            .await;
    assert!(matches!(ahead, Err(Error::Invalid { .. })));
}

#[sqlx::test]
async fn an_external_write_resets_the_epoch_and_clears_the_log(db: PgPool) {
    let s = setup(db).await;
    let old = epoch(&s).await;
    accepted(&s, s.ann, "a", old, vec![append("1", 0, "a")]).await;
    let root = root_id(&s.w, s.ann).await;
    file(&s.w, s.ann, root, "a.docx", "replaced from webdav").await;
    let next = epoch(&s).await;
    assert_eq!(next, old + 1);
    let late =
        s.w.cloud
            .editing
            .submit(s.ann, s.file, "a", old, vec![append("2", 1, "b")])
            .await;
    assert!(matches!(late, Ok(Submit::Reset { epoch }) if epoch == next));
    assert_eq!(replay(&s, next).await, "");
    let state = s.w.cloud.editing.state(s.file).await.unwrap().unwrap();
    assert_eq!((state.head, state.base_seq), (0, 0));
}
