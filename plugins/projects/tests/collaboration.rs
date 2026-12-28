use crate::common::*;
use acloud::http::Method;
use acloud::pages::{Answer, FileSource};
use acloud::serde_json::{Value, json};
use acloud::sharing::Grantee;

use projects::exports::api;

#[test]
fn links_show_only_issues_the_reader_may_see() {
    let mut w = World::new();
    w.project("ONE");
    w.project("TWO");
    let one = w.issue("ONE", "here");
    w.issue("TWO", "there");
    let detail = w.send(
        &format!("/issue/{one}/links"),
        json!({"issue": "TWO-1", "kind": "relates"}),
    );
    assert_eq!(detail["links"].as_array().unwrap().len(), 1);
    w.member("ONE", BEN, "viewer");
    w.act(BEN);
    assert_eq!(w.read(&format!("/issue/{one}"))["links"], json!([]));
}

#[test]
fn an_attachment_is_kept_shown_and_released_and_watching_is_personal() {
    let mut w = World::new();
    w.project("ATT");
    w.member("ATT", BEN, "viewer");
    let id = w.issue("ATT", "with file");
    let back = json!({"back": "/ATT/issues/ATT-1"});
    let address = format!("/issues/{id}/attachments");
    let nothing = w.app.visit(Method::Post, &address, &back);
    assert!(matches!(nothing, Answer::Invalid(_)), "{nothing:?}");
    w.app
        .stand_ins()
        .attach("plan.png", "image/png", b"generated");
    let sent = w.app.visit(Method::Post, &address, &back);
    assert!(matches!(sent, Answer::Redirect(_)), "{sent:?}");
    let shown = w.app.visit(Method::Get, "/ATT/issues/ATT-1", &json!({}));
    let Answer::Page(screen) = shown else {
        panic!("{shown:?}");
    };
    assert_eq!(screen.files.len(), 2);
    let detail = w.read(&format!("/issue/{id}"));
    assert_eq!(detail["attachments"][0]["name"], "plan.png");
    let attachment = detail["attachments"][0]["id"].as_i64().unwrap();
    let file = format!("/attachment/{attachment}");
    w.act(MIA);
    assert_eq!(w.get(&file).status, 404);
    w.act(BEN);
    assert_eq!(w.get(&file).status, 200);
    assert_eq!(w.app.delete(&file).status, 403);
    w.put(&format!("/issue/{id}/watch"), json!({"watching": true}));
    w.act(ANNA);
    let response = w.app.delete(&file);
    w.ok(response);
    assert_eq!(w.get(&file).status, 404);
}

#[test]
fn a_file_from_the_drive_becomes_a_copy_of_the_issue() {
    let mut w = World::new();
    w.project("DRI");
    w.member("DRI", BEN, "viewer");
    let id = w.issue("DRI", "with plan");
    let folder = w.app.stand_ins().add_folder(None, "plans");
    let plan = w
        .app
        .stand_ins()
        .add_file(Some(&folder), "plan.txt", b"first");
    let send = |w: &mut World, node: &str| {
        let body = json!({"back": "/DRI/issues/DRI-1", "node": node});
        let address = format!("/issues/{id}/attachments/drive");
        w.app.visit(Method::Post, &address, &body)
    };
    let hidden = send(&mut w, &plan);
    assert!(!matches!(hidden, Answer::Redirect(_)), "{hidden:?}");
    for person in [ANNA.0, BEN.0] {
        let shared = Grantee::User(person.to_owned());
        w.app.stand_ins().share_file(&folder, shared, false);
    }
    w.app.stand_ins().give_file(ANNA.0, &folder, false);
    let whole = send(&mut w, &folder);
    assert!(matches!(whole, Answer::Invalid(_)), "{whole:?}");
    let sent = send(&mut w, &plan);
    assert!(matches!(sent, Answer::Redirect(_)), "{sent:?}");

    w.app.stand_ins().write_file(&plan, b"second");
    w.app.stand_ins().take_back_file(ANNA.0, &folder);
    let shown = w.read(&format!("/issue/{id}"))["attachments"][0].clone();
    assert_eq!(shown["name"], "plan.txt");
    w.act(BEN);
    let file = w.get(&format!("/attachment/{}", shown["id"]));
    assert_eq!((file.status, file.body), (200, b"first".to_vec()));
    w.app.stand_ins().give_file(BEN.0, &folder, false);
    let refused = send(&mut w, &plan);
    assert!(!matches!(refused, Answer::Redirect(_)), "{refused:?}");
}

