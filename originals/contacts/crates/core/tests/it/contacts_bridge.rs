use acloud_core::Error;
use acloud_core::collections::Kind;
use acloud_core::contacts::{ContactFields, ContactPatch, LabeledValue};
use acloud_core::files::Condition;
use sqlx::PgPool;

use crate::common::{user, world};

pub(crate) const PIXEL: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";

pub(crate) const APPLE: &str = "BEGIN:VCARD\r\nVERSION:3.0\r\nPRODID:-//Apple Inc.//iOS 18//EN\r\nUID:apple-1\r\nN:M\u{fc}ller;J\u{fc}rgen;;Dr.;\r\nFN:Dr. J\u{fc}rgen M\u{fc}ller\r\nORG:Muster GmbH;Vertrieb\r\nitem1.EMAIL;type=INTERNET;type=HOME;type=pref:juergen@example.org\r\nitem1.X-ABLabel:_$!<Home>!$_\r\nTEL;type=CELL;type=VOICE;type=pref:+49 170 1234567\r\nADR;type=WORK:;;Hauptstra\u{df}e 1;M\u{fc}nchen;BY;80331;Deutschland\r\nX-SOCIALPROFILE;type=twitter;x-user=jm:https://twitter.com/jm\r\nX-CUSTOM-FLAG:keep-me\r\nCATEGORIES:Arbeit,Familie\r\nNOTE:Zeile eins\\nZeile zwei\r\nREV:20260101T000000Z\r\nEND:VCARD\r\n";

