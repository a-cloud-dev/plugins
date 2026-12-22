use acloud_core::Error;
use acloud_core::wiki::{HitFilter, NewComment, Role};
use sqlx::PgPool;

use crate::kit::*;

#[sqlx::test]
async fn strangers_see_nothing_of_a_space_not_its_pages_tree_versions_comments_or_search_hits(
    db: PgPool,
) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let eve = user(&w, "eve").await;
    let space = space(&w, ann, "HR").await;
    let page = published(&w, ann, space.id, None, "Salaries", "confidential figures").await;
    w.cloud
        .wiki
        .add_comment(
            ann,
            page,
            &NewComment {
                parent_id: None,
                body: "secret remark".into(),
                anchor: None,
            },
        )
        .await
        .unwrap();
    assert!(matches!(
        w.cloud.wiki.page(eve, page).await,
        Err(Error::NotFound)
    ));
    assert!(matches!(
        w.cloud.wiki.children(eve, space.id, None).await,
        Err(Error::NotFound)
    ));
    assert!(matches!(
        w.cloud.wiki.versions(eve, page).await,
        Err(Error::NotFound)
    ));
    assert!(matches!(
        w.cloud.wiki.version(eve, page, 1).await,
        Err(Error::NotFound)
    ));
    assert!(matches!(
        w.cloud.wiki.comments(eve, page).await,
        Err(Error::NotFound)
    ));
    assert!(matches!(
        w.cloud.wiki.ancestors(eve, page).await,
        Err(Error::NotFound)
    ));
    assert!(matches!(
        w.cloud.wiki.edit_state(eve, page).await,
        Err(Error::NotFound)
    ));
    assert!(
        w.cloud
            .wiki
            .search(eve, "confidential", &HitFilter::default(), 10)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        w.cloud
            .wiki
            .find_pages(eve, "Salaries", 10)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        w.cloud
            .wiki
            .recently_updated(eve, 10)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(w.cloud.wiki.space_labels(eve, space.id).await.is_err());
    assert!(w.cloud.wiki.templates(eve, space.id, "en").await.is_err());
}

#[sqlx::test]
async fn backlinks_never_name_pages_the_reader_cannot_see(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let ben = user(&w, "ben").await;
    let open = space(&w, ann, "PUB").await;
    let closed = space(&w, ann, "PRV").await;
    grant(&w, ann, open.id, ben, Role::View).await;
    let target = published(&w, ann, open.id, None, "Target", "t").await;
    let mut doc = doc_with("see ");
    doc["doc"]["content"][0]["content"][0]["marks"] = serde_json::json!([]);
    doc["doc"]["content"][0]["content"].as_array_mut().unwrap().push(serde_json::json!({"type": "text", "text": "target", "marks": [{"type": "link", "attrs": {"href": format!("/wiki/pages/{target}")}}]}));
    for (space_id, title) in [(open.id, "Visible linker"), (closed.id, "Hidden linker")] {
        let page = w
            .cloud
            .wiki
            .create_page(ann, space_id, None, title, None, "en")
            .await
            .unwrap();
        w.cloud
            .wiki
            .publish(ann, page, None, Some(doc.clone()), None, "")
            .await
            .unwrap();
    }
    let seen = w.cloud.wiki.page(ben, target).await.unwrap();
    assert_eq!(
        seen.backlinks
            .iter()
            .map(|b| b.title.as_str())
            .collect::<Vec<_>>(),
        ["Visible linker"]
    );
    assert_eq!(
        w.cloud
            .wiki
            .page(ann, target)
            .await
            .unwrap()
            .backlinks
            .len(),
        2
    );
}

#[sqlx::test]
async fn a_viewer_cannot_write_and_never_gets_drafts_or_unpublished_pages(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let vic = user(&w, "vic").await;
    let space = space(&w, ann, "DOC").await;
    grant(&w, ann, space.id, vic, Role::View).await;
    let page = published(&w, ann, space.id, None, "Live", "published text").await;
    w.cloud
        .wiki
        .save_draft(ann, page, "Live", &doc_with("draft text"))
        .await
        .unwrap();
    let seen = w.cloud.wiki.page(vic, page).await.unwrap();
    assert!(seen.doc.to_string().contains("published text"));
    assert!(!seen.doc.to_string().contains("draft text"));
    let unpublished = w
        .cloud
        .wiki
        .create_page(ann, space.id, None, "WIP", None, "en")
        .await
        .unwrap();
    assert!(matches!(
        w.cloud.wiki.page(vic, unpublished).await,
        Err(Error::NotFound)
    ));
    assert!(
        w.cloud
            .wiki
            .children(vic, space.id, None)
            .await
            .unwrap()
            .iter()
            .all(|n| n.id != unpublished)
    );
    assert!(matches!(
        w.cloud.wiki.edit_state(vic, page).await,
        Err(Error::Forbidden)
    ));
    assert!(matches!(
        w.cloud
            .wiki
            .save_draft(vic, page, "x", &doc_with("x"))
            .await,
        Err(Error::Forbidden)
    ));
    assert!(matches!(
        w.cloud
            .wiki
            .publish(vic, page, None, Some(doc_with("x")), None, "")
            .await,
        Err(Error::Forbidden)
    ));
    assert!(matches!(
        w.cloud
            .wiki
            .create_page(vic, space.id, None, "n", None, "en")
            .await,
        Err(Error::Forbidden)
    ));
    assert!(matches!(
        w.cloud.wiki.set_state(vic, page, "trashed").await,
        Err(Error::Forbidden)
    ));
    assert!(matches!(
        w.cloud.wiki.set_labels(vic, page, &["a".into()]).await,
        Err(Error::Forbidden)
    ));
    assert!(matches!(
        w.cloud
            .wiki
            .add_comment(
                vic,
                page,
                &NewComment {
                    parent_id: None,
                    body: "hi".into(),
                    anchor: None
                }
            )
            .await,
        Err(Error::Forbidden)
    ));
    let other = w.cloud.wiki.version(vic, page, 1).await.unwrap();
    assert!(other.doc.to_string().contains("published text"));
}
