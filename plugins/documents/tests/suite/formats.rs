use acloud::http::Method;
use acloud::serde_json::{Value, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

use super::world::{LETTER, all_done, folder_with, give, names, props, shelf, started};

const WORDS: &[u8] = include_bytes!("../sheets/files/words.jpg");
const PLAIN: &[u8] = include_bytes!("../sheets/files/plain.jpg");
const TEXT: &[u8] = include_bytes!("../sheets/files/letter.docx");
const TABLE: &[u8] = include_bytes!("../sheets/files/table.xlsx");
const SLIDES: &[u8] = include_bytes!("../sheets/files/slides.odp");

fn sorted(shelf: &Value) -> Vec<String> {
    let mut names = names(shelf);
    names.sort();
    names
}

fn text(app: &mut TestApp, row: &Value) -> String {
    let path = format!("/documents/{}/text", row["id"]);
    let read = props(app.visit(Method::Get, &path, &json!({ "from": 0 })));
    read["pages"].to_string()
}

#[test]
fn pictures_and_office_files_are_found_by_their_words() -> acloud::Result<()> {
    let mut app = started()?;
    let files: [(&str, &[u8]); 5] = [
        ("aal.jpg", WORDS),
        ("beet.docx", TEXT),
        ("fest.odp", SLIDES),
        ("miete.xlsx", TABLE),
        ("power.pdf", LETTER),
    ];
    folder_with(&mut app, &files)?;
    let all = shelf(&mut app, "");

    assert_eq!(sorted(&all), files.map(|(name, _)| name));
    for (word, name, look) in [
        ("Krabben", "aal.jpg", "picture"),
        ("zweimal", "beet.docx", "words"),
        ("Vereinsfest", "fest.odp", "words"),
        ("Nebenkosten", "miete.xlsx", "words"),
    ] {
        let found = shelf(&mut app, &format!("?words={word}"));
        assert_eq!(names(&found), [name], "{word}");
        assert_eq!(found["rows"][0]["look"], look);
        assert!(text(&mut app, &found["rows"][0]).contains(word));
    }
    let bill = shelf(&mut app, "?words=Krabben")["rows"][0]["about"].clone();
    assert_eq!(bill["amount"], 8_640);
    Ok(())
}

#[test]
fn a_photo_without_words_stays_out_and_is_not_counted() -> acloud::Result<()> {
    let mut app = started()?;
    folder_with(&mut app, &[("beach.jpg", PLAIN), ("power.pdf", LETTER)])?;
    let all = shelf(&mut app, "");

    assert_eq!(names(&all), ["power.pdf"]);
    assert_eq!(all["total"], 1);
    assert_eq!(all["state"]["all"], 1);
    Ok(())
}

#[test]
fn a_photo_in_the_inbox_folder_is_shown_even_without_words() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "Post");
    app.stand_ins().give_file("1", &folder, true);
    app.visit(Method::Post, "/desk", &json!({ "folder": folder }));
    app.run_workers()?;
    app.stand_ins().attach("beach.jpg", "image/jpeg", PLAIN);
    app.stand_ins()
        .attach("Beet.docx", "application/octet-stream", TEXT);
    let brought = props(app.visit(Method::Post, "/brought", &json!({})));
    all_done(&mut app)?;

    assert_eq!(brought["added"], 2);
    assert_eq!(sorted(&shelf(&mut app, "")), ["Beet.docx", "beach.jpg"]);
    Ok(())
}

#[test]
fn the_photo_of_another_person_shows_in_no_count() -> acloud::Result<()> {
    let mut app = started()?;
    folder_with(&mut app, &[("aal.jpg", WORDS), ("beach.jpg", PLAIN)])?;
    let own = app.stand_ins().add_folder(None, "Own");
    app.stand_ins().add_file(Some(&own), "power.pdf", LETTER);
    app.stand_ins().add_group("7", "Team", &["2"]);
    app.stand_ins()
        .share_file(&own, Grantee::Group("7".to_owned()), false);
    app.sign_in("2", "Ada");
    give(&mut app, "2", &own);
    app.run_workers()?;
    all_done(&mut app)?;
    let mine = shelf(&mut app, "");

    assert_eq!(names(&mine), ["power.pdf"]);
    assert_eq!(mine["state"]["all"], 1);
    assert_eq!(
        names(&shelf(&mut app, "?words=Krabben")),
        Vec::<String>::new()
    );
    Ok(())
}

#[test]
fn a_picture_that_could_not_be_read_is_listed_with_the_reason() -> acloud::Result<()> {
    let mut app = started()?;
    folder_with(&mut app, &[("half.jpg", &PLAIN[..700])])?;
    let all = shelf(&mut app, "");

    assert_eq!(names(&all), ["half.jpg"]);
    assert_eq!(all["rows"][0]["reason"], "stopped");
    Ok(())
}
