use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

const MARCH: i64 = 1_803_859_200;
const APRIL: i64 = 1_806_537_600;

fn rename(w: &mut World, event: &Value) -> Answer {
    let input = json!({
        "calendarId": event["calendarId"], "uid": event["uid"], "scope": "all",
        "recurrenceId": null, "patch": {"title": "Taken over"}, "recurrenceRules": null,
        "moveTo": null, "expectedSequence": event["sequence"]
    });
    w.visit(Method::Put, "/events", &input)
}

#[test]
fn nobody_reaches_the_calendar_of_somebody_else() {
    let mut w = World::new();
    let own = w.own();
    let made = w.create(&own, fields("Secret", "2027-03-02T09:00:00"), json!([]));
    w.act(BEN);

    assert!(w.events(MARCH, APRIL).is_empty());
    assert!(!matches!(rename(&mut w, &made), Answer::Data(_)));
    let one = format!("/calendars/{own}");
    for (method, address) in [
        (Method::Delete, one.clone()),
        (Method::Get, format!("{one}/shares")),
    ] {
        let answer = w.visit(method, &address, &json!({}));
        let refused = matches!(
            answer,
            Answer::NotFound | Answer::Denied | Answer::Invalid(_)
        );
        assert!(refused, "{address}: {answer:?}");
    }
    assert!(w.refused(Method::Post, "/exports", &json!({"calendar": own})));
    w.act(ANNA);
    let begun = w.call(Method::Post, "/exports", &json!({"calendar": own}));
    let file = format!("/exports/{}", begun["id"]);
    w.act(BEN);
    assert!(!matches!(
        w.visit(Method::Get, &file, &json!({})),
        Answer::Page(_)
    ));
    w.act(ANNA);
    assert_eq!(w.events(MARCH, APRIL)[0]["title"], "Secret");
}

#[test]
fn a_shared_calendar_is_changed_only_with_the_right_and_only_while_shared() {
    let mut w = World::new();
    let own = w.own();
    let made = w.create(&own, fields("Plan", "2027-03-02T09:00:00"), json!([]));
    w.share(&own, "view");
    w.act(BEN);
    assert_eq!(w.events(MARCH, APRIL)[0]["title"], "Plan");
    assert!(!matches!(rename(&mut w, &made), Answer::Data(_)));

    w.act(ANNA);
    let shares = w.share(&own, "edit");
    w.act(BEN);
    assert!(matches!(rename(&mut w, &made), Answer::Data(_)));

    w.act(ANNA);
    let id = shares[0]["id"].as_str().unwrap();
    w.call(
        Method::Delete,
        &format!("/calendars/{own}/shares/{id}"),
        &json!({}),
    );
    w.act(BEN);
    assert!(w.events(MARCH, APRIL).is_empty());
}

#[test]
fn whoever_sees_only_free_and_busy_learns_no_titles() {
    let mut w = World::new();
    let own = w.own();
    w.create(&own, fields("Surprise", "2027-03-02T09:00:00"), json!([]));
    w.share(&own, "busy");
    w.act(BEN);

    let seen = Value::from(w.events(MARCH, APRIL)).to_string();
    let found = w.read("/search?q=Surprise");
    let exported = w.visit(Method::Post, "/exports", &json!({"calendar": own}));

    assert!(!seen.contains("Surprise"), "{seen}");
    assert!(!found.to_string().contains("Surprise"), "{found}");
    assert!(!matches!(exported, Answer::Data(_)), "{exported:?}");
}

#[test]
fn whoever_sees_only_free_and_busy_sees_the_times_and_nothing_else() {
    let mut w = World::new();
    let own = w.own();
    let mut meeting = with_guests(&mut w, "Surprise", &["carl@example.org"]);
    meeting["location"] = json!("Room 5");
    meeting["description"] = json!("Do not tell");
    w.create(&own, meeting, json!([]));
    w.share(&own, "busy");
    w.act(BEN);

    let on_the_page = Value::from(w.events(MARCH, APRIL));
    let listed = w.page("/")["calendars"].clone();
    let asked = w.read(&format!("/busy?people={}&from={MARCH}&to={APRIL}", ANNA.0));
    let searched: Vec<Value> = ["Surprise", "Room", "tell", "carl"]
        .iter()
        .map(|word| w.read(&format!("/search?q={word}")))
        .collect();

    assert_eq!(
        on_the_page.as_array().map(Vec::len),
        Some(1),
        "{on_the_page}"
    );
    assert_eq!(
        on_the_page[0]["start"], "2027-03-02T09:00:00",
        "{on_the_page}"
    );
    assert!(listed.to_string().contains(&own), "{listed}");
    assert_eq!(asked[0]["visible"], true, "{asked}");
    assert_eq!(
        asked[0]["intervals"].as_array().map(Vec::len),
        Some(1),
        "{asked}"
    );
    let all = format!(
        "{on_the_page}{listed}{asked}{}",
        Value::from(searched.clone())
    );
    for word in ["Surprise", "Room 5", "Do not tell", "carl"] {
        assert!(!all.contains(word), "{word}: {all}");
    }
    assert!(
        searched.iter().all(|found| found == &json!([])),
        "{searched:?}"
    );
}

