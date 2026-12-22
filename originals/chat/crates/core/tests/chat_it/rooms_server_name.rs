use crate::common::*;
use acloud_core::chat::{
    EncryptionPolicy, NewRoom, RoomKind, derive_server_name, is_provisional_name,
};
use acloud_core::{Cloud, Error};
use sqlx::PgPool;

#[test]
fn the_server_name_comes_from_the_public_url() {
    assert_eq!(
        derive_server_name("https://www.Cloud.Example.org/path?q=1").as_deref(),
        Some("cloud.example.org")
    );
    assert_eq!(
        derive_server_name("https://cloud.example.org:8448").as_deref(),
        Some("cloud.example.org:8448")
    );
    assert_eq!(
        derive_server_name("http://localhost:8080/").as_deref(),
        Some("localhost:8080")
    );
    assert_eq!(derive_server_name("https://:443"), None);
    assert!(is_provisional_name("localhost:8080"));
    assert!(is_provisional_name("192.168.1.4"));
    assert!(is_provisional_name("[::1]:8448"));
    assert!(!is_provisional_name("cloud.example.org"));
}

#[sqlx::test]
async fn the_server_name_follows_the_url_until_the_first_room_then_locks(db: PgPool) {
    let dir = tempfile::tempdir().unwrap();
    let cloud = Cloud::with_pool(db.clone(), dir.path()).unwrap();
    let chat = &cloud.chat;
    assert_eq!(chat.server_name().await.unwrap(), None);

    let first = chat
        .ensure_server_name("https://old.example.org")
        .await
        .unwrap();
    assert_eq!(first.server_name, "old.example.org");
    let moved = chat
        .ensure_server_name("https://www.new.example.org")
        .await
        .unwrap();
    assert_eq!(moved.server_name, "new.example.org");

    let custom = chat.set_server_name("Chat.Example.Org").await.unwrap();
    assert_eq!(custom.server_name, "chat.example.org");
    assert!(custom.is_custom && !custom.is_locked());
    let kept = chat
        .ensure_server_name("https://other.example.org")
        .await
        .unwrap();
    assert_eq!(kept.server_name, "chat.example.org");
    assert!(chat.set_server_name("not a name").await.is_err());

    let s = Setup {
        cloud: Cloud::with_pool(db.clone(), dir.path()).unwrap(),
        db,
        _dir: dir,
    };
    let ann = user(&s, "ann").await;
    create_room(&s, "one", ("ann", ann)).await;

    let locked = s.cloud.chat.server_name().await.unwrap().unwrap();
    assert!(locked.is_locked());
    assert!(matches!(
        s.cloud.chat.set_server_name("else.example.org").await,
        Err(Error::Locked)
    ));
    let still = s
        .cloud
        .chat
        .ensure_server_name("https://third.example.org")
        .await
        .unwrap();
    assert_eq!(still.server_name, "chat.example.org");
    let raw = sqlx::query("UPDATE chat_server SET server_name = 'x.example.org'")
        .execute(&s.db)
        .await;
    assert!(raw.is_err());
}

#[sqlx::test]
async fn a_provisional_server_name_is_never_locked(db: PgPool) {
    let dir = tempfile::tempdir().unwrap();
    let cloud = Cloud::with_pool(db.clone(), dir.path()).unwrap();
    cloud.chat.set_server_name("localhost:8080").await.unwrap();
    let s = Setup {
        cloud,
        db,
        _dir: dir,
    };
    let ann = user(&s, "ann").await;
    create_room(&s, "one", ("ann", ann)).await;
    assert!(
        !s.cloud
            .chat
            .server_name()
            .await
            .unwrap()
            .unwrap()
            .is_locked()
    );
    let renamed = s
        .cloud
        .chat
        .set_server_name("chat.example.org")
        .await
        .unwrap();
    assert_eq!(renamed.server_name, "chat.example.org");
    create_room(&s, "two", ("ann", ann)).await;
    assert!(
        s.cloud
            .chat
            .server_name()
            .await
            .unwrap()
            .unwrap()
            .is_locked()
    );
}

#[sqlx::test]
async fn a_room_needs_a_server_name(db: PgPool) {
    let dir = tempfile::tempdir().unwrap();
    let cloud = Cloud::with_pool(db, dir.path()).unwrap();
    let made = cloud
        .chat
        .create_room(&NewRoom {
            room_id: "!a:x".to_owned(),
            room_version: "11".to_owned(),
            creator_id: None,
            kind: RoomKind::Dm,
            group_id: None,
            team_folder_id: None,
            encryption_policy: EncryptionPolicy::Required,
        })
        .await;
    assert!(matches!(
        made,
        Err(Error::Invalid {
            field: "server_name",
            ..
        })
    ));
}

#[sqlx::test]
async fn the_signing_key_is_created_once(db: PgPool) {
    let s = setup(db).await;
    let (a, b) = tokio::join!(s.cloud.chat.signing_key(), s.cloud.chat.signing_key());
    let (a, b) = (a.unwrap(), b.unwrap());
    assert_eq!(a, b);
    assert!(a.key_id.starts_with("ed25519:"));
    assert_ne!(a.seed, [0_u8; 32]);
    assert_eq!(s.cloud.chat.signing_key().await.unwrap(), a);
}
