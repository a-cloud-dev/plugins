use chat_sealed::policy::Trust;
use matrix_sdk_crypto::CollectStrategy;
use ruma::user_id;

use crate::device::{Device, greet};
use crate::post::Post;

async fn three() -> (Post, Device, Device, Device) {
    let post = Post::default();
    let ada = Device::new("@ada:x", "A");
    let ben = Device::new("@ben:x", "B");
    greet(&post, &ada, &ben).await;
    let listener = Device::new("@ben:x", "LISTENER");
    listener.greets(&post).await;
    ada.greets(&post).await;
    (post, ada, ben, listener)
}

#[tokio::test]
async fn a_device_the_server_slipped_in_gets_no_key() {
    let (post, ada, ben, listener) = three().await;
    ada.says(&post, "only for ben").await;

    let letters = |device: &str| {
        let letters = post.letters_to(user_id!("@ben:x"), device);
        let sealed = |one: &&serde_json::Value| one["type"] == "m.room.encrypted";
        letters.iter().filter(sealed).count()
    };
    assert_eq!((letters("B"), letters("LISTENER")), (1, 0));
    ben.hears(&post).await;
    let read = ben.reads_with_trust(&post).await;
    assert_eq!(read, [("only for ben".to_owned(), Trust::Vouched)]);

    listener.hears(&post).await;
    assert!(listener.cannot_read(&post).await);
}

#[tokio::test]
async fn a_message_from_a_device_nobody_vouched_for_is_marked() {
    let (post, ada, _ben, mut listener) = three().await;
    listener.shares = CollectStrategy::AllDevices;
    listener.says(&post, "I am ben").await;
    ada.hears(&post).await;
    let read = ada.reads_with_trust(&post).await;
    assert_eq!(read, [("I am ben".to_owned(), Trust::Nobody)]);
}

#[tokio::test]
async fn a_device_nobody_vouched_for_cannot_write_with_our_settings() {
    let (post, _ada, _ben, listener) = three().await;
    let engine = listener.engine().await.unwrap();
    assert!(
        listener
            .said_with(&engine, &post, "I am ben")
            .await
            .is_err()
    );
    assert!(post.said().is_empty());
}
