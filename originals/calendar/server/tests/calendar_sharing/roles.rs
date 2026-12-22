use super::*;

struct Scene {
    app: Application,
    alice: TestResponse,
    bob: TestResponse,
    bob_id: i64,
    uid: String,
}

async fn scene(app: Application) -> Scene {
    with_email(&app, "alice", "alice@example.org").await;
    let bob_id = with_email(&app, "bob", "bob@example.org").await;
    let alice = sign_in(&app, "alice").await;
    let bob = sign_in(&app, "bob").await;
    let open = create(&app, &alice, event("Teamsitzung", &[], "public")).await;
    create(&app, &alice, event("Arzt", &[], "secret")).await;
    create(&app, &alice, event("Geheim", &[], "private")).await;
    let uid = open["changes"][0]["after"]["uid"]
        .as_str()
        .expect("uid")
        .to_owned();
    Scene {
        app,
        alice,
        bob,
        bob_id,
        uid,
    }
}

impl Scene {
    async fn share(&self, role: &str) -> Value {
        let shared = self
            .app
            .post("/calendar/calendars/personal/shares")
            .with_cookies_from(&self.alice)
            .json(json!({ "grantee": { "kind": "user", "id": self.bob_id }, "role": role }))
            .await;
        shared.assert_created();
        shared.json()
    }

    fn shared_event(&self) -> String {
        format!(
            "/calendar/calendars/personal_shared_by_alice/events/{}",
            self.uid
        )
    }

    async fn titles_for_bob(&self) -> Vec<String> {
        let range = self
            .app
            .get(format!(
                "/calendar/events?from={FROM}&to={TO}&calendars=personal_shared_by_alice"
            ))
            .with_cookies_from(&self.bob)
            .await;
        let mut titles: Vec<String> = range.json()["events"]
            .as_array()
            .expect("events")
            .iter()
            .map(|found| found["title"].as_str().expect("title").to_owned())
            .collect();
        titles.sort();
        titles
    }

    async fn audit(&self, action: &str) -> Vec<acloud_core::identity::AuditEvent> {
        let cloud = self.app.resolve::<Cloud>().await;
        let filter = AuditFilter {
            action: Some(action.to_owned()),
            ..AuditFilter::default()
        };
        cloud
            .identity
            .audit
            .search(&filter, 10)
            .await
            .expect("audit")
    }
}

#[laravel::test(app = support::app)]
async fn a_viewer_sees_masked_events_and_cannot_write(app: Application) {
    let scene = scene(app).await;
    scene
        .app
        .get("/calendar/calendars/personal_shared_by_alice/shares")
        .with_cookies_from(&scene.bob)
        .header("accept", "application/json")
        .await
        .assert_status(404);
    scene.share("view").await;
    let listed = scene
        .app
        .get("/calendar/calendars")
        .with_cookies_from(&scene.bob)
        .await
        .json();
    let mine = listed
        .as_array()
        .expect("list")
        .iter()
        .find(|found| found["id"] == "personal_shared_by_alice")
        .expect("shared calendar");
    assert_eq!(
        (
            mine["rights"]["mayReadItems"].clone(),
            mine["rights"]["mayWriteAll"].clone(),
            mine["isDefault"].clone()
        ),
        (json!(true), json!(false), json!(false))
    );
    assert_eq!(
        scene.titles_for_bob().await,
        vec!["Busy", "Teamsitzung"],
        "private hidden, secret masked"
    );
    scene
        .app
        .put(scene.shared_event())
        .with_cookies_from(&scene.bob)
        .json(json!({ "scope": "all", "patch": { "title": "Meins" }, "expectedSequence": 0 }))
        .await
        .assert_status(403);
    scene
        .app
        .post("/calendar/events")
        .with_cookies_from(&scene.bob)
        .json(json!({ "calendarId": "personal_shared_by_alice", "fields": event("x", &[], "public")["fields"].clone(), "recurrenceRules": [] }))
        .await
        .assert_status(403);
}

#[laravel::test(app = support::app)]
async fn an_editor_changes_the_event_and_only_the_editor_undoes_it(app: Application) {
    let scene = scene(app).await;
    let id = scene.share("view").await["id"].as_i64().expect("id");
    scene
        .app
        .put(format!("/calendar/shares/{id}"))
        .with_cookies_from(&scene.bob)
        .json(json!({ "role": "manage" }))
        .await
        .assert_status(403);
    scene
        .app
        .put(format!("/calendar/shares/{id}"))
        .with_cookies_from(&scene.alice)
        .json(json!({ "role": "edit" }))
        .await
        .assert_status(204);
    let edited = scene
        .app
        .put(scene.shared_event())
        .with_cookies_from(&scene.bob)
        .json(json!({ "scope": "all", "patch": { "title": "Gemeinsam" }, "expectedSequence": 0 }))
        .await;
    edited.assert_ok();
    assert_eq!(
        edited.json()["changes"][0]["after"]["calendarId"],
        "personal_shared_by_alice"
    );
    let undo = format!(
        "/calendar/changes/{}/undo",
        edited.json()["changeId"].as_str().expect("id")
    );
    scene
        .app
        .post(&undo)
        .with_cookies_from(&scene.alice)
        .header("accept", "application/json")
        .await
        .assert_status(404);
    scene
        .app
        .post(&undo)
        .with_cookies_from(&scene.bob)
        .header("accept", "application/json")
        .await
        .assert_ok();
}

#[laravel::test(app = support::app)]
async fn leaving_and_unsharing_remove_the_share_and_are_audited(app: Application) {
    let scene = scene(app).await;
    scene.share("view").await;
    scene
        .app
        .delete("/calendar/calendars/personal_shared_by_alice")
        .with_cookies_from(&scene.bob)
        .await
        .assert_status(204);
    let remaining = scene
        .app
        .get("/calendar/calendars/personal/shares")
        .with_cookies_from(&scene.alice)
        .await
        .json();
    assert!(
        remaining.as_array().expect("shares").is_empty(),
        "leaving removes the share"
    );
    let id = scene.share("busy").await["id"].as_i64().expect("id");
    scene
        .app
        .delete(format!("/calendar/shares/{id}"))
        .with_cookies_from(&scene.alice)
        .await
        .assert_status(204);
    let shared: Vec<_> = scene
        .audit("calendar.share")
        .await
        .into_iter()
        .filter(|event| event.object_label == "personal")
        .collect();
    assert_eq!(shared.len(), 2);
    assert!(!scene.audit("calendar.unshare").await.is_empty());
}
