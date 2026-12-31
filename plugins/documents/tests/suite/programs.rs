use acloud::http::Response;
use acloud::serde_json::{Value, from_slice, json, to_vec};
use acloud::serve::Served;
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

use super::world::{EMPTY, FAX, LETTER, MIXED, all_done, folder_with, give, started};

fn ask(app: &mut TestApp, (method, place): (&str, &str), body: Vec<u8>, kind: &str) -> Response {
    let (path, query) = place.split_once('?').unwrap_or((place, ""));
    let headers = vec![
        (
            "accept".to_owned(),
            "application/json; version=9".to_owned(),
        ),
        ("content-type".to_owned(), kind.to_owned()),
    ];
    let request = Served::handed(
        method.to_owned(),
        format!("/documents/api/{path}"),
        query.to_owned(),
        headers,
        (body, None),
    );
    app.served(request)
        .unwrap_or_else(|error| Response::new(599, "text/plain", error.message().to_owned()))
}

pub fn read(app: &mut TestApp, place: &str) -> Value {
    let answer = ask(app, ("GET", place), Vec::new(), "");
    from_slice(&answer.body).unwrap_or_else(|_| json!(answer.status))
}

pub fn send(app: &mut TestApp, way: (&str, &str), body: &Value) -> (u16, Value) {
    let body = to_vec(body).unwrap_or_default();
    let answer = ask(app, way, body, "application/json");
    (
        answer.status,
        from_slice(&answer.body).unwrap_or(Value::Null),
    )
}

pub fn upload(
    app: &mut TestApp,
    name: &str,
    content: &[u8],
    fields: &[(&str, &str)],
) -> (u16, Value) {
    let mut body = Vec::new();
    for (field, value) in fields {
        let part = format!(
            "--mark\r\nContent-Disposition: form-data; name=\"{field}\"\r\n\r\n{value}\r\n"
        );
        body.extend(part.into_bytes());
    }
    let head = format!(
        "--mark\r\nContent-Disposition: form-data; name=\"document\"; filename=\"{name}\"\r\n\
         Content-Type: application/pdf\r\n\r\n"
    );
    body.extend(head.into_bytes());
    body.extend(content);
    body.extend(b"\r\n--mark--\r\n");
    let kind = "multipart/form-data; boundary=mark";
    let answer = ask(app, ("POST", "documents/post_document/"), body, kind);
    (
        answer.status,
        from_slice(&answer.body).unwrap_or(Value::Null),
    )
}

fn titles(answer: &Value) -> Vec<&str> {
    let rows = answer["results"].as_array().map(Vec::as_slice);
    let rows = rows.unwrap_or_default().iter();
    rows.filter_map(|row| row["title"].as_str()).collect()
}

pub fn desk(app: &mut TestApp, folder: &str) {
    app.visit(
        acloud::http::Method::Post,
        "/desk",
        &json!({ "folder": folder }),
    );
}

#[test]
fn a_program_asks_for_similar_documents_and_for_one_of_two_words() -> acloud::Result<()> {
    let mut app = started()?;
    folder_with(&mut app, &[("letter.pdf", LETTER), ("mixed.pdf", MIXED)])?;
    let found = read(&mut app, "documents/?query=%C3%9Cbersee");
    let number = &found["results"][0]["id"];
    let near = read(&mut app, &format!("documents/?more_like_id={number}"));
    assert_eq!(near["count"], json!(1), "{near}");
    let nobody = read(&mut app, "documents/?more_like_id=999");
    assert_eq!(nobody["count"], json!(0));
    let either = read(&mut app, "documents/?query=qqzz%20OR%20%C3%BCbersee");
    assert_eq!(either["count"], found["count"], "{either}");
    Ok(())
}

