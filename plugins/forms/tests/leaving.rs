use acloud::blobs;
use acloud::db::statement;
use acloud::events::platform::PERSON_REMOVED;
use acloud::farewell::GivenTo;
use acloud::prelude::Json;
use acloud::serde_json::json;

use crate::kit::{Forms, finished};

#[path = "../../../kit/marked.rs"]
mod marked;

const KINDS: [&str; 4] = ["form", "results", "office", "sheet"];
const REGISTERED_AT_ONCE: usize = 500;

impl Forms {
    fn count(&mut self, sql: &'static str) -> i64 {
        let found: Option<(i64,)> = self.app.run(|| statement(sql).one()).expect("a count");
        found.expect("a number").0
    }

    fn many(&mut self, most: i64) -> Vec<i64> {
        let first = self.blank();
        let made: Vec<(i64,)> = self
            .app
            .run(|| {
                statement(
                    r#"INSERT INTO "form" ("owner", "title", "head", "paper", "retired", "rules", "state",
                                          "wide", "rev", "news", "created_at", "edited_at")
                       SELECT "owner", 'Harbour ' || "at", "head", "paper", "retired", "rules", 'open',
                              "wide", "rev", "news", "created_at", "edited_at"
                       FROM "form", jsonb_array_elements_text($2::jsonb) AS "at" WHERE "id" = $1 RETURNING "id""#,
                )
                .bind(first)
                .bind(Json((2..=most).collect::<Vec<i64>>()))
                .rows()
            })
            .expect("forms are made");
        let made: Vec<i64> = made.into_iter().map(|(id,)| id).collect();
        for some in made.chunks(REGISTERED_AT_ONCE) {
            let registered = self.app.run(|| {
                some.iter().try_for_each(|form| {
                    KINDS.iter().try_for_each(|kind| {
                        acloud::sharing::Resource::new("forms", kind, form.to_string()).register()
                    })
                })
            });
            registered.expect("they are registered");
        }
        [vec![first], made].concat()
    }

    fn goes(&mut self, person: &str, given_to: GivenTo) -> usize {
        self.app.stand_ins().remove_person(person, given_to);
        let mut tries = 1;
        while let Err(why) = self.app.deliver(PERSON_REMOVED, person) {
            assert!(tries < 10, "it never ends: {why}");
            tries += 1;
        }
        tries
    }
}