#[test]
fn a_person_is_new_until_the_first_event() {
    let mut w = World::new();
    assert_eq!(w.page("/")["me"]["isNew"], true);
    let own = w.own();
    w.create(&own, fields("First", "2027-03-02T09:00:00"), json!([]));
    assert_eq!(w.page("/")["me"]["isNew"], false);
}

#[test]
fn an_invitation_to_the_own_mail_address_is_known_as_the_own() {
    let mut w = World::new();
    let addresses = w.page("/")["me"]["addresses"].clone();
    assert_eq!(addresses, json!(["anna", "anna@example.org"]));
}

#[test]
fn the_undo_of_somebody_else_is_not_found() {
    let mut w = World::new();
    let own = w.own();
    let made = w.create(&own, fields("Plan", "2027-03-02T09:00:00"), json!([]));
    let moved = w.change(&made, "all", None, json!({"title": "Moved"}));
    w.act(BEN);
    assert!(matches!(w.undo(&moved), Answer::NotFound));
}

#[test]
fn a_guest_is_found_invited_and_answers() {
    let mut w = World::new();
    let own = w.own();
    let me = w.page("/")["me"].clone();
    let ben = w.read("/people?q=ben")[0].clone();
    assert_eq!(ben["id"], BEN.0);
    let person = |name: &Value, email: &Value, role: &str, answer: &str| json!({"name": name, "email": email, "roles": [role], "participationStatus": answer, "kind": "individual"});
    let mut meeting = fields("Planning", "2027-03-02T09:00:00");
    meeting["participants"] = json!({
        "me": person(&me["name"], &me["addresses"][0], "owner", "accepted"),
        "ben": person(&ben["name"], &ben["address"], "attendee", "needs-action"),
    });
    let made = w.create(&own, meeting, json!([]));
    let emails: Vec<&Value> = made["participants"]
        .as_object()
        .unwrap()
        .values()
        .map(|one| &one["email"])
        .collect();
    assert!(emails.contains(&&ben["address"]), "{emails:?}");

    w.act(BEN);
    let theirs = w.events(1_803_859_200, 1_806_537_600)[0].clone();
    assert_eq!(theirs["uid"], made["uid"]);
    assert_ne!(theirs["calendarId"], own);
    let reply =
        json!({"calendarId": theirs["calendarId"], "uid": made["uid"], "status": "accepted"});
    assert_eq!(
        w.call(Method::Post, "/events/answer", &reply)["status"],
        "done"
    );
}

#[test]
fn hidden_calendars_and_settings_belong_to_one_person() {
    let mut w = World::new();
    let own = w.own();
    w.call(
        Method::Put,
        &format!("/calendars/{own}/shown"),
        &json!({"shown": false}),
    );
    let settings = w.page("/")["settings"].clone();
    let mut wanted = settings.clone();
    wanted["weekStart"] = json!(7);
    w.call(Method::Put, "/settings", &wanted);

    let mine = w.page("/");
    assert_eq!(mine["calendars"][0]["isVisible"], false);
    assert_eq!(mine["settings"]["weekStart"], 7);
    w.act(BEN);
    let theirs = w.page("/");
    assert_eq!(theirs["calendars"][0]["isVisible"], true);
    assert_eq!(theirs["settings"], settings);
}

#[test]
fn a_shared_calendar_has_a_colour_of_its_own_that_never_reaches_the_owner() {
    let mut w = World::new();
    let own = w.own();
    w.share(&own, "manage");
    let before = w.read("/calendars")[0].clone();
    w.act(BEN);

    let all = w.read("/calendars");
    let shown = all.as_array().unwrap();
    let theirs = shown.iter().find(|one| one["id"] == own).unwrap();
    let mine = shown.iter().find(|one| one["id"] != own).unwrap();
    assert_ne!(theirs["color"], mine["color"]);
    let same = json!({"name": theirs["name"], "color": theirs["color"]});
    w.call(Method::Put, &format!("/calendars/{own}"), &same);

    w.act(ANNA);
    let after = w.read("/calendars")[0].clone();
    assert_eq!(
        (&after["name"], &after["color"]),
        (&before["name"], &before["color"])
    );
}

