use crate::common::*;
use acloud::Subject;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::json;

#[test]
fn an_open_page_hears_of_changes_made_on_a_phone() {
    let mut w = World::new();
    let own = w.own();
    let about = Subject::new("calendar", &own);
    let Answer::Page(screen) = w.visit(Method::Get, "/", &json!({})) else {
        panic!("no page");
    };
    assert!(screen.watch.iter().any(|watch| watch.about == about));

    w.app.stand_ins().changes.clear();
    w.changed_on_a_phone();

    assert!(w.app.stand_ins().changes.contains(&about));
}

#[test]
fn whoever_gets_or_loses_a_calendar_sees_it_on_the_open_page() {
    let mut w = World::new();
    let own = w.own();
    let theirs = Subject::new("calendars", BEN.0);
    w.act(BEN);
    let Answer::Page(screen) = w.visit(Method::Get, "/", &json!({})) else {
        panic!("no page");
    };
    assert!(screen.watch.iter().any(|watch| watch.about == theirs));
    w.act(ANNA);
    let shares = format!("/calendars/{own}/shares");
    let wanted = json!({"id": BEN.0, "kind": "user", "role": "view"});

    let held = w.call(Method::Put, &shares, &wanted);
    assert_eq!(w.app.stand_ins().changes, std::slice::from_ref(&theirs));

    let share = held[0]["id"].as_str().unwrap();
    w.call(Method::Delete, &format!("{shares}/{share}"), &json!({}));
    assert_eq!(w.app.stand_ins().changes, [theirs.clone(), theirs]);
}

#[test]
fn a_page_with_many_calendars_opens_and_hears_of_each_of_them() {
    const MOST_THE_PLATFORM_TAKES: usize = 20;
    let mut w = World::new();
    for at in 0..40 {
        let wanted = json!({"name": format!("Course {at}"), "color": "#0b8043"});
        w.call(Method::Post, "/calendars", &wanted);
    }
    let Answer::Page(screen) = w.visit(Method::Get, "/", &json!({})) else {
        panic!("no page");
    };
    assert!(screen.watch.len() <= MOST_THE_PLATFORM_TAKES);

    w.app.stand_ins().changes.clear();
    w.changed_on_a_phone();

    let told = w.app.stand_ins().changes.clone();
    assert!(screen.watch.iter().any(|one| told.contains(&one.about)));
}
