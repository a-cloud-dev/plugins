use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use acloud::sharing::Grantee;

use crate::kit::{Office, refused, room_named, told, value};

const NAME: &str = "Salaries.pdf";

fn user(person: &str) -> Grantee {
    Grantee::User(person.to_owned())
}

pub fn file_of(office: &mut Office, person: &str, name: &str) -> String {
    let mut held = office.app.stand_ins();
    let file = held.add_file(None, name, b"%PDF-1.7");
    held.set_owner(&file, person);
    held.give_file(person, &file, false);
    file
}

fn picture_of(office: &mut Office) -> String {
    let mut held = office.app.stand_ins();
    let folder = held.add_folder(None, "Pictures");
    held.set_owner(&folder, "ada");
    held.give_file("ada", &folder, true);
    drop(held);
    let made = office.app.run(|| {
        let mut picture = acloud::blobs::create("pier.png", "image/png")?;
        picture.write(b"PNG")?;
        acloud::files::create(&folder, "pier.png", &picture.finish()?)
    });
    made.expect("a picture").id
}

pub fn link(office: &mut Office, file: &str, text: &str) -> String {
    let said = office.say_with(text, json!({"nodes": [file]}));
    said["event"].as_str().expect("an event").to_owned()
}

fn shown(office: &mut Office) -> Value {
    office.talk()["messages"][0]["file"].clone()
}

