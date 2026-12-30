use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

const CARA: &str = "cara@outside.example";
const MARCH: i64 = 1_803_859_200;
const APRIL: i64 = 1_806_537_600;

fn planned(w: &mut World, guests: &[&str], may_change: bool, rules: Value) -> Value {
    let own = w.own();
    let mut wanted = with_guests(w, "Planning", guests);
    wanted["guestsMayChange"] = json!(may_change);
    wanted["alerts"] = json!([{"minutesBefore": 45}]);
    let made = w.create(&own, wanted, rules);
    for who in guests.iter().filter(|who| !who.contains('@')) {
        w.answer_as((who, who), "accepted");
    }
    w.act(ANNA);
    w.app.stand_ins().notifications.clear();
    made
}

impl World {
    fn all_of(&mut self, who: (&str, &str)) -> Vec<Value> {
        self.act(who);
        self.events(MARCH, APRIL)
    }

    fn one_of(&mut self, who: (&str, &str)) -> Value {
        self.all_of(who)[0].clone()
    }

    fn answer_as(&mut self, who: (&str, &str), status: &str) {
        let copy = self.one_of(who);
        let said = json!({"calendarId": copy["calendarId"], "uid": copy["uid"], "status": status});
        self.call(Method::Post, "/events/answer", &said);
    }

    fn kinds_heard(&mut self) -> Vec<String> {
        let told = std::mem::take(&mut self.app.stand_ins().notifications);
        let one = |(people, what): (Vec<String>, acloud::notifications::Notification)| {
            format!("{} {}", people.join(","), what.kind)
        };
        let mut all: Vec<String> = told.into_iter().map(one).collect();
        all.sort();
        all
    }
}

fn status(event: &Value, who: &str) -> Value {
    event["participants"][who]["participationStatus"].clone()
}

fn titles(all: &[Value]) -> Vec<&str> {
    all.iter()
        .map(|one| one["title"].as_str().unwrap())
        .collect()
}

fn is_moved(event: &Value) {
    assert_eq!(event["title"], "Plans");
    assert_eq!(event["start"], "2027-03-02T11:00:00");
    assert_eq!(event["color"], Value::Null);
    assert_eq!(status(event, "ben"), "accepted");
    assert_eq!(status(event, "mia"), "needs-action");
}

#[test]
fn a_guest_moves_the_event_for_everyone_and_takes_it_back() {
    let mut w = World::new();
    planned(&mut w, &[BEN.0, MIA.0], true, json!([]));
    let copy = w.one_of(BEN);
    let patch = json!({"start": "2027-03-02T11:00:00", "title": "Plans", "color": "#112233"});
    let done = w.change(&copy, "all", None, patch);
    assert_eq!(done["changes"][0]["after"]["title"], "Plans");
    assert_eq!(done["changes"][0]["after"]["id"], copy["id"]);
    assert_eq!(w.kinds_heard(), ["anna edited", "mia changed"]);

    for who in [ANNA, BEN, MIA] {
        is_moved(&w.one_of(who));
    }
    assert_eq!(w.one_of(ANNA)["alerts"], json!([{"minutesBefore": 45}]));

    w.act(MIA);
    assert!(!matches!(w.undo(&done), Answer::Data(_)));
    w.act(BEN);
    assert!(matches!(w.undo(&done), Answer::Data(_)));
    for who in [ANNA, BEN, MIA] {
        assert_eq!(w.one_of(who)["title"], "Planning");
        assert_eq!(w.one_of(who)["start"], "2027-03-02T09:00:00");
    }
}

