use acloud_api::{CalendarEventView, EventPatch, Scope, UpdateEventRequest};
use serde_json::{Value, json};

#[test]
fn a_patch_tells_a_cleared_value_from_an_absent_one() {
    let absent: EventPatch = serde_json::from_value(json!({ "title": "x" })).unwrap();
    assert_eq!(absent.color, None);
    let cleared: EventPatch = serde_json::from_value(json!({ "color": null })).unwrap();
    assert_eq!(cleared.color, Some(None));
    let set: EventPatch = serde_json::from_value(json!({ "color": "#ff0000" })).unwrap();
    assert_eq!(set.color, Some(Some("#ff0000".to_owned())));
    assert_eq!(
        serde_json::to_value(&cleared).unwrap(),
        json!({ "color": null })
    );
    assert_eq!(
        serde_json::to_value(&absent).unwrap(),
        json!({ "title": "x" })
    );
}

#[test]
fn an_event_has_the_shape_of_the_design_model() {
    let wire = json!({
        "title": "Teambesprechung", "description": "", "location": "", "start": "2026-03-02T09:00:00",
        "timeZone": "Europe/Berlin", "duration": "PT1H", "showWithoutTime": false, "status": "confirmed",
        "freeBusyStatus": "busy", "privacy": "public", "color": null,
        "participants": { "a": { "name": "Anna", "email": "a@example.org", "roles": ["owner"], "participationStatus": "needs-action", "kind": "individual" } },
        "links": {}, "alerts": [{ "minutesBefore": 10 }], "kind": "event", "bufferBefore": 0, "bufferAfter": 0,
        "id": "personal/s1", "uid": "s1", "calendarId": "personal",
        "recurrenceRules": [{ "frequency": "weekly", "byDay": [{ "day": "mo" }], "count": 10 }],
        "excludedRecurrenceRules": [],
        "recurrenceOverrides": {
            "2026-03-16T09:00:00": { "start": "2026-03-16T14:00:00", "title": "verschoben" },
            "2026-03-23T09:00:00": { "excluded": true }
        },
        "sequence": 2, "updated": "2026-03-01T10:00:00Z"
    });
    let event: CalendarEventView = serde_json::from_value(wire.clone()).unwrap();
    assert_eq!(event.fields.title, "Teambesprechung");
    assert_eq!(event.recurrence_overrides.len(), 2);
    assert_eq!(serde_json::to_value(&event).unwrap(), wire);
}

#[test]
fn updates_name_their_scope_and_the_sequence_they_saw() {
    let request: UpdateEventRequest = serde_json::from_value(json!({
        "scope": "following", "recurrenceId": "2026-03-16T09:00:00",
        "patch": { "start": "2026-03-16T10:00:00" }, "expectedSequence": 3
    }))
    .unwrap();
    assert_eq!(request.scope, Scope::Following);
    assert_eq!(request.expected_sequence, 3);
    let wire: Value = serde_json::to_value(&request).unwrap();
    assert!(wire.get("recurrenceRules").is_none());
    assert!(
        serde_json::from_value::<UpdateEventRequest>(
            json!({ "scope": "never", "patch": {}, "expectedSequence": 0, "recurrenceId": null })
        )
        .is_err()
    );
}