#[test]
fn a_file_from_files_is_sent_as_a_link_and_not_as_a_copy() {
    let mut office = Office::start();
    office.app.set_cloud_address("https://cloud.example.com");
    let file = file_of(&mut office, "ada", NAME);
    let chosen = value(office.post("/files/chosen", json!({"id": file})));
    assert_eq!(
        (&chosen["id"], &chosen["name"]),
        (&json!(file), &json!(NAME))
    );
    link(&mut office, &file, "Please read");
    let seen = office.talk()["messages"][0].clone();
    assert_eq!(seen["text"], "Please read");
    assert_eq!(seen["kind"], "file");
    let way = format!("https://cloud.example.com/files/search?q=Salaries.pdf&open={file}");
    assert_eq!(
        (
            &seen["file"]["node"],
            &seen["file"]["name"],
            &seen["file"]["way"]
        ),
        (&json!(file), &json!(NAME), &json!(way))
    );
    let kept: Vec<(Option<String>,)> = office
        .app
        .run(|| {
            acloud::db::statement(r#"SELECT "blob" FROM "said" WHERE "node" IS NOT NULL"#).rows()
        })
        .expect("the rows");
    assert_eq!(kept, [(None,)]);
}

#[test]
fn a_linked_file_has_its_name_of_now_and_its_rights_of_now() {
    let mut office = Office::start();
    let file = file_of(&mut office, "ada", NAME);
    link(&mut office, &file, "");
    office.app.stand_ins().share_file(&file, user("ben"), false);
    assert_eq!(shown(office.be("ben"))["name"], NAME);
    office.app.stand_ins().remove_file(&file);
    let gone = shown(&mut office);
    assert_eq!((&gone["hidden"], &gone["name"]), (&json!(true), &json!("")));
}

#[test]
fn who_may_not_read_a_file_hears_no_name_anywhere() {
    let mut office = Office::start();
    let file = file_of(&mut office, "ada", NAME);
    let event = link(&mut office, &file, "");
    office.does("pin", json!({"event": event, "on": true}));
    let harbour = office.harbour.clone();
    let direct = value(office.post("/talk", json!({"people": ["ben"], "key": "pair"})));
    let direct = direct["go"].as_str().expect("a way").to_owned();
    let words = json!({"text": "", "key": "direct", "nodes": [file]});
    value(office.post(&format!("{direct}/say"), words));
    let kinds = told(&mut office);
    assert_eq!(kinds, [(vec!["ben".to_owned()], "file".to_owned())]);

    office.be("ben");
    for path in [
        "/".to_owned(),
        direct,
        format!("/c/{harbour}?panel=files"),
        format!("/c/{harbour}?panel=files&sort=name"),
        format!("/c/{harbour}?panel=pins"),
        "/search?query=has:file%20in:harbour".to_owned(),
    ] {
        let seen = office.props(&path).to_string();
        assert!(!seen.contains("Salaries"), "{path}: {seen}");
    }
    let list = office.props(&format!("/c/{harbour}?panel=files"));
    assert_eq!(list["files"]["messages"][0]["file"]["hidden"], true);
    let line = room_named(&office.props("/"), "ada");
    assert_eq!(
        (&line["said"], &line["carries"]),
        (&json!(""), &json!(true))
    );
    assert_eq!(
        refused(&office.post("/files/chosen", json!({"id": file}))),
        404
    );
    let foreign = json!({"text": "", "key": "foreign", "nodes": [file]});
    assert_eq!(refused(&office.act("say", foreign)), 404);
}

#[test]
fn a_linked_picture_is_shown_to_whoever_may_see_it() {
    let mut office = Office::start();
    let picture = picture_of(&mut office);
    link(&mut office, &picture, "");
    let path = format!("/c/{}", office.harbour);
    let mut pictures = |person: &str| {
        let Answer::Page(page) = office.be(person).app.visit(Method::Get, &path, &json!({})) else {
            panic!("no page")
        };
        page.files.len()
    };
    assert_eq!((pictures("ada"), pictures("ben")), (1, 0));
}

#[test]
fn a_copy_sent_on_purpose_is_open_to_everybody_in_the_chat() {
    let mut office = Office::start();
    let file = file_of(&mut office, "ada", NAME);
    office.say_with("Here", json!({"copies": [file]}));
    let seen = shown(office.be("ben"));
    assert_eq!(
        (
            &seen["name"],
            &seen["node"],
            &seen["hidden"],
            &seen["ready"]
        ),
        (&json!(NAME), &Value::Null, &json!(false), &json!(true))
    );
    let foreign = json!({"text": "", "key": "foreign", "copies": [file]});
    assert_eq!(refused(&office.act("say", foreign)), 404);
    office.be("ada").app.stand_ins().remove_file(&file);
    assert_eq!(shown(&mut office)["name"], NAME);
    let many = json!({"text": "", "key": "many", "nodes": vec!["x"; 11]});
    assert_eq!(refused(&office.act("say", many)), 422);
}

#[test]
fn a_linked_file_is_passed_on_deleted_and_brought_back() {
    let mut office = Office::start();
    let file = file_of(&mut office, "ada", NAME);
    let event = link(&mut office, &file, "Look");
    let pier = office.room("pier", &["ada", "cleo"]);
    let passed = json!({"events": [event], "to": [pier], "text": "", "key": "on"});
    value(office.act("forward", passed));
    let there = office.props(&format!("/c/{pier}"));
    let messages = there["messages"].as_array().expect("messages");
    assert!(
        messages
            .iter()
            .any(|one| one["file"]["node"] == json!(file))
    );
    office.does("remove", json!({"event": event, "key": "away"}));
    let gone = office.talk()["messages"][0].clone();
    assert_eq!(
        (&gone["kind"], &gone["file"]),
        (&json!("deleted"), &Value::Null)
    );
    office.does("restore", json!({"event": event}));
    assert_eq!(shown(&mut office)["name"], NAME);
}

#[test]
fn a_change_in_files_reaches_the_open_chats_that_link_the_file() {
    let mut office = Office::start();
    let file = file_of(&mut office, "ada", NAME);
    link(&mut office, &file, "");
    office.app.stand_ins().changes.clear();
    office.app.stand_ins().write_file(&file, b"%PDF-1.7 new");
    office.app.deliver_file_events().expect("heard");
    let heard = office.app.stand_ins().changes.clone();
    let room = office.harbour.clone();
    assert!(
        heard.iter().any(|one| one.kind == "room" && one.id == room),
        "{heard:?}"
    );
}

#[test]
fn a_change_in_files_reaches_every_chat_that_links_the_file_however_many() {
    let mut office = Office::start();
    let file = file_of(&mut office, "ada", NAME);
    link(&mut office, &file, "");
    let copied = office.app.run(|| {
        acloud::db::statement(
            r#"INSERT INTO "said" ("position", "event", "room", "person", "kind", "emote", "text", "node", "shown", "replies", "edited", "redacted", "at")
                SELECT 1, 'link-' || n, 'far-' || n, "person", 'message', false, '', "node", true, 0, false, false, now()
                FROM "said", (SELECT jsonb_array_elements_text($1::jsonb) AS n) numbers WHERE "node" IS NOT NULL"#,
        )
        .bind(acloud::prelude::Json((1..=1300).collect::<Vec<i64>>()))
        .execute()
    });
    assert_eq!(copied.expect("the statement runs"), 1300);
    office.app.stand_ins().changes.clear();
    office.app.stand_ins().write_file(&file, b"%PDF-1.7 new");
    office.app.deliver_file_events().expect("heard");
    let heard = office.app.stand_ins().changes.clone();
    let rooms = heard.iter().filter(|one| one.kind == "room").count();
    assert_eq!(rooms, 1301);
}

#[test]
fn only_who_sent_a_link_replaces_it_by_a_copy_that_everybody_can_open() {
    let mut office = Office::start();
    let file = file_of(&mut office, "ada", NAME);
    let event = link(&mut office, &file, "");
    let path = office.there("copied");
    let wanted = json!({"event": event});
    assert_eq!(refused(&office.be("ben").post(&path, wanted.clone())), 403);
    assert_eq!(shown(&mut office)["hidden"], true);
    office.be("ada").post(&path, wanted.clone());
    let seen = shown(office.be("ben"));
    assert_eq!((&seen["name"], &seen["node"]), (&json!(NAME), &Value::Null));
    assert_eq!(refused(&office.be("ada").post(&path, wanted)), 404);
}