#[test]
fn a_mention_notifies_the_person_who_may_see_the_project() {
    let mut w = World::new();
    w.project("MEN");
    w.member("MEN", BEN, "member");
    let lea = ("lea", "Lea van Dyk");
    w.app.stand_ins().add_person(lea.0, lea.1);
    w.member("MEN", lea, "viewer");
    let id = w.issue("MEN", "talk");
    let before = w.app.stand_ins().notifications.len();
    w.send(
        &format!("/issue/{id}/comments"),
        json!({"body": doc("please look @Ben, @LeavanDyk and @Mia")}),
    );
    let held = w.app.stand_ins();
    let told: Vec<&String> = held.notifications[before..]
        .iter()
        .flat_map(|(to, _)| to)
        .collect();
    assert_eq!(told, ["ben", "lea"]);
}

#[test]
fn other_plugins_read_only_what_the_user_may_see() {
    let mut w = World::new();
    w.project("API");
    w.issue("API", "visible to members");
    let keys = vec!["API-1".to_owned(), "API-9".to_owned()];
    let mine = w.app.run(|| api::get_many(keys.clone())).unwrap();
    assert_eq!(mine.len(), 1);
    assert_eq!(mine[0].status, "To Do");
    assert_eq!(mine[0].href, "/API/issues/API-1");
    let made = w
        .app
        .run(|| {
            api::create(api::NewIssue {
                project_key: "API".to_owned(),
                title: "from a mail".to_owned(),
                text: Some("line one\n\nline two".to_owned()),
            })
        })
        .unwrap();
    assert_eq!(made.key, "API-2");
    let found = w
        .app
        .run(|| api::search("mail".to_owned(), None, 10))
        .unwrap();
    assert_eq!(found.items.len(), 1);
    w.act(BEN);
    assert!(w.app.run(|| api::get_many(keys)).unwrap().is_empty());
    assert!(
        w.app
            .run(|| api::search("mail".to_owned(), None, 10))
            .unwrap()
            .items
            .is_empty()
    );
    let refused = w.app.run(|| {
        api::create(api::NewIssue {
            project_key: "API".to_owned(),
            title: "intruder".to_owned(),
            text: None,
        })
    });
    assert!(refused.is_err());
}

#[test]
fn the_home_page_lists_issues_assigned_to_the_user_and_due() {
    let mut w = World::new();
    w.project("HOME");
    let id = w.issue("HOME", "due soon");
    let response = w.app.patch(
        &format!("/issue/{id}"),
        &json!({"assigneeId": "anna", "dueDate": "2027-01-15"}),
    );
    w.ok(response);
    let home: Value = w.read("/");
    assert_eq!(keys(&home["assigned"]), ["HOME-1"]);
    let start = acloud::Timestamp::from_unix_seconds(1_798_000_000);
    let end = acloud::Timestamp::from_unix_seconds(1_801_000_000);
    let agenda = w.app.agenda(start, end).unwrap();
    assert_eq!(agenda.len(), 1);
    assert_eq!(agenda[0].path, "/HOME/issues/HOME-1");
}

#[test]
fn the_day_of_the_home_page_is_the_day_where_the_person_is() {
    let mut w = World::new();
    w.project("HOME");
    for (title, due) in [
        ("yesterday", "2027-01-14"),
        ("today", "2027-01-15"),
        ("tomorrow", "2027-01-16"),
    ] {
        let id = w.issue("HOME", title);
        let change = json!({"assigneeId": "anna", "dueDate": due});
        let response = w.app.patch(&format!("/issue/{id}"), &change);
        w.ok(response);
    }
    let midnight = "2027-01-15T00:00:00Z"
        .parse::<acloud::Timestamp>()
        .unwrap()
        .unix_seconds();
    for east in [-10, -5, 0, 1, 9, 13] {
        let start = midnight - east * 3_600;
        let at = acloud::Timestamp::from_unix_seconds;
        let agenda = w.app.agenda(at(start), at(start + 86_400)).unwrap();
        let titles: Vec<&str> = agenda.iter().map(|entry| entry.title.as_str()).collect();
        assert_eq!(titles, ["today"], "{east} hours east");
        assert!(agenda[0].starts_at.is_none());
    }
}

