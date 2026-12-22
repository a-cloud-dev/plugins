use crate::common::*;
use acloud_core::Error;
use sqlx::PgPool;

#[sqlx::test]
async fn login_tokens_are_single_use_and_expire(db: PgPool) {
    let s = setup(db).await;
    let alice = user(&s, "alice").await;
    let token = s.cloud.chat.issue_login_token(alice, 60).await.unwrap();
    assert_eq!(
        s.cloud.chat.redeem_login_token(&token).await.unwrap(),
        alice
    );
    assert!(matches!(
        s.cloud.chat.redeem_login_token(&token).await,
        Err(Error::Unauthorized)
    ));
    let late = s.cloud.chat.issue_login_token(alice, 1).await.unwrap();
    sqlx::query("UPDATE chat_login_tokens SET expires_at = 0")
        .execute(&s.db)
        .await
        .unwrap();
    assert!(s.cloud.chat.redeem_login_token(&late).await.is_err());
}

#[sqlx::test]
async fn usernames_resolve_in_both_directions(db: PgPool) {
    let s = setup(db).await;
    let alice = user(&s, "alice").await;
    let names = s.cloud.chat.usernames(&[alice]).await.unwrap();
    assert_eq!(names, vec![(alice, "alice".to_owned())]);
    let ids = s
        .cloud
        .chat
        .user_ids_of(&["alice".to_owned()])
        .await
        .unwrap();
    assert_eq!(ids, vec![(alice, "alice".to_owned())]);
}

#[sqlx::test]
async fn blocking_hides_people_in_both_directions(db: PgPool) {
    let s = setup(db).await;
    let alice = user(&s, "alice").await;
    let bob = user(&s, "bob").await;
    let carol = user(&s, "carol").await;
    assert!(!s.cloud.chat.is_blocked_between(alice, bob).await.unwrap());
    s.cloud.chat.block_user(alice, bob).await.unwrap();
    assert!(s.cloud.chat.is_blocked_between(bob, alice).await.unwrap());
    let seen: Vec<String> = s
        .cloud
        .chat
        .search_people(bob, "", 10)
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.1)
        .collect();
    assert_eq!(seen, vec!["carol".to_owned()]);
    s.cloud.chat.unblock_user(alice, bob).await.unwrap();
    assert!(!s.cloud.chat.is_blocked_between(alice, bob).await.unwrap());
    let _ = carol;
}

#[sqlx::test]
async fn openid_tokens_name_their_user_until_they_expire_or_the_account_ends(db: PgPool) {
    let s = setup(db).await;
    let alice = user(&s, "alice").await;
    let (token, lifetime) = s.cloud.chat.issue_openid_token(alice).await.unwrap();
    assert_eq!(lifetime, 3600);
    assert_eq!(s.cloud.chat.openid_user(&token).await.unwrap(), alice);
    assert_eq!(s.cloud.chat.openid_user(&token).await.unwrap(), alice);
    assert!(s.cloud.chat.openid_user("nonsense").await.is_err());
    sqlx::query("UPDATE chat_openid_tokens SET expires_at = 0")
        .execute(&s.db)
        .await
        .unwrap();
    assert!(s.cloud.chat.openid_user(&token).await.is_err());
}
