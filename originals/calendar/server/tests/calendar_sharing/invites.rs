use super::*;

#[laravel::test(app = support::app)]
async fn invitations_are_answered_in_the_web(app: Application) {
    with_email(&app, "alice", "alice@example.org").await;
    with_email(&app, "bob", "bob@example.org").await;
    let alice_session = sign_in(&app, "alice").await;
    let bob_session = sign_in(&app, "bob").await;
    let invited = create(
        &app,
        &alice_session,
        event(
            "Planung",
            &["bob@example.org", "eve@outside.example"],
            "public",
        ),
    )
    .await;
    assert_eq!(
        invited["notNotified"],
        json!(["eve@outside.example"]),
        "outsiders wait for mail and are named"
    );
    let uid = invited["changes"][0]["after"]["uid"]
        .as_str()
        .expect("uid")
        .to_owned();

    let seen = app
        .get(format!("/calendar/events?from={FROM}&to={TO}"))
        .with_cookies_from(&bob_session)
        .await;
    assert_eq!(
        seen.json()["events"][0]["participants"]["bob@example.org"]["participationStatus"],
        "needs-action"
    );
    let answered = app
        .post(format!("/calendar/calendars/personal/events/{uid}/rsvp"))
        .with_cookies_from(&bob_session)
        .json(json!({ "status": "accepted" }))
        .await;
    answered.assert_ok();
    assert!(answered.json()["changeId"].as_str().is_some());
    let boss = app
        .get(format!("/calendar/events?from={FROM}&to={TO}"))
        .with_cookies_from(&alice_session)
        .await;
    assert_eq!(
        boss.json()["events"][0]["participants"]["bob@example.org"]["participationStatus"],
        "accepted"
    );
    app.post(format!("/calendar/calendars/personal/events/{uid}/rsvp"))
        .with_cookies_from(&bob_session)
        .json(json!({ "status": "needs-action" }))
        .await
        .assert_status(422);
    app.post(format!("/calendar/calendars/personal/events/{uid}/rsvp"))
        .with_cookies_from(&alice_session)
        .json(json!({ "status": "declined" }))
        .await
        .assert_status(422);
}

#[laravel::test(app = support::app)]
async fn free_busy_respects_the_role(app: Application) {
    let alice = with_email(&app, "alice", "alice@example.org").await;
    let bob = with_email(&app, "bob", "bob@example.org").await;
    let alice_session = sign_in(&app, "alice").await;
    let bob_session = sign_in(&app, "bob").await;
    create(&app, &alice_session, event("Planung", &[], "public")).await;
    let hidden = app
        .get(format!(
            "/calendar/freebusy?people={alice}&from={FROM}&to={TO}"
        ))
        .with_cookies_from(&bob_session)
        .await;
    hidden.assert_ok();
    assert_eq!(
        hidden.json()["people"][0]["isVisible"],
        false,
        "nothing is shared yet"
    );
    app.post("/calendar/calendars/personal/shares")
        .with_cookies_from(&alice_session)
        .json(json!({ "grantee": { "kind": "user", "id": bob }, "role": "busy" }))
        .await
        .assert_created();
    let shown = app
        .get(format!(
            "/calendar/freebusy?people={alice},{bob}&from={FROM}&to={TO}"
        ))
        .with_cookies_from(&bob_session)
        .await;
    assert_eq!(shown.json()["people"][0]["isVisible"], true);
    assert_eq!(shown.json()["people"][0]["intervals"][0]["status"], "busy");
    app.get(format!("/calendar/freebusy?people={alice}&from={FROM}"))
        .with_cookies_from(&bob_session)
        .header("accept", "application/json")
        .await
        .assert_status(422);
}
