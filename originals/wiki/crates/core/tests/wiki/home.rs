use acloud_core::home::Reader;
use acloud_core::wiki::{Grantee, RestrictionSet, Role};
use sqlx::PgPool;

use crate::kit::*;

#[sqlx::test]
async fn the_start_page_names_recent_pages_but_never_restricted_ones_to_others(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let ben = user(&w, "ben").await;
    let space = space(&w, ann, "TDY").await;
    grant(&w, ann, space.id, ben, Role::Edit).await;
    let open = published(&w, ann, space.id, None, "Open plan", "open").await;
    let secret = published(&w, ann, space.id, None, "Secret plan", "secret").await;
    let only_ann = RestrictionSet {
        view: vec![Grantee::User(ann)],
        edit: vec![],
    };
    w.cloud
        .wiki
        .set_restrictions(ann, secret, &only_ann)
        .await
        .unwrap();
    let read = |id: i64| {
        let home = w.cloud.home.clone();
        async move {
            home.read(Reader {
                id,
                is_admin: false,
                time_zone: None,
            })
            .await
            .wiki
            .unwrap_or_default()
            .into_iter()
            .map(|page| page.id)
            .collect::<Vec<_>>()
        }
    };
    let mine = read(ann).await;
    assert!(mine.contains(&open) && mine.contains(&secret));
    let theirs = read(ben).await;
    assert!(theirs.contains(&open));
    assert!(!theirs.contains(&secret));
    let nobody = user(&w, "nobody").await;
    assert!(read(nobody).await.is_empty());
}
