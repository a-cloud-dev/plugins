use acloud_core::Error;
use acloud_core::wiki::{Grantee, HitFilter, NewComment, RestrictionSet, Role};
use sqlx::PgPool;
use std::ops::Not;

use crate::kit::*;

#[sqlx::test]
async fn a_view_restriction_hides_the_page_and_its_children_from_everyone_else(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let ben = user(&w, "ben").await;
    let cy = user(&w, "cy").await;
    let space = space(&w, ann, "R").await;
    grant(&w, ann, space.id, ben, Role::Edit).await;
    grant(&w, ann, space.id, cy, Role::Edit).await;
    let parent = published(&w, ann, space.id, None, "Board", "board minutes").await;
    let child = published(
        &w,
        ann,
        space.id,
        Some(parent),
        "Budget",
        "budget board minutes",
    )
    .await;
    w.cloud
        .wiki
        .add_comment(
            ann,
            child,
            &NewComment {
                parent_id: None,
                body: "private".into(),
                anchor: None,
            },
        )
        .await
        .unwrap();
    let only_ben = RestrictionSet {
        view: vec![Grantee::User(ben)],
        edit: vec![],
    };
    w.cloud
        .wiki
        .set_restrictions(ann, parent, &only_ben)
        .await
        .unwrap();
    for page in [parent, child] {
        assert!(matches!(
            w.cloud.wiki.page(cy, page).await,
            Err(Error::NotFound)
        ));
        assert!(matches!(
            w.cloud.wiki.comments(cy, page).await,
            Err(Error::NotFound)
        ));
        assert!(w.cloud.wiki.page(ben, page).await.is_ok());
    }
    assert!(
        w.cloud
            .wiki
            .children(cy, space.id, None)
            .await
            .unwrap()
            .iter()
            .all(|n| n.id != parent)
    );
    assert!(
        w.cloud
            .wiki
            .search(cy, "board", &HitFilter::default(), 10)
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        w.cloud
            .wiki
            .search(ben, "board", &HitFilter::default(), 10)
            .await
            .unwrap()
            .len(),
        2
    );
    assert!(matches!(
        w.cloud
            .wiki
            .save_draft(cy, child, "x", &doc_with("x"))
            .await,
        Err(Error::NotFound)
    ));
    w.cloud
        .wiki
        .set_restrictions(ann, parent, &RestrictionSet::default())
        .await
        .unwrap();
    assert!(w.cloud.wiki.page(cy, child).await.is_ok());
}

#[sqlx::test]
async fn an_edit_restriction_lets_others_read_and_comment_but_not_change(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let ben = user(&w, "ben").await;
    let cy = user(&w, "cy").await;
    let space = space(&w, ann, "E").await;
    grant(&w, ann, space.id, ben, Role::Edit).await;
    grant(&w, ann, space.id, cy, Role::Edit).await;
    let page = published(&w, ann, space.id, None, "Policy", "policy").await;
    let child = published(&w, ann, space.id, Some(page), "Sub", "sub").await;
    let team = group(&w, "editors", &[ben]).await;
    let set = RestrictionSet {
        view: vec![],
        edit: vec![Grantee::Group(team)],
    };
    w.cloud
        .wiki
        .set_restrictions(ann, page, &set)
        .await
        .unwrap();
    assert_eq!(
        w.cloud.wiki.page_role(page, ben).await.unwrap(),
        Role::Edit.rank()
    );
    assert_eq!(
        w.cloud.wiki.page_role(page, cy).await.unwrap(),
        Role::Comment.rank()
    );
    assert_eq!(
        w.cloud.wiki.page_role(child, cy).await.unwrap(),
        Role::Comment.rank()
    );
    assert!(matches!(
        w.cloud
            .wiki
            .publish(cy, child, None, Some(doc_with("x")), None, "")
            .await,
        Err(Error::Forbidden)
    ));
    assert!(
        w.cloud
            .wiki
            .publish(ben, child, None, Some(doc_with("y")), None, "")
            .await
            .is_ok()
    );
    assert!(
        w.cloud
            .wiki
            .add_comment(
                cy,
                page,
                &NewComment {
                    parent_id: None,
                    body: "ok".into(),
                    anchor: None
                }
            )
            .await
            .is_ok()
    );
}

#[sqlx::test]
async fn the_person_who_restricts_keeps_access_and_space_admins_can_always_lift_it(db: PgPool) {
    let w = world(db);
    let ann = site_admin(&w, "ann").await;
    set_default_rule(&w, ann, false).await;
    let ben = user(&w, "ben").await;
    let cy = user(&w, "cy").await;
    let space = space(&w, ann, "A").await;
    grant(&w, ann, space.id, ben, Role::Edit).await;
    grant(&w, ann, space.id, cy, Role::Edit).await;
    let page = published(&w, ben, space.id, None, "Mine", "m").await;
    let set = RestrictionSet {
        view: vec![Grantee::User(cy)],
        edit: vec![],
    };
    w.cloud.wiki.set_restrictions(cy, page, &set).await.unwrap();
    assert!(w.cloud.wiki.page(ben, page).await.is_ok());
    assert!(w.cloud.wiki.page(cy, page).await.is_ok());
    assert!(w.cloud.wiki.page(ann, page).await.is_ok());
    assert!(
        w.cloud
            .wiki
            .restrictions(ann, page)
            .await
            .unwrap()
            .is_empty()
            .not()
    );
    w.cloud
        .wiki
        .set_restrictions(
            ben,
            page,
            &RestrictionSet {
                view: vec![Grantee::User(ben)],
                edit: vec![],
            },
        )
        .await
        .unwrap();
    assert!(matches!(
        w.cloud.wiki.page(cy, page).await,
        Err(Error::NotFound)
    ));
}
