use acloud_core::Error;
use acloud_core::contacts::{ContactFields, LabeledValue};
use sqlx::PgPool;

use crate::contacts_bridge::{APPLE, lines, patch, setup, stored};

const OLD_CARD: &str = "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:old-1\r\nFN:Rita Roth\r\nitem1.TEL;type=pref:+49 30 1\r\nitem1.X-ABLabel:Firmenhandy\r\nitem2.EMAIL;type=INTERNET;type=pref:rita@example.org\r\nitem2.X-ABLabel:_$!<Mobile>!$_\r\nitem3.X-ABDATE;type=pref:20150620\r\nitem3.X-ABLabel:_$!<Anniversary>!$_\r\nitem4.X-ABDATE:2001-02-03\r\nitem4.X-ABLabel:Einstand\r\nCATEGORIES:Arbeit,Starred\r\nREV:20260101T000000Z\r\nEND:VCARD\r\n";

fn entry(label: &str, value: &str) -> LabeledValue {
    LabeledValue {
        label: label.into(),
        value: value.into(),
    }
}

#[sqlx::test]
async fn free_labels_dates_and_stars_of_other_clients_are_read(db: PgPool) {
    let setup = setup(db, &[("old-1.vcf", OLD_CARD)]).await;
    let view = setup
        .world
        .cloud
        .contacts
        .contact(setup.alice, "contacts", "old-1")
        .await
        .unwrap();
    assert_eq!(view.fields.phones, vec![entry("Firmenhandy", "+49 30 1")]);
    assert_eq!(
        view.fields.emails,
        vec![entry("mobile", "rita@example.org")]
    );
    assert_eq!(
        view.fields.dates,
        vec![
            entry("anniversary", "2015-06-20"),
            entry("Einstand", "2001-02-03")
        ]
    );
    assert!(view.fields.is_favorite);
    assert_eq!(
        view.fields.labels,
        vec!["Arbeit"],
        "the star is not a label"
    );
}

#[sqlx::test]
async fn an_unchanged_edit_keeps_every_byte_and_a_removed_value_takes_its_label_along(db: PgPool) {
    let setup = setup(db, &[("old-1.vcf", OLD_CARD)]).await;
    let contacts = &setup.world.cloud.contacts;
    let view = contacts
        .contact(setup.alice, "contacts", "old-1")
        .await
        .unwrap();
    let same = patch(serde_json::json!({
        "phones": view.fields.phones, "dates": view.fields.dates, "isFavorite": true
    }));
    contacts
        .update(setup.alice, "contacts", "old-1", &same, &view.etag)
        .await
        .unwrap();
    let kept = |text: &str| {
        lines(text)
            .into_iter()
            .filter(|line| !line.starts_with("REV:"))
            .collect::<Vec<_>>()
    };
    assert_eq!(kept(&stored(&setup, "old-1.vcf").await), kept(OLD_CARD));
    let current = contacts
        .contact(setup.alice, "contacts", "old-1")
        .await
        .unwrap();
    let removal = patch(serde_json::json!({
        "phones": [], "dates": [{ "label": "anniversary", "value": "2015-06-20" }]
    }));
    contacts
        .update(setup.alice, "contacts", "old-1", &removal, &current.etag)
        .await
        .unwrap();
    let text = stored(&setup, "old-1.vcf").await;
    assert!(!text.contains("Firmenhandy") && !text.contains("+49 30 1"));
    assert!(!text.contains("Einstand") && !text.contains("2001-02-03"));
    assert!(
        text.contains("item3.X-ABDATE;type=pref:20150620"),
        "kept as written"
    );
    assert!(
        text.contains("item2.EMAIL"),
        "the mail stays with its label"
    );
    assert!(text.contains("item2.X-ABLabel:_$!<Mobile>!$_"));
}

