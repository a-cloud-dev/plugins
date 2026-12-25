use crate::common::*;
use acloud::Result;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::json;
use calendar::api::dates::{self, Dated, Planned, Repeat};

const MARCH: i64 = 1_803_859_200;
const APRIL: i64 = 1_806_537_600;
const NINE: i64 = 1_803_978_000;
const HOUR: i64 = 3600;
const CHAT: &str = "chat";

fn meeting(key: &str) -> Planned {
    Planned {
        key: key.to_owned(),
        title: "Planning".to_owned(),
        text: "What comes next".to_owned(),
        place: "https://cloud.example/call/7".to_owned(),
        time_zone: "UTC".to_owned(),
        start: "2027-03-02T09:00:00".to_owned(),
        end: "2027-03-02T10:00:00".to_owned(),
        repeat: Repeat::Never,
        guests: vec![BEN.0.to_owned()],
    }
}

impl World {
    fn plan(&mut self, app: &str, wanted: Planned) -> Result<()> {
        self.app.called_by(app);
        self.app.run(|| dates::plan(app.to_owned(), wanted))
    }

    fn cancel(&mut self, app: &str, key: &str) -> Result<bool> {
        self.app.called_by(app);
        self.app
            .run(|| dates::cancel(app.to_owned(), key.to_owned()))
    }

    fn dates(&mut self, app: &str) -> Vec<Dated> {
        self.app.called_by(app);
        self.app
            .run(|| dates::between(app.to_owned(), MARCH, APRIL))
            .unwrap()
    }
}

#[test]
fn a_meeting_of_another_app_stands_in_the_calendar() {
    let mut w = World::new();
    w.plan(CHAT, meeting("m1")).unwrap();

    let shown = w.events(MARCH, APRIL)[0].clone();
    assert_eq!(shown["title"], "Planning");
    assert_eq!(shown["description"], "What comes next");
    assert_eq!(shown["participants"].as_object().unwrap().len(), 2);
    assert_eq!(shown["alerts"][0]["minutesBefore"], 30);

    let found = w.dates(CHAT);
    let one = &found[0];
    assert_eq!((found.len(), one.start, one.end), (1, NINE, NINE + HOUR));
    assert_eq!(one.key.as_deref(), Some("m1"));
    assert_eq!(one.place, "https://cloud.example/call/7");
    let mut names: Vec<&str> = one.guests.iter().map(|one| one.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, [ANNA.1, BEN.1]);
}

#[test]
fn the_same_key_again_changes_the_meeting_and_keeps_what_the_person_set() {
    let mut w = World::new();
    w.plan(CHAT, meeting("m1")).unwrap();
    let first = w.events(MARCH, APRIL)[0].clone();
    w.change(&first, "all", None, json!({"color": "#3d9a5b"}));
    let coloured = w.events(MARCH, APRIL)[0].clone();

    w.plan(CHAT, meeting("m1")).unwrap();
    assert_eq!(w.events(MARCH, APRIL), [coloured]);

    let mut later = meeting("m1");
    later.title = "Planning, later".to_owned();
    later.start = "2027-03-02T10:00:00".to_owned();
    later.end = "2027-03-02T10:30:00".to_owned();
    later.guests.push(MIA.0.to_owned());
    w.plan(CHAT, later).unwrap();

    let all = w.events(MARCH, APRIL);
    assert_eq!(
        (all.len(), &all[0]["title"]),
        (1, &json!("Planning, later"))
    );
    assert_eq!(all[0]["duration"], "PT30M");
    assert_eq!(all[0]["color"], "#3d9a5b");
    assert_eq!(all[0]["participants"].as_object().unwrap().len(), 3);
}

#[test]
fn an_app_neither_sees_nor_touches_the_keys_of_another() {
    let mut w = World::new();
    w.plan(CHAT, meeting("m1")).unwrap();

    assert!(!w.cancel("projects", "m1").unwrap());
    let seen = w.dates("projects");
    assert_eq!((seen.len(), seen[0].key.as_deref()), (1, None));
    w.plan("projects", meeting("m1")).unwrap();
    assert_eq!(w.dates(CHAT).len(), 2);

    assert!(w.cancel(CHAT, "m1").unwrap());
    assert!(!w.cancel(CHAT, "m1").unwrap());
    assert_eq!(w.dates("projects")[0].key.as_deref(), Some("m1"));
}

#[test]
fn a_meeting_is_found_where_the_person_has_moved_it() {
    let mut w = World::new();
    let wanted = json!({"name": "Club", "color": "#3d9a5b"});
    let club = w.call(Method::Post, "/calendars", &wanted)["id"].clone();
    w.plan(CHAT, meeting("m1")).unwrap();
    let made = w.events(MARCH, APRIL)[0].clone();
    let moving = json!({
        "calendarId": made["calendarId"], "uid": made["uid"], "scope": "all",
        "recurrenceId": null, "patch": {}, "recurrenceRules": null,
        "moveTo": club, "expectedSequence": made["sequence"]
    });
    w.call(Method::Put, "/events", &moving);

    let mut wanted = meeting("m1");
    wanted.title = "Renamed".to_owned();
    w.plan(CHAT, wanted).unwrap();

    let all = w.events(MARCH, APRIL);
    assert_eq!((all.len(), &all[0]["title"]), (1, &json!("Renamed")));
    assert_eq!(all[0]["calendarId"], club);
    assert!(w.cancel(CHAT, "m1").unwrap());
}

