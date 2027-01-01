use acloud::http::Method;
use acloud::serde_json::{Value, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

#[path = "../../../../kit/marked.rs"]
mod marked;

use super::world::{LETTER, MIXED, give, names, settle, shelf, started};

fn seen(app: &mut TestApp) -> String {
    [
        "",
        "?words=süßmilch",
        "?words=secret",
        "?show=unread",
        "?show=twice",
    ]
    .map(|query| shelf(app, query).to_string())
    .join("\n")
}

fn shared(app: &mut TestApp) -> acloud::Result<String> {
    let folder = app.stand_ins().add_folder(None, "Team");
    app.stand_ins().add_file(Some(&folder), "secret.pdf", MIXED);
    app.stand_ins().add_group("7", "Team", &["2"]);
    app.stand_ins()
        .share_file(&folder, Grantee::Group("7".to_owned()), false);
    give(app, "1", &folder);
    app.sign_in("2", "Ada");
    give(app, "2", &folder);
    app.run_workers()?;
    app.news_were_missed()?;
    Ok(folder)
}

#[test]
fn who_loses_a_common_folder_learns_nothing_more_of_it() -> acloud::Result<()> {
    let mut app = started()?;
    shared(&mut app)?;
    let before = shelf(&mut app, "");

    let path = format!("/documents/{}/text", before["rows"][0]["id"]);
    let text = app.visit(Method::Get, &path, &json!({}));
    app.stand_ins().add_group("7", "Team", &[]);
    let refused = app.visit(Method::Get, &path, &json!({}));
    let after = seen(&mut app);
    app.sign_in("1", "Bea");
    let owner = shelf(&mut app, "");

    assert_eq!(names(&before), ["secret.pdf"]);
    assert!(
        super::world::props(text)["pages"][1]["text"]
            .to_string()
            .contains("Übersee")
    );
    assert!(!matches!(refused, acloud::pages::Answer::Data(_)));
    assert!(
        !after.contains("secret.pdf") && !after.contains("Team"),
        "{after}"
    );
    assert!(after.contains(r#""all":0"#), "{after}");
    assert_eq!(names(&owner), ["secret.pdf"]);
    Ok(())
}

#[test]
fn a_person_without_the_right_never_gets_what_another_gave() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "Private");
    app.stand_ins()
        .add_file(Some(&folder), "secret.pdf", LETTER);
    give(&mut app, "1", &folder);
    app.run_workers()?;

    app.sign_in("2", "Ada");
    let stolen = app.visit(Method::Post, "/folders", &json!({ "folder": folder }));
    settle(&mut app)?;
    let after = seen(&mut app);

    assert!(!matches!(stolen, acloud::pages::Answer::Data(_)));
    assert!(
        !after.contains("secret.pdf") && !after.contains("Private"),
        "{after}"
    );
    Ok(())
}

fn meddle(app: &mut TestApp, document: &Value, shelf: &Value) {
    let sender = &shelf["senders"][0]["id"];
    app.visit(
        Method::Post,
        "/fields",
        &json!({ "ids": [document], "fields": { "kind": "" } }),
    );
    app.visit(
        Method::Post,
        "/tags",
        &json!({ "ids": [document], "tag": "Mine", "on": true }),
    );
    app.visit(
        Method::Put,
        &format!("/labels/{sender}"),
        &json!({ "name": "Other" }),
    );
    app.visit(Method::Delete, &format!("/labels/{sender}"), &json!({}));
    app.visit(
        Method::Delete,
        &format!("/views/{}", shelf["views"][0]["id"]),
        &json!({}),
    );
    app.visit(
        Method::Delete,
        &format!("/folders/{}", shelf["folders"][0]["source"]),
        &json!({}),
    );
}

#[test]
fn names_views_and_changes_of_one_person_do_not_reach_another() -> acloud::Result<()> {
    let mut app = started()?;
    shared(&mut app)?;
    app.sign_in("1", "Bea");
    let mine = shelf(&mut app, "")["rows"][0]["id"].clone();
    let fields = json!({ "sender": "Clinic", "kind": "Finding", "date": "2026-02-02" });
    app.visit(
        Method::Post,
        "/fields",
        &json!({ "ids": [mine], "fields": fields }),
    );
    app.visit(
        Method::Post,
        "/tags",
        &json!({ "ids": [mine], "tag": "Illness", "on": true }),
    );
    app.visit(
        Method::Post,
        "/views",
        &json!({ "name": "Doctors", "wanted": { "words": "clinic" } }),
    );
    let of_one = shelf(&mut app, "");

    app.sign_in("2", "Ada");
    let of_two = seen(&mut app);
    let sender = of_one["senders"][0]["id"].clone();
    let place = of_one["folders"][0]["id"].clone();
    let by_sender = shelf(&mut app, &format!("?sender={sender}"));
    let by_place = shelf(&mut app, &format!("?place={place}"));
    meddle(&mut app, &mine, &of_one);
    app.sign_in("1", "Bea");
    let still = shelf(&mut app, "");

    for word in ["Clinic", "Finding", "Illness", "Doctors", "2026-02-02"] {
        assert!(!of_two.contains(word), "{word}");
    }
    assert_eq!(
        (by_sender["total"].clone(), by_place["total"].clone()),
        (json!(0), json!(0))
    );
    assert_eq!(still, of_one);
    Ok(())
}

#[test]
fn a_person_who_is_removed_leaves_nothing() -> acloud::Result<()> {
    let mut app = started()?;
    shared(&mut app)?;
    let mine: Value = shelf(&mut app, "")["rows"][0]["id"].clone();
    app.visit(
        Method::Post,
        "/tags",
        &json!({ "ids": [mine], "tag": "Mine", "on": true }),
    );

    app.deliver(acloud::events::platform::PERSON_REMOVED, "2")?;
    let left = app.run(|| {
        acloud::db::statement(
            r#"SELECT (SELECT count(*) FROM "document" WHERE "person" = '2')
                    + (SELECT count(*) FROM "source" WHERE "person" = '2')
                    + (SELECT count(*) FROM "label" WHERE "person" = '2')
                    + (SELECT count(*) FROM "tagged")"#,
        )
        .one::<(i64,)>()
    })?;
    app.sign_in("1", "Bea");

    assert_eq!(left, Some((0,)));
    assert_eq!(names(&shelf(&mut app, "")), ["secret.pdf"]);
    Ok(())
}

#[test]
fn every_row_marked_to_go_goes_with_the_person() -> acloud::Result<()> {
    let mut app = started()?;
    let apart = marked::Apart {
        whole: &["place.person"],
        ..Default::default()
    };
    marked::all_marked_rows_go(&mut app, ["2", "3"], &apart, |app| {
        let heard = app.deliver(acloud::events::platform::PERSON_REMOVED, "2");
        heard.expect("it is heard");
    })?;
    Ok(())
}
