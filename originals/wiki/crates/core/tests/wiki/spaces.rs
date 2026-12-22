use acloud_core::Error;
use acloud_core::wiki::{Grantee, Role, SpaceFields, SpaceStarter};
use sqlx::PgPool;

use crate::kit::*;

#[sqlx::test]
async fn a_new_space_makes_its_creator_admin_and_gets_a_home_page(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let created = w
        .cloud
        .wiki
        .create_space(ann, &fields("eng", "Engineering"), SpaceStarter::Team, "de")
        .await
        .unwrap();
    assert_eq!(created.key, "ENG");
    assert_eq!(created.role, Role::Admin.rank());
    let home = created.home_page_id.expect("home page");
    let page = w.cloud.wiki.page(ann, home).await.unwrap();
    assert_eq!(page.title, "Startseite");
    let children = w
        .cloud
        .wiki
        .children(ann, created.id, Some(home))
        .await
        .unwrap();
    assert_eq!(children.len(), 3);
    assert!(matches!(
        w.cloud
            .wiki
            .create_space(ann, &fields("ENG", "Again"), SpaceStarter::Blank, "en")
            .await,
        Err(Error::AlreadyExists(_))
    ));
    assert!(
        w.cloud
            .wiki
            .create_space(ann, &fields("a b", "Bad"), SpaceStarter::Blank, "en")
            .await
            .is_err()
    );
}

#[sqlx::test]
async fn a_personal_space_exists_once_and_stays_private(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let ben = user(&w, "ben").await;
    let first = w.cloud.wiki.personal_space(ann, "en").await.unwrap();
    let second = w.cloud.wiki.personal_space(ann, "en").await.unwrap();
    assert_eq!(first.id, second.id);
    assert_eq!(first.kind, "personal");
    assert!(matches!(
        w.cloud.wiki.space(ben, first.id).await,
        Err(Error::NotFound)
    ));
    assert!(
        w.cloud
            .wiki
            .spaces(ben, "", false)
            .await
            .unwrap()
            .iter()
            .all(|s| s.id != first.id)
    );
    let own = SpaceFields {
        default_role: Some(Role::View),
        ..fields("X", "x")
    };
    w.cloud
        .wiki
        .update_space(ann, first.id, &own)
        .await
        .unwrap();
    assert!(matches!(
        w.cloud.wiki.space(ben, first.id).await,
        Err(Error::NotFound)
    ));
}

#[sqlx::test]
async fn grants_for_users_and_groups_and_a_default_role_decide_the_space_role(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let ben = user(&w, "ben").await;
    let cy = user(&w, "cy").await;
    let dee = user(&w, "dee").await;
    let space = space(&w, ann, "KB").await;
    assert_eq!(w.cloud.wiki.space_role(space.id, ben).await.unwrap(), 0);
    grant(&w, ann, space.id, ben, Role::Edit).await;
    let team = group(&w, "team", &[cy]).await;
    w.cloud
        .wiki
        .set_space_grant(ann, space.id, &Grantee::Group(team), Some(Role::Comment))
        .await
        .unwrap();
    assert_eq!(
        w.cloud.wiki.space_role(space.id, ben).await.unwrap(),
        Role::Edit.rank()
    );
    assert_eq!(
        w.cloud.wiki.space_role(space.id, cy).await.unwrap(),
        Role::Comment.rank()
    );
    assert_eq!(w.cloud.wiki.space_role(space.id, dee).await.unwrap(), 0);
    let open = SpaceFields {
        default_role: Some(Role::View),
        ..fields("KB", "KB")
    };
    w.cloud
        .wiki
        .update_space(ann, space.id, &open)
        .await
        .unwrap();
    assert_eq!(
        w.cloud.wiki.space_role(space.id, dee).await.unwrap(),
        Role::View.rank()
    );
    assert_eq!(
        w.cloud.wiki.space_role(space.id, cy).await.unwrap(),
        Role::Comment.rank()
    );
    w.cloud
        .wiki
        .set_space_grant(ann, space.id, &Grantee::User(ben), None)
        .await
        .unwrap();
    assert_eq!(
        w.cloud.wiki.space_role(space.id, ben).await.unwrap(),
        Role::View.rank()
    );
    assert!(matches!(
        w.cloud.wiki.space_grants(ben, space.id).await,
        Err(Error::Forbidden)
    ));
    assert_eq!(
        w.cloud
            .wiki
            .space_grants(ann, space.id)
            .await
            .unwrap()
            .len(),
        1
    );
}

#[sqlx::test]
async fn only_admins_edit_archive_and_everyone_with_access_can_star_a_space(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let ben = user(&w, "ben").await;
    let space = space(&w, ann, "OPS").await;
    grant(&w, ann, space.id, ben, Role::Edit).await;
    assert!(matches!(
        w.cloud
            .wiki
            .update_space(ben, space.id, &fields("OPS", "New"))
            .await,
        Err(Error::Forbidden)
    ));
    assert!(matches!(
        w.cloud.wiki.archive_space(ben, space.id, true).await,
        Err(Error::Forbidden)
    ));
    w.cloud.wiki.star_space(ben, space.id, true).await.unwrap();
    assert!(w.cloud.wiki.space(ben, space.id).await.unwrap().starred);
    assert!(!w.cloud.wiki.space(ann, space.id).await.unwrap().starred);
    w.cloud
        .wiki
        .archive_space(ann, space.id, true)
        .await
        .unwrap();
    assert!(
        w.cloud
            .wiki
            .spaces(ann, "", false)
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(w.cloud.wiki.spaces(ann, "", true).await.unwrap().len(), 1);
    assert!(
        w.cloud
            .wiki
            .create_page(ann, space.id, None, "x", None, "en")
            .await
            .is_err()
    );
    w.cloud
        .wiki
        .archive_space(ann, space.id, false)
        .await
        .unwrap();
    assert!(
        w.cloud
            .wiki
            .create_page(ann, space.id, None, "x", None, "en")
            .await
            .is_ok()
    );
}