fn colour_of(w: &mut World, id: &str) -> Value {
    let all = w.read("/calendars");
    let shown = all.as_array().unwrap();
    shown.iter().find(|one| one["id"] == id).unwrap()["color"].clone()
}

#[test]
fn a_colour_once_shown_stays_when_a_new_calendar_takes_it() {
    let mut w = World::new();
    let annas = w.own();
    w.share(&annas, "view");
    w.act(BEN);
    let before = colour_of(&mut w, &annas);

    let band = json!({"name": "Band", "color": before});
    w.call(Method::Post, "/calendars", &band);
    assert_eq!(colour_of(&mut w, &annas), before);

    w.act(ANNA);
    let red = json!({"name": "Personal", "color": "#d4544e"});
    w.call(Method::Put, &format!("/calendars/{annas}"), &red);
    w.act(BEN);
    assert_eq!(colour_of(&mut w, &annas), before);
}

#[test]
fn whoever_only_looks_chooses_the_colour_for_themselves() {
    let mut w = World::new();
    let annas = w.own();
    w.share(&annas, "view");
    let hers = colour_of(&mut w, &annas);
    w.act(BEN);
    let shown = w.read("/calendars");
    let name = shown
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["id"] == annas)
        .unwrap()["name"]
        .clone();

    let path = format!("/calendars/{annas}");
    let pink = json!({"name": name, "color": "#c65a8c"});
    assert_eq!(w.call(Method::Put, &path, &pink)["color"], "#c65a8c");
    assert_eq!(colour_of(&mut w, &annas), "#c65a8c");
    assert!(w.refused(
        Method::Put,
        &path,
        &json!({"name": "Mine now", "color": "#c65a8c"})
    ));

    w.act(ANNA);
    assert_eq!(colour_of(&mut w, &annas), hers);
}

#[test]
fn one_answer_holds_all_calendars_each_with_its_own_rights() {
    let mut w = World::new();
    let secret = |name: &str| {
        format!(
            "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:{name}\r\nDTSTAMP:20270101T000000Z\r\nDTSTART:20270302T090000Z\r\nDTEND:20270302T100000Z\r\nSUMMARY:{name}\r\nCLASS:PRIVATE\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
        )
    };
    let own = w.own();
    let import = |id: &str| format!("/calendars/{id}/import");
    w.call(
        Method::Post,
        &import(&own),
        &json!({"text": secret("Annas secret")}),
    );
    w.create(&own, fields("Open plan", "2027-03-02T11:00:00"), json!([]));
    w.share(&own, "view");
    w.act(BEN);
    let bens = w.own();
    w.call(
        Method::Post,
        &import(&bens),
        &json!({"text": secret("Bens secret")}),
    );

    let seen = Value::from(w.events(MARCH, APRIL)).to_string();

    assert!(seen.contains("Open plan"), "{seen}");
    assert!(seen.contains("Bens secret"), "{seen}");
    assert!(!seen.contains("Annas secret"), "{seen}");
}

fn add_to_list(w: &mut World, calendar: &str, shown: bool) {
    let path = format!("/calendars/{calendar}/listed");
    w.call(Method::Put, &path, &json!({ "shown": shown }));
}

#[test]
fn a_calendar_for_everyone_is_offered_and_stands_only_in_the_lists_that_took_it() {
    let mut w = World::new();
    let own = w.own();
    let path = format!("/calendars/{own}/shares");
    let count = |w: &mut World| w.read("/calendars").as_array().unwrap().len();
    let share = |w: &mut World, id: &str, kind: &str| {
        let wanted = json!({"id": id, "kind": kind, "role": "view"});
        w.call(Method::Put, &path, &wanted)
    };
    w.act(BEN);
    assert_eq!(w.read("/offers"), json!([]));
    let refused = w.visit(
        Method::Put,
        &format!("/calendars/{own}/listed"),
        &json!({"shown": true}),
    );
    assert!(!matches!(refused, Answer::Done), "{refused:?}");

    w.act(ANNA);
    share(&mut w, BEN.0, "user");
    share(&mut w, "", "everyone");
    w.act(BEN);
    assert_eq!(count(&mut w), 2, "who had it before keeps it");
    let offers = w.read("/offers");
    assert_eq!(
        (&offers[0]["id"], &offers[0]["isListed"]),
        (&json!(own), &json!(true))
    );

    w.act(MIA);
    assert_eq!(count(&mut w), 1);
    assert_eq!(w.read("/offers")[0]["isListed"], json!(false));
    add_to_list(&mut w, &own, true);
    assert_eq!(count(&mut w), 2);
    w.call(Method::Post, &format!("/calendars/{own}/leave"), &json!({}));
    assert_eq!(count(&mut w), 1);

    w.act(ANNA);
    assert_eq!(w.read("/offers"), json!([]), "ones own is no offer");
    share(&mut w, MIA.0, "user");
    w.act(MIA);
    assert_eq!(count(&mut w), 2, "whoever is named gets it into the list");
}