#[test]
fn a_comment_for_a_role_stays_hidden_from_everyone_else() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", BEN, "viewer");
    w.member("WEB", MIA, "member");
    let issue = w.issue("WEB", "Quay wall");
    w.act(BEN);
    w.put(&format!("/issue/{issue}/watch"), json!({"watching": true}));
    w.act(ANNA);
    let path = format!("/issue/{issue}/comments");
    let secret = json!({"body": doc("The budget is granite"), "audience": 2});
    let made = w.send(&path, secret);
    assert_eq!(made["comments"][0]["audience"], 2);
    let comment = made["comments"][0]["id"].as_i64().unwrap();
    assert!(w.found("text ~ granite").is_empty());

    w.act(MIA);
    let seen = w.read(&format!("/issue/{issue}"));
    assert_eq!(seen["comments"].as_array().unwrap().len(), 1);
    let above = json!({"body": doc("For the chiefs"), "audience": 3});
    assert_eq!(w.app.post(&path, &above).status, 422);

    w.act(BEN);
    assert_eq!(w.read(&format!("/issue/{issue}"))["comments"], json!([]));
    w.act(ANNA);
    w.member("WEB", BEN, "member");
    w.send(&path, json!({"body": doc("Chiefs only"), "audience": 3}));
    w.act(BEN);
    let seen = w.read(&format!("/issue/{issue}"));
    assert_eq!(seen["comments"][0]["id"], comment);
    assert_eq!(seen["comments"].as_array().unwrap().len(), 1);
}

#[test]
fn parents_labels_reporter_and_watchers_are_chosen_on_the_issue() {
    let mut w = World::new();
    w.project("PCK");
    w.member("PCK", BEN, "member");
    let epic_type = w.named("PCK", "types", "Epic");
    let epic = w.send(
        "/PCK/issues",
        json!({"typeId": epic_type, "summary": "Harbour"}),
    );
    let id = w.issue("PCK", "Lamp");
    let changed = w.app.patch(
        &format!("/issue/{id}"),
        &json!({"labels": ["light"], "reporterId": "ben", "parentId": epic["id"]}),
    );
    let changed = w.ok(changed);
    assert_eq!(changed["reporterName"], "Ben");
    let told = changed["activity"].as_array().unwrap();
    assert!(told.iter().any(|entry| entry["field"] == "reporter"));
    let picks = w.read(&format!("/issue/{id}/picks"));
    assert_eq!(picks["labels"], json!(["light"]));
    assert_eq!(picks["parents"][0]["id"], epic["id"]);
    assert_eq!(picks["parents"].as_array().unwrap().len(), 1);

    let path = format!("/issue/{id}/watch");
    w.put(&path, json!({"watching": true, "person": "ben"}));
    let foreign = json!({"watching": true, "person": "mia"});
    assert_eq!(w.app.put(&path, &foreign).status, 422);
    w.act(MIA);
    assert_eq!(w.get(&format!("/issue/{id}/picks")).status, 404);
}

