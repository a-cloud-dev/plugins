use acloud::http::Method;
use acloud::serde_json::{Value, json};
use acloud::testing::TestApp;

use super::order::{post, row, three};
use super::programs::{read, send};
use super::world::{names, props, settle, shelf, started};

fn put(app: &mut TestApp, id: &Value, on: bool) {
    post(app, "/away", &json!({ "ids": [id], "on": on }));
}

#[test]
fn what_is_taken_out_is_nowhere_but_in_its_own_list() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let id = row(&mut app, "a.pdf")["id"].clone();
    post(
        &mut app,
        "/notes",
        &json!({ "ids": [id], "text": "bleibt" }),
    );
    put(&mut app, &id, true);
    settle(&mut app)?;
    let all = shelf(&mut app, "");

    assert_eq!(names(&all), ["b.pdf", "c.pdf"]);
    assert_eq!(
        (&all["state"]["all"], &all["state"]["away"]),
        (&json!(2), &json!(1))
    );
    assert!(names(&shelf(&mut app, "?words=bremsen")).is_empty());
    assert!(
        names(&shelf(&mut app, "?show=open"))
            .iter()
            .all(|name| name != "a.pdf")
    );
    assert_eq!(names(&shelf(&mut app, "?show=away")), ["a.pdf"]);
    assert_eq!(
        names(&shelf(&mut app, "?show=away&words=bremsen")),
        ["a.pdf"]
    );
    let text = app.visit(Method::Get, &format!("/documents/{id}/text"), &json!({}));
    assert_eq!(props(text), "NotFound");

    put(&mut app, &id, false);
    let back = row(&mut app, "a.pdf");
    assert_eq!((&back["id"], &back["notes"]), (&id, &json!(1)));
    assert_eq!(shelf(&mut app, "")["state"]["away"], 0);
    Ok(())
}

#[test]
fn it_stays_out_when_its_folder_is_looked_at_again() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = three(&mut app)?;
    let id = row(&mut app, "a.pdf")["id"].clone();
    put(&mut app, &id, true);
    app.stand_ins().take_back_file("1", &folder);
    settle(&mut app)?;
    assert!(names(&shelf(&mut app, "?show=away")).is_empty());
    assert_eq!(shelf(&mut app, "")["state"]["away"], 0);
    app.stand_ins().give_file("1", &folder, false);
    settle(&mut app)?;
    settle(&mut app)?;

    assert_eq!(names(&shelf(&mut app, "")), ["b.pdf", "c.pdf"]);
    assert_eq!(names(&shelf(&mut app, "?show=away")), ["a.pdf"]);
    app.sign_in("2", "Ada");
    put(&mut app, &id, false);
    assert!(names(&shelf(&mut app, "?show=away")).is_empty());
    app.sign_in("1", "Bea");
    assert_eq!(names(&shelf(&mut app, "?show=away")), ["a.pdf"]);
    Ok(())
}

#[test]
fn a_folder_that_is_dropped_takes_what_was_taken_out_with_it() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let id = row(&mut app, "a.pdf")["id"].clone();
    put(&mut app, &id, true);
    let source = shelf(&mut app, "")["folders"][0]["source"].clone();
    app.visit(Method::Delete, &format!("/folders/{source}"), &json!({}));
    let left =
        app.run(|| acloud::db::statement(r#"SELECT count(*) FROM "document""#).one::<(i64,)>())?;
    assert_eq!(left, Some((0,)));
    Ok(())
}

#[test]
fn deleting_in_a_program_takes_out_and_its_bin_gives_back() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let mark = read(&mut app, "documents/?title__icontains=a")["results"][0]["id"].clone();
    let place = format!("documents/{mark}/");
    assert_eq!(send(&mut app, ("DELETE", &place), &json!({})).0, 204);
    let bin = read(&mut app, "trash/");
    assert_eq!(
        (&bin["count"], &bin["results"][0]["id"]),
        (&json!(1), &mark)
    );
    assert!(bin["results"][0]["deleted_at"].is_string());
    assert_eq!(names(&shelf(&mut app, "")), ["b.pdf", "c.pdf"]);
    let act = |what: &str| json!({ "documents": [mark], "action": what });
    assert_eq!(send(&mut app, ("POST", "trash/"), &act("empty")).0, 403);
    assert_eq!(send(&mut app, ("POST", "trash/"), &act("restore")).0, 200);
    assert_eq!(read(&mut app, "documents/")["count"], 3);
    let several = json!({ "documents": [mark], "method": "delete", "parameters": {} });
    assert_eq!(
        send(&mut app, ("POST", "documents/bulk_edit/"), &several).0,
        200
    );
    assert_eq!(shelf(&mut app, "")["state"]["away"], 1);
    Ok(())
}
