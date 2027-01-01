use crate::kit::{Wiki, is_refused, paragraph, text};
use acloud::db::statement;
use acloud::events::platform;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use wiki::rooms::Room;

#[path = "../../../kit/marked.rs"]
mod marked;

fn start() -> (Wiki, i64) {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "edit");
    wiki.grant("TEAM", "user", "3", "view");
    let page = wiki.page(space, None, "Plan", "x");
    (wiki, page)
}

fn enter(wiki: &mut Wiki, page: i64) -> i64 {
    let room = &wiki.props(&format!("/pages/{page}/edit"))["room"];
    room.as_i64().expect("a room")
}

fn write(wiki: &mut Wiki, page: i64, room: i64, (person, words): (&str, &str)) -> Answer {
    wiki.app
        .stand_ins()
        .page_stored(&Room::item(room), person, words);
    let input = json!({"room": room, "doc": text(words)});
    wiki.put(&format!("/pages/{page}/room"), input)
}

fn publish(wiki: &mut Wiki, page: i64, room: i64, reach: Option<i64>) -> Answer {
    let input = json!({"room": room, "reach": reach});
    wiki.post(&format!("/pages/{page}/room/publish"), input)
}

fn may_enter(wiki: &mut Wiki, room: i64) -> bool {
    wiki.app.run(|| Room::item(room).live().read()).is_ok()
}

fn shown(wiki: &mut Wiki, page: i64) -> Value {
    wiki.props(&format!("/pages/{page}"))
}

fn draft(wiki: &mut Wiki, page: i64) -> Value {
    wiki.props(&format!("/pages/{page}/edit"))["draft"].clone()
}

#[test]
fn a_page_has_one_draft_that_everybody_writes_and_anybody_publishes() {
    let (mut wiki, page) = start();
    let room = enter(&mut wiki, page);
    assert_eq!(enter(wiki.ben(), page), room);
    let saved = write(&mut wiki, page, room, ("2", "by ben"));
    assert!(matches!(saved, Answer::Data(_)));
    assert_eq!(draft(wiki.ada(), page)["doc"], text("by ben"));
    let title = json!({"room": room, "title": "Better plan"});
    wiki.put(&format!("/pages/{page}/room"), title);
    assert_eq!(draft(wiki.ben(), page)["title"], "Better plan");
    assert_eq!(shown(&mut wiki, page)["page"]["title"], "Plan");
    assert_eq!(
        publish(&mut wiki, page, room, None),
        Answer::Redirect(format!("/pages/{page}"))
    );
    let after = shown(&mut wiki, page);
    assert_eq!(after["doc"], text("by ben"));
    assert_eq!(after["page"]["title"], "Better plan");
    assert_eq!(after["page"]["draft"], false);
    let latest = wiki.props(&format!("/pages/{page}/history"))["versions"][0].clone();
    assert_eq!(latest["author"]["name"], "Ben Cole");
    assert_eq!(latest["with"][0]["name"], "Ada Berg");
    assert_eq!(enter(wiki.ada(), page), room);
}

#[test]
fn whoever_only_looks_into_the_text_leaves_no_draft_behind() {
    let (mut wiki, page) = start();
    let room = enter(&mut wiki, page);
    let mut same = text("x");
    same["content"][0]["attrs"] = json!({"id": "n_1", "align": null});
    let stored = Room::item(room);
    wiki.app.stand_ins().page_stored(&stored, "1", "x");
    let path = format!("/pages/{page}/room");
    let saved = wiki.put(&path, json!({"room": room, "doc": same, "title": "Plan"}));
    assert!(matches!(saved, Answer::Data(_)));
    wiki.post(&format!("{path}/leave"), json!({"room": room}));
    assert_eq!(shown(&mut wiki, page)["page"]["draft"], false);
    assert!(!may_enter(&mut wiki, room));
    let room = enter(&mut wiki, page);
    write(&mut wiki, page, room, ("1", "xy"));
    write(&mut wiki, page, room, ("1", "x"));
    assert_eq!(draft(&mut wiki, page)["doc"], text("x"));
}