#[test]
fn a_comment_is_answered_and_gets_reactions() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", BEN, "member");
    w.member("WEB", MIA, "viewer");
    let issue = w.issue("WEB", "Quay wall");
    let made = w.send(
        &format!("/issue/{issue}/comments"),
        json!({"body": doc("For the crew"), "audience": 2}),
    );
    let first = made["comments"][0]["id"].as_i64().unwrap();
    let answers = format!("/comment/{first}/answers");
    let reaction = format!("/comment/{first}/reaction");
    let thumb = |given: bool| json!({"sign": "👍", "given": given});

    w.act(MIA);
    assert_eq!(
        w.app.post(&answers, &json!({"body": doc("Hm")})).status,
        404
    );
    assert_eq!(w.app.put(&reaction, &thumb(true)).status, 404);

    w.act(BEN);
    let shown = w.send(&answers, json!({"body": doc("Agreed")}));
    let answer = &shown["comments"][1];
    assert_eq!(answer["answersId"], first);
    assert_eq!(answer["audience"], 2, "an answer never reaches more people");
    let second = answer["id"].as_i64().unwrap();
    w.put(&reaction, thumb(true));
    w.put(&reaction, thumb(true));
    for odd in ["x", "", "Käse", "täglich", "🎉 yes", &"🎉".repeat(17)] {
        let odd = json!({"sign": odd, "given": true});
        assert_eq!(w.app.put(&reaction, &odd).status, 422, "{odd}");
    }

    w.act(ANNA);
    let deeper = w.send(
        &format!("/comment/{second}/answers"),
        json!({"body": doc("Then we start")}),
    );
    assert_eq!(deeper["comments"][2]["answersId"], first);
    w.put(&reaction, thumb(true));
    let given = w.read(&format!("/issue/{issue}"))["comments"][0]["reactions"].clone();
    assert_eq!(given[0]["count"], 2);
    assert_eq!(given[0]["mine"], true);
    w.put(&reaction, thumb(false));
    let given = w.read(&format!("/issue/{issue}"))["comments"][0]["reactions"].clone();
    assert_eq!(given[0]["count"], 1);
    assert_eq!(given[0]["mine"], false);

    assert_eq!(w.app.delete(&format!("/comment/{first}")).status, 204);
    let left = w.read(&format!("/issue/{issue}"))["comments"].clone();
    assert_eq!(left.as_array().unwrap().len(), 2);
    assert!(
        left.as_array()
            .unwrap()
            .iter()
            .all(|c| c["answersId"].is_null())
    );
}

#[test]
fn all_files_come_in_one_download_and_none_overwrites_another() {
    let mut w = World::new();
    w.project("ATT");
    let id = w.issue("ATT", "with files");
    let address = "/ATT/issues/ATT-1?pack=true";
    let empty = w.app.visit(Method::Get, address, &json!({}));
    assert!(matches!(empty, Answer::Invalid(_)), "{empty:?}");
    for (name, bytes) in [
        ("note.txt", "123456789"),
        ("NOTE.txt", "second"),
        ("pläne/a", ""),
    ] {
        w.app
            .stand_ins()
            .attach(name, "text/plain", bytes.as_bytes());
    }
    let back = json!({"back": "/ATT/issues/ATT-1"});
    w.app
        .visit(Method::Post, &format!("/issues/{id}/attachments"), &back);
    let Answer::Page(screen) = w.app.visit(Method::Get, address, &json!({})) else {
        panic!("no page");
    };
    let shown = screen.files.iter().find(|file| file.key == "all-files");
    let FileSource::Blob(blob) = &shown.unwrap().source else {
        panic!("no blob");
    };
    let bytes = w.app.run(|| acloud::blobs::get(blob)?.bytes()).unwrap();
    let holds = |part: &[u8]| bytes.windows(part.len()).filter(|at| *at == part).count();
    assert_eq!(holds(b"PK\x03\x04"), 3);
    assert_eq!(holds(&0xCBF4_3926_u32.to_le_bytes()), 2);
    assert_eq!(holds(b"NOTE (2).txt"), 2);
    assert_eq!(holds("pläne_a".as_bytes()), 2);
}

#[test]
fn any_sign_is_a_reaction_but_one_person_gives_at_most_twenty() {
    let mut w = World::new();
    w.project("WEB");
    let issue = w.issue("WEB", "Quay wall");
    let made = w.send(
        &format!("/issue/{issue}/comments"),
        json!({"body": doc("For the crew")}),
    );
    let reaction = format!("/comment/{}/reaction", made["comments"][0]["id"]);
    let give = |sign: &str, given: bool| json!({"sign": sign, "given": given});
    let animals = ('\u{1f400}'..'\u{1f40d}').map(String::from);
    for sign in animals.chain(["🦭", "ℹ️", "Ⓜ️", "1️⃣", "🇩🇪", "👨‍👩‍👧", "👩🏽‍❤️‍💋‍👨🏿"].map(String::from))
    {
        w.put(&reaction, give(&sign, true));
    }
    assert_eq!(w.app.put(&reaction, &give("🎈", true)).status, 422);
    w.put(&reaction, give("🦭", true));
    w.put(&reaction, give("🦭", false));
    w.put(&reaction, give("🎈", true));
}
