use crate::common::*;
use acloud::http::Method;
use acloud::pages::{Answer, FileSource};
use acloud::serde_json::{Value, json};

const TEXT: &[u8] = b"Bring the oars";

fn anna() -> acloud::sharing::Grantee {
    acloud::sharing::Grantee::User(ANNA.0.to_owned())
}

fn old_copy(w: &mut World, name: &str) -> Value {
    let key = w.app.run(|| {
        let file = acloud::blobs::store(name, "text/plain", TEXT)?;
        file.keep()?;
        let key = acloud::Uuid::random().to_string();
        acloud::db::statement(
            r#"INSERT INTO "attached" ("key", "person", "blob", "name", "looked") VALUES ($1, $2, $3, $4, 9999999999)"#,
        )
        .bind(key.clone())
        .bind(ANNA.0.to_owned())
        .bind(file.id.clone())
        .bind(name.to_owned())
        .execute()?;
        Ok(key)
    });
    let href = format!("urn:uuid:{}", key.unwrap());
    json!({"href": href, "kind": "other", "title": name, "contentType": "text/plain"})
}

fn chosen(w: &mut World, name: &str) -> (String, Value) {
    let file = {
        let mut stand_ins = w.app.stand_ins();
        let file = stand_ins.add_file(None, name, TEXT);
        stand_ins.share_file(&file, anna(), false);
        stand_ins.give_file(ANNA.0, &file, false);
        file
    };
    let link = w.call(Method::Post, "/files/chosen", &json!({"id": file}))[0].clone();
    (file, link)
}

fn folder(w: &mut World) -> String {
    let folder = {
        let mut stand_ins = w.app.stand_ins();
        let folder = stand_ins.add_folder(None, "Events");
        stand_ins.share_file(&folder, anna(), true);
        stand_ins.give_file(ANNA.0, &folder, true);
        folder
    };
    let mut settings = w.page("/")["settings"].clone();
    settings["fileFolder"] = json!(folder);
    w.call(Method::Put, "/settings", &settings);
    folder
}

fn names(w: &mut World, folder: &str) -> Vec<String> {
    let found = w.app.run(|| acloud::files::all(Some(folder))).unwrap();
    found.into_iter().map(|entry| entry.name).collect()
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
    let link = old_copy(&mut w, "plan.txt");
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
    let link = old_copy(&mut w, "plan.txt");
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
    let link = old_copy(&mut w, "plan.txt");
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
    let used = old_copy(&mut w, "used.txt");
    let unused = old_copy(&mut w, "unused.txt");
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
fn a_file_chosen_in_files_is_linked_and_not_copied() {
    let mut w = World::new();
    let own = w.own();
    let (file, link) = chosen(&mut w, "plans.txt");
    assert_eq!(link["href"], format!("/f/{file}"));
    assert_eq!(link["title"], "plans.txt");
    w.create(&own, with_file(&link), json!([]));
    assert_eq!(march(&mut w)["links"][link["href"].as_str().unwrap()], link);
    let written = String::from_utf8_lossy(&w.exported(None)).replace("\r\n ", "");
    assert!(
        written.contains(&format!("X-NC-FILE-ID={file}")),
        "{written}"
    );
}

#[test]
fn an_upload_goes_into_the_folder_the_person_chose() {
    let mut w = World::new();
    w.app.stand_ins().attach("plan.txt", "text/plain", TEXT);
    assert!(w.refused(Method::Post, "/files", &json!({})));
    let folder = folder(&mut w);
    w.app.stand_ins().attach("plan.txt", "text/plain", TEXT);
    let first = w.call(Method::Post, "/files", &json!({}))[0].clone();
    w.app.stand_ins().attach("plan.txt", "text/plain", TEXT);
    let second = w.call(Method::Post, "/files", &json!({}))[0].clone();
    assert!(first["href"].as_str().unwrap().starts_with("/f/"));
    assert_ne!(first["href"], second["href"]);
    assert_eq!(second["title"], "plan (2).txt");
    assert_eq!(names(&mut w, &folder), ["plan (2).txt", "plan.txt"]);
}

#[test]
fn an_old_copy_is_saved_to_files_by_whoever_may_open_it() {
    let mut w = World::new();
    let own = w.own();
    let link = old_copy(&mut w, "plan.txt");
    let event = w.create(&own, with_file(&link), json!([]));
    let folder = folder(&mut w);
    let key = link["href"]
        .as_str()
        .unwrap()
        .strip_prefix("urn:uuid:")
        .unwrap()
        .to_owned();
    let saved = w.call(
        Method::Post,
        "/files/save",
        &json!({"key": key, "event": event["id"]}),
    );
    assert_eq!(saved["title"], "plan.txt");
    assert_eq!(names(&mut w, &folder), ["plan.txt"]);
    w.act(BEN);
    assert!(w.refused(
        Method::Post,
        "/files/save",
        &json!({"key": key, "event": event["id"]})
    ));
}

#[test]
fn letters_to_guests_leave_linked_files_out() {
    let mut w = World::new();
    let own = w.own();
    let (_, link) = chosen(&mut w, "plans.txt");
    let mut wanted = with_guests(&mut w, "Rowing", &["zoe@club.example"]);
    wanted["links"] = with_file(&link)["links"].clone();
    w.create(&own, wanted, json!([]));
    let sent = w.sent();
    assert!(!sent.is_empty());
    assert!(!sent.iter().any(|one| one.file.contains("/f/")));
}

#[test]
fn the_rows_of_files_are_asked_with_the_rights_of_who_looks() {
    let mut w = World::new();
    w.own();
    let (file, _) = chosen(&mut w, "plans.txt");
    let rows = w.call(Method::Post, "/files/rows", &json!({"ids": [file, "999"]}));
    assert!(rows["address"].as_str().unwrap().starts_with("http"));
    assert_eq!(rows["files"].as_array().unwrap().len(), 1);
    assert_eq!(rows["files"][0]["name"], "plans.txt");
    w.act(BEN);
    let none = w.call(Method::Post, "/files/rows", &json!({"ids": [file]}));
    assert!(none["files"].as_array().unwrap().is_empty());
}

fn only(w: &mut World) -> Value {
    w.events(1_803_800_000, 1_804_200_000)[0].clone()
}

#[test]
fn the_name_of_a_file_one_may_not_read_stays_on_the_server_and_in_the_event() {
    let mut w = World::new();
    w.act(BEN);
    w.own();
    w.act(ANNA);
    let (_, link) = chosen(&mut w, "Salaries.xlsx");
    let shared = w.own();
    w.create(&shared, with_file(&link), json!([]));
    w.share_with(BEN.0, &shared, "edit");
    let href = link["href"].as_str().unwrap().to_owned();

    w.act(BEN);
    let seen = only(&mut w);
    let found = w.call(Method::Get, "/search?q=Rowing", &json!({}));
    let told = format!("{seen}{found}");
    assert!(!told.contains("Salaries"), "{told}");
    assert_eq!(seen["links"][&href]["title"], "");

    w.change(
        &seen,
        "all",
        None,
        json!({"title": "Regatta", "links": seen["links"]}),
    );

    w.act(ANNA);
    assert_eq!(only(&mut w)["links"][&href]["title"], "Salaries.xlsx");
}
