use acloud::Timestamp;
use acloud::db::statement;
use acloud::serde_json::{Value, json};
use acloud::testing::TestApp;

use super::order::{post, row, three};
use super::world::{all_done, names, props, shelf, started};

type Sent = (String, String, Vec<(String, String)>);

fn day(app: &mut TestApp, ahead: i64) -> acloud::Result<String> {
    let day = app.run(|| {
        statement("SELECT to_char(now() + $1 * interval '1 day', 'YYYY-MM-DD')")
            .bind(ahead)
            .one::<(String,)>()
    })?;
    Ok(day.unwrap_or_default().0)
}

fn set(app: &mut TestApp, ids: &[&Value], day: &str, ahead: Option<i64>, done: bool) -> Value {
    let wanted = json!({ "ids": ids, "day": day, "ahead": ahead, "done": done });
    props(post(app, "/deadlines", &wanted))
}

fn planned(app: &mut TestApp) -> acloud::Result<Vec<bool>> {
    let rows: Vec<(bool,)> = app.run(|| {
        statement(r#"SELECT "at" IS NOT NULL FROM "deadline" ORDER BY "document""#).rows()
    })?;
    Ok(rows.into_iter().map(|(is_planned,)| is_planned).collect())
}

fn reached(app: &mut TestApp) -> acloud::Result<Vec<Sent>> {
    app.run(|| {
        statement(r#"UPDATE "deadline" SET "at" = $1 WHERE "at" IS NOT NULL"#)
            .bind(Timestamp::from_unix_seconds(0))
            .execute()
    })?;
    all_done(app)?;
    let sent = std::mem::take(&mut app.stand_ins().notifications);
    let sent = sent
        .into_iter()
        .map(|(_, one)| (one.kind, one.path, one.arguments));
    Ok(sent.collect())
}

#[test]
fn deadlines_are_listed_by_day_until_they_are_done() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let [a, b] = ["a.pdf", "b.pdf"].map(|name| row(&mut app, name)["id"].clone());
    assert_eq!(shelf(&mut app, "")["state"]["due"], 0);
    set(&mut app, &[&a], "2031-05-01", Some(7), false);
    set(&mut app, &[&b], "2031-03-01", None, false);
    for wrong in ["2031-02-30", "morgen"] {
        set(&mut app, &[&a], wrong, None, false);
    }

    let due = json!({ "day": "2031-05-01", "ahead": 7, "done": false });
    assert_eq!(row(&mut app, "a.pdf")["due"], due);
    assert_eq!(names(&shelf(&mut app, "?show=due")), ["b.pdf", "a.pdf"]);
    assert_eq!(names(&shelf(&mut app, "?words=frist:2031-05")), ["a.pdf"]);
    assert_eq!(names(&shelf(&mut app, "?words=due:empty")), ["c.pdf"]);
    set(&mut app, &[&b], "2031-03-01", None, true);
    let left = shelf(&mut app, "?show=due");
    assert_eq!(
        (names(&left), &left["state"]["due"]),
        (vec!["a.pdf".to_owned()], &json!(1))
    );
    set(&mut app, &[&a], "", None, false);
    assert_eq!(row(&mut app, "a.pdf")["due"], Value::Null);
    Ok(())
}

#[test]
fn a_reminder_comes_before_and_on_the_day_and_never_after_it_is_done() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let a = row(&mut app, "a.pdf")["id"].clone();
    let later = day(&mut app, 5)?;
    set(&mut app, &[&a], &later, Some(2), false);
    let first = reached(&mut app)?;
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].0, "due_soon");
    assert_eq!(first[0].1, format!("/?one={a}"));
    assert!(
        first[0]
            .2
            .contains(&("title".into(), "Hafenwerk GmbH, HW-2041".into()))
    );
    assert_eq!(planned(&mut app)?, [true]);

    set(&mut app, &[&a], &later, Some(2), true);
    assert_eq!(planned(&mut app)?, [false]);
    assert!(reached(&mut app)?.is_empty());
    set(&mut app, &[&a], &later, None, false);
    assert_eq!(planned(&mut app)?, [false]);
    Ok(())
}