#[test]
fn a_person_who_is_removed_leaves_the_drafts_and_touches_no_other() {
    let (mut wiki, page) = start();
    let space = wiki.space("quay", json!({}));
    let other = wiki.page(space, None, "Alone", "x");
    let room = enter(&mut wiki, page);
    enter(wiki.ben(), page);
    write(&mut wiki, page, room, ("2", "by ben"));
    let alone = enter(wiki.ada(), other);
    write(&mut wiki, other, alone, ("1", "by ada"));
    let rows = |wiki: &mut Wiki| -> Vec<(i64, i64, String)> {
        let all = "SELECT page, xmin::text::bigint, writers::text FROM draft ORDER BY page";
        wiki.app.run(|| statement(all).rows()).unwrap()
    };
    let before = rows(&mut wiki);
    wiki.app.deliver(platform::PERSON_REMOVED, "2").unwrap();
    let after = rows(&mut wiki);
    assert_eq!(before.len(), 2);
    assert!(before[0].2.contains("\"2\""), "{before:?}");
    assert!(!after[0].2.contains("\"2\""), "{after:?}");
    assert_eq!(before[1], after[1]);
}

#[test]
fn only_the_page_that_stored_the_text_last_saves_it() {
    let (mut wiki, page) = start();
    let room = enter(&mut wiki, page);
    enter(wiki.ben(), page);
    write(&mut wiki, page, room, ("2", "newer"));
    let late = json!({"room": room, "doc": text("older")});
    wiki.ada().put(&format!("/pages/{page}/room"), late.clone());
    assert_eq!(draft(&mut wiki, page)["doc"], text("newer"));
    wiki.ben().put(&format!("/pages/{page}/room"), late);
    assert_eq!(draft(&mut wiki, page)["doc"], text("newer"));
}

#[test]
fn publishing_waits_for_words_that_are_not_saved_yet() {
    let (mut wiki, page) = start();
    let room = enter(&mut wiki, page);
    write(&mut wiki, page, room, ("1", "one"));
    wiki.app
        .stand_ins()
        .page_stored(&Room::item(room), "1", "two");
    let reached = wiki.data(&format!("/pages/{page}/room?room={room}"));
    assert_eq!(reached, json!({"version": 2, "saved": 1}));
    assert!(is_refused(&publish(&mut wiki, page, room, Some(2))));
    let input = json!({"room": room, "doc": text("two")});
    wiki.put(&format!("/pages/{page}/room"), input);
    publish(&mut wiki, page, room, Some(2));
    assert_eq!(shown(&mut wiki, page)["doc"], text("two"));
}

#[test]
fn a_room_opens_only_to_those_who_may_edit() {
    let (mut wiki, page) = start();
    let room = enter(&mut wiki, page);
    assert!(may_enter(wiki.ben(), room));
    assert!(!may_enter(wiki.cleo(), room));
    let refused = write(&mut wiki, page, room, ("3", "x"));
    assert_eq!(refused, Answer::Denied);
    wiki.ada().grant("TEAM", "user", "2", "view");
    assert!(!may_enter(wiki.ben(), room));
    assert_eq!(write(&mut wiki, page, room, ("2", "late")), Answer::Denied);
}

#[test]
fn a_restriction_from_above_closes_the_room_and_opens_it_again() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "edit");
    wiki.grant("TEAM", "user", "3", "edit");
    let above = wiki.page(space, None, "Above", "x");
    let below = wiki.ben().page(space, Some(above), "Below", "y");
    let room = enter(&mut wiki, below);
    assert!(may_enter(wiki.cleo(), room));
    let limits = format!("/pages/{above}/restrictions");
    for kind in ["view", "edit"] {
        let mut only_ada = json!({"view": [], "edit": []});
        only_ada[kind] = json!([{"kind": "user", "id": "1"}]);
        wiki.ada().put(&limits, only_ada);
        assert!(may_enter(&mut wiki, room), "an administrator, {kind}");
        assert!(may_enter(wiki.ben(), room), "the owner, {kind}");
        assert!(!may_enter(wiki.cleo(), room), "somebody else, {kind}");
    }
    wiki.ada().put(&limits, json!({"view": [], "edit": []}));
    assert!(may_enter(wiki.cleo(), room));
}

