use acloud_core::Error;
use acloud_core::wiki::Role;
use sqlx::PgPool;

use crate::kit::*;

#[sqlx::test]
async fn the_tree_loads_level_by_level_and_pages_move_and_reorder(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let space = space(&w, ann, "T").await;
    let a = published(&w, ann, space.id, None, "A", "a").await;
    let b = published(&w, ann, space.id, None, "B", "b").await;
    let a1 = published(&w, ann, space.id, Some(a), "A1", "a1").await;
    let a11 = published(&w, ann, space.id, Some(a1), "A11", "a11").await;
    let roots = w.cloud.wiki.children(ann, space.id, None).await.unwrap();
    let names: Vec<&str> = roots.iter().map(|n| n.title.as_str()).collect();
    assert_eq!(names, ["Home", "A", "B"]);
    assert!(roots.iter().find(|n| n.id == a).unwrap().has_children);
    assert!(!roots.iter().find(|n| n.id == b).unwrap().has_children);
    let open = w
        .cloud
        .wiki
        .open_tree(ann, space.id, Some(a11))
        .await
        .unwrap();
    assert!(open.iter().any(|n| n.id == a1) && open.iter().any(|n| n.parent_id == Some(a1)));
    let crumbs = w.cloud.wiki.ancestors(ann, a11).await.unwrap();
    assert_eq!(crumbs.iter().map(|n| n.id).collect::<Vec<_>>(), [a, a1]);
    w.cloud
        .wiki
        .move_page(ann, b, space.id, None, Some(a))
        .await
        .unwrap();
    let names: Vec<String> = w
        .cloud
        .wiki
        .children(ann, space.id, None)
        .await
        .unwrap()
        .into_iter()
        .map(|n| n.title)
        .collect();
    assert_eq!(names, ["Home", "B", "A"]);
    w.cloud
        .wiki
        .move_page(ann, a1, space.id, Some(b), None)
        .await
        .unwrap();
    assert_eq!(
        w.cloud.wiki.children(ann, space.id, Some(b)).await.unwrap()[0].id,
        a1
    );
    assert!(matches!(
        w.cloud
            .wiki
            .move_page(ann, b, space.id, Some(a11), None)
            .await,
        Err(Error::Invalid { .. })
    ));
}

#[sqlx::test]
async fn pages_move_with_their_children_between_spaces_only_with_edit_rights_on_both(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let ben = user(&w, "ben").await;
    let one = space(&w, ann, "ONE").await;
    let two = space(&w, ann, "TWO").await;
    grant(&w, ann, one.id, ben, Role::Edit).await;
    grant(&w, ann, two.id, ben, Role::View).await;
    let parent = published(&w, ann, one.id, None, "P", "p").await;
    let child = published(&w, ann, one.id, Some(parent), "C", "c").await;
    assert!(matches!(
        w.cloud
            .wiki
            .move_page(ben, parent, two.id, None, None)
            .await,
        Err(Error::Forbidden)
    ));
    w.cloud
        .wiki
        .move_page(ann, parent, two.id, None, None)
        .await
        .unwrap();
    assert_eq!(
        w.cloud.wiki.page(ann, child).await.unwrap().space_id,
        two.id
    );
    assert!(
        w.cloud
            .wiki
            .children(ann, one.id, None)
            .await
            .unwrap()
            .iter()
            .all(|n| n.id != parent)
    );
}

#[sqlx::test]
async fn copying_a_page_copies_its_visible_children_and_labels(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let ben = user(&w, "ben").await;
    let one = space(&w, ann, "ONE").await;
    let two = space(&w, ann, "TWO").await;
    grant(&w, ann, one.id, ben, Role::View).await;
    grant(&w, ann, two.id, ben, Role::Edit).await;
    let parent = published(&w, ann, one.id, None, "Guide", "p").await;
    let open = published(&w, ann, one.id, Some(parent), "Open", "o").await;
    let secret = published(&w, ann, one.id, Some(parent), "Secret", "s").await;
    w.cloud
        .wiki
        .set_labels(ann, parent, &["Howto".into(), "how to".into()])
        .await
        .unwrap();
    w.cloud
        .wiki
        .set_restrictions(
            ann,
            secret,
            &acloud_core::wiki::RestrictionSet {
                view: vec![acloud_core::wiki::Grantee::User(ann)],
                edit: vec![],
            },
        )
        .await
        .unwrap();
    let copy = w
        .cloud
        .wiki
        .copy_page(ben, parent, two.id, None, true, "en")
        .await
        .unwrap();
    let page = w.cloud.wiki.page(ben, copy).await.unwrap();
    assert_eq!(page.title, "Copy of Guide");
    assert_eq!(page.labels, ["how-to", "howto"]);
    let kids = w
        .cloud
        .wiki
        .children(ben, two.id, Some(copy))
        .await
        .unwrap();
    assert_eq!(
        kids.iter().map(|k| k.title.as_str()).collect::<Vec<_>>(),
        ["Open"]
    );
    let _ = (open, secret);
    assert!(matches!(
        w.cloud
            .wiki
            .copy_page(ben, parent, one.id, None, false, "en")
            .await,
        Err(Error::Forbidden)
    ));
}

#[sqlx::test]
async fn trash_and_archive_take_the_subtree_along_and_restore_brings_it_back(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let space = space(&w, ann, "T").await;
    let a = published(&w, ann, space.id, None, "A", "a").await;
    let a1 = published(&w, ann, space.id, Some(a), "A1", "a").await;
    w.cloud.wiki.set_state(ann, a, "trashed").await.unwrap();
    assert!(
        w.cloud
            .wiki
            .children(ann, space.id, None)
            .await
            .unwrap()
            .iter()
            .all(|n| n.id != a)
    );
    let trash = w
        .cloud
        .wiki
        .removed_pages(ann, space.id, "trashed")
        .await
        .unwrap();
    assert_eq!(trash.len(), 1);
    assert_eq!(trash[0].id, a);
    w.cloud.wiki.set_state(ann, a, "current").await.unwrap();
    assert_eq!(
        w.cloud.wiki.children(ann, space.id, Some(a)).await.unwrap()[0].id,
        a1
    );
    w.cloud.wiki.set_state(ann, a1, "archived").await.unwrap();
    assert_eq!(
        w.cloud
            .wiki
            .removed_pages(ann, space.id, "archived")
            .await
            .unwrap()
            .len(),
        1
    );
    w.cloud.wiki.set_state(ann, a, "trashed").await.unwrap();
    w.cloud.wiki.set_state(ann, a, "current").await.unwrap();
    assert!(
        w.cloud
            .wiki
            .children(ann, space.id, Some(a))
            .await
            .unwrap()
            .is_empty()
    );
    w.cloud.wiki.set_state(ann, a1, "current").await.unwrap();
    assert_eq!(
        w.cloud
            .wiki
            .children(ann, space.id, Some(a))
            .await
            .unwrap()
            .len(),
        1
    );
    let home = space.home_page_id.unwrap();
    assert!(w.cloud.wiki.set_state(ann, home, "trashed").await.is_err());
    w.cloud.wiki.set_state(ann, a, "trashed").await.unwrap();
    w.cloud.wiki.purge_page(ann, a).await.unwrap();
    assert!(matches!(
        w.cloud.wiki.page(ann, a1).await,
        Err(Error::NotFound)
    ));
    assert!(w.cloud.wiki.purge_page(ann, home).await.is_err());
}
