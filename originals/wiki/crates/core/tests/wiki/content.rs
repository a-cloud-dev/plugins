use acloud_core::Error;
use acloud_core::wiki::Role;
use sqlx::PgPool;

use crate::kit::*;

#[sqlx::test]
async fn a_new_page_is_a_draft_until_published_and_each_publish_makes_a_version(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let space = space(&w, ann, "V").await;
    let page = w
        .cloud
        .wiki
        .create_page(ann, space.id, None, "Plan", Some("builtin:meeting"), "de")
        .await
        .unwrap();
    let draft = w.cloud.wiki.edit_state(ann, page).await.unwrap();
    assert!(draft.from_draft);
    assert!(draft.doc.to_string().contains("Agenda"));
    let view = w.cloud.wiki.page(ann, page).await.unwrap();
    assert!(!view.published && view.version == 0);
    w.cloud
        .wiki
        .save_draft(ann, page, "Plan", &doc_with("first"))
        .await
        .unwrap();
    assert_eq!(
        w.cloud
            .wiki
            .publish(ann, page, None, None, None, "")
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        w.cloud
            .wiki
            .publish(
                ann,
                page,
                Some("Plan 2".into()),
                Some(doc_with("second")),
                Some(1),
                "typo"
            )
            .await
            .unwrap(),
        2
    );
    let versions = w.cloud.wiki.versions(ann, page).await.unwrap();
    assert_eq!(
        versions.iter().map(|v| v.number).collect::<Vec<_>>(),
        [2, 1]
    );
    assert_eq!(versions[0].summary, "typo");
    assert_eq!(versions[0].author.as_deref(), Some("ann"));
    let current = w.cloud.wiki.page(ann, page).await.unwrap();
    assert_eq!(current.title, "Plan 2");
    assert_eq!(current.last_editor.unwrap().name, "ann");
    assert!(!current.has_draft);
    let first = w.cloud.wiki.version(ann, page, 1).await.unwrap();
    assert!(first.doc.to_string().contains("first"));
}

#[sqlx::test]
async fn restoring_a_version_publishes_it_again_as_a_new_version(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let space = space(&w, ann, "V").await;
    let page = published(&w, ann, space.id, None, "Doc", "old words").await;
    w.cloud
        .wiki
        .publish(ann, page, None, Some(doc_with("new words")), None, "")
        .await
        .unwrap();
    assert_eq!(w.cloud.wiki.restore_version(ann, page, 1).await.unwrap(), 3);
    let now = w.cloud.wiki.page(ann, page).await.unwrap();
    assert!(now.doc.to_string().contains("old words"));
    assert_eq!(
        w.cloud.wiki.versions(ann, page).await.unwrap()[0].summary,
        "restored:1"
    );
    assert!(matches!(
        w.cloud.wiki.restore_version(ann, page, 9).await,
        Err(Error::NotFound)
    ));
}

#[sqlx::test]
async fn publishing_over_a_newer_version_is_refused_and_drafts_are_private_per_person(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let ben = user(&w, "ben").await;
    let space = space(&w, ann, "C").await;
    grant(&w, ann, space.id, ben, Role::Edit).await;
    let page = published(&w, ann, space.id, None, "Shared", "v1").await;
    w.cloud
        .wiki
        .save_draft(ann, page, "Shared", &doc_with("ann draft"))
        .await
        .unwrap();
    w.cloud
        .wiki
        .save_draft(ben, page, "Shared", &doc_with("ben draft"))
        .await
        .unwrap();
    assert!(
        w.cloud
            .wiki
            .edit_state(ann, page)
            .await
            .unwrap()
            .doc
            .to_string()
            .contains("ann draft")
    );
    assert!(
        w.cloud
            .wiki
            .edit_state(ben, page)
            .await
            .unwrap()
            .doc
            .to_string()
            .contains("ben draft")
    );
    w.cloud
        .wiki
        .publish(ann, page, None, None, Some(1), "")
        .await
        .unwrap();
    assert!(matches!(
        w.cloud
            .wiki
            .publish(ben, page, None, None, Some(1), "")
            .await,
        Err(Error::Changed)
    ));
    assert!(
        w.cloud
            .wiki
            .edit_state(ben, page)
            .await
            .unwrap()
            .doc
            .to_string()
            .contains("ben draft")
    );
    w.cloud.wiki.discard_draft(ben, page).await.unwrap();
    assert!(
        w.cloud
            .wiki
            .edit_state(ben, page)
            .await
            .unwrap()
            .doc
            .to_string()
            .contains("ann draft")
    );
}