#[test]
fn without_leave_a_guest_changes_only_the_own_copy() {
    let mut w = World::new();
    planned(&mut w, &[BEN.0], false, json!([]));
    let copy = w.one_of(BEN);
    w.change(&copy, "all", None, json!({"title": "Taken over"}));
    assert_eq!(w.one_of(ANNA)["title"], "Planning");
    assert!(w.kinds_heard().is_empty());

    let copy = w.one_of(BEN);
    w.change(&copy, "all", None, json!({"guestsMayChange": true}));
    let copy = w.one_of(BEN);
    assert_eq!(
        copy["guestsMayChange"], true,
        "in the own copy one may write anything"
    );
    let input = json!({
        "calendarId": copy["calendarId"], "uid": copy["uid"], "scope": "all", "recurrenceId": null,
        "patch": {"title": "Taken over"}, "recurrenceRules": null, "moveTo": null,
        "expectedSequence": copy["sequence"]
    });
    assert!(w.refused(Method::Put, "/events", &input));
    assert_eq!(w.one_of(ANNA)["title"], "Planning");
}

#[test]
fn a_reminder_of_ones_own_does_not_keep_a_guest_from_changing_the_event() {
    let mut w = World::new();
    planned(&mut w, &[BEN.0], true, json!([]));
    let copy = w.one_of(BEN);
    w.change(
        &copy,
        "all",
        None,
        json!({"alerts": [{"minutesBefore": 5}]}),
    );
    let copy = w.one_of(BEN);
    w.change(&copy, "all", None, json!({"title": "Plans"}));
    assert_eq!(w.one_of(ANNA)["title"], "Plans");
    assert_eq!(w.one_of(ANNA)["alerts"], json!([{"minutesBefore": 45}]));
    assert_eq!(w.one_of(BEN)["alerts"], json!([{"minutesBefore": 5}]));
}

#[test]
fn a_guest_cannot_speak_for_others_or_touch_the_organizer() {
    let mut w = World::new();
    planned(&mut w, &[BEN.0, MIA.0], true, json!([]));
    let copy = w.one_of(BEN);
    let mut people = copy["participants"].clone();
    people["mia"]["participationStatus"] = json!("declined");
    people["mia"]["note"] = json!("never");
    people["mia"]["roles"] = json!(["optional"]);
    people["anna"]["roles"] = json!(["attendee"]);
    people["ben"]["roles"] = json!(["owner"]);
    people[CARA] = person("Cara", CARA, "owner");
    people[CARA]["participationStatus"] = json!("accepted");
    let done = w.change(&copy, "all", None, json!({"participants": people}));
    assert_eq!(done["notNotified"], json!([CARA]));
    assert!(w.sent().is_empty());

    let event = w.one_of(ANNA);
    assert_eq!(status(&event, "mia"), "accepted");
    assert_eq!(event["participants"]["mia"]["note"], Value::Null);
    assert_eq!(event["participants"]["mia"]["roles"], json!(["optional"]));
    assert_eq!(status(&event, CARA), "needs-action");
    assert_eq!(event["participants"][CARA]["roles"], json!(["attendee"]));
    assert_eq!(event["participants"]["anna"]["roles"], json!(["owner"]));

    let copy = w.one_of(BEN);
    w.change(&copy, "all", None, json!({"participants": {}}));
    let event = w.one_of(ANNA);
    let left: Vec<&String> = event["participants"].as_object().unwrap().keys().collect();
    assert_eq!(left, ["anna", "ben"]);
}

#[test]
fn a_guest_changes_a_series_from_one_date_on_and_takes_it_back() {
    let mut w = World::new();
    planned(&mut w, &[BEN.0, MIA.0], true, daily(5));
    let copy = w.one_of(BEN);
    let from = Some("2027-03-04T09:00:00");
    let done = w.change(&copy, "following", from, json!({"title": "Later"}));
    for who in [ANNA, BEN, MIA] {
        let all = w.all_of(who);
        let mut names = titles(&all);
        names.sort_unstable();
        assert_eq!(names, ["Later", "Planning"], "{}", who.0);
    }
    w.act(BEN);
    let Answer::Data(back) = w.undo(&done) else {
        panic!("not undone")
    };
    assert_eq!(titles(&w.all_of(ANNA)), ["Planning"]);
    assert_eq!(titles(&w.all_of(BEN)), ["Planning"]);
    let again = w.undo(&acloud::serde_json::from_str(&back).unwrap());
    assert!(matches!(again, Answer::Data(_)));
    assert_eq!(w.all_of(ANNA).len(), 2);
}