#[test]
fn a_calendar_is_shared_with_everyone_and_taken_back() {
    let mut w = World::new();
    let own = w.own();
    w.create(&own, fields("Surprise", "2027-03-02T09:00:00"), json!([]));
    let path = format!("/calendars/{own}/shares");
    let has = |w: &mut World| {
        let all = w.read("/calendars");
        all.as_array().unwrap().iter().any(|one| one["id"] == *own)
    };
    let ask = |role: &str| json!({"id": "", "kind": "everyone", "role": role});
    let refused = w.visit(Method::Put, &path, &ask("manage"));
    assert!(!matches!(refused, Answer::Data(_)), "{refused:?}");

    let shares = w.call(Method::Put, &path, &ask("busy"));
    assert_eq!(
        (&shares[0]["kind"], &shares[0]["role"]),
        (&json!("everyone"), &json!("busy"))
    );
    w.act(MIA);
    assert!(!has(&mut w));
    add_to_list(&mut w, &own, true);
    let seen = Value::from(w.events(MARCH, APRIL)).to_string();
    assert!(!seen.contains("Surprise"), "{seen}");
    assert!(has(&mut w));

    w.act(ANNA);
    let shares = w.call(Method::Put, &path, &ask("view"));
    assert_eq!(shares.as_array().unwrap().len(), 1);
    w.act(BEN);
    assert!(w.events(MARCH, APRIL).is_empty());
    add_to_list(&mut w, &own, true);
    assert!(
        Value::from(w.events(MARCH, APRIL))
            .to_string()
            .contains("Surprise")
    );

    w.act(ANNA);
    let share = shares[0]["id"].as_str().unwrap();
    w.call(Method::Delete, &format!("{path}/{share}"), &json!({}));
    w.act(BEN);
    assert!(w.events(MARCH, APRIL).is_empty());
    assert!(!has(&mut w));
}

#[test]
fn the_meeting_asked_about_does_not_count_as_taken_not_even_between_others() {
    let mut w = World::new();
    w.act(BEN);
    let theirs = w.own();
    w.share_with(ANNA.0, &theirs, "busy");
    for start in ["2027-03-02T08:00:00", "2027-03-02T10:00:00"] {
        let mut maybe = fields("Maybe", start);
        maybe["status"] = json!("tentative");
        w.create(&theirs, maybe, json!([]));
    }
    w.act(ANNA);
    let own = w.own();
    let mut meeting = with_guests(&mut w, "Talk", &[BEN.0]);
    meeting["start"] = json!("2027-03-02T09:00:00");
    let made = w.create(&own, meeting, json!([]));
    let at = 1_803_974_400;
    let mut spans = |more: &str| {
        let found = w.read(&format!("/busy?people=ben&from={MARCH}&to={APRIL}{more}"));
        let spans = found[0]["intervals"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let hours = |span: &Value| {
            let of = |edge: &str| (span[edge].as_i64().unwrap_or_default() / 1000 - at) / 3600;
            (of("startMs"), of("endMs"))
        };
        spans.iter().map(hours).collect::<Vec<_>>()
    };
    let id = made["id"].as_str().unwrap_or_default().to_owned();
    let uid = made["uid"].as_str().unwrap_or_default().to_owned();

    assert_eq!(spans(""), [(-1, 2)]);
    assert_eq!(spans(&format!("&event={id}&at={at}")), [(-1, 0), (1, 2)]);
    assert_eq!(spans(&format!("&event={id}&at={}", at + 60)), [(-1, 2)]);
    assert_eq!(spans(&format!("&event={theirs}/{uid}&at={at}")), [(-1, 2)]);
    assert_eq!(spans(&format!("&event=nothing&at={at}")), [(-1, 2)]);
}