#[test]
fn a_rhythm_is_kept_changed_and_ended() {
    let mut w = World::new();
    let rules = |w: &mut World| w.events(MARCH, APRIL)[0]["recurrenceRules"].clone();
    for (repeat, frequency) in [
        (Repeat::Daily, "daily"),
        (Repeat::Workdays, "weekly"),
        (Repeat::Weekly, "weekly"),
        (Repeat::Monthly, "monthly"),
    ] {
        let mut wanted = meeting("m1");
        wanted.repeat = repeat;
        w.plan(CHAT, wanted).unwrap();
        assert_eq!(rules(&mut w)[0]["frequency"], frequency);
    }
    w.plan(CHAT, meeting("m1")).unwrap();
    assert_eq!(rules(&mut w), json!([]));
}

#[test]
fn whoever_only_sees_free_and_busy_gives_no_titles_to_other_apps() {
    let mut w = World::new();
    let own = w.own();
    w.create(&own, fields("Surprise", "2027-03-02T09:00:00"), json!([]));
    w.share(&own, "busy");
    w.act(BEN);

    let seen = w.dates(CHAT);

    assert!(seen.iter().all(|one| !one.title.contains("Surprise")));
}

#[test]
fn a_guest_neither_changes_nor_cancels_the_meeting_of_somebody_else() {
    let mut w = World::new();
    let own = w.own();
    w.plan(CHAT, meeting("m1")).unwrap();
    w.share(&own, "edit");
    w.act(BEN);

    assert_eq!(w.dates(CHAT)[0].key.as_deref(), Some("m1"));
    assert!(w.cancel(CHAT, "m1").is_err());
    assert!(w.plan(CHAT, meeting("m1")).is_err());

    w.act(ANNA);
    assert_eq!(w.dates(CHAT).len(), 1);
}

#[test]
fn a_meeting_that_also_stands_in_a_shared_calendar_is_told_once() {
    let mut w = World::new();
    w.act(BEN);
    let theirs = w.own();
    w.plan(CHAT, meeting("m1")).unwrap();
    w.share_with(ANNA.0, &theirs, "view");
    w.act(ANNA);
    let own = w.own();
    w.plan(CHAT, meeting("m1")).unwrap();
    let seen = w.dates(CHAT);
    assert_eq!((seen.len(), &seen[0].calendar), (1, &own));
}

#[test]
fn a_cancelled_event_and_a_strange_wish_are_left_out() {
    let mut w = World::new();
    let own = w.own();
    let mut off = fields("Off", "2027-03-02T09:00:00");
    off["status"] = json!("cancelled");
    w.create(&own, off, json!([]));
    assert!(w.dates(CHAT).is_empty());

    let wrong: [fn(&mut Planned); 5] = [
        |one| one.key = "a@b".to_owned(),
        |one| one.end = one.start.clone(),
        |one| one.start = "tomorrow".to_owned(),
        |one| one.time_zone = "Moon/Base".to_owned(),
        |one| one.guests = vec!["nobody".to_owned()],
    ];
    for spoil in wrong {
        let mut wanted = meeting("m1");
        spoil(&mut wanted);
        assert!(w.plan(CHAT, wanted).is_err());
    }
    assert!(w.plan("Chat App", meeting("m1")).is_err());
    assert_eq!(w.events(MARCH, APRIL).len(), 1);
}

#[test]
fn others_hear_that_dates_changed() {
    let mut w = World::new();
    let own = w.own();
    w.changed_on_a_phone();

    let told = format!("{:?}", w.app.stand_ins().events);
    assert!(
        told.contains("dates-changed") && told.contains(&own),
        "{told}"
    );
    let read = w.app.run(dates::calendars).unwrap();
    assert_eq!(read, [own]);
    assert!(matches!(
        w.visit(Method::Get, "/", &json!({})),
        Answer::Page(_)
    ));
}

#[test]
fn other_apps_see_when_somebody_is_taken_and_never_with_what() {
    let mut w = World::new();
    let own = w.own();
    w.create(&own, fields("Dentist", "2027-03-02T09:00:00"), json!([]));
    let ask = |w: &mut World| {
        let people = vec![ANNA.0.to_owned(), BEN.0.to_owned()];
        w.app.run(|| dates::busy(people, MARCH, APRIL)).unwrap()
    };
    w.act(BEN);
    w.own();
    let hidden = ask(&mut w);
    assert_eq!((&*hidden[0].person, &*hidden[1].person), (ANNA.0, BEN.0));
    assert!(!hidden[0].is_visible && hidden[0].taken.is_empty());
    assert!(hidden[1].is_visible);

    w.act(ANNA);
    w.share(&own, "busy");
    w.act(BEN);
    let shown = ask(&mut w);
    assert!(shown[0].is_visible);
    assert_eq!(shown[0].taken.len(), 1);
    assert_eq!(shown[0].taken[0].end - shown[0].taken[0].start, 3600);
    assert!(!shown[0].taken[0].is_tentative);
}

#[test]
fn an_app_that_gives_the_name_of_another_one_is_refused() {
    let mut w = World::new();
    w.plan(CHAT, meeting("m1")).unwrap();
    for caller in ["projects", ""] {
        w.app.called_by(caller);
        let app = || CHAT.to_owned();
        let read = w.app.run(|| dates::meeting(app(), "m1".to_owned()));
        let ended = w.app.run(|| dates::cancel(app(), "m1".to_owned()));
        let planned = w.app.run(|| dates::plan(app(), meeting("m2")));
        let listed = w.app.run(|| dates::between(app(), MARCH, APRIL));
        assert!(read.is_err() && ended.is_err() && planned.is_err() && listed.is_err());
    }
    assert_eq!(w.dates(CHAT).len(), 1);
}
