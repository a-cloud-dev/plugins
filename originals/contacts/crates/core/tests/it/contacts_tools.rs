use sqlx::PgPool;

use crate::contacts_bridge::{APPLE, card, setup, stored};

#[sqlx::test]
async fn duplicates_are_suggested_and_merging_is_one_undoable_change(db: PgPool) {
    let cards = [
        (
            "a.vcf",
            card(
                "a",
                "Eva Berg",
                "EMAIL:eva@example.org\r\nTEL:+49 170 1111111\r\nCATEGORIES:Arbeit\r\n",
            ),
        ),
        (
            "b.vcf",
            card(
                "b",
                "Eva M. Berg",
                "EMAIL:EVA@example.org\r\nORG:Firma\r\nNOTE:alt\r\nCATEGORIES:Familie\r\n",
            ),
        ),
        ("c.vcf", card("c", "Karl Klein", "TEL:0170 2222222\r\n")),
        ("d.vcf", card("d", "Karl Klein", "")),
        (
            "e.vcf",
            card("e", "Nur Einer", "EMAIL:solo@example.org\r\n"),
        ),
    ];
    let refs: Vec<(&str, &str)> = cards
        .iter()
        .map(|(uri, data)| (*uri, data.as_str()))
        .collect();
    let setup = setup(db, &refs).await;
    let contacts = &setup.world.cloud.contacts;
    let found = contacts.duplicates(setup.alice, "contacts").await.unwrap();
    assert_eq!(found.len(), 2, "{found:?}");
    let eva = found
        .iter()
        .find(|group| group.ids.contains(&"contacts/a".to_owned()))
        .unwrap();
    assert_eq!(eva.reason, "email");
    assert_eq!(eva.suggestion.full_name, "Eva M. Berg");
    assert_eq!(eva.suggestion.emails.len(), 1);
    assert_eq!(eva.suggestion.labels, vec!["Arbeit", "Familie"]);
    assert!(eva.suggestion.notes == "alt" && eva.suggestion.organization == "Firma");
    let before = (stored(&setup, "a.vcf").await, stored(&setup, "b.vcf").await);
    assert_eq!(
        contacts
            .list(setup.alice, None, None, None, 0, 100)
            .await
            .unwrap()
            .total,
        5,
        "suggesting changes nothing"
    );
    let merged = contacts
        .merge(
            setup.alice,
            "contacts",
            "a",
            &["b".to_owned()],
            &eva.suggestion,
        )
        .await
        .unwrap();
    assert_eq!(merged.changes.len(), 2);
    assert!(merged.changes.iter().any(|change| change.after.is_none()));
    assert_eq!(
        contacts
            .list(setup.alice, None, None, None, 0, 100)
            .await
            .unwrap()
            .total,
        4
    );
    contacts.undo(setup.alice, &merged.change_id).await.unwrap();
    assert_eq!(
        (stored(&setup, "a.vcf").await, stored(&setup, "b.vcf").await),
        before,
        "byte for byte"
    );
}

#[sqlx::test]
async fn vcards_are_imported_and_exported_without_losing_properties(db: PgPool) {
    let setup = setup(db, &[("apple-1.vcf", APPLE)]).await;
    let contacts = &setup.world.cloud.contacts;
    let file = format!(
        "{}{}{}BEGIN:VCARD\r\nVERSION:3.0\r\nN:Doe;Jane;;;\r\nX-KEEP:yes\r\nEND:VCARD\r\nBEGIN:VCARD\r\nVERSION:3.0\r\nEND:VCARD\r\n",
        card("new-1", "Neu Eins", "X-ODD;a=b:c\r\n"),
        APPLE,
        card("new-2", "Neu Zwei", ""),
    );
    let report = contacts
        .import(setup.alice, "contacts", &file)
        .await
        .unwrap();
    assert_eq!(
        (report.created, report.skipped, report.failed.len()),
        (3, 1, 1),
        "{report:?}"
    );
    assert!(report.failed[0].contains("no name"));
    assert_eq!(
        contacts
            .list(setup.alice, None, None, None, 0, 100)
            .await
            .unwrap()
            .total,
        4
    );
    let nameless = contacts
        .list(setup.alice, None, Some("doe"), None, 0, 10)
        .await
        .unwrap();
    assert_eq!(nameless.contacts[0].full_name, "Jane Doe");
    let exported = contacts
        .export(setup.alice, "contacts", None)
        .await
        .unwrap();
    assert_eq!(exported.matches("BEGIN:VCARD").count(), 4);
    assert!(exported.contains("X-ODD;a=b:c") && exported.contains("X-KEEP:yes"));
    let again = contacts
        .import(setup.alice, "contacts", &exported)
        .await
        .unwrap();
    assert_eq!(
        (again.created, again.skipped),
        (0, 4),
        "a second import changes nothing"
    );
    let some = contacts
        .export(setup.alice, "contacts", Some(&["new-2".to_owned()]))
        .await
        .unwrap();
    assert_eq!(some.matches("BEGIN:VCARD").count(), 1);
    let undone = contacts
        .undo(setup.alice, &report.changed.unwrap().change_id)
        .await
        .unwrap();
    assert_eq!(undone.changes.len(), 3);
    assert_eq!(
        contacts
            .list(setup.alice, None, None, None, 0, 100)
            .await
            .unwrap()
            .total,
        1
    );
}

#[sqlx::test]
async fn address_books_are_managed(db: PgPool) {
    let setup = setup(db, &[]).await;
    let contacts = &setup.world.cloud.contacts;
    assert_eq!(contacts.books(setup.alice).await.unwrap().len(), 1);
    let book = contacts.create_book(setup.alice, "Verein").await.unwrap();
    assert_eq!(
        contacts
            .rename_book(setup.alice, &book.uri, "Sportverein")
            .await
            .unwrap()
            .display_name,
        "Sportverein"
    );
    assert!(contacts.create_book(setup.alice, " ").await.is_err());
    assert!(
        contacts.delete_book(setup.alice, "contacts").await.is_err(),
        "the default stays"
    );
    contacts.delete_book(setup.alice, &book.uri).await.unwrap();
}