#[test]
fn a_guest_takes_two_changes_back_one_after_the_other() {
    let mut w = World::new();
    planned(&mut w, &[BEN.0], true, json!([]));
    let copy = w.one_of(BEN);
    let first = w.change(&copy, "all", None, json!({"title": "First"}));
    let copy = w.one_of(BEN);
    let second = w.change(&copy, "all", None, json!({"title": "Second"}));
    w.act(BEN);
    w.undo(&second);
    assert_eq!(w.one_of(ANNA)["title"], "First");
    w.act(BEN);
    w.undo(&first);
    assert_eq!(w.one_of(ANNA)["title"], "Planning");
}

#[test]
fn a_change_over_a_newer_one_is_refused() {
    let mut w = World::new();
    planned(&mut w, &[BEN.0], true, json!([]));
    let copy = w.one_of(BEN);
    let done = w.change(&copy, "all", None, json!({"title": "First"}));
    let mine = w.one_of(ANNA);
    w.change(&mine, "all", None, json!({"title": "Second"}));
    w.act(BEN);
    let input = json!({
        "calendarId": copy["calendarId"], "uid": copy["uid"], "scope": "all", "recurrenceId": null,
        "patch": {"title": "Third"}, "recurrenceRules": null, "moveTo": null,
        "expectedSequence": copy["sequence"]
    });
    assert_eq!(w.call(Method::Put, "/events", &input)["status"], "stale");
    let undone = json!({"changeId": done["changeId"]});
    assert_eq!(
        w.call(Method::Post, "/events/undo", &undone)["status"],
        "stale"
    );
    assert_eq!(w.one_of(ANNA)["title"], "Second");
}

#[test]
fn a_guest_puts_the_event_into_another_calendar_and_moves_it_in_one_save() {
    let mut w = World::new();
    planned(&mut w, &[BEN.0], true, json!([]));
    let copy = w.one_of(BEN);
    let new = json!({"name": "Travel", "color": "#33691e"});
    let travel = w.call(Method::Post, "/calendars", &new)["id"].clone();
    let input = json!({
        "calendarId": copy["calendarId"], "uid": copy["uid"], "scope": "all", "recurrenceId": null,
        "patch": {"start": "2027-03-02T11:00:00"}, "recurrenceRules": null, "moveTo": travel,
        "expectedSequence": copy["sequence"]
    });

    let done = w.call(Method::Put, "/events", &input);

    let mine = w.one_of(BEN);
    assert_eq!(
        (&mine["calendarId"], &mine["start"]),
        (&travel, &json!("2027-03-02T11:00:00"))
    );
    assert_eq!(w.all_of(BEN).len(), 1);
    assert_eq!(w.one_of(ANNA)["start"], "2027-03-02T11:00:00");
    w.act(BEN);
    assert!(matches!(w.undo(&done), Answer::Data(_)));
    let mine = w.one_of(BEN);
    assert_eq!(
        (&mine["calendarId"], &mine["start"]),
        (&copy["calendarId"], &copy["start"])
    );
    assert_eq!(w.all_of(BEN).len(), 1);
    assert_eq!(w.one_of(ANNA)["start"], copy["start"]);
}

#[test]
fn a_first_calendar_made_by_an_invitation_takes_the_name_its_owner_reads() {
    let mut w = World::new();
    let own = w.own();
    let wanted = with_guests(&mut w, "Planning", &[BEN.0]);
    w.create(&own, wanted, json!([]));

    w.act(BEN);
    w.app.set_language("de");
    let calendars = w.read("/calendars");

    let names: Vec<&str> = calendars
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["isDefault"] == true)
        .map(|one| one["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Persönlich"]);
    assert_eq!(w.all_of(BEN).len(), 1);
}
