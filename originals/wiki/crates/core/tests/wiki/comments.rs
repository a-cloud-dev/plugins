use acloud_core::Error;
use acloud_core::wiki::{NewComment, Role};
use serde_json::json;
use sqlx::PgPool;

use crate::kit::*;

fn note(body: &str) -> NewComment {
    NewComment {
        parent_id: None,
        body: body.to_owned(),
        anchor: None,
    }
}

#[sqlx::test]
async fn inline_and_page_comments_form_threads_that_can_be_resolved_and_reopened(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let cy = user(&w, "cy").await;
    let vic = user(&w, "vic").await;
    let space = space(&w, ann, "C").await;
    grant(&w, ann, space.id, cy, Role::Comment).await;
    grant(&w, ann, space.id, vic, Role::View).await;
    let page = published(&w, ann, space.id, None, "Talk", "some text here").await;
    let anchor = json!({"quote": "text", "blockId": "n_first"});
    let inline = w
        .cloud
        .wiki
        .add_comment(
            cy,
            page,
            &NewComment {
                anchor: Some(anchor.clone()),
                ..note("what about this?")
            },
        )
        .await
        .unwrap();
    assert_eq!(inline.anchor, Some(anchor));
    let reply = w
        .cloud
        .wiki
        .add_comment(
            ann,
            page,
            &NewComment {
                parent_id: Some(inline.id),
                ..note("fixed")
            },
        )
        .await
        .unwrap();
    assert!(
        w.cloud
            .wiki
            .add_comment(
                ann,
                page,
                &NewComment {
                    parent_id: Some(reply.id),
                    ..note("nested")
                }
            )
            .await
            .is_err()
    );
    w.cloud
        .wiki
        .add_comment(ann, page, &note("general remark"))
        .await
        .unwrap();
    assert!(matches!(
        w.cloud.wiki.resolve_comment(vic, inline.id, true).await,
        Err(Error::Forbidden)
    ));
    w.cloud
        .wiki
        .resolve_comment(cy, inline.id, true)
        .await
        .unwrap();
    let all = w.cloud.wiki.comments(vic, page).await.unwrap();
    assert_eq!(all.len(), 3);
    assert!(all[0].resolved_at.is_some() && all[0].resolved_by.as_deref() == Some("cy"));
    w.cloud
        .wiki
        .resolve_comment(ann, inline.id, false)
        .await
        .unwrap();
    assert!(
        w.cloud.wiki.comments(vic, page).await.unwrap()[0]
            .resolved_at
            .is_none()
    );
    assert!(matches!(
        w.cloud.wiki.edit_comment(ann, inline.id, "x").await,
        Err(Error::Forbidden)
    ));
    assert!(matches!(
        w.cloud.wiki.delete_comment(vic, inline.id).await,
        Err(Error::Forbidden)
    ));
    w.cloud.wiki.delete_comment(ann, inline.id).await.unwrap();
    assert_eq!(w.cloud.wiki.comments(ann, page).await.unwrap().len(), 1);
}

#[sqlx::test]
async fn mentions_in_published_pages_and_comments_and_watched_pages_notify_people_who_may_see_the_page(
    db: PgPool,
) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let ben = user(&w, "ben").await;
    let cy = user(&w, "cy").await;
    let eve = user(&w, "eve").await;
    let space = space(&w, ann, "N").await;
    grant(&w, ann, space.id, ben, Role::Edit).await;
    grant(&w, ann, space.id, cy, Role::View).await;
    let page = published(&w, ann, space.id, None, "Notes", "start").await;
    let mut doc = doc_with("hello ");
    doc["doc"]["content"][0]["content"]
        .as_array_mut()
        .unwrap()
        .extend([
            json!({"type": "mention", "attrs": {"userId": ben, "label": "@ben"}}),
            json!({"type": "mention", "attrs": {"userId": eve, "label": "@eve"}}),
        ]);
    w.cloud.wiki.watch(cy, page, true).await.unwrap();
    w.cloud
        .wiki
        .publish(ann, page, None, Some(doc), None, "")
        .await
        .unwrap();
    let ben_notices = w.cloud.notifications.list(ben, 10).await.unwrap();
    assert_eq!(ben_notices.len(), 1);
    assert_eq!(ben_notices[0].app, "wiki");
    assert_eq!(ben_notices[0].kind, "mention");
    assert!(ben_notices[0].title.contains("Notes"));
    assert_eq!(ben_notices[0].href, Some(format!("/wiki/pages/{page}")));
    assert!(
        w.cloud
            .notifications
            .list(eve, 10)
            .await
            .unwrap()
            .is_empty()
    );
    let cy_notices = w.cloud.notifications.list(cy, 10).await.unwrap();
    assert_eq!(cy_notices.len(), 1);
    assert_eq!(cy_notices[0].kind, "page");
    w.cloud
        .wiki
        .add_comment(ben, page, &note("ping @cy please"))
        .await
        .unwrap();
    assert_eq!(w.cloud.notifications.list(cy, 10).await.unwrap().len(), 2);
    assert!(
        w.cloud
            .notifications
            .list(ann, 10)
            .await
            .unwrap()
            .is_empty()
    );
}
