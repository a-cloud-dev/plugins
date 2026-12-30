use crate::common::*;
use crate::dav::{PERSONAL, Reply, event};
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

fn bare(task: &Value) -> Value {
    let mut task = task.clone();
    task.as_object_mut().unwrap().remove("etag");
    task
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
    assert_eq!(w.tasks(), vec![bare(&made)]);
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
    assert_eq!(w.tasks(), vec![bare(&made)]);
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

fn uid(number: u32) -> String {
    format!("3f1c1a52-6c3e-4a57-9c0e-{number:012}")
}

impl World {
    fn named(&mut self, calendar: &str, number: u32, title: &str) -> Value {
        let wanted = json!({"calendarId": calendar, "uid": uid(number), "wish": {"title": title}});
        self.call(Method::Post, "/tasks", &wanted)
    }

    fn place(&mut self, task: &Value, wanted: Value) -> Answer {
        let mut asked = json!({"calendarId": task["calendarId"], "uid": task["uid"]});
        for (key, value) in wanted.as_object().unwrap() {
            asked[key] = value.clone();
        }
        self.visit(Method::Put, "/tasks/place", &asked)
    }

    fn list_of(&mut self, name: &str) -> String {
        let wanted = json!({"name": name, "color": "#3a7bd5"});
        let made = self.call(Method::Post, "/tasks/lists", &wanted);
        made["id"].as_str().unwrap().to_owned()
    }

    fn in_order(&mut self, calendar: &str, parent: &Value) -> Vec<String> {
        let mut held = self.tasks();
        held.retain(|task| task["calendarId"] == calendar && task["parent"] == *parent);
        held.sort_by_key(|task| (task["order"].as_i64(), task["uid"].to_string()));
        held.iter()
            .map(|task| task["title"].as_str().unwrap().to_owned())
            .collect()
    }
}

fn three(w: &mut World, list: &str) -> [Value; 3] {
    [
        w.named(list, 1, "One"),
        w.named(list, 2, "Two"),
        w.named(list, 3, "Three"),
    ]
}

#[test]
fn a_new_list_holds_tasks_and_no_events() {
    let mut w = World::new();
    let list = w.list_of("Groceries");
    let held = w.read("/tasks/lists").as_array().unwrap().clone();
    let events = w.page("/")["calendars"].as_array().unwrap().clone();
    let made = held.iter().find(|one| one["id"] == list.as_str()).unwrap();
    assert_eq!(made["holdsEvents"], false);
    assert_eq!(made["name"], "Groceries");
    assert!(events.iter().all(|one| one["id"] != list.as_str()));
    assert!(events.iter().all(|one| one["holdsEvents"] == true));
    w.named(&list, 1, "Milk");
    assert_eq!(w.in_order(&list, &Value::Null), ["Milk"]);
}

#[test]
fn a_task_is_starred_and_stars_reach_other_programs() {
    let mut w = World::new();
    let own = w.own();
    let made = w.named(&own, 1, "Milk");
    assert_eq!(made["isStarred"], false);
    assert_eq!(
        w.wanting(&made, json!({"isStarred": true}))["isStarred"],
        true
    );
    let path = format!("{PERSONAL}{}.ics", uid(1));
    let told = w.dav("GET", &path, &[], "").text();
    assert!(
        told.contains("BEGIN:VTODO") && told.contains("PRIORITY:1"),
        "{told}"
    );
    assert!(told.contains("X-APPLE-SORT-ORDER:"), "{told}");
    assert_eq!(
        w.wanting(&made, json!({"isStarred": false}))["isStarred"],
        false
    );
}

#[test]
fn new_tasks_stand_on_top_and_are_ordered_by_hand() {
    let mut w = World::new();
    let list = w.list_of("Home");
    let [one, two, three] = three(&mut w, &list);
    let order = |w: &mut World| w.in_order(&list, &Value::Null);
    assert_eq!(order(&mut w), ["Three", "Two", "One"]);
    w.place(&one, json!({"before": two["uid"]}));
    assert_eq!(order(&mut w), ["Three", "One", "Two"]);
    w.place(&three, json!({}));
    assert_eq!(order(&mut w), ["One", "Two", "Three"]);
    for _ in 0..12 {
        w.place(&three, json!({"before": two["uid"]}));
        w.place(&one, json!({"before": two["uid"]}));
    }
    assert_eq!(order(&mut w), ["Three", "One", "Two"]);
}

#[test]
fn a_new_subtask_stands_below_those_already_there() {
    let mut w = World::new();
    let list = w.list_of("Home");
    let over = w.named(&list, 1, "One");
    for (number, title) in [(2, "First"), (3, "Second")] {
        let wanted = json!({"calendarId": list, "uid": uid(number), "parent": over["uid"], "wish": {"title": title}});
        w.call(Method::Post, "/tasks", &wanted);
    }
    assert_eq!(w.in_order(&list, &over["uid"]), ["First", "Second"]);
}

#[test]
fn a_subtask_is_one_level_below_a_task_of_its_list() {
    let mut w = World::new();
    let list = w.list_of("Home");
    let away = w.list_of("Away");
    let [one, two, three] = three(&mut w, &list);
    let stray = w.named(&away, 4, "Stray");
    w.place(&two, json!({"parent": one["uid"]}));
    assert_eq!(w.in_order(&list, &one["uid"]), ["Two"]);
    assert_eq!(w.in_order(&list, &Value::Null), ["Three", "One"]);
    for (task, parent) in [
        (&three, &two),
        (&one, &three),
        (&three, &three),
        (&stray, &one),
    ] {
        let answer = w.place(task, json!({"parent": parent["uid"]}));
        assert!(matches!(answer, Answer::Invalid(_)), "{answer:?}");
    }
    let path = "/remote.php/dav/calendars/anna/".to_owned();
    assert!(
        w.dav("PROPFIND", &path, &[("depth", "1")], "")
            .text()
            .contains("VTODO")
    );
    w.place(&two, json!({}));
    assert!(w.in_order(&list, &one["uid"]).is_empty());
}

#[test]
fn a_task_takes_its_subtasks_to_another_list() {
    let mut w = World::new();
    let list = w.list_of("Home");
    let away = w.list_of("Away");
    let [one, two, _] = three(&mut w, &list);
    w.place(&two, json!({"parent": one["uid"]}));
    w.place(&one, json!({"moveTo": away}));
    assert_eq!(w.in_order(&away, &Value::Null), ["One"]);
    assert_eq!(w.in_order(&away, &one["uid"]), ["Two"]);
    assert_eq!(w.in_order(&list, &Value::Null), ["Three"]);
}

#[test]
fn a_done_task_closes_its_subtasks_and_a_repeating_one_opens_them_again() {
    let mut w = World::new();
    let list = w.list_of("Home");
    let [one, two, _] = three(&mut w, &list);
    w.place(&two, json!({"parent": one["uid"]}));
    let is_done = |w: &mut World| {
        let held = w.tasks();
        let two = held.iter().find(|task| task["title"] == "Two").unwrap();
        two["doneAt"].is_i64()
    };
    w.wanting(&one, json!({"isDone": true}));
    assert!(is_done(&mut w));
    let weekly = json!({
        "isDone": false, "due": due("2027-03-02"), "rules": [{"frequency": "weekly"}]
    });
    w.wanting(&one, weekly);
    w.wanting(&two, json!({"isDone": true}));
    let next = w.wanting(&one, json!({"isDone": true}));
    assert_eq!(next["due"]["at"], "2027-03-09");
    assert!(!is_done(&mut w));
}

#[test]
fn a_deleted_task_takes_its_subtasks_into_the_trash() {
    let mut w = World::new();
    let list = w.list_of("Home");
    let [one, two, _] = three(&mut w, &list);
    w.place(&two, json!({"parent": one["uid"]}));
    w.call(Method::Post, "/tasks/delete", &one);
    assert_eq!(w.tasks().len(), 1);
    assert_eq!(w.read("/trash")["thrown"].as_array().unwrap().len(), 2);
}

#[test]
fn who_may_only_look_places_nothing() {
    let mut w = World::new();
    let own = w.own();
    let made = w.named(&own, 1, "Milk");
    w.share(&own, "view");
    w.act(BEN);
    assert!(matches!(w.place(&made, json!({})), Answer::Denied));
}

#[test]
fn a_list_of_a_phone_is_a_list_here_with_its_tasks_and_lists_keep_their_order() {
    let mut w = World::new();
    let make = r#"<B:mkcalendar xmlns:B="urn:ietf:params:xml:ns:caldav"><A:set xmlns:A="DAV:"><A:prop><A:displayname>Shopping</A:displayname><B:supported-calendar-component-set><B:comp name="VTODO"/></B:supported-calendar-component-set></A:prop></A:set></B:mkcalendar>"#;
    let path = "/remote.php/dav/calendars/anna/shopping/";
    assert_eq!(w.dav("MKCALENDAR", path, &[], make).status, 201);
    let data = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTODO\r\nUID:bread\r\nSUMMARY:Bread\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
    assert_eq!(
        w.dav("PUT", &format!("{path}bread.ics"), &[], data).status,
        201
    );
    let second = w.list_of("Work");
    let lists = w.read("/tasks/lists");
    assert_eq!(lists[0]["name"], "Shopping");
    let first = lists[0]["id"].as_str().unwrap().to_owned();
    assert_eq!(w.in_order(&first, &Value::Null), ["Bread"]);
    let mut settings = w.page("/")["settings"].clone();
    settings["taskLists"] = json!([second, first]);
    w.call(Method::Put, "/settings", &settings);
    assert_eq!(w.read("/tasks/lists")[0]["name"], "Work");
}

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