#[test]
fn more_forms_than_one_delivery_can_take_away_all_go() {
    let mut forms = Forms::start();
    let made = forms.many(1_300);
    let tries = forms.goes("1", GivenTo::Nobody);
    assert!(tries > 1, "one delivery was enough");
    assert_eq!(forms.count(r#"SELECT count(*) FROM "form""#), 0);
    let held = forms.app.stand_ins();
    assert!(held.left().is_empty());
    assert!(!held.finds("1", &format!("form-{}", made[0])));
}

#[test]
fn more_forms_than_one_delivery_can_hand_over_all_change_hands() {
    let mut forms = Forms::start();
    let made = forms.many(2_600);
    let tries = forms.goes("1", GivenTo::Person("2".to_owned()));
    assert!(tries > 1, "one delivery was enough");
    let hers = r#"SELECT count(*) FROM "form" WHERE "owner" = '2'"#;
    assert_eq!(forms.count(hers), 2_600);
    forms.ben();
    for form in [made[0], made[2_599]] {
        let shown = forms.props(&format!("/forms/{form}/settings"));
        assert_eq!(shown["frame"]["share"], true);
        assert_eq!(forms.props(&format!("/forms/{form}/answers"))["total"], 0);
    }
}

#[test]
fn makers_of_many_forms_hear_once_that_nobody_decides() {
    let mut forms = Forms::start();
    let made = forms.many(2_000);
    let asked = forms.app.run(|| {
        statement(
            r#"INSERT INTO "approver" ("form", "person") SELECT "id", '3' FROM "form" WHERE "id" > 0"#,
        )
        .execute()?;
        statement(r#"UPDATE "form" SET "rules" = jsonb_set("rules", '{approval}', 'true')"#)
            .execute()
    });
    asked.expect("somebody decides");
    let tries = forms.goes("3", GivenTo::Nobody);
    assert!(tries > 1, "one delivery was enough");
    assert_eq!(forms.count(r#"SELECT count(*) FROM "approver""#), 0);
    let held = forms.app.stand_ins();
    let mut told: Vec<&str> = held
        .notifications
        .iter()
        .filter(|(_, one)| one.kind == "undecided")
        .map(|(_, one)| one.path.as_str())
        .collect();
    let all = told.len();
    told.sort_unstable();
    told.dedup();
    assert_eq!((told.len(), all), (made.len(), made.len()));
}

#[test]
fn a_form_somebody_got_later_is_found_again() {
    let mut forms = Forms::start();
    let form = forms.form_of(json!([{"id": "w", "kind": "short", "title": "Why?"}]));
    finished(&forms.put(&format!("/forms/{form}/state"), json!({"state": "open"})));
    forms.goes("1", GivenTo::TeamFolder("5".to_owned()));
    for kind in ["form", "sheet"] {
        let given = forms.app.hand_over_left(kind, form, "2");
        given.expect("handed over");
    }
    let held = forms.app.stand_ins();
    assert!(held.finds("2", &format!("form-{form}")));
    assert!(held.finds("2", &format!("fill-{form}")));
}

#[test]
fn a_form_with_more_files_than_one_delivery_can_release_goes_when_it_is_deleted() {
    let mut forms = Forms::start();
    let form = forms.blank();
    let blobs: Vec<String> = (0..17)
        .flat_map(|_| {
            let stored = forms.app.run(|| {
                (0..600)
                    .map(|_| {
                        let blob = blobs::store("cv.pdf", "application/pdf", b"%PDF made up")?;
                        blob.keep()?;
                        Ok(blob.id)
                    })
                    .collect::<acloud::Result<Vec<String>>>()
            });
            stored.expect("files are stored")
        })
        .collect();
    let answered = forms.app.run(|| {
        statement(
            r#"WITH "one" AS (INSERT INTO "answer" ("form", "code", "given", "by_hand", "state", "rev", "shown")
                   VALUES ($1, 'made-up', '{}', '{}', 'sent', 1, false) RETURNING "id")
               INSERT INTO "answer_file" ("answer", "code", "item", "name", "blob")
               SELECT "one"."id", "blob", 'w', 'cv.pdf', "blob"
               FROM "one", jsonb_array_elements_text($2::jsonb) AS "blob""#,
        )
        .bind(form)
        .bind(Json(blobs.clone()))
        .execute()
    });
    answered.expect("an answer with files");
    forms.goes("1", GivenTo::TeamFolder("5".to_owned()));
    let mut told = forms.app.delete_left("form", form);
    let mut tries = 1;
    while let Err(why) = told {
        assert!(tries < 10, "it never ends: {why}");
        told = forms.app.repeat_decision("form", form);
        tries += 1;
    }
    assert!(tries > 1, "one delivery was enough");
    assert_eq!(forms.count(r#"SELECT count(*) FROM "form""#), 0);
    let held = forms.app.stand_ins();
    let is_kept = |id: &String| held.blob(id).is_some_and(|(_, is_kept)| is_kept);
    assert!(!blobs.iter().any(is_kept));
}

const OWNERS: &str = r#"SELECT (SELECT count(*) FROM "form" WHERE "owner" = '2')
    + 10 * (SELECT count(*) FROM "brand" WHERE "owner" = '2')"#;

#[test]
fn own_rows_go_although_the_administrators_have_too_much_to_decide() {
    let mut forms = Forms::start();
    forms.many(300);
    let mine = forms.app.run(|| {
        statement(r#"INSERT INTO "approver" ("form", "person") SELECT "id", '1' FROM "form" WHERE "title" = 'Harbour 2'"#)
            .execute()?;
        statement(r#"INSERT INTO "follower" ("form", "person", "tell", "told", "files", "news", "rev") SELECT "id", '1', '', 0, false, 0, 0 FROM "form" WHERE "title" = 'Harbour 3'"#)
            .execute()
    });
    mine.expect("they decide and follow");
    let team = GivenTo::TeamFolder("5".to_owned());
    forms.app.stand_ins().remove_person("1", team);
    let tries = (0..4).map(|_| forms.app.deliver(PERSON_REMOVED, "1"));
    assert!(tries.collect::<Vec<_>>().iter().all(Result::is_err));

    assert_eq!(forms.app.stand_ins().left().len(), 1_000);
    let own = [
        forms.count(r#"SELECT count(*) FROM "approver""#),
        forms.count(r#"SELECT count(*) FROM "follower""#),
    ];
    assert_eq!(own, [0, 0]);
}

fn with_a_brand() -> Forms {
    let mut forms = Forms::start();
    forms.blank();
    forms.post(
        "/brands",
        json!({"name": "North Quay", "colour": "#1f8a8a"}),
    );
    assert_eq!(forms.count(r#"SELECT count(*) FROM "brand""#), 1);
    forms
}

#[test]
fn a_refused_heir_is_not_named_as_the_owner() {
    let mut forms = with_a_brand();
    forms.app.stand_ins().send_away("2");
    forms.goes("1", GivenTo::Person("2".to_owned()));
    assert_eq!(forms.count(OWNERS), 0);
    let again = forms.app.deliver(PERSON_REMOVED, "1");
    again.expect("heard again");
    assert_eq!(forms.count(OWNERS), 0);
}

#[test]
fn an_heir_stays_the_owner_when_the_farewell_comes_again() {
    let mut forms = with_a_brand();
    forms.goes("1", GivenTo::Person("2".to_owned()));
    let again = forms.app.deliver(PERSON_REMOVED, "1");
    again.expect("heard again");
    assert_eq!(forms.count(OWNERS), 11);
}

#[test]
fn every_row_marked_to_go_goes_with_the_person() {
    let mut forms = Forms::start();
    marked::all_marked_rows_go(
        &mut forms.app,
        ["2", "3"],
        &marked::Apart::default(),
        |app| {
            app.stand_ins().remove_person("2", GivenTo::Nobody);
            app.deliver(PERSON_REMOVED, "2").expect("it is heard");
            app.run_jobs().expect("the jobs run");
        },
    )
    .expect("every table is asked");
}
