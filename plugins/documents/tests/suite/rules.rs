use acloud::Timestamp;
use acloud::db::statement;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

use super::order::{bill, confirm, learnt, post, row, three};
use super::world::{all_done, folder_with, names, props, settle, shelf, started};

type Sent = (Vec<String>, String, String, Vec<(String, String)>);

fn told(app: &mut TestApp) -> acloud::Result<Vec<Sent>> {
    app.run(|| {
        statement(r#"UPDATE "telling" SET "made" = $1"#)
            .bind(Timestamp::from_unix_seconds(0))
            .execute()
    })?;
    all_done(app)?;
    let sent = std::mem::take(&mut app.stand_ins().notifications);
    let told = sent
        .into_iter()
        .map(|(to, one)| (to, one.kind, one.path, one.arguments));
    Ok(told.collect())
}

fn add(app: &mut TestApp, folder: &str, name: &str, letter: &[u8]) -> acloud::Result<String> {
    let file = app.stand_ins().add_file(Some(folder), name, letter);
    settle(app)?;
    learnt(app)?;
    Ok(file)
}

fn day(app: &mut TestApp, ago: i64) -> acloud::Result<String> {
    let day = app.run(|| {
        statement(
            "SELECT to_char(now() - interval '8 hours' - $1 * interval '1 day', 'YYYY-MM-DD')",
        )
        .bind(ago)
        .one::<(String,)>()
    })?;
    Ok(day.unwrap_or_default().0)
}

fn tyres(number: &str) -> Vec<u8> {
    bill(
        "Reifen Lindqvist",
        "01.10.2025",
        number,
        "vier Winterreifen",
    )
}

#[test]
fn only_what_comes_after_a_rule_is_told() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = three(&mut app)?;
    let rule = json!({ "words": "winterreifen", "tells_me": true, "note": "Bitte zahlen" });
    post(&mut app, "/rules", &rule);
    all_done(&mut app)?;
    let old = told(&mut app)?;
    add(&mut app, &folder, "d.pdf", &tyres("88123"))?;
    let new = told(&mut app)?;
    let id = row(&mut app, "d.pdf")["id"].to_string();
    settle(&mut app)?;

    assert!(old.is_empty(), "{old:?}");
    let words = [
        ("title", "Reifen Lindqvist, 88123"),
        ("note", "Bitte zahlen"),
    ];
    let words = words.map(|(name, value)| (name.to_owned(), value.to_owned()));
    let [(to, kind, path, arguments)] = new.as_slice() else {
        panic!("{new:?}");
    };
    assert_eq!((to, kind.as_str()), (&vec!["1".to_owned()], "fits_note"));
    assert_eq!(path, &format!("/?one={id}"));
    assert!(
        words.iter().all(|word| arguments.contains(word)),
        "{arguments:?}"
    );
    assert_eq!(names(&shelf(&mut app, &path[1..])), ["d.pdf"]);
    assert!(told(&mut app)?.is_empty());
    Ok(())
}

#[test]
fn a_tag_set_later_makes_an_old_document_fit() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let ids = json!([row(&mut app, "a.pdf")["id"]]);
    let rule =
        json!({ "has_tag": "Steuer", "tells_me": true, "tag": "Berater", "takes": "Steuer" });
    post(&mut app, "/rules", &rule);
    all_done(&mut app)?;
    let before = told(&mut app)?;
    post(
        &mut app,
        "/tags",
        &json!({ "ids": ids, "tag": "Steuer", "on": true }),
    );
    learnt(&mut app)?;

    let tags = shelf(&mut app, "")["tags"].clone();
    let id_of = |name: &str| {
        let all = tags.as_array().cloned().unwrap_or_default();
        let found = all.into_iter().find(|tag| tag["name"] == name);
        found.unwrap_or_default()["id"].clone()
    };
    let one = row(&mut app, "a.pdf");
    assert_eq!((before.len(), told(&mut app)?.len()), (0, 1));
    assert_eq!(one["tags"], json!([id_of("Berater")]));
    assert!(
        !one["about"]["maybe"]
            .to_string()
            .contains(&id_of("Steuer").to_string())
    );
    Ok(())
}

#[test]
fn one_rule_leads_to_the_next_and_ends() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    post(
        &mut app,
        "/rules",
        &json!({ "has_tag": "B", "tag": "A", "takes": "B" }),
    );
    post(&mut app, "/rules", &json!({ "has_tag": "A", "tag": "B" }));
    post(
        &mut app,
        "/rules",
        &json!({ "words": "bremsen", "tag": "A", "names": "Autohaus" }),
    );
    for _ in 0..4 {
        learnt(&mut app)?;
    }

    let all = shelf(&mut app, "");
    let one = row(&mut app, "a.pdf");
    assert_eq!(all["state"]["ordering"], false);
    let sender = all["senders"].as_array().into_iter().flatten();
    let named = sender.filter(|sender| sender["id"] == one["sender"]);
    assert_eq!(
        named.map(|sender| &sender["name"]).collect::<Vec<_>>(),
        ["Autohaus"]
    );
    assert_eq!(one["tags"].as_array().map(Vec::len), Some(1));
    Ok(())
}