#[sqlx::test]
async fn new_free_labels_dates_and_custom_fields_are_written_like_apple_does(db: PgPool) {
    let setup = setup(db, &[("apple-1.vcf", APPLE)]).await;
    let contacts = &setup.world.cloud.contacts;
    let fields = ContactFields {
        full_name: "Max Muster".into(),
        phones: vec![entry("Work mobile", "+49 1"), entry("home", "+49 2")],
        dates: vec![
            entry("anniversary", "2015-06-20"),
            entry("Einzug", "--03-04"),
        ],
        custom: vec![entry("Kundennummer", "K-1;2")],
        is_favorite: true,
        labels: vec!["Freunde".into()],
        ..ContactFields::default()
    };
    let created = contacts
        .create(setup.alice, "contacts", &fields, None)
        .await
        .unwrap();
    let uid = created.changes[0].after.as_ref().unwrap().uid.clone();
    let text = stored(&setup, &format!("{uid}.vcf")).await;
    for wanted in [
        "ITEM1.TEL:+49 1",
        "ITEM1.X-ABLABEL:Work mobile",
        "TEL;TYPE=home:+49 2",
        "ITEM2.X-ABDATE:2015-06-20",
        "ITEM2.X-ABLABEL:_$!<Anniversary>!$_",
        "ITEM3.X-ABDATE:--03-04",
        "ITEM3.X-ABLABEL:Einzug",
        "ITEM4.X-ACLOUD-FIELD:K-1\\;2",
        "ITEM4.X-ABLABEL:Kundennummer",
        "CATEGORIES:Freunde,starred",
    ] {
        assert!(text.contains(wanted), "{wanted} in {text}");
    }
    let back = contacts
        .contact(setup.alice, "contacts", &uid)
        .await
        .unwrap();
    assert_eq!(back.fields.phones, fields.phones);
    assert_eq!(back.fields.dates, fields.dates);
    assert_eq!(back.fields.custom, fields.custom);
    assert!(back.fields.is_favorite);
}

#[sqlx::test]
async fn the_star_is_listed_kept_by_label_edits_and_removed_alone(db: PgPool) {
    let setup = setup(db, &[("old-1.vcf", OLD_CARD), ("apple-1.vcf", APPLE)]).await;
    let contacts = &setup.world.cloud.contacts;
    let starred = contacts
        .list(setup.alice, None, None, Some("starred"), 0, 100)
        .await
        .unwrap();
    assert_eq!(starred.total, 1);
    assert!(starred.contacts[0].is_favorite);
    assert!(starred.labels.iter().all(|label| label.name != "Starred"));
    let moved = contacts
        .relabel(
            setup.alice,
            "contacts",
            &["old-1".into()],
            &["Neu".into()],
            &["Arbeit".into()],
        )
        .await
        .unwrap();
    assert!(moved.changes[0].after.as_ref().unwrap().fields.is_favorite);
    let view = contacts
        .contact(setup.alice, "contacts", "old-1")
        .await
        .unwrap();
    let off = patch(serde_json::json!({ "isFavorite": false }));
    contacts
        .update(setup.alice, "contacts", "old-1", &off, &view.etag)
        .await
        .unwrap();
    let text = stored(&setup, "old-1.vcf").await;
    assert!(text.contains("CATEGORIES:Neu\r\n"), "{text}");
    assert_eq!(
        contacts
            .list(setup.alice, None, None, Some("starred"), 0, 100)
            .await
            .unwrap()
            .total,
        0
    );
}

#[sqlx::test]
async fn bad_dates_and_values_are_refused(db: PgPool) {
    let setup = setup(db, &[("old-1.vcf", OLD_CARD)]).await;
    let contacts = &setup.world.cloud.contacts;
    let etag = contacts
        .contact(setup.alice, "contacts", "old-1")
        .await
        .unwrap()
        .etag;
    for bad in [
        serde_json::json!({ "dates": [{ "label": "x", "value": "2015-13-01" }] }),
        serde_json::json!({ "dates": [{ "label": "x", "value": "tomorrow" }] }),
        serde_json::json!({ "custom": [{ "label": "x\r\nEND:VCARD", "value": "v" }] }),
        serde_json::json!({ "custom": [{ "label": "x", "value": "a\nb" }] }),
    ] {
        let result = contacts
            .update(setup.alice, "contacts", "old-1", &patch(bad), &etag)
            .await;
        assert!(matches!(result, Err(Error::Invalid { .. })));
    }
}
