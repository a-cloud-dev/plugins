use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

use super::world::{
    LETTER, LOCKED, all_done, folder_with, give, names, props, settle, shelf, started,
};

const BOOK: &[u8] = include_bytes!("../sheets/pages/book.pdf");
const GUARDED: &[u8] = include_bytes!("../sheets/pages/guarded.pdf");
const INVOICE: &[u8] = include_bytes!("../sheets/pages/invoice.pdf");
const SIGNED: &[u8] = include_bytes!("../sheets/pages/signed.pdf");

fn writable(app: &mut TestApp, files: &[(&str, &[u8])]) -> acloud::Result<String> {
    let folder = folder_with(app, files)?;
    app.stand_ins().give_file("1", &folder, true);
    Ok(folder)
}

fn row(app: &mut TestApp, name: &str) -> Value {
    let all = shelf(app, "");
    let rows = all["rows"].as_array().cloned().unwrap_or_default();
    let found = rows.into_iter().find(|row| row["name"] == name);
    found.unwrap_or_default()
}

fn plan(sources: &[&Value], results: &[&[(i64, i64, i64)]]) -> Value {
    let leaf = |(source, page, turns): &(i64, i64, i64)| json!({ "source": source, "page": page, "turns": turns });
    let source = |row: &&Value| json!({ "id": row["id"], "version": row["version"] });
    let leaves = |one: &&[(i64, i64, i64)]| one.iter().map(leaf).collect::<Vec<Value>>();
    json!({
        "sources": sources.iter().map(source).collect::<Vec<Value>>(),
        "results": results.iter().map(leaves).collect::<Vec<Vec<Value>>>(),
        "folder": null,
        "anyway": false,
    })
}

fn save_anyway(app: &mut TestApp, plan: &Value) -> Value {
    let mut plan = plan.clone();
    plan["anyway"] = json!(true);
    save(app, &plan)
}

fn save(app: &mut TestApp, plan: &Value) -> Value {
    props(app.visit(Method::Post, "/pages", plan))
}

fn text(app: &mut TestApp, row: &Value) -> Vec<String> {
    let read = props(app.visit(
        Method::Get,
        &format!("/documents/{}/text", row["id"]),
        &json!({}),
    ));
    let pages = read["pages"].as_array().cloned().unwrap_or_default();
    let first = |page: &Value| {
        let text = page["text"].as_str().unwrap_or_default();
        text.lines().next().unwrap_or_default().to_owned()
    };
    pages.iter().map(first).collect()
}

#[test]
fn pages_are_turned_and_ordered_as_a_new_version_that_is_read_again() -> acloud::Result<()> {
    let mut app = started()?;
    writable(&mut app, &[("book.pdf", BOOK)])?;
    let book = row(&mut app, "book.pdf");
    let screen = props(app.visit(
        Method::Get,
        &format!("/pages?ids={}", book["id"]),
        &json!({}),
    ));
    assert_eq!(screen["writable"], true);
    assert_eq!(screen["folder"], "Letters");
    assert_eq!(screen["papers"][0]["name"], "book.pdf");

    let wanted = plan(&[&book], &[&[(0, 2, 0), (0, 0, 1)]]);
    let done = save_anyway(&mut app, &wanted);
    assert_eq!(
        done,
        json!({ "outcome": "saved", "replaced": true, "made": [], "loss": null })
    );
    all_done(&mut app)?;

    let new = row(&mut app, "book.pdf");
    assert_eq!(new["id"], book["id"]);
    assert_ne!(new["version"], book["version"]);
    assert_eq!(new["pages"], 2);
    let words = ["Seite drei Leuchtturm", "Seite eins Ankerplatz"];
    assert_eq!(text(&mut app, &new), words);
    assert!(names(&shelf(&mut app, "?words=Bootssteg")).is_empty());

    let again = save_anyway(&mut app, &wanted);
    assert_eq!(again["outcome"], "changed");
    assert_eq!(row(&mut app, "book.pdf")["version"], new["version"]);
    Ok(())
}

