use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

const ONE: &str = "3f1c1a52-6c3e-4a57-9c0e-1d2f3a4b5c6d";
const PHONE: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTODO\r\nUID:phone\r\nSUMMARY:Buy bread\r\nDUE;VALUE=DATE:20270302\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";

fn due(at: &str) -> Value {
    json!({"at": at, "timeZone": "Europe/Berlin"})
}

impl World {
    fn task(&mut self, calendar: &str, wish: Value) -> Value {
        let wanted = json!({"calendarId": calendar, "uid": ONE, "wish": wish});
        self.call(Method::Post, "/tasks", &wanted)
    }

    fn wanting(&mut self, task: &Value, wish: Value) -> Value {
        let wanted = json!({"calendarId": task["calendarId"], "uid": task["uid"], "wish": wish});
        self.call(Method::Put, "/tasks", &wanted)
    }

    fn tasks(&mut self) -> Vec<Value> {
        self.read("/tasks").as_array().unwrap().clone()
    }
}

#[test]
fn a_task_is_made_done_opened_changed_and_deleted() {
    let mut w = World::new();
    let own = w.own();
    let made = w.task(&own, json!({"title": "Water the plants"}));
    assert_eq!(made["title"], "Water the plants");
    assert_eq!(
        (&made["due"], &made["doneAt"]),
        (&Value::Null, &Value::Null)
    );
    assert_eq!(w.tasks(), vec![made.clone()]);
    assert!(w.events(1_803_859_200, 1_806_537_600).is_empty());
    let done = w.wanting(&made, json!({"isDone": true}));
    assert!(done["doneAt"].is_i64());
    let open = w.wanting(
        &made,
        json!({"isDone": false, "due": due("2027-03-02"), "text": "Twice"}),
    );
    assert_eq!(
        (&open["due"]["at"], &open["text"]),
        (&json!("2027-03-02"), &json!("Twice"))
    );
    assert_eq!(w.wanting(&made, json!({"due": null}))["due"], Value::Null);
    w.call(
        Method::Post,
        "/tasks/delete",
        &json!({"calendarId": own, "uid": ONE}),
    );
    assert!(w.tasks().is_empty());
}

#[test]
fn a_deleted_task_comes_back_out_of_the_trash() {
    let mut w = World::new();
    let own = w.own();
    let made = w.task(&own, json!({"title": "Water the plants"}));
    w.call(
        Method::Post,
        "/tasks/delete",
        &json!({"calendarId": own, "uid": ONE}),
    );
    let trash = w.read("/trash");
    let thrown = &trash["thrown"][0];
    assert_eq!(thrown["task"]["title"], "Water the plants");
    let back = format!("/trash/{}/restore", thrown["id"]);
    w.call(Method::Post, &back, &json!({}));
    assert_eq!(w.tasks(), vec![made]);
    assert!(w.read("/trash")["thrown"].as_array().unwrap().is_empty());
}

#[test]
fn a_task_of_a_phone_stands_in_the_list_and_goes_to_another_calendar() {
    let mut w = World::new();
    let own = w.own();
    let import = format!("/calendars/{own}/import");
    w.call(Method::Post, &import, &json!({"text": PHONE}));
    let found = w.tasks()[0].clone();
    assert_eq!(
        (&found["title"], &found["uid"]),
        (&json!("Buy bread"), &json!("phone"))
    );
    let wanted = json!({"name": "Home", "color": "#3a7bd5"});
    let home = w.call(Method::Post, "/calendars", &wanted)["id"].clone();
    let moved = json!({"calendarId": own, "uid": "phone", "moveTo": home});
    assert_eq!(w.call(Method::Put, "/tasks", &moved)["calendarId"], home);
    assert_eq!(w.tasks().len(), 1);
}

#[test]
fn who_may_only_look_sees_tasks_but_changes_none() {
    let mut w = World::new();
    let own = w.own();
    let made = w.task(&own, json!({"title": "Water the plants"}));
    w.share(&own, "view");
    w.share_with(MIA.0, &own, "busy");
    w.act(BEN);
    assert_eq!(w.tasks().len(), 1);
    let wanted = json!({"calendarId": own, "uid": made["uid"], "wish": {"isDone": true}});
    assert!(w.refused(Method::Put, "/tasks", &wanted));
    assert!(w.refused(Method::Post, "/tasks/delete", &wanted));
    w.act(MIA);
    assert!(w.tasks().is_empty());
}

#[test]
fn an_event_is_no_task_and_a_strange_id_makes_none() {
    let mut w = World::new();
    let own = w.own();
    let event = w.create(&own, fields("Review", "2027-03-02T09:00:00"), json!([]));
    let wanted = json!({"calendarId": own, "uid": event["uid"], "wish": {"isDone": true}});
    assert!(w.refused(Method::Put, "/tasks", &wanted));
    let strange = json!({"calendarId": own, "uid": "x\r\nBEGIN:VALARM", "wish": {}});
    let answer = w.visit(Method::Post, "/tasks", &strange);
    assert!(matches!(answer, Answer::Invalid(_)));
}

#[test]
fn a_task_with_a_time_rings_and_a_done_one_does_not() {
    let mut w = World::new();
    let own = w.own();
    let at = acloud::Timestamp::now().unix_seconds() - 60;
    let wanted = json!({"at": local(at), "timeZone": "UTC"});
    let made = w.task(&own, json!({"title": "Call the dentist", "due": wanted}));
    w.last_looked(600);
    let told = w.rung();
    assert_eq!(told.len(), 1);
    assert!(told[0].1.contains("Call the dentist"));
    w.wanting(&made, json!({"due": wanted}));
    w.wanting(&made, json!({"isDone": true}));
    w.last_looked(600);
    assert!(w.rung().is_empty());
}
