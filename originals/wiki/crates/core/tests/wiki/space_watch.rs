use acloud_core::Error;
use acloud_core::wiki::{Grantee, RestrictionSet, Role};
use sqlx::PgPool;

use crate::kit::*;

async fn kinds(w: &World, user: i64) -> Vec<(String, String)> {
    w.cloud
        .notifications
        .list(user, 20)
        .await
        .expect("notifications")
        .into_iter()
        .filter(|notification| notification.app == "wiki")
        .map(|notification| (notification.kind, notification.title))
        .collect()
}

#[sqlx::test]
async fn watching_a_space_is_personal_and_needs_access_to_it(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let ben = user(&w, "ben").await;
    let cat = user(&w, "cat").await;
    let space = space(&w, ann, "WCH").await;
    grant(&w, ann, space.id, ben, Role::View).await;
    w.cloud.wiki.watch_space(ben, space.id, true).await.unwrap();
    assert!(w.cloud.wiki.space(ben, space.id).await.unwrap().watching);
    assert!(!w.cloud.wiki.space(ann, space.id).await.unwrap().watching);
    assert!(matches!(
        w.cloud.wiki.watch_space(cat, space.id, true).await,
        Err(Error::NotFound)
    ));
    w.cloud
        .wiki
        .watch_space(ben, space.id, false)
        .await
        .unwrap();
    assert!(!w.cloud.wiki.space(ben, space.id).await.unwrap().watching);
}

#[sqlx::test]
async fn space_watchers_hear_of_new_and_changed_pages_they_may_see_but_not_their_own(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let ben = user(&w, "ben").await;
    let cat = user(&w, "cat").await;
    let space = space(&w, ann, "NTF").await;
    grant(&w, ann, space.id, ben, Role::Edit).await;
    grant(&w, ann, space.id, cat, Role::View).await;
    let open = published(&w, ann, space.id, None, "Roadmap", "open").await;
    let secret = published(&w, ann, space.id, None, "Salaries", "secret").await;
    let only = RestrictionSet {
        view: vec![Grantee::User(ann), Grantee::User(ben)],
        edit: vec![],
    };
    w.cloud
        .wiki
        .set_restrictions(ann, secret, &only)
        .await
        .unwrap();
    for who in [ann, ben, cat] {
        w.cloud.wiki.watch_space(who, space.id, true).await.unwrap();
    }
    w.cloud
        .wiki
        .publish(ben, secret, None, Some(doc_with("changed")), None, "")
        .await
        .unwrap();
    w.cloud
        .wiki
        .publish(ann, open, None, Some(doc_with("again")), None, "")
        .await
        .unwrap();

    let ann_seen = kinds(&w, ann).await;
    assert!(ann_seen.iter().any(|(_, m)| m.contains("Salaries")));
    assert!(!ann_seen.iter().any(|(_, m)| m.contains("Roadmap")));
    let ben_seen = kinds(&w, ben).await;
    assert!(
        ben_seen
            .iter()
            .any(|(k, m)| k == "page" && m.contains("Roadmap"))
    );
    assert!(!ben_seen.iter().any(|(_, m)| m.contains("Salaries")));
    assert_eq!(ben_seen.len(), 1);
    let cat_seen = kinds(&w, cat).await;
    assert!(cat_seen.iter().any(|(_, m)| m.contains("Roadmap")));
    assert!(cat_seen.iter().all(|(_, m)| !m.contains("Salaries")));
}

#[sqlx::test]
async fn people_who_watch_the_space_and_the_page_hear_of_a_change_once(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let ben = user(&w, "ben").await;
    let space = space(&w, ann, "ONC").await;
    grant(&w, ann, space.id, ben, Role::View).await;
    let page = published(&w, ann, space.id, None, "Guide", "v1").await;
    w.cloud.wiki.watch_space(ben, space.id, true).await.unwrap();
    w.cloud.wiki.watch(ben, page, true).await.unwrap();
    w.cloud
        .wiki
        .publish(ann, page, None, Some(doc_with("v2")), None, "")
        .await
        .unwrap();
    assert_eq!(kinds(&w, ben).await.len(), 1);
}

#[sqlx::test]
async fn a_space_export_lists_published_pages_in_tree_order_without_restricted_ones(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let ben = user(&w, "ben").await;
    let cat = user(&w, "cat").await;
    let space = space(&w, ann, "EXP").await;
    grant(&w, ann, space.id, ben, Role::View).await;
    let first = published(&w, ann, space.id, None, "First", "a").await;
    let child = published(&w, ann, space.id, Some(first), "Child", "b").await;
    let second = published(&w, ann, space.id, None, "Second", "c").await;
    let hidden = published(&w, ann, space.id, None, "Hidden", "d").await;
    w.cloud
        .wiki
        .create_page(ann, space.id, None, "Unpublished", None, "en")
        .await
        .unwrap();
    let only = RestrictionSet {
        view: vec![Grantee::User(ann)],
        edit: vec![],
    };
    w.cloud
        .wiki
        .set_restrictions(ann, hidden, &only)
        .await
        .unwrap();
    let titles = |pages: Vec<acloud_core::wiki::ExportPage>| {
        pages.into_iter().map(|p| p.title).collect::<Vec<_>>()
    };
    let mine = titles(w.cloud.wiki.space_export(ann, space.id).await.unwrap());
    let home = mine.first().cloned().unwrap_or_default();
    let rest: Vec<&str> = mine
        .iter()
        .map(String::as_str)
        .filter(|t| *t != home)
        .collect();
    assert_eq!(rest, ["First", "Child", "Second", "Hidden"]);
    let theirs = titles(w.cloud.wiki.space_export(ben, space.id).await.unwrap());
    assert!(!theirs.iter().any(|t| t == "Hidden" || t == "Unpublished"));
    assert!(theirs.iter().any(|t| t == "Child"));
    let _ = (child, second);
    assert!(matches!(
        w.cloud.wiki.space_export(cat, space.id).await,
        Err(Error::NotFound)
    ));
}