#[test]
fn no_reminder_names_a_file_that_is_closed_or_taken_out() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = three(&mut app)?;
    let [a, b] = ["a.pdf", "b.pdf"].map(|name| row(&mut app, name)["id"].clone());
    let later = day(&mut app, 5)?;
    set(&mut app, &[&a, &b], &later, Some(0), false);
    post(&mut app, "/away", &json!({ "ids": [b], "on": true }));
    let sent = reached(&mut app)?;
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].1, format!("/?one={a}"));

    app.stand_ins().take_back_file("1", &folder);
    assert!(reached(&mut app)?.is_empty());
    assert_eq!(planned(&mut app)?, [true, true]);
    Ok(())
}

#[test]
fn many_deadlines_at_once_are_one_notice() -> acloud::Result<()> {
    let mut app = started()?;
    let letter = super::world::LETTER;
    let files = ["1.pdf", "2.pdf", "3.pdf", "4.pdf"].map(|name| (name, letter));
    super::world::folder_with(&mut app, &files)?;
    let rows = shelf(&mut app, "")["rows"].clone();
    let ids: Vec<&Value> = rows
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| &row["id"])
        .collect();
    let later = day(&mut app, 5)?;
    set(&mut app, &ids, &later, Some(0), false);
    let sent = reached(&mut app)?;

    assert_eq!(sent.len(), 1);
    assert_eq!(
        (sent[0].0.as_str(), sent[0].1.as_str()),
        ("due_many", "/?show=due")
    );
    assert_eq!(sent[0].2, [("count".to_owned(), "4".to_owned())]);
    Ok(())
}

#[test]
fn a_deadline_for_several_can_be_undone_and_is_nobody_elses() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let [a, b] = ["a.pdf", "b.pdf"].map(|name| row(&mut app, name)["id"].clone());
    set(&mut app, &[&a], "2031-05-01", Some(7), false);
    let past = set(&mut app, &[&a, &b], "2032-01-01", None, false);
    app.sign_in("2", "Ada");
    set(&mut app, &[&a], "2033-01-01", None, false);
    set(&mut app, &[&a, &b], "2033-01-01", None, false);
    assert_eq!(shelf(&mut app, "")["state"]["due"], 0);
    app.sign_in("1", "Bea");
    assert_eq!(row(&mut app, "b.pdf")["due"]["day"], "2032-01-01");
    post(&mut app, &format!("/undone/{past}"), &json!({}));

    let due = json!({ "day": "2031-05-01", "ahead": 7, "done": false });
    assert_eq!(row(&mut app, "a.pdf")["due"], due);
    assert_eq!(row(&mut app, "b.pdf")["due"], Value::Null);
    assert_eq!(planned(&mut app)?, [true]);
    Ok(())
}

#[test]
fn what_is_set_for_several_leaves_out_a_closed_folder() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let closed = super::world::folder_with(&mut app, &[("far.pdf", super::world::LETTER)])?;
    let [a, b, far] = ["a.pdf", "b.pdf", "far.pdf"].map(|name| row(&mut app, name)["id"].clone());
    app.stand_ins().take_back_file("1", &closed);
    set(&mut app, &[&a, &b, &far], "2031-05-01", None, false);
    let note = json!({ "ids": [a, b, far], "text": "Kielschwein" });
    post(&mut app, "/notes", &note);

    let mut open = [a, b].map(|id| (id.as_i64().unwrap_or_default(),));
    open.sort_unstable();
    for ask in [
        r#"SELECT "document" FROM "deadline" ORDER BY 1"#,
        r#"SELECT "document" FROM "note" ORDER BY 1"#,
    ] {
        let held = app.run(|| statement(ask).rows::<(i64,)>())?;
        assert_eq!(held, open, "{ask}");
    }
    Ok(())
}