#[test]
fn a_moved_page_takes_the_rights_of_its_new_space() {
    let (mut wiki, page) = start();
    let room = enter(&mut wiki, page);
    let other = wiki.space("quiet", json!({}));
    assert!(may_enter(wiki.ben(), room));
    let to = json!({"space": other, "parent": null, "before": null});
    assert_eq!(
        wiki.ada().post(&format!("/pages/{page}/move"), to),
        Answer::Done
    );
    assert!(may_enter(&mut wiki, room));
    assert!(!may_enter(wiki.ben(), room));
}

#[test]
fn a_discarded_shared_draft_comes_back_for_everyone() {
    let (mut wiki, page) = start();
    let room = enter(&mut wiki, page);
    write(&mut wiki, page, room, ("1", "much work"));
    let draft_path = format!("/pages/{page}/room/draft");
    wiki.ben().delete(&draft_path);
    let next = enter(&mut wiki, page);
    assert_ne!(next, room);
    assert_eq!(draft(&mut wiki, page)["doc"], text("x"));
    assert!(is_refused(&write(
        &mut wiki,
        page,
        room,
        ("2", "into the old room")
    )));
    let history = wiki.props(&format!("/pages/{page}/history"));
    assert!(history["discarded"].is_string());
    wiki.ada()
        .post(&format!("/pages/{page}/draft/back"), json!({}));
    assert_eq!(draft(&mut wiki, page)["doc"], text("much work"));
    assert_ne!(enter(&mut wiki, page), next);
}

#[test]
fn a_restored_version_replaces_the_draft_and_keeps_it_for_a_day() {
    let (mut wiki, page) = start();
    wiki.publish(page, "Plan", text("second"));
    let room = enter(&mut wiki, page);
    write(&mut wiki, page, room, ("1", "third"));
    wiki.post(&format!("/pages/{page}/versions/1/restore"), json!({}));
    assert_eq!(shown(&mut wiki, page)["doc"], text("x"));
    assert_ne!(enter(&mut wiki, page), room);
    assert_eq!(draft(&mut wiki, page)["doc"], text("x"));
    let history = wiki.props(&format!("/pages/{page}/history"));
    assert!(history["discarded"].is_string());
}

fn task(words: &str, mark: &str) -> Value {
    json!({"type": "paragraph", "attrs": {"list": {"level": 0, "text": mark}},
        "content": [{"type": "text", "text": words}]})
}

#[test]
fn a_tick_while_others_write_is_not_lost() {
    let (mut wiki, page) = start();
    let list = |mark: &str, more: &str| json!({"type": "doc", "content": [task("ropes", mark), paragraph(more)]});
    wiki.publish(page, "Plan", list("☐", "a"));
    let room = enter(&mut wiki, page);
    enter(wiki.ben(), page);
    let tick = json!({"version": 2, "item": 0, "done": true});
    assert_eq!(
        wiki.ada().put(&format!("/pages/{page}/tick"), tick),
        Answer::Done
    );
    wiki.app
        .stand_ins()
        .page_stored(&Room::item(room), "1", "b");
    let input = json!({"room": room, "doc": list("☐", "b")});
    wiki.put(&format!("/pages/{page}/room"), input);
    publish(&mut wiki, page, room, None);
    assert_eq!(shown(&mut wiki, page)["doc"], list("☑", "b"));
    assert_ne!(enter(wiki.ben(), page), room);
}

#[test]
fn words_left_in_the_room_are_announced_as_a_draft() {
    let (mut wiki, page) = start();
    let room = enter(&mut wiki, page);
    wiki.app
        .stand_ins()
        .page_stored(&Room::item(room), "1", "left in a hurry");
    assert_eq!(shown(&mut wiki, page)["page"]["draft"], false);
    wiki.post(&format!("/pages/{page}/room/leave"), json!({"room": room}));
    assert_eq!(shown(&mut wiki, page)["page"]["draft"], true);
    assert_eq!(enter(wiki.ben(), page), room);
}

