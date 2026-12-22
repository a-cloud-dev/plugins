use super::*;

#[laravel::test(app = support::app)]
async fn address_books_are_shared_too(app: Application) {
    support::member(&app, "alice", false).await;
    let bob = support::member(&app, "bob", false).await.user.id;
    let alice_session = sign_in(&app, "alice").await;
    let bob_session = sign_in(&app, "bob").await;
    let card = json!({ "fields": { "fullName": "Eva Berg", "prefix": "", "givenName": "", "middleName": "", "familyName": "", "suffix": "", "nickname": "", "organization": "", "jobTitle": "", "emails": [], "phones": [], "addresses": [], "urls": [], "birthday": null, "notes": "", "labels": [] } });
    app.post("/contacts/books/contacts/cards")
        .with_cookies_from(&alice_session)
        .json(card)
        .await
        .assert_created();
    app.post("/contacts/books/contacts/shares")
        .with_cookies_from(&alice_session)
        .json(json!({ "grantee": { "kind": "user", "id": bob }, "role": "busy" }))
        .await
        .assert_status(422);
    app.post("/contacts/books/contacts/shares")
        .with_cookies_from(&alice_session)
        .json(json!({ "grantee": { "kind": "user", "id": bob }, "role": "view" }))
        .await
        .assert_created();
    let listed = app
        .get("/contacts/cards?book=contacts_shared_by_alice")
        .with_cookies_from(&bob_session)
        .await;
    assert_eq!(listed.json()["total"], 1);
    app.post("/contacts/books/contacts_shared_by_alice/cards")
        .with_cookies_from(&bob_session)
        .json(json!({ "fields": { "fullName": "Neu", "prefix": "", "givenName": "", "middleName": "", "familyName": "", "suffix": "", "nickname": "", "organization": "", "jobTitle": "", "emails": [], "phones": [], "addresses": [], "urls": [], "birthday": null, "notes": "", "labels": [] } }))
        .await
        .assert_status(403);
    shared_book_rights(&app, &bob_session).await;
}

async fn shared_book_rights(app: &Application, bob_session: &TestResponse) {
    let books = app
        .get("/contacts/books")
        .with_cookies_from(bob_session)
        .await
        .json();
    let books = books.as_array().expect("books");
    assert_eq!(books.len(), 2);
    let shared = books
        .iter()
        .find(|found| found["id"] == "contacts_shared_by_alice")
        .expect("shared book");
    assert_eq!(shared["owner"], "alice");
    assert_eq!(
        shared["rights"],
        json!({ "mayRead": true, "mayWrite": false, "mayAdmin": false, "mayDelete": false })
    );
    assert_eq!(shared["isDefault"], false);
    let own = books
        .iter()
        .find(|found| found["id"] == "contacts")
        .expect("own book");
    assert_eq!(own["owner"], Value::Null);
    assert_eq!(own["rights"]["mayDelete"], true);
}
