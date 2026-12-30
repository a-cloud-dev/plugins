use crate::common::*;
use crate::dav::{Reply, event};
use crate::tasks::{three, uid};
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

impl World {
    fn clear(&mut self, list: &str) -> Value {
        self.call(Method::Post, "/tasks/clear", &json!({"calendarId": list}))
    }

    fn done(&mut self, task: &Value) {
        self.wanting(task, json!({"isDone": true}));
    }

    fn long_done(&mut self) {
        self.sql(r#"UPDATE "event" SET "changed" = 0 WHERE "kind" = 'VTODO'"#);
    }
}

#[test]
fn deleting_the_done_ones_never_takes_an_open_one_and_comes_back_whole() {
    let mut w = World::new();
    let list = w.list_of("Home");
    let [one, two, three] = three(&mut w, &list);
    w.place(&two, json!({"parent": one["uid"]}));
    w.place(&three, json!({"parent": one["uid"]}));
    w.done(&one);
    w.wanting(&two, json!({"isDone": false}));
    w.long_done();

    let cleared = w.clear(&list);

    assert_eq!(cleared["more"], false);
    let mut gone: Vec<&str> = cleared["gone"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one.as_str().unwrap())
        .collect();
    gone.sort_unstable();
    assert_eq!(gone, [uid(1), uid(3)]);
    assert_eq!(w.in_order(&list, &Value::Null), ["Two"]);

    let input = json!({"calendarId": list, "gone": cleared["gone"], "freed": cleared["freed"]});
    w.call(Method::Post, "/tasks/unclear", &input);
    assert_eq!(w.in_order(&list, &Value::Null), ["One"]);
    assert_eq!(w.in_order(&list, &one["uid"]).len(), 2);
}

fn many_done(w: &mut World, calendar: &str, count: u32) {
    let tasks: String = (0..count)
        .map(|number| format!("BEGIN:VTODO\r\nUID:old-{number}\r\nSUMMARY:Old\r\nSTATUS:COMPLETED\r\nEND:VTODO\r\n"))
        .collect();
    let text = format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{tasks}END:VCALENDAR\r\n");
    let import = format!("/calendars/{calendar}/import");
    w.call(Method::Post, &import, &json!({"text": text}));
}

#[test]
fn more_done_tasks_than_one_call_takes_are_all_cleared() {
    let mut w = World::new();
    let own = w.own();
    many_done(&mut w, &own, 230);
    w.long_done();
    let mut all = 0;
    for _ in 0..5 {
        let cleared = w.clear(&own);
        all += cleared["gone"].as_array().unwrap().len();
        if cleared["more"] == false {
            break;
        }
    }
    assert_eq!(all, 230);
}

#[test]
fn a_task_takes_its_long_done_subtasks_with_it() {
    let mut w = World::new();
    let list = w.list_of("Home");
    let [one, two, _] = three(&mut w, &list);
    w.place(&two, json!({"parent": one["uid"]}));
    w.done(&two);
    w.long_done();
    assert_eq!(w.tasks().len(), 2);

    w.call(Method::Post, "/tasks/delete", &one);

    assert_eq!(w.read("/trash")["thrown"].as_array().unwrap().len(), 2);
}

#[test]
fn moving_among_many_subtasks_stays_within_the_steps_of_one_save() {
    let mut w = World::new();
    let list = w.list_of("Home");
    let over = w.named(&list, 1, "Over");
    let subtasks: String = (0..205)
        .map(|number| format!("BEGIN:VTODO\r\nUID:sub-{number}\r\nSUMMARY:Sub {number}\r\nRELATED-TO;RELTYPE=PARENT:{}\r\nX-APPLE-SORT-ORDER:{number}\r\nEND:VTODO\r\n", uid(1)))
        .collect();
    let text = format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{subtasks}END:VCALENDAR\r\n");
    let import = format!("/calendars/{list}/import");
    w.call(Method::Post, &import, &json!({"text": text}));
    let sub = |number: u32| json!({"calendarId": list, "uid": format!("sub-{number}")});
    let moved = w.place(&sub(100), json!({"parent": over["uid"], "before": "sub-1"}));
    assert!(matches!(moved, Answer::Data(_)), "{moved:?}");
    w.done(&over);
    assert!(w.tasks().iter().all(|task| task["doneAt"].is_i64()));
    w.call(Method::Post, "/tasks/delete", &over);
    assert!(w.tasks().is_empty());
}

#[test]
fn a_task_goes_to_a_list_somebody_shared_with_me_and_back() {
    let mut w = World::new();
    let own = w.list_of("Mine");
    w.act(BEN);
    let theirs = w.list_of("Ben's");
    w.share_with(ANNA.0, &theirs, "edit");
    w.act(ANNA);
    let made = w.named(&own, 1, "Milk");

    let moved = json!({"calendarId": own, "uid": made["uid"], "moveTo": theirs});
    let there = w.call(Method::Put, "/tasks", &moved);
    assert_eq!(there["calendarId"], theirs.as_str());
    let back = w.place(&there, json!({"moveTo": own}));
    assert!(matches!(back, Answer::Data(_)), "{back:?}");
    assert_eq!(w.in_order(&own, &Value::Null), ["Milk"]);
}

#[test]
fn an_undo_with_an_old_etag_stops_when_somebody_changed_the_task() {
    let mut w = World::new();
    let list = w.list_of("Home");
    let made = w.named(&list, 1, "Milk");
    let done = w.wanting(&made, json!({"isDone": true}));
    w.wanting(&done, json!({"title": "Oat milk"}));

    let undo = json!({"calendarId": list, "uid": made["uid"], "wish": {"isDone": false}, "etag": done["etag"]});
    assert!(w.refused(Method::Put, "/tasks", &undo));
    let back = json!({"calendarId": list, "uid": made["uid"], "moveTo": list, "parent": null, "before": null, "etag": done["etag"]});
    assert!(w.refused(Method::Put, "/tasks/place", &back));
    assert!(w.tasks()[0]["doneAt"].is_i64());

    let now = w.wanting(&done, json!({"title": "Milk"}));
    let undo = json!({"calendarId": list, "uid": made["uid"], "wish": {"isDone": false}, "etag": now["etag"]});
    w.call(Method::Put, "/tasks", &undo);
    assert_eq!(w.tasks()[0]["doneAt"], Value::Null);
}

#[test]
fn a_list_of_tasks_takes_no_event_from_a_file_or_a_phone() {
    let mut w = World::new();
    let list = w.list_of("Home");
    let text = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:e\r\nDTSTART:20270302T090000Z\r\nSUMMARY:Party\r\nEND:VEVENT\r\nBEGIN:VTODO\r\nUID:t\r\nSUMMARY:Bread\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
    let import = format!("/calendars/{list}/import");
    let done = w.call(Method::Post, &import, &json!({"text": text}));
    assert_eq!(
        (&done["added"], &done["why"]["other"]),
        (&json!(1), &json!(1))
    );
    assert_eq!(w.in_order(&list, &Value::Null), ["Bread"]);

    let make = r#"<B:mkcalendar xmlns:B="urn:ietf:params:xml:ns:caldav"><A:set xmlns:A="DAV:"><A:prop><A:displayname>Shopping</A:displayname><B:supported-calendar-component-set><B:comp name="VTODO"/></B:supported-calendar-component-set></A:prop></A:set></B:mkcalendar>"#;
    let folder = "/remote.php/dav/calendars/anna/shopping/";
    assert_eq!(w.dav("MKCALENDAR", folder, &[], make).status, 201);
    let event = event("party", "20270302T090000Z", "");
    let reply = w.dav("PUT", &format!("{folder}party.ics"), &[], &event);
    assert_eq!(reply.status, 403, "{}", reply.text());
}

impl World {
    fn unclear(&mut self, list: &str, taken: &Value) -> Value {
        let input = json!({"calendarId": list, "gone": taken["gone"], "freed": taken["freed"]});
        self.call(Method::Post, "/tasks/unclear", &input)
    }
}

fn cleared_with_open_subtasks(w: &mut World) -> (String, Value, [Value; 3]) {
    let list = w.list_of("Home");
    let all = three(w, &list);
    w.place(&all[1], json!({"parent": all[0]["uid"]}));
    w.place(&all[2], json!({"parent": all[0]["uid"]}));
    w.done(&all[0]);
    w.wanting(&all[1], json!({"isDone": false}));
    w.wanting(&all[2], json!({"isDone": false}));
    let cleared = w.clear(&list);
    (list, cleared, all)
}

#[test]
fn an_undo_brings_back_what_it_can_and_leaves_changed_subtasks_alone() {
    let mut w = World::new();
    let (list, cleared, [one, two, three]) = cleared_with_open_subtasks(&mut w);
    w.wanting(&two, json!({"title": "Renamed"}));
    w.call(Method::Post, "/tasks/delete", &three);

    let undone = w.unclear(&list, &cleared);

    assert_eq!(undone["kept"], 2);
    let mut titles = w.in_order(&list, &Value::Null);
    titles.sort();
    assert_eq!(titles, ["One", "Renamed"]);
    assert!(w.in_order(&list, &one["uid"]).is_empty());
}

#[test]
fn an_undo_is_not_all_or_nothing_when_the_trash_lost_one() {
    let mut w = World::new();
    let list = w.list_of("Home");
    let [one, two, _] = three(&mut w, &list);
    w.done(&one);
    w.done(&two);
    let cleared = w.clear(&list);
    w.sql(r#"DELETE FROM "trash" WHERE "uid" LIKE '%01'"#);

    let undone = w.unclear(&list, &cleared);

    assert_eq!(undone["kept"], 1);
    assert_eq!(w.tasks().len(), 2);
}

#[test]
fn a_finished_task_says_which_subtasks_it_closed_and_in_which_version() {
    let mut w = World::new();
    let list = w.list_of("Home");
    let [one, two, _] = three(&mut w, &list);
    w.place(&two, json!({"parent": one["uid"]}));

    let done = w.wanting(&one, json!({"isDone": true}));

    assert_eq!(done["followed"].as_array().unwrap().len(), 1);
    let below = &done["followed"][0];
    let undo = json!({"calendarId": list, "uid": below["uid"], "wish": {"isDone": false}, "etag": below["etag"]});
    w.call(Method::Put, "/tasks", &undo);
}

#[test]
fn a_task_with_many_subtasks_comes_back_with_all_of_them() {
    let mut w = World::new();
    let list = w.list_of("Home");
    let over = w.named(&list, 1, "Over");
    let subtasks: String = (0..230)
        .map(|number| format!("BEGIN:VTODO\r\nUID:sub-{number}\r\nSUMMARY:Sub\r\nRELATED-TO;RELTYPE=PARENT:{}\r\nEND:VTODO\r\n", uid(1)))
        .collect();
    let text = format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{subtasks}END:VCALENDAR\r\n");
    let import = format!("/calendars/{list}/import");
    w.call(Method::Post, &import, &json!({"text": text}));

    let taken = w.call(Method::Post, "/tasks/delete", &over);

    let gone = taken["gone"].as_array().unwrap();
    assert_eq!(gone.len(), 231);
    for some in gone.chunks(180) {
        w.unclear(&list, &json!({"gone": some, "freed": []}));
    }
    assert_eq!(w.in_order(&list, &over["uid"]).len(), 230);
}

#[test]
fn an_event_is_not_moved_into_a_list_of_tasks() {
    let mut w = World::new();
    let list = w.list_of("Home");
    let own = w.own();
    let made = w.create(&own, fields("Party", "2027-03-02T09:00:00"), json!([]));
    let input = json!({
        "calendarId": own, "uid": made["uid"], "scope": "all", "recurrenceId": null,
        "patch": {}, "recurrenceRules": null, "moveTo": list, "expectedSequence": made["sequence"]
    });

    assert!(w.refused(Method::Put, "/events", &input));
    assert_eq!(w.events(1_803_900_000, 1_804_100_000).len(), 1);
}