#[test]
fn a_file_is_split_and_the_parts_lie_beside_it() -> acloud::Result<()> {
    let mut app = started()?;
    writable(&mut app, &[("book.pdf", BOOK)])?;
    let book = row(&mut app, "book.pdf");

    let parts: [&[(i64, i64, i64)]; 3] = [&[(0, 0, 0), (0, 1, 0)], &[(0, 2, 0)], &[(0, 3, 0)]];
    let done = save_anyway(&mut app, &plan(&[&book], &parts));
    all_done(&mut app)?;

    assert_eq!(done["made"], json!(["book (2).pdf", "book (3).pdf"]));
    let mut all = names(&shelf(&mut app, "?show=open"));
    all.sort();
    assert_eq!(all, ["book (2).pdf", "book (3).pdf", "book.pdf"]);
    let found = names(&shelf(&mut app, "?words=Leuchtturm"));
    assert_eq!(found, ["book (2).pdf"]);
    Ok(())
}

#[test]
fn several_files_become_one_and_the_others_stay() -> acloud::Result<()> {
    let mut app = started()?;
    writable(&mut app, &[("book.pdf", BOOK), ("letter.pdf", LETTER)])?;
    let (book, letter) = (row(&mut app, "book.pdf"), row(&mut app, "letter.pdf"));

    let done = save_anyway(
        &mut app,
        &plan(&[&letter, &book], &[&[(0, 0, 0), (1, 3, 0), (0, 1, 0)]]),
    );
    all_done(&mut app)?;

    assert_eq!(done["outcome"], "saved");
    let joined = row(&mut app, "letter.pdf");
    assert_eq!(joined["pages"], 3);
    assert_eq!(text(&mut app, &joined)[1], "Seite vier Netzflicker");
    assert_eq!(row(&mut app, "book.pdf")["version"], book["version"]);
    Ok(())
}

#[test]
fn a_file_that_may_only_be_read_is_never_changed() -> acloud::Result<()> {
    let mut app = started()?;
    folder_with(&mut app, &[("book.pdf", BOOK)])?;
    let book = row(&mut app, "book.pdf");
    let mut wanted = plan(&[&book], &[&[(0, 1, 0)]]);
    let screen = props(app.visit(
        Method::Get,
        &format!("/pages?ids={}", book["id"]),
        &json!({}),
    ));
    assert_eq!(screen["writable"], false);
    assert_eq!(screen["folder"], Value::Null);

    assert_eq!(save_anyway(&mut app, &wanted)["outcome"], "asks");
    let mine = app.stand_ins().add_folder(None, "Neu");
    app.stand_ins().give_file("1", &mine, false);
    wanted["folder"] = json!(mine);
    assert!(save_anyway(&mut app, &wanted)["outcome"].is_null());
    app.stand_ins().give_file("1", &mine, true);
    let done = save_anyway(&mut app, &wanted);
    all_done(&mut app)?;

    let told = json!({ "outcome": "saved", "replaced": false, "made": ["book.pdf"], "loss": null });
    assert_eq!(done, told);
    let all = shelf(&mut app, "");
    let pages = all["rows"].as_array().cloned().unwrap_or_default();
    let mut pages: Vec<i64> = pages
        .iter()
        .filter_map(|row| row["pages"].as_i64())
        .collect();
    pages.sort_unstable();
    assert_eq!(pages, [1, 4]);
    Ok(())
}

