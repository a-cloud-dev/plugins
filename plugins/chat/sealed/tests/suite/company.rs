use chat_sealed::{EngineError, Stage, files};
use serde_json::json;

use crate::home::{Home, Seat};

const ADA: &str = "@ada:x";
const BEN: &str = "@ben:x";

async fn signed(home: &Home, who: &str, device: &str) -> Seat {
    let seat = home.enter(who, device).await;
    home.takes(&seat, seat.desk.signs().await.unwrap()).await;
    seat
}

fn both() -> [String; 2] {
    [ADA, BEN].map(str::to_owned)
}

#[tokio::test]
async fn a_device_nobody_signed_is_told_apart() {
    let home = Home::default();
    let ada = signed(&home, ADA, "A").await;
    signed(&home, BEN, "B").await;
    home.looks(&ada, &[ADA, BEN]).await;
    home.enter(BEN, "SLIPPED").await;
    home.looks(&ada, &[BEN]).await;
    let ben = &ada.desk.standing(&both()).await.unwrap()[1];
    let devices: Vec<_> = ben
        .devices
        .iter()
        .map(|one| (one.id.as_str(), one.is_vouched))
        .collect();
    assert_eq!(devices, [("B", true), ("SLIPPED", false)]);
    assert!(ben.has_identity && !ben.is_other);
}

#[tokio::test]
async fn nothing_is_sealed_for_somebody_who_could_never_read_it() {
    let home = Home::default();
    let ada = signed(&home, ADA, "A").await;
    home.looks(&ada, &[ADA, BEN]).await;
    let refused = ada.desk.prepares("!r:x", &both()).await;
    assert!(matches!(refused, Err(EngineError::Absent)));
    home.enter(BEN, "B").await;
    home.looks(&ada, &[BEN]).await;
    let refused = ada.desk.prepares("!r:x", &both()).await;
    assert!(matches!(refused, Err(EngineError::Absent)));
}

#[tokio::test]
async fn nothing_is_sealed_for_another_identity_until_it_is_accepted() {
    let home = Home::default();
    let ada = signed(&home, ADA, "A").await;
    signed(&home, BEN, "B").await;
    home.looks(&ada, &[ADA, BEN]).await;
    signed(&home, BEN, "NEW").await;
    home.looks(&ada, &[BEN]).await;
    assert!(ada.desk.standing(&both()).await.unwrap()[1].is_other);
    let refused = ada.desk.prepares("!r:x", &both()).await;
    assert!(matches!(refused, Err(EngineError::OtherIdentity)));
    let words = json!({ "body": "Which door?" });
    let refused = ada
        .desk
        .seals(("!r:x", &both()), "m.room.message", &words)
        .await;
    assert!(matches!(refused, Err(EngineError::OtherIdentity)));

    ada.desk.accepts(BEN).await.unwrap();
    assert!(!ada.desk.standing(&both()).await.unwrap()[1].is_other);
    assert!(ada.desk.prepares("!r:x", &both()).await.is_ok());
}

async fn compares(home: &Home, old: &Seat, new: &Seat) -> String {
    home.looks(new, &[ADA]).await;
    home.looks(old, &[ADA]).await;
    home.takes(new, new.desk.asks_device().await.unwrap()).await;
    home.turn(&[old, new]).await;
    let asked = old.desk.pairings();
    assert_eq!((asked[0].stage, asked[0].is_mine), (Stage::Asked, false));
    let id = asked[0].id.clone();
    home.takes(old, old.desk.agrees(&id).await.unwrap()).await;
    home.turn(&[old, new]).await;
    id
}

#[tokio::test]
async fn another_own_device_lets_a_new_one_in_after_comparing() {
    let home = Home::default();
    let old = signed(&home, ADA, "OLD").await;
    let made = old.desk.makes_recovery().await.unwrap();
    old.desk.begins_backup("1").await.unwrap();
    let new = home.enter(ADA, "NEW").await;
    let id = compares(&home, &old, &new).await;
    let (one, two) = (&old.desk.pairings()[0], &new.desk.pairings()[0]);
    assert_eq!((one.stage, two.stage), (Stage::Compare, Stage::Compare));
    assert_eq!((one.signs.len(), &one.signs), (7, &two.signs));

    for seat in [&old, &new] {
        home.takes(seat, seat.desk.matches(&id).await.unwrap())
            .await;
        home.turn(&[&old, &new]).await;
    }
    assert_eq!(new.desk.pairings()[0].stage, Stage::Done);
    assert!(new.desk.misses_secrets().await.unwrap());
    home.looks(&old, &[ADA]).await;
    home.turn(&[&new, &old]).await;
    assert!(new.desk.is_signed().await);
    assert!(new.desk.was_given_backup().await.unwrap());
    for seat in [&old, &new] {
        home.takes(seat, seat.desk.letters().await.unwrap()).await;
        let left = seat.desk.letters().await.unwrap();
        assert!(left.is_empty(), "sent again and again: {left:?}");
    }
    let kept = json!({ "rooms": {} });
    let taken = new.desk.takes_back("1", made["backup"].clone(), kept).await;
    assert_eq!(taken.unwrap(), 0);
}

#[tokio::test]
async fn who_says_the_signs_differ_lets_nobody_in() {
    let home = Home::default();
    let old = signed(&home, ADA, "OLD").await;
    let new = home.enter(ADA, "NEW").await;
    let id = compares(&home, &old, &new).await;
    home.takes(&old, old.desk.ends(&id).await.unwrap()).await;
    home.turn(&[&old, &new]).await;
    assert_eq!(new.desk.pairings()[0].stage, Stage::Ended);
    new.desk.misses_secrets().await.unwrap();
    home.turn(&[&new, &old]).await;
    assert!(!new.desk.is_signed().await);
    assert!(!new.desk.was_given_backup().await.unwrap());
}

#[test]
fn a_file_opens_with_its_key_and_not_when_it_was_changed() {
    let plain = b"the plan of the pier".repeat(1000);
    let sealed = files::seals(&plain).unwrap();
    assert_eq!(sealed.bytes.len(), plain.len());
    assert!(!sealed.bytes.windows(8).any(|part| part == b"the plan"));
    let opened = files::opens(&sealed.bytes, sealed.opens.clone()).unwrap();
    assert_eq!(opened, plain);
    let mut changed = sealed.bytes;
    changed[7] ^= 1;
    assert!(files::opens(&changed, sealed.opens).is_err());
}
