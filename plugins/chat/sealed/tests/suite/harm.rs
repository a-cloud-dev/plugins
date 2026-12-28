use std::collections::BTreeSet;

use chat_sealed::EngineError;

use crate::device::{Device, greet};
use crate::post::Post;
use crate::shelves::Fault;

async fn two() -> (Post, Device, Device) {
    let post = Post::default();
    let ada = Device::new("@ada:x", "A");
    let ben = Device::new("@ben:x", "B");
    greet(&post, &ada, &ben).await;
    (post, ada, ben)
}

async fn why(device: &Device) -> String {
    device.engine().await.err().expect("a reason").to_string()
}

#[tokio::test]
async fn a_tab_that_was_overtaken_by_another_writes_nothing_until_it_is_opened_again() {
    let (post, ada, ben) = two().await;
    let first = ada.engine().await.unwrap();
    ada.said_with(&first, &post, "from the first tab")
        .await
        .unwrap();
    let second = ada.engine().await.unwrap();
    ada.said_with(&second, &post, "from the second tab")
        .await
        .unwrap();

    let kept = ada.shelf.kept.lock().unwrap().clone();
    let refused = ada
        .said_with(&first, &post, "from the first tab again")
        .await;
    assert!(refused.unwrap_err().to_string().contains("another tab"));
    assert_eq!(*ada.shelf.kept.lock().unwrap(), kept);

    let first = ada.engine().await.unwrap();
    ada.said_with(&first, &post, "from the first tab again")
        .await
        .unwrap();
    ben.hears(&post).await;
    let read = ben.reads_all(&post).await;
    assert_eq!(
        read,
        [
            "from the first tab",
            "from the second tab",
            "from the first tab again"
        ]
    );
    let places = post.places();
    assert_eq!(places.iter().collect::<BTreeSet<_>>().len(), 3);
}

#[tokio::test]
async fn a_full_store_says_so_and_keeps_all_it_had() {
    let (post, ada, ben) = two().await;
    ada.says(&post, "before").await;
    ben.hears(&post).await;
    let kept = ada.shelf.kept.lock().unwrap().clone();
    let engine = ada.engine().await.unwrap();
    let next = *ada.shelf.changes.lock().unwrap() + 1;
    *ada.shelf.fault.lock().unwrap() = Some((next, Fault::Refused));
    let refused = ada.said_with(&engine, &post, "too much").await.unwrap_err();
    let refused = refused.downcast_ref::<EngineError>().unwrap();
    assert_eq!(refused.code(), "full");
    let stopped = ada.said_with(&engine, &post, "too much").await.unwrap_err();
    assert!(
        stopped.to_string().contains("open the store again"),
        "{stopped}"
    );
    assert_eq!(*ada.shelf.kept.lock().unwrap(), kept);
    assert_eq!(ada.reads(&post).await, "before");
}

#[tokio::test]
async fn keys_without_their_account_are_missed_and_not_replaced_in_silence() {
    let (post, ada, _ben) = two().await;
    ada.says(&post, "before").await;
    ada.shelf.kept.lock().unwrap().remove("keys/account");
    assert!(why(&ada).await.contains("missing"));
}

#[tokio::test]
async fn keys_of_a_newer_version_are_left_alone() {
    let (_post, ada, _ben) = two().await;
    let newer = br#"{"Format":2}"#.to_vec();
    ada.shelf
        .kept
        .lock()
        .unwrap()
        .insert("keys/format".to_owned(), newer);
    assert!(why(&ada).await.contains("newer version"));
}

#[tokio::test]
async fn another_person_cannot_open_the_keys() {
    let (_post, ada, _ben) = two().await;
    let mut other = Device::new("@ben:x", "A");
    other.shelf = ada.shelf.clone();
    assert!(why(&other).await.contains("doesn't match"));
}
