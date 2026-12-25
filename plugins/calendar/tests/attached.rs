use crate::common::*;
use acloud::http::Method;
use acloud::pages::{Answer, FileSource};
use acloud::serde_json::{Value, json};

fn upload(w: &mut World, name: &str) -> Value {
    let text = b"Bring the oars";
    w.app.stand_ins().attach(name, "text/plain", text);
    w.call(Method::Post, "/files", &json!({}))[0].clone()
}

fn with_file(link: &Value) -> Value {
    let mut wanted = fields("Rowing", "2027-03-02T09:00:00");
    let href = link["href"].as_str().unwrap();
    wanted["links"] = json!({ href: link });
    wanted
}

fn address(link: &Value, event: &Value) -> String {
    let key = link["href"].as_str().unwrap();
    let key = key.strip_prefix("urn:uuid:").unwrap();
    let event = event["id"].as_str().unwrap_or_default();
    format!("/files/{key}?event={event}")
}

fn content(w: &mut World, address: &str) -> Option<String> {
    let Answer::Page(screen) = w.visit(Method::Get, address, &json!({})) else {
        return None;
    };
    let FileSource::Blob(id) = &screen.files[0].source else {
        panic!("not a blob");
    };
    let stand_ins = w.app.stand_ins();
    let (bytes, is_kept) = stand_ins.blob(id).unwrap();
    assert!(is_kept);
    Some(String::from_utf8_lossy(bytes).into_owned())
}

fn march(w: &mut World) -> Value {
    w.events(1_803_859_200, 1_806_537_600)[0].clone()
}

#[test]
fn a_file_on_an_event_opens_for_whoever_sees_the_event() {
    let mut w = World::new();
    let own = w.own();
    let link = upload(&mut w, "plan.txt");
    let event = w.create(&own, with_file(&link), json!([]));
    assert_eq!(march(&mut w)["links"][link["href"].as_str().unwrap()], link);
    let place = address(&link, &event);
    let text = Some("Bring the oars".to_owned());
    assert_eq!(content(&mut w, &place), text);
    w.act(BEN);
    assert_eq!(content(&mut w, &place), None);
    w.act(ANNA);
    w.share(&own, "view");
    w.act(BEN);
    assert_eq!(content(&mut w, &place), text);
    assert_eq!(content(&mut w, &address(&link, &Value::Null)), None);
}

#[test]
fn whoever_sees_only_that_somebody_is_busy_gets_no_file() {
    let mut w = World::new();
    let own = w.own();
    let link = upload(&mut w, "plan.txt");
    let event = w.create(&own, with_file(&link), json!([]));
    w.share(&own, "busy");
    w.act(BEN);
    assert!(march(&mut w)["links"].as_object().unwrap().is_empty());
    assert_eq!(content(&mut w, &address(&link, &event)), None);
}

#[test]
fn a_guest_opens_the_file_from_the_own_calendar_and_letters_leave_it_out() {
    let mut w = World::new();
    let own = w.own();
    let link = upload(&mut w, "plan.txt");
    w.app.stand_ins().confirm_address(BEN.0, "ben@example.org");
    let mut wanted = with_guests(&mut w, "Rowing", &["ben@example.org", "zoe@club.example"]);
    wanted["links"] = with_file(&link)["links"].clone();
    w.create(&own, wanted, json!([]));
    let sent = w.sent();
    assert!(!sent.is_empty());
    assert!(!sent.iter().any(|one| one.file.contains("urn:uuid:")));
    w.act(BEN);
    let copy = march(&mut w);
    let place = address(&link, &copy);
    assert_eq!(content(&mut w, &place).as_deref(), Some("Bring the oars"));
}

#[test]
fn a_file_no_event_holds_goes_after_a_while_and_others_stay() {
    let mut w = World::new();
    let own = w.own();
    let used = upload(&mut w, "used.txt");
    let unused = upload(&mut w, "unused.txt");
    let event = w.create(&own, with_file(&used), json!([]));
    let kept = |w: &mut World, link: &Value| content(w, &address(link, &event)).is_some();
    w.app.run_job("tidy", "").unwrap();
    assert!(kept(&mut w, &unused));
    w.sql(r#"UPDATE "attached" SET "looked" = 0"#);
    w.app.run_job("tidy", "").unwrap();
    assert!(!kept(&mut w, &unused));
    assert!(kept(&mut w, &used));
}

#[test]
fn a_file_chosen_in_files_is_copied_onto_the_event() {
    let mut w = World::new();
    let own = w.own();
    let plans = {
        let mut stand_ins = w.app.stand_ins();
        let plans = stand_ins.add_file(None, "plans.txt", b"Bring the oars");
        let anna = acloud::sharing::Grantee::User(ANNA.0.to_owned());
        stand_ins.share_file(&plans, anna, false);
        stand_ins.give_file(ANNA.0, &plans, false);
        plans
    };
    let link = w.call(Method::Post, "/files/chosen", &json!({"id": plans}))[0].clone();
    assert_eq!(link["title"], "plans.txt");
    let event = w.create(&own, with_file(&link), json!([]));
    w.app.stand_ins().remove_file(&plans);
    let left = content(&mut w, &address(&link, &event));
    assert_eq!(left.as_deref(), Some("Bring the oars"));
}