#[test]
fn a_password_is_taken_off_and_never_kept() -> acloud::Result<()> {
    let mut app = started()?;
    writable(
        &mut app,
        &[("locked.pdf", LOCKED), ("guarded.pdf", GUARDED)],
    )?;
    let locked = row(&mut app, "locked.pdf");
    assert_eq!(locked["reason"], "locked");
    let path = format!("/documents/{}/unlocked", locked["id"]);
    let open = |app: &mut TestApp, password: &str| {
        let asked = json!({ "version": locked["version"], "password": password, "folder": null });
        props(app.visit(Method::Post, &path, &asked))
    };

    for wrong in ["", "falsch"] {
        assert_eq!(open(&mut app, wrong)["outcome"], "locked", "{wrong}");
    }
    let plan_for = plan(&[&locked], &[&[(0, 0, 0)]]);
    assert_eq!(save(&mut app, &plan_for)["outcome"], "locked");
    assert_eq!(open(&mut app, "geheim")["replaced"], true);
    all_done(&mut app)?;

    let free = row(&mut app, "locked.pdf");
    assert_eq!(free["state"], "done");
    assert_eq!(names(&shelf(&mut app, "?words=20815")), ["locked.pdf"]);
    let log = app.log().join("\n");
    assert!(!log.contains("geheim") && !log.contains("falsch"));

    let guarded = row(&mut app, "guarded.pdf");
    let wanted = plan(&[&guarded], &[&[(0, 0, 0)]]);
    assert_eq!(save(&mut app, &wanted)["outcome"], "guarded");
    let asked = json!({ "version": guarded["version"], "password": "x", "folder": null });
    let path = format!("/documents/{}/unlocked", guarded["id"]);
    let told = props(app.visit(Method::Post, &path, &asked));
    assert_eq!(told["outcome"], "guarded");
    Ok(())
}

#[test]
fn a_signed_file_is_changed_only_when_the_person_says_so() -> acloud::Result<()> {
    let mut app = started()?;
    writable(&mut app, &[("signed.pdf", SIGNED)])?;
    let signed = row(&mut app, "signed.pdf");
    let mut wanted = plan(&[&signed], &[&[(0, 0, 1)]]);

    let asked = save(&mut app, &wanted);
    assert_eq!(asked["outcome"], "loses");
    assert_eq!(asked["loss"]["signature"], true);
    assert_eq!(row(&mut app, "signed.pdf")["version"], signed["version"]);
    wanted["anyway"] = json!(true);
    assert_eq!(save(&mut app, &wanted)["outcome"], "saved");
    Ok(())
}

#[test]
fn nobody_works_on_the_pages_of_another() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = writable(&mut app, &[("book.pdf", BOOK), ("locked.pdf", LOCKED)])?;
    let book = row(&mut app, "book.pdf");
    let locked = row(&mut app, "locked.pdf");
    let unknown = json!({ "id": 9999, "version": "1" });
    let own = app.stand_ins().add_folder(None, "Ada");
    app.stand_ins().add_file(Some(&own), "ada.pdf", LETTER);
    app.sign_in("2", "Ada");
    give(&mut app, "2", &own);
    app.stand_ins().give_file("2", &own, true);
    app.run_workers()?;
    all_done(&mut app)?;
    let ada = row(&mut app, "ada.pdf");

    let refused = |app: &mut TestApp, book: &Value| {
        let alone = app.visit(Method::Post, "/pages", &plan(&[book], &[&[(0, 0, 0)]]));
        let joined = plan(&[&ada, book], &[&[(0, 0, 0), (1, 0, 0)]]);
        let joined = app.visit(Method::Post, "/pages", &joined);
        let screen = format!("/pages?ids={},{}", ada["id"], book["id"]);
        let screen = app.visit(Method::Get, &screen, &json!({}));
        let asked = json!({ "version": book["version"], "password": "geheim", "folder": null });
        let path = format!("/documents/{}/unlocked", book["id"]);
        let open = app.visit(Method::Post, &path, &asked);
        let told: Vec<String> = [alone, joined, screen, open]
            .iter()
            .map(|one| format!("{one:?}"))
            .collect();
        assert!(told.iter().all(|one| !one.contains("book")), "{told:?}");
        told
    };
    let nothing = refused(&mut app, &unknown);
    assert_eq!(refused(&mut app, &book), nothing);
    assert_eq!(refused(&mut app, &locked), nothing);
    assert_eq!(row(&mut app, "ada.pdf")["version"], ada["version"]);

    app.stand_ins().add_group("7", "Team", &["2"]);
    app.stand_ins()
        .share_file(&folder, Grantee::Group("7".to_owned()), false);
    give(&mut app, "2", &folder);
    app.run_workers()?;
    all_done(&mut app)?;
    let shared = row(&mut app, "book.pdf");
    let screen = format!("/pages?ids={}", shared["id"]);
    assert!(matches!(
        app.visit(Method::Get, &screen, &json!({})),
        Answer::Page(_)
    ));
    let wanted = plan(&[&shared], &[&[(0, 0, 0)]]);
    assert_eq!(save_anyway(&mut app, &wanted)["outcome"], "asks");
    app.stand_ins().add_group("7", "Team", &[]);
    assert!(save_anyway(&mut app, &wanted)["outcome"].is_null());
    Ok(())
}