#[test]
fn an_empty_room_is_closed_and_a_draft_keeps_it_open() {
    let (mut wiki, page) = start();
    let out = format!("/pages/{page}/room/leave");
    let room = enter(&mut wiki, page);
    enter(wiki.ben(), page);
    wiki.post(&out, json!({"room": room}));
    assert_eq!(enter(&mut wiki, page), room);
    wiki.post(&out, json!({"room": room}));
    wiki.ada().post(&out, json!({"room": room}));
    let next = enter(&mut wiki, page);
    assert_ne!(next, room);
    write(&mut wiki, page, next, ("1", "more"));
    wiki.post(&out, json!({"room": next}));
    assert_eq!(enter(&mut wiki, page), next);
}

#[test]
fn a_shared_draft_is_published_at_the_planned_time() {
    let (mut wiki, page) = start();
    let room = enter(&mut wiki, page);
    write(&mut wiki, page, room, ("1", "later"));
    let at = acloud::prelude::Timestamp::now().plus(std::time::Duration::from_secs(3600));
    let plan = json!({"at": at, "summary": "", "quiet": true});
    wiki.ben().put(&format!("/pages/{page}/plan"), plan);
    assert!(draft(wiki.ada(), page)["publish_at"].is_string());
    let held = wiki.app.stand_ins();
    let job = held.jobs.iter().find(|job| job.name == "publish_planned");
    let job = job.expect("a job").input.clone();
    drop(held);
    wiki.app
        .run_job("publish_planned", &job)
        .expect("the job runs");
    let after = shown(&mut wiki, page);
    assert_eq!(after["doc"], text("later"));
    assert_eq!(after["page"]["editor"]["name"], "Ben Cole");
}

#[test]
fn a_new_page_stays_with_its_author() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "admin");
    let page = wiki.draft(space, None, "Plan");
    let path = format!("/pages/{page}");
    let room = enter(&mut wiki, page);
    assert!(!may_enter(wiki.ben(), room));
    assert!(matches!(
        wiki.ben().get(&format!("{path}/edit")),
        Answer::NotFound
    ));
    assert!(may_enter(wiki.ada(), room));
}

#[test]
fn two_windows_of_the_author_write_one_new_page() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit"}));
    let page = wiki.draft(space, None, "Plan");
    let path = format!("/pages/{page}");
    let room = enter(&mut wiki, page);
    assert_eq!(enter(&mut wiki, page), room);
    write(&mut wiki, page, room, ("1", "first and second"));
    let alone = json!({"title": "Plan", "doc": text("first"), "force": true});
    let late = wiki.put(&format!("{path}/draft"), alone);
    assert!(is_refused(&late));
    let edit = wiki.props(&format!("{path}/edit"));
    assert_eq!(edit["draft"]["doc"], text("first and second"));
    assert_eq!(edit["old"], Value::Null);
    wiki.delete(&format!("{path}/draft/old"));
    assert_eq!(shown(&mut wiki, page)["doc"], text("first and second"));
    assert!(!may_enter(wiki.ben(), room));
    let there = json!({"room": room});
    enter(wiki.ada(), page);
    let sent = publish(&mut wiki, page, room, None);
    assert_eq!(sent, Answer::Redirect(path.clone()));
    assert_eq!(shown(wiki.ben(), page)["doc"], text("first and second"));
    let next = enter(wiki.ben(), page);
    assert!(may_enter(&mut wiki, next));
    wiki.ada().post(&format!("{path}/room/leave"), there);
    let new = wiki.draft(space, None, "Tmp");
    enter(&mut wiki, new);
    let gone = wiki.delete(&format!("/pages/{new}/room/draft"));
    assert_eq!(gone, Answer::Redirect("/".to_owned()));
    assert!(wiki.is_closed(new));
}

#[test]
fn every_row_marked_to_go_goes_with_the_person() {
    let mut wiki = Wiki::start();
    let apart = marked::Apart {
        values: &[(
            "transfer.work",
            r#"{"pieces": [], "joined": 0, "results": []}"#,
        )],
        ..Default::default()
    };
    marked::all_marked_rows_go(&mut wiki.app, ["2", "3"], &apart, |app| {
        let heard = app.deliver(platform::PERSON_REMOVED, "2");
        heard.expect("it is heard");
    })
    .expect("every table is asked");
}