#[test]
fn a_changed_file_is_told_each_time() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = three(&mut app)?;
    post(
        &mut app,
        "/rules",
        &json!({ "moment": "changed", "words": "winterreifen", "tells_me": true }),
    );
    learnt(&mut app)?;
    let file = add(&mut app, &folder, "d.pdf", &tyres("88123"))?;
    let new = told(&mut app)?.len();
    let mut times = Vec::new();
    for number in ["88124", "88125"] {
        app.stand_ins().write_file(&file, &tyres(number));
        settle(&mut app)?;
        learnt(&mut app)?;
        times.push(told(&mut app)?.len());
        settle(&mut app)?;
        times.push(told(&mut app)?.len());
    }

    assert_eq!((new, times), (0, vec![1, 0, 1, 0]));
    Ok(())
}

#[test]
fn a_day_counted_from_the_letter_is_reached_once() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let id = row(&mut app, "a.pdf")["id"].clone();
    let soon = day(&mut app, 9)?;
    let set = json!({ "ids": [id], "fields": { "date": soon } });
    post(&mut app, "/fields", &set);
    let rule = json!({ "moment": "day", "days": 10, "tag": "Fällig", "tells_me": true });
    post(&mut app, "/rules", &rule);
    learnt(&mut app)?;
    let before = (
        row(&mut app, "a.pdf")["tags"].clone(),
        told(&mut app)?.len(),
    );
    app.run(|| {
        statement(r#"UPDATE "rule" SET "days" = 9, "looked" = to_char(looked::date - interval '1 day', 'YYYY-MM-DD')"#)
            .execute()
    })?;
    learnt(&mut app)?;
    let after = told(&mut app)?;
    learnt(&mut app)?;

    assert_eq!(before, (json!([]), 0));
    assert_eq!(after.len(), 1, "{after:?}");
    assert_eq!(
        row(&mut app, "a.pdf")["tags"].as_array().map(Vec::len),
        Some(1)
    );
    let old = row(&mut app, "c.pdf");
    assert_eq!(
        (&old["tags"], old["about"]["maybe"].as_array().map(Vec::len)),
        (&json!([]), Some(1))
    );
    assert!(told(&mut app)?.is_empty());
    Ok(())
}

#[test]
fn others_hear_only_of_files_they_may_open_and_only_the_name() -> acloud::Result<()> {
    let mut app = started()?;
    app.stand_ins().add_person("2", "Ada");
    app.stand_ins().add_person("3", "Bo");
    let folder = folder_with(&mut app, &[])?;
    let rule = json!({ "words": "winterreifen", "names": "Geheimname", "tag": "Geheimwort",
                       "people": ["2", "3"] });
    post(&mut app, "/rules", &rule);
    learnt(&mut app)?;
    let file = app
        .stand_ins()
        .add_file(Some(&folder), "d.pdf", &tyres("88123"));
    app.stand_ins()
        .share_file(&file, Grantee::User("2".to_owned()), false);
    settle(&mut app)?;
    learnt(&mut app)?;
    let sent = told(&mut app)?;

    let [(to, kind, path, arguments)] = sent.as_slice() else {
        panic!("{sent:?}");
    };
    assert_eq!((to, kind.as_str()), (&vec!["2".to_owned()], "told"));
    assert!(arguments.contains(&("title".to_owned(), "d.pdf".to_owned())));
    assert!(
        !format!("{arguments:?}").contains("Geheim") && !format!("{arguments:?}").contains("88123")
    );

    app.sign_in("3", "Bo");
    let real = app.visit(Method::Get, path, &json!({}));
    let made_up = app.visit(Method::Get, "/told/987654", &json!({}));
    assert_eq!(props(real), json!({ "file": file, "name": "d.pdf" }));
    assert_eq!(props(made_up), json!({ "file": "987654", "name": "" }));
    app.sign_in("1", "Bea");
    assert!(matches!(
        app.visit(Method::Get, path, &json!({})),
        Answer::Redirect(_)
    ));
    Ok(())
}

#[test]
fn many_at_once_are_one_notice_unless_somebody_may_not_see_all() -> acloud::Result<()> {
    let mut app = started()?;
    app.stand_ins().add_person("2", "Ada");
    let folder = folder_with(&mut app, &[])?;
    let rule = json!({ "words": "winterreifen", "tells_me": true, "people": ["2"] });
    post(&mut app, "/rules", &rule);
    learnt(&mut app)?;
    let mut files = Vec::new();
    for at in 0..5 {
        let letter = tyres(&format!("8812{at}"));
        files.push(
            app.stand_ins()
                .add_file(Some(&folder), &format!("{at}.pdf"), &letter),
        );
    }
    for file in &files[..2] {
        app.stand_ins()
            .share_file(file, Grantee::User("2".to_owned()), false);
    }
    settle(&mut app)?;
    learnt(&mut app)?;
    let sent = told(&mut app)?;

    let to = |person: &str| -> Vec<String> {
        let mine = sent
            .iter()
            .filter(|(to, ..)| to.iter().any(|one| one == person));
        mine.map(|(_, kind, ..)| kind.clone()).collect()
    };
    assert_eq!(
        (to("1"), to("2")),
        (vec!["fits_many".to_owned()], vec!["told".to_owned(); 2])
    );
    let count = ("count".to_owned(), "5".to_owned());
    assert!(
        sent.iter()
            .any(|(.., arguments)| arguments.contains(&count))
    );
    Ok(())
}