pub(crate) fn lines(text: &str) -> Vec<String> {
    text.split("\r\n")
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

pub(crate) fn card(uid: &str, name: &str, extra: &str) -> String {
    format!("BEGIN:VCARD\r\nVERSION:3.0\r\nUID:{uid}\r\nFN:{name}\r\n{extra}END:VCARD\r\n")
}

pub(crate) struct Setup {
    pub(crate) world: crate::common::World,
    pub(crate) alice: i64,
}

pub(crate) async fn setup(db: PgPool, cards: &[(&str, &str)]) -> Setup {
    let world = world(db);
    let alice = user(&world, "alice").await;
    for (uri, data) in cards {
        world
            .cloud
            .collections
            .put(
                alice,
                Kind::AddressBook,
                "contacts",
                uri,
                data,
                Condition::None,
            )
            .await
            .unwrap();
    }
    Setup { world, alice }
}

pub(crate) async fn stored(setup: &Setup, uri: &str) -> String {
    setup
        .world
        .cloud
        .collections
        .object(setup.alice, Kind::AddressBook, "contacts", uri)
        .await
        .unwrap()
        .data
}

pub(crate) fn patch(json: serde_json::Value) -> ContactPatch {
    serde_json::from_value(json).unwrap()
}

#[sqlx::test]
async fn an_edit_from_the_web_changes_only_what_was_changed(db: PgPool) {
    let setup = setup(db, &[("apple-1.vcf", APPLE)]).await;
    let contacts = &setup.world.cloud.contacts;
    let view = contacts
        .contact(setup.alice, "contacts", "apple-1")
        .await
        .unwrap();
    assert_eq!(
        (
            view.fields.given_name.as_str(),
            view.fields.organization.as_str()
        ),
        ("J\u{fc}rgen", "Muster GmbH")
    );
    assert_eq!(
        view.fields.emails,
        vec![LabeledValue {
            label: "home".into(),
            value: "juergen@example.org".into()
        }]
    );
    assert_eq!(view.fields.labels, vec!["Arbeit", "Familie"]);
    assert_eq!(view.fields.notes, "Zeile eins\nZeile zwei");
    let before = lines(&stored(&setup, "apple-1.vcf").await);
    let mut phones = view.fields.phones.clone();
    phones.push(LabeledValue {
        label: "work".into(),
        value: "+49 89 55555".into(),
    });
    let edit = patch(serde_json::json!({ "givenName": "Juergen", "phones": phones }));
    let changed = contacts
        .update(setup.alice, "contacts", "apple-1", &edit, &view.etag)
        .await
        .unwrap();
    assert_eq!(
        changed.changes[0].after.as_ref().unwrap().fields.given_name,
        "Juergen"
    );
    let after = lines(&stored(&setup, "apple-1.vcf").await);
    let volatile = |line: &String| line.starts_with("N:") || line.starts_with("REV:");
    let kept: Vec<&String> = before.iter().filter(|line| !volatile(line)).collect();
    for line in kept {
        assert!(after.contains(line), "{line} survived");
    }
    assert!(
        after
            .iter()
            .any(|line| line == "N:M\u{fc}ller;Juergen;;Dr.;")
    );
    assert!(
        after
            .iter()
            .any(|line| line.starts_with("TEL;TYPE=work:+49 89 55555"))
    );
    assert!(
        after.contains(&"item1.X-ABLabel:_$!<Home>!$_".to_owned())
            && after.contains(&"X-CUSTOM-FLAG:keep-me".to_owned())
    );
    assert!(
        after
            .iter()
            .any(|line| line.starts_with("REV:") && line != "REV:20260101T000000Z")
    );
}

#[sqlx::test]
async fn contacts_are_created_listed_searched_and_labelled(db: PgPool) {
    let setup = setup(db, &[("apple-1.vcf", APPLE)]).await;
    let contacts = &setup.world.cloud.contacts;
    let mut fields = ContactFields {
        full_name: "Anna Schr\u{f6}der".into(),
        given_name: "Anna".into(),
        family_name: "Schr\u{f6}der".into(),
        ..ContactFields::default()
    };
    fields.emails.push(LabeledValue {
        label: "work".into(),
        value: "anna@example.org".into(),
    });
    fields.labels = vec!["Familie".into()];
    fields.birthday = Some("1990-03-12".into());
    let created = contacts
        .create(setup.alice, "contacts", &fields, Some(PIXEL))
        .await
        .unwrap();
    let uid = created.changes[0].after.as_ref().unwrap().uid.clone();
    let all = contacts
        .list(setup.alice, None, None, None, 0, 100)
        .await
        .unwrap();
    assert_eq!(all.total, 2);
    assert_eq!(
        all.contacts[0].full_name, "Anna Schr\u{f6}der",
        "sorted by name"
    );
    assert!(all.contacts[0].has_photo);
    assert_eq!(
        all.labels
            .iter()
            .map(|label| (label.name.as_str(), label.count))
            .collect::<Vec<_>>(),
        vec![("Arbeit", 1), ("Familie", 2)]
    );
    assert_eq!(
        contacts
            .list(setup.alice, None, Some("SCHR\u{d6}DER"), None, 0, 100)
            .await
            .unwrap()
            .total,
        1,
        "case does not matter"
    );
    assert_eq!(
        contacts
            .list(setup.alice, None, Some("anna@"), None, 0, 100)
            .await
            .unwrap()
            .total,
        1
    );
    assert_eq!(
        contacts
            .list(setup.alice, None, None, Some("Arbeit"), 0, 100)
            .await
            .unwrap()
            .total,
        1
    );
    assert_eq!(
        contacts
            .list(setup.alice, Some("contacts"), None, None, 1, 100)
            .await
            .unwrap()
            .contacts
            .len(),
        1
    );
    let (media, bytes) = contacts.photo(setup.alice, "contacts", &uid).await.unwrap();
    assert_eq!((media.as_str(), bytes.len()), ("image/png", 70));
    let view = contacts
        .contact(setup.alice, "contacts", &uid)
        .await
        .unwrap();
    assert_eq!(view.fields.birthday.as_deref(), Some("1990-03-12"));
    let cleared = patch(serde_json::json!({ "photo": null, "labels": ["Freunde"] }));
    contacts
        .update(setup.alice, "contacts", &uid, &cleared, &view.etag)
        .await
        .unwrap();
    assert!(contacts.photo(setup.alice, "contacts", &uid).await.is_err());
    let moved = contacts
        .relabel(
            setup.alice,
            "contacts",
            &[uid.clone(), "apple-1".into()],
            &["Neu".into()],
            &["Arbeit".into()],
        )
        .await
        .unwrap();
    assert_eq!(moved.changes.len(), 2);
    let labels = contacts
        .list(setup.alice, None, None, None, 0, 100)
        .await
        .unwrap()
        .labels;
    assert!(
        labels
            .iter()
            .any(|label| label.name == "Neu" && label.count == 2)
            && labels.iter().all(|label| label.name != "Arbeit")
    );
    let bad = patch(serde_json::json!({ "photo": "data:text/html;base64,AAAA" }));
    assert!(matches!(
        contacts
            .update(
                setup.alice,
                "contacts",
                &uid,
                &bad,
                &contacts
                    .contact(setup.alice, "contacts", &uid)
                    .await
                    .unwrap()
                    .etag
            )
            .await,
        Err(Error::Invalid { .. })
    ));
}

#[sqlx::test]
async fn stale_edits_foreign_access_and_undo_rules(db: PgPool) {
    let setup = setup(db, &[("apple-1.vcf", APPLE)]).await;
    let contacts = &setup.world.cloud.contacts;
    let original = stored(&setup, "apple-1.vcf").await;
    let view = contacts
        .contact(setup.alice, "contacts", "apple-1")
        .await
        .unwrap();
    let edit = patch(serde_json::json!({ "nickname": "J" }));
    assert!(matches!(
        contacts
            .update(setup.alice, "contacts", "apple-1", &edit, "wrong")
            .await,
        Err(Error::Changed)
    ));
    let mallory = user(&setup.world, "mallory").await;
    assert!(matches!(
        contacts
            .update(mallory, "contacts", "apple-1", &edit, &view.etag)
            .await,
        Err(Error::NotFound)
    ));
    let removed = contacts
        .delete(setup.alice, "contacts", "apple-1", Some(&view.etag))
        .await
        .unwrap();
    assert!(matches!(
        contacts.undo(mallory, &removed.change_id).await,
        Err(Error::NotFound)
    ));
    contacts
        .undo(setup.alice, &removed.change_id)
        .await
        .unwrap();
    assert_eq!(
        stored(&setup, "apple-1.vcf").await,
        original,
        "byte for byte, photo-free card incl. grouped properties"
    );
    let second = contacts
        .update(
            setup.alice,
            "contacts",
            "apple-1",
            &edit,
            &contacts
                .contact(setup.alice, "contacts", "apple-1")
                .await
                .unwrap()
                .etag,
        )
        .await
        .unwrap();
    let foreign = stored(&setup, "apple-1.vcf")
        .await
        .replace("NICKNAME:J", "NICKNAME:Von einem Handy");
    setup
        .world
        .cloud
        .collections
        .put(
            setup.alice,
            Kind::AddressBook,
            "contacts",
            "apple-1.vcf",
            &foreign,
            Condition::None,
        )
        .await
        .unwrap();
    assert!(matches!(
        contacts.undo(setup.alice, &second.change_id).await,
        Err(Error::Changed)
    ));
    let broken = patch(serde_json::json!({ "fullName": "  " }));
    assert!(matches!(
        contacts
            .update(
                setup.alice,
                "contacts",
                "apple-1",
                &broken,
                &contacts
                    .contact(setup.alice, "contacts", "apple-1")
                    .await
                    .unwrap()
                    .etag
            )
            .await,
        Err(Error::Invalid { .. })
    ));
}