#[test]
fn a_program_finds_documents_by_words_and_fields() -> acloud::Result<()> {
    let mut app = started()?;
    folder_with(&mut app, &[("letter.pdf", LETTER), ("mixed.pdf", MIXED)])?;

    let all = read(&mut app, "documents/?ordering=title&page_size=1");
    let next = read(&mut app, "documents/?ordering=title&page_size=1&page=2");
    let found = read(&mut app, "documents/?query=%C3%9Cbersee");
    let not = read(&mut app, "documents/?query=-%C3%9Cbersee");
    let named = read(&mut app, "documents/?title__icontains=LETT");
    let none = read(&mut app, "documents/?storage_path__id=4");
    let later = read(&mut app, "documents/?added__date__gt=2100-01-01");
    let number = &found["results"][0]["id"];
    let one = read(&mut app, &format!("documents/{number}/"));
    let words = read(&mut app, "search/autocomplete/?term=%C3%BCbers");
    assert!(words.to_string().contains("ubersee"), "{words}");
    let numbers = read(&mut app, "documents/?fields=id&page_size=25000");

    assert_eq!((&all["count"], titles(&all)), (&json!(2), vec!["letter"]));
    let link = all["next"].as_str().unwrap_or_default();
    assert!(
        link.starts_with("https://")
            && link.contains("/documents/api/documents/?")
            && link.ends_with("page=2"),
        "{link}"
    );
    assert_eq!(
        (titles(&next), &next["next"]),
        (vec!["mixed"], &Value::Null)
    );
    assert_eq!(titles(&found), ["mixed"]);
    let marked = found["results"][0]["__search_hit__"]["highlights"].to_string();
    assert!(
        marked.contains("match") && marked.contains("bersee"),
        "{marked}"
    );
    assert_eq!(titles(&not), ["letter"]);
    assert_eq!(titles(&named), ["letter"]);
    assert_eq!((titles(&none), titles(&later)), (Vec::new(), Vec::new()));
    assert!(one["content"].to_string().contains("Übersee"), "{one}");
    assert_eq!(numbers["results"].as_array().map(Vec::len), Some(2));
    assert_eq!(
        numbers["results"][0].as_object().map(|row| row.len()),
        Some(1)
    );
    Ok(())
}

#[test]
fn numbers_never_tell_how_many_documents_others_have() -> acloud::Result<()> {
    let mut app = started()?;
    folder_with(
        &mut app,
        &[("a.pdf", LETTER), ("b.pdf", MIXED), ("c.pdf", FAX)],
    )?;
    read(&mut app, "documents/");
    send(&mut app, ("POST", "tags/"), &json!({ "name": "Haus" }));

    app.sign_in("2", "Ada");
    let folder = app.stand_ins().add_folder(None, "Mine");
    app.stand_ins().add_file(Some(&folder), "own.pdf", LETTER);
    app.stand_ins()
        .share_file(&folder, Grantee::User("2".to_owned()), true);
    give(&mut app, "2", &folder);
    app.run_workers()?;
    all_done(&mut app)?;
    let mine = read(&mut app, "documents/");
    let tag = send(&mut app, ("POST", "tags/"), &json!({ "name": "Haus" }));

    assert_eq!(titles(&mine), ["own"]);
    let first = mine["results"][0]["id"].as_i64().unwrap_or_default();
    let last = tag.1["id"].as_i64().unwrap_or_default();
    assert!(first == 2 && last < 6, "{first} {last}");
    for number in 2..12 {
        let one = read(&mut app, &format!("documents/{number}/"));
        assert!(number == first || one["title"].is_null(), "{one}");
    }
    let tags = read(&mut app, "tags/");
    assert_eq!(tags["count"], 2);
    Ok(())
}