#[test]
fn a_rule_is_changed_only_by_its_person_and_counts_before_it_is_kept() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let rule = json!({ "words": "winterreifen", "tag": "Auto" });
    post(&mut app, "/rules", &rule);
    learnt(&mut app)?;
    let id = shelf(&mut app, "")["rules"][0]["id"].clone();
    let place = shelf(&mut app, "")["folders"][0]["id"].clone();
    let path = format!("/rules/{id}");
    app.sign_in("2", "Ada");
    let foreign = app.visit(Method::Put, &path, &rule);
    let placed = post(
        &mut app,
        "/rules",
        &json!({ "place": place, "tag": "Auto" }),
    );
    let counted = props(app.visit(Method::Get, "/rules/tried?words=winterreifen", &json!({})));
    app.sign_in("1", "Bea");
    let own = props(app.visit(Method::Get, "/rules/tried?words=winterreifen", &json!({})));
    let next = json!({ "place": place, "words": "eiche", "tag": "Möbel" });
    app.visit(Method::Put, &path, &next);
    learnt(&mut app)?;

    assert_eq!(
        (format!("{foreign:?}"), format!("{placed:?}")),
        ("NotFound".into(), "NotFound".into())
    );
    assert_eq!((counted, own), (json!(0), json!(1)));
    let rules = shelf(&mut app, "")["rules"].clone();
    assert_eq!(
        (rules.as_array().map(Vec::len), &rules[0]["words"]),
        (Some(1), &json!("eiche"))
    );
    assert_eq!(row(&mut app, "c.pdf")["tags"], json!([rules[0]["tag"]]));
    Ok(())
}

#[test]
fn a_rule_needs_a_condition_a_result_and_people_who_are_there() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    for rule in [
        json!({ "tag": "Auto" }),
        json!({ "words": "eiche" }),
        json!({ "words": "eiche", "tag": "A", "takes": "A" }),
        json!({ "words": "eiche", "people": ["77"] }),
        json!({ "moment": "day", "days": 99_999, "tag": "A" }),
        json!({ "words": "eiche", "tells_me": true, "note": "x".repeat(201) }),
    ] {
        post(&mut app, "/rules", &rule);
    }
    assert_eq!(shelf(&mut app, "")["rules"], json!([]));

    app.stand_ins().add_person("2", "Ada");
    let found = props(app.visit(Method::Get, "/people?words=Ada", &json!({})));
    assert_eq!(found, json!([{ "id": "2", "name": "Ada" }]));
    let rule = json!({ "is_kind": "Rechnung", "people": ["2"], "kind": "Beleg" });
    post(&mut app, "/rules", &rule);
    confirm(&mut app, "a.pdf");
    learnt(&mut app)?;
    let kept: Value = shelf(&mut app, "")["rules"][0].clone();
    assert_eq!(kept["people"], found);
    app.run(|| statement(r#"SELECT count(*) FROM "followed" WHERE "is_open""#).one::<(i64,)>())
        .map(|open| assert_eq!(open, Some((2,))))
}

#[test]
fn a_rule_whose_folder_went_points_to_none_of_the_folders_shown() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = three(&mut app)?;
    let cars = app.stand_ins().add_folder(Some(&folder), "Cars");
    settle(&mut app)?;
    let shown = |app: &mut TestApp| {
        let shelf = shelf(app, "");
        let folders = shelf["folders"].as_array().cloned().unwrap_or_default();
        let cars = folders.iter().find(|one| one["root"] == false).cloned();
        let has_rules = folders
            .iter()
            .any(|one| one["id"] == shelf["rules"][0]["place"]);
        (cars.map(|one| one["id"].clone()), has_rules)
    };
    let (place, _) = shown(&mut app);
    let rule = json!({ "place": place, "tag": "Auto" });
    post(&mut app, "/rules", &rule);
    assert_eq!(shown(&mut app), (place.clone(), true));

    app.stand_ins().remove_file(&cars);
    settle(&mut app)?;
    assert_eq!(shown(&mut app), (None, false));
    app.stand_ins().add_folder(Some(&folder), "Cars");
    settle(&mut app)?;

    let (back, has_rules) = shown(&mut app);
    assert!(back.is_some() && back != place);
    assert!(!has_rules);
    Ok(())
}