#[test]
fn what_a_file_encloses_is_kept_or_named_before_it_is_gone() -> acloud::Result<()> {
    let mut app = started()?;
    writable(&mut app, &[("invoice.pdf", INVOICE)])?;
    let invoice = row(&mut app, "invoice.pdf");
    let turned = plan(
        &[&invoice],
        &[&[(0, 0, 1), (0, 1, 0), (0, 2, 0), (0, 3, 0)]],
    );
    let mut without = plan(&[&invoice], &[&[(0, 1, 0), (0, 2, 0)]]);

    let asked = save(&mut app, &without);
    assert_eq!(asked["outcome"], "loses");
    let loss = json!({
        "signature": false,
        "files": ["factur-x.xml", "Maße.txt"],
        "bookmarks": true
    });
    assert_eq!(asked["loss"], loss);
    assert_eq!(row(&mut app, "invoice.pdf")["version"], invoice["version"]);
    without["anyway"] = json!(true);
    assert_eq!(save(&mut app, &without)["outcome"], "saved");
    assert_ne!(save(&mut app, &turned)["outcome"], "loses");
    Ok(())
}

#[test]
fn a_split_that_is_refused_leaves_no_part_behind() -> acloud::Result<()> {
    let mut app = started()?;
    writable(&mut app, &[("book.pdf", BOOK)])?;
    let mut book = row(&mut app, "book.pdf");
    let file = book["file"].as_str().unwrap_or_default().to_owned();
    app.stand_ins().write_file(&file, BOOK);
    book["version"] = json!("1+");

    let parts: [&[(i64, i64, i64)]; 2] = [&[(0, 0, 0), (0, 1, 0)], &[(0, 2, 0), (0, 3, 0)]];
    let done = save_anyway(&mut app, &plan(&[&book], &parts));
    all_done(&mut app)?;
    settle(&mut app)?;

    let told = json!({ "outcome": "changed", "replaced": false, "made": [], "loss": null });
    assert_eq!(names(&shelf(&mut app, "?show=open")), ["book.pdf"]);
    assert_eq!(done, told);
    Ok(())
}

#[test]
fn a_file_keeps_all_its_pages_when_a_part_cannot_be_written() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = writable(&mut app, &[("book.pdf", BOOK)])?;
    let book = row(&mut app, "book.pdf");
    for number in 2..=50 {
        let name = format!("book ({number}).pdf");
        app.stand_ins().add_file(Some(&folder), &name, b"taken");
    }

    let parts: [&[(i64, i64, i64)]; 2] = [&[(0, 0, 0), (0, 1, 0)], &[(0, 2, 0), (0, 3, 0)]];
    let done = save_anyway(&mut app, &plan(&[&book], &parts));
    settle(&mut app)?;

    assert!(done["outcome"].is_null());
    assert_eq!(row(&mut app, "book.pdf")["pages"], 4);
    Ok(())
}

#[test]
fn parts_that_were_written_are_named_when_a_later_one_cannot_be() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = writable(&mut app, &[("book.pdf", BOOK)])?;
    let book = row(&mut app, "book.pdf");
    for number in 3..=50 {
        let name = format!("book ({number}).pdf");
        app.stand_ins().add_file(Some(&folder), &name, b"taken");
    }

    let parts: [&[(i64, i64, i64)]; 3] = [&[(0, 0, 0)], &[(0, 1, 0)], &[(0, 2, 0), (0, 3, 0)]];
    let done = save_anyway(&mut app, &plan(&[&book], &parts));
    settle(&mut app)?;

    let made = ["book (2).pdf"];
    let told = json!({ "outcome": "partly", "replaced": false, "made": made, "loss": null });
    assert_eq!(done, told);
    assert_eq!(row(&mut app, "book.pdf")["pages"], 4);
    assert_eq!(row(&mut app, "book (2).pdf")["pages"], 1);
    Ok(())
}