#[test]
fn a_program_learns_nothing_of_a_folder_that_was_taken_away() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "Team");
    app.stand_ins().add_file(Some(&folder), "secret.pdf", MIXED);
    app.stand_ins().add_group("7", "Team", &["2"]);
    app.stand_ins()
        .share_file(&folder, Grantee::Group("7".to_owned()), false);
    app.sign_in("2", "Ada");
    give(&mut app, "2", &folder);
    app.run_workers()?;
    all_done(&mut app)?;
    let before = read(&mut app, "documents/");
    let number = before["results"][0]["id"].to_string();

    app.stand_ins().add_group("7", "Team", &[]);
    let places = [
        "documents/".to_owned(),
        "documents/?query=%C3%9Cbersee".to_owned(),
        format!("documents/{number}/"),
        format!("documents/{number}/download/"),
        format!("documents/{number}/metadata/"),
        format!("documents/{number}/suggestions/"),
    ];
    let after: Vec<String> = places
        .iter()
        .map(|place| read(&mut app, place).to_string())
        .collect();

    assert_eq!(titles(&before), ["secret"]);
    let after = after.join("\n");
    assert!(
        !after.contains("secret") && !after.contains("bersee"),
        "{after}"
    );
    assert!(after.starts_with(r#"{"count":0"#), "{after}");
    Ok(())
}

#[test]
fn removing_the_inbox_tag_confirms_and_fields_are_changed() -> acloud::Result<()> {
    let mut app = started()?;
    folder_with(&mut app, &[("letter.pdf", LETTER)])?;
    let sender = json!({ "name": "Stadtwerke", "match": "", "matching_algorithm": 6 });
    let (made, sender) = send(&mut app, ("POST", "correspondents/"), &sender);
    let (_, tag) = send(&mut app, ("POST", "tags/"), &json!({ "name": "Haus" }));
    let twice = send(&mut app, ("POST", "tags/"), &json!({ "name": "haus" }));
    let shown = read(&mut app, "documents/?is_in_inbox=true")["results"][0].clone();
    let place = format!("documents/{}/", shown["id"]);

    let change = json!({
        "title": "letter", "correspondent": sender["id"], "created": "2024-02-03",
        "tags": [1, tag["id"]], "storage_path": null, "owner": 1,
    });
    let (changed, open) = send(&mut app, ("PATCH", &place), &change);
    let (_, done) = send(
        &mut app,
        ("PATCH", &place),
        &json!({ "remove_inbox_tags": true }),
    );
    let renamed = send(&mut app, ("PATCH", &place), &json!({ "title": "other" }));
    let deleted = send(&mut app, ("DELETE", &place), &json!({}));
    let by_tag = read(&mut app, &format!("documents/?tags__id__all={}", tag["id"]));
    let inbox = read(&mut app, "documents/?tags__id__all=1");
    let senders = read(&mut app, "correspondents/");

    assert_eq!((made, twice.0, changed), (201, 400, 200));
    assert_eq!(shown["tags"], json!([1]));
    assert_eq!(open["correspondent"], sender["id"]);
    assert_eq!(open["created"], "2024-02-03");
    assert_eq!(open["tags"].as_array().map(Vec::len), Some(2), "{open}");
    assert_eq!(done["tags"], json!([tag["id"]]));
    assert_eq!((renamed.0, deleted.0), (400, 403));
    assert_eq!(
        (titles(&by_tag), titles(&inbox)),
        (vec!["letter"], Vec::new())
    );
    let of = senders["results"].as_array().cloned().unwrap_or_default();
    let mine = of.iter().find(|one| one["name"] == "Stadtwerke");
    assert_eq!(
        mine.map(|one| one["document_count"].clone()),
        Some(json!(1))
    );
    Ok(())
}

#[test]
fn several_documents_are_changed_at_once() -> acloud::Result<()> {
    let mut app = started()?;
    folder_with(&mut app, &[("letter.pdf", LETTER), ("mixed.pdf", MIXED)])?;
    let (_, tag) = send(&mut app, ("POST", "tags/"), &json!({ "name": "Haus" }));
    let rows = read(&mut app, "documents/")["results"].clone();
    let ids = json!([rows[0]["id"], rows[1]["id"]]);
    let change = |method: &str, parameters: Value| json!({ "documents": ids, "method": method, "parameters": parameters });
    let way = ("POST", "documents/bulk_edit/");

    let on = send(
        &mut app,
        way,
        &change("add_tag", json!({ "tag": tag["id"] })),
    );
    let tagged = read(&mut app, &format!("documents/?tags__id__in={}", tag["id"]));
    let off = change(
        "modify_tags",
        json!({ "add_tags": [], "remove_tags": [1, tag["id"]] }),
    );
    send(&mut app, way, &off);
    let left = read(&mut app, "documents/?is_tagged=true");
    let foreign = json!({ "documents": [999], "method": "add_tag", "parameters": { "tag": 1 } });
    let foreign = send(&mut app, way, &foreign);
    let gone = send(&mut app, way, &change("delete", json!({})));

    assert_eq!(on, (200, json!({ "result": "OK" })));
    assert_eq!((&tagged["count"], &left["count"]), (&json!(2), &json!(0)));
    assert_eq!((foreign.0, gone.0), (404, 400));
    Ok(())
}

#[test]
fn an_upload_lands_in_the_inbox_folder_and_its_task_ends() -> acloud::Result<()> {
    let mut app = started()?;
    let before = upload(&mut app, "scan.pdf", LETTER, &[]);
    let folder = app.stand_ins().add_folder(None, "Inbox");
    app.stand_ins().give_file("1", &folder, true);
    desk(&mut app, &folder);
    app.run_workers()?;
    let (_, tag) = send(&mut app, ("POST", "tags/"), &json!({ "name": "Haus" }));
    let tag = tag["id"].to_string();

    let fields = [
        ("title", "Brief: vom Amt"),
        ("created", "2024-02-03"),
        ("tags", tag.as_str()),
    ];
    let (status, task) = upload(&mut app, "scan.pdf", LETTER, &fields);
    let wrong = upload(&mut app, "note.txt", b"only text", &[]);
    let place = format!("tasks/?task_id={}", task.as_str().unwrap_or_default());
    let waiting = read(&mut app, &place);
    app.run_workers()?;
    all_done(&mut app)?;
    let ended = read(&mut app, &place);
    let shown = read(&mut app, "documents/");

    assert_eq!((before.0, wrong.0, status), (400, 400, 200));
    assert_eq!(waiting[0]["status"], "PENDING", "{waiting}");
    assert_eq!(ended[0]["status"], "SUCCESS", "{ended}");
    let row = &shown["results"][0];
    assert_eq!(ended[0]["related_document"], row["id"].to_string());
    assert_eq!(
        (titles(&shown), &row["created"]),
        (vec!["Brief vom Amt"], &json!("2024-02-03"))
    );
    assert_eq!(row["tags"].as_array().map(Vec::len), Some(2));
    Ok(())
}

#[test]
fn only_the_versions_9_and_10_are_answered() -> acloud::Result<()> {
    let mut app = started()?;
    folder_with(&mut app, &[("empty.pdf", EMPTY)])?;
    let with = |version: &str| {
        let accept = format!("application/json; version={version}");
        let header = vec![("accept".to_owned(), accept)];
        let path = "/documents/api/ui_settings/".to_owned();
        Served::handed(
            "GET".to_owned(),
            path,
            String::new(),
            header,
            (Vec::new(), None),
        )
    };

    let status = ["3", "8", "9", "10", "11"]
        .map(|version| app.served(with(version)).map_or(0, |answer| answer.status));
    let settings = read(&mut app, "ui_settings/");
    let numbers = read(&mut app, "statistics/");

    assert_eq!(status, [406, 406, 200, 200, 406]);
    assert_eq!(settings["user"]["id"], 1);
    assert_eq!(numbers["documents_total"], 1);
    for place in [
        "",
        "tags/",
        "users/",
        "saved_views/",
        "tasks/",
        "storage_paths/",
        "document_types/",
    ] {
        assert!(read(&mut app, place).as_i64().is_none(), "{place}");
    }
    assert_eq!(read(&mut app, "mail_accounts/").as_i64(), None);
    let words = read(&mut app, "search/autocomplete/?term=xx");
    assert_eq!(words, json!([]));
    Ok(())
}
