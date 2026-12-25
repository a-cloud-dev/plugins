use std::collections::BTreeSet;

use crate::post::{Device, Post};
use crate::shelves::Fault;

const SAID: [(&str, &str); 7] = [
    ("ada", "The crane is broken"),
    ("ada", "Who has the rope?"),
    ("ben", "I have it"),
    ("ada", "Bring it to the Heron"),
    ("ben", "On my way"),
    ("ada", "Thank you"),
    ("ada", "See you at six"),
];

async fn walk(fault: Option<(&str, usize, Fault)>) -> [usize; 2] {
    let post = Post::default();
    let ada = Device::new("@ada:x", "A");
    let ben = Device::new("@ben:x", "B");
    if let Some((who, at, fault)) = fault {
        let device = if who == "ada" { &ada } else { &ben };
        *device.shelf.fault.lock().unwrap() = Some((at, fault));
    }
    for device in [&ada, &ben, &ada, &ben] {
        device.greets(&post).await;
    }
    for (who, text) in SAID {
        let (writer, reader) = if who == "ada" {
            (&ada, &ben)
        } else {
            (&ben, &ada)
        };
        writer.says(&post, text).await;
        reader.hears(&post).await;
        assert_eq!(reader.reads(&post).await, text, "{fault:?}");
    }
    let places = post.places();
    let once: BTreeSet<_> = places.iter().collect();
    assert_eq!(once.len(), SAID.len(), "a key was used twice: {fault:?}");
    let all: Vec<_> = SAID.iter().map(|(_, text)| *text).collect();
    for device in [&ada, &ben] {
        assert_eq!(device.reads_all(&post).await, all, "{fault:?}");
    }
    [&ada, &ben].map(|one| *one.shelf.changes.lock().unwrap())
}

#[tokio::test]
async fn two_devices_talk_although_every_tab_is_closed_after_every_step() {
    let [ada, ben] = walk(None).await;
    assert!(ada > SAID.len() && ben > SAID.len(), "{ada} {ben}");
}

#[tokio::test]
async fn wherever_a_change_is_refused_nothing_is_lost_and_no_key_is_used_twice() {
    let changes = walk(None).await;
    for (who, changes) in ["ada", "ben"].into_iter().zip(changes) {
        for at in 1..=changes {
            walk(Some((who, at, Fault::Refused))).await;
        }
    }
}

#[tokio::test]
async fn wherever_a_tab_closes_right_after_a_change_nothing_is_lost_and_no_key_is_used_twice() {
    let changes = walk(None).await;
    for (who, changes) in ["ada", "ben"].into_iter().zip(changes) {
        for at in 1..=changes {
            walk(Some((who, at, Fault::KeptButNotTold))).await;
        }
    }
}