#[sqlx::test]
async fn invalid_documents_and_empty_titles_are_refused_and_discarding_a_new_page_removes_it(
    db: PgPool,
) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let space = space(&w, ann, "D").await;
    let page = w
        .cloud
        .wiki
        .create_page(ann, space.id, None, "", None, "en")
        .await
        .unwrap();
    assert!(
        w.cloud
            .wiki
            .save_draft(ann, page, "x", &serde_json::json!({"doc": 1}))
            .await
            .is_err()
    );
    assert!(
        w.cloud
            .wiki
            .publish(ann, page, None, Some(doc_with("x")), None, "")
            .await
            .is_err()
    );
    let big = "x".repeat(5 * 1024 * 1024);
    assert!(
        w.cloud
            .wiki
            .save_draft(ann, page, "x", &doc_with(&big))
            .await
            .is_err()
    );
    w.cloud.wiki.discard_draft(ann, page).await.unwrap();
    assert!(matches!(
        w.cloud.wiki.page(ann, page).await,
        Err(Error::NotFound)
    ));
}

#[sqlx::test]
async fn labels_watching_reactions_stars_and_visits_are_kept_per_person(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let ben = user(&w, "ben").await;
    let space = space(&w, ann, "S").await;
    grant(&w, ann, space.id, ben, Role::View).await;
    let page = published(&w, ann, space.id, None, "Social", "s").await;
    w.cloud
        .wiki
        .set_labels(
            ann,
            page,
            &["#Release".into(), "release".into(), "q4 plan".into()],
        )
        .await
        .unwrap();
    assert_eq!(
        w.cloud.wiki.space_labels(ben, space.id).await.unwrap(),
        [("q4-plan".to_owned(), 1), ("release".to_owned(), 1)]
    );
    w.cloud.wiki.react(ben, page, "👍", true).await.unwrap();
    w.cloud.wiki.react(ann, page, "👍", true).await.unwrap();
    assert!(w.cloud.wiki.react(ann, page, "💩", true).await.is_err());
    let view = w.cloud.wiki.page(ben, page).await.unwrap();
    assert_eq!((view.reactions[0].count, view.reactions[0].mine), (2, true));
    w.cloud.wiki.watch(ben, page, true).await.unwrap();
    w.cloud.wiki.star_page(ben, page, true).await.unwrap();
    let view = w.cloud.wiki.page(ben, page).await.unwrap();
    assert!(view.watching && view.starred);
    assert!(!w.cloud.wiki.page(ann, page).await.unwrap().watching);
    w.cloud.wiki.record_visit(ben, page).await.unwrap();
    w.cloud.wiki.record_visit(ben, page).await.unwrap();
    assert_eq!(
        w.cloud.wiki.recently_visited(ben, 5).await.unwrap()[0].id,
        page
    );
    assert!(
        w.cloud
            .wiki
            .recently_visited(ann, 5)
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(w.cloud.wiki.starred_pages(ben).await.unwrap().len(), 1);
    assert_eq!(w.cloud.wiki.page(ann, page).await.unwrap().viewers, 1);
}

#[sqlx::test]
async fn pages_saved_with_empty_text_nodes_open_again_with_a_space(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let space = space(&w, ann, "R").await;
    let page = w
        .cloud
        .wiki
        .create_page(ann, space.id, None, "Broken", None, "en")
        .await
        .unwrap();
    let mut broken = doc_with("Hello");
    broken["doc"]["content"][0]["content"] = serde_json::json!([
        {"type": "text", "text": "Hello"},
        {"type": "text", "text": null}
    ]);
    w.cloud
        .wiki
        .save_draft(ann, page, "Broken", &broken)
        .await
        .unwrap();
    w.cloud
        .wiki
        .publish(ann, page, None, None, None, "")
        .await
        .unwrap();
    let view = w.cloud.wiki.page(ann, page).await.unwrap();
    assert_eq!(view.doc["doc"]["content"][0]["content"][1]["text"], " ");
    let edit = w.cloud.wiki.edit_state(ann, page).await.unwrap();
    assert_eq!(edit.doc["doc"]["content"][0]["content"][1]["text"], " ");
    let version = w.cloud.wiki.version(ann, page, 1).await.unwrap();
    assert_eq!(version.doc["doc"]["content"][0]["content"][1]["text"], " ");
}
