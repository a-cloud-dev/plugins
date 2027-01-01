use acloud::db;
use acloud::events::platform;
use acloud::farewell::GivenTo;
use acloud::pages::Answer;
use acloud::prelude::Json;
use acloud::serde_json::json;

use crate::kit::Kit;

#[path = "../../../kit/marked.rs"]
mod marked;

impl Kit {
    fn leaves(&mut self, person: &str, given_to: GivenTo) {
        self.app.stand_ins().remove_person(person, given_to);
        let heard = self.app.deliver(platform::PERSON_REMOVED, person);
        heard.expect("the farewell is heard");
    }

    fn hears_again(&mut self, person: &str) {
        let heard = self.app.deliver(platform::PERSON_REMOVED, person);
        heard.expect("the farewell is heard again");
    }

    fn left_alone(&mut self, given_to: GivenTo) -> String {
        self.let_in("group:10", None);
        let chart = self.chart.to_string();
        self.leaves("1", given_to);
        let left = self.app.stand_ins().left();
        let left: Vec<&str> = left.iter().map(|one| one.id.as_str()).collect();
        assert_eq!(left, [chart.as_str()]);
        chart
    }

    fn owners(&mut self) -> Vec<String> {
        let found = self
            .app
            .run(|| db::statement(r#"SELECT "owner" FROM "chart""#).rows::<(String,)>());
        let found = found.expect("the owners");
        found.into_iter().map(|(owner,)| owner).collect()
    }

    fn rows_with(&mut self, words: &str) -> i64 {
        let words = format!("%{words}%");
        let found: acloud::Result<Option<(i64,)>> = self.app.run(|| {
            acloud::db::statement(
                r#"SELECT (SELECT count(*) FROM "change" WHERE "before"::text LIKE $1 OR "after"::text LIKE $1)
                 + (SELECT count(*) FROM "holder" WHERE "name" LIKE $1)
                 + (SELECT count(*) FROM "planned" WHERE "patch"::text LIKE $1)
                 + (SELECT count(*) FROM "profile" WHERE "person" = '2')"#,
            )
            .bind(words)
            .one()
        });
        found.expect("counted").expect("a number").0
    }
}

#[test]
fn a_gone_account_leaves_an_open_position_and_the_team_stays() {
    let mut kit = Kit::start();
    let ben = kit.account("2", "Head of Workshop", None);
    kit.changed(ben, json!({"department": "Workshop"}));
    let under = kit.person("Omar Haddad", "Engineer", Some(ben));
    let path = kit.at(&format!("/seats/{under}"));
    let held = kit.card(ben)["holders"].clone();
    kit.put(
        &path,
        json!({"patch": {"holders": held}, "day": "2199-01-01"}),
    );
    assert!(kit.rows_with("Ben Cole") > 0);
    kit.leaves("2", GivenTo::Nobody);
    kit.ada();
    let open = kit.named("Head of Workshop");
    assert_eq!(
        (open.id, open.name.as_str(), open.department.as_str()),
        (ben, "", "Workshop")
    );
    assert_eq!(kit.named("Omar Haddad").lead, Some(ben));
    assert_eq!(kit.rows_with("Ben Cole"), 0);
}

#[test]
fn a_chart_goes_to_whom_the_administrator_chose() {
    let mut kit = Kit::start();
    kit.person("Mara Lindqvist", "Director", None);
    kit.leaves("1", GivenTo::Person("2".to_owned()));
    let path = kit.at("/settings");
    let access = kit.ben().props(&path)["access"].clone();
    assert_eq!(access["owner"]["title"], "Ben Cole");
}

#[test]
fn a_refused_heir_is_not_named_as_the_owner() {
    let mut kit = Kit::start();
    kit.person("Mara Lindqvist", "Director", None);
    kit.app.stand_ins().send_away("2");
    kit.leaves("1", GivenTo::Person("2".to_owned()));
    assert_eq!(kit.owners(), ["1"]);
    kit.hears_again("1");
    assert_eq!(kit.owners(), ["1"]);
}

#[test]
fn an_heir_stays_the_owner_when_the_farewell_comes_again() {
    let mut kit = Kit::start();
    kit.person("Mara Lindqvist", "Director", None);
    kit.leaves("1", GivenTo::Person("2".to_owned()));
    kit.hears_again("1");
    assert_eq!(kit.owners(), ["2"]);
}

#[test]
fn a_shared_chart_stays_when_nobody_was_chosen() {
    let mut kit = Kit::start();
    kit.person("Mara Lindqvist", "Director", None);
    kit.leaves("1", GivenTo::Nobody);
    assert_eq!(kit.cleo().places().len(), 1);
}

#[test]
fn a_chart_nobody_else_sees_goes_with_its_owner() {
    let mut kit = Kit::start();
    kit.person("Mara Lindqvist", "Director", None);
    kit.let_in("group:10", None);
    kit.leaves("1", GivenTo::Nobody);
    assert_eq!(kit.rows_with("Mara"), 0);
    let path = kit.at("");
    assert_eq!(kit.cleo().get(&path), Answer::NotFound);
}

#[test]
fn every_position_of_a_gone_account_is_left_not_only_the_first_fifty() {
    let mut kit = Kit::start();
    for at in 0..60 {
        let made = kit.post("/charts", json!({"name": format!("Branch {at}")}));
        let Answer::Redirect(path) = made else {
            panic!("a chart")
        };
        kit.chart = path[3..].parse().expect("an id");
        kit.account("2", "Clerk", None);
    }
    kit.leaves("2", GivenTo::Nobody);
    assert_eq!(kit.rows_with("Ben Cole"), 0);
}

fn goes_in_steps(kit: &mut Kit, person: &str, given_to: GivenTo) {
    kit.app.stand_ins().remove_person(person, given_to);
    let mut tries = 1;
    while let Err(why) = kit.app.deliver(platform::PERSON_REMOVED, person) {
        assert!(tries < 10, "it never ends: {why}");
        tries += 1;
    }
}

#[test]
fn a_long_history_forgets_a_gone_account_in_steps() {
    let mut kit = Kit::start();
    kit.account("2", "Clerk", None);
    let written = kit.app.run(|| {
        db::statement(
            r#"INSERT INTO "change" ("chart", "seat", "step", "action", "by", "by_name", "at", "before", "after", "undone")
               SELECT "chart", "seat", "step", "action", "by", "by_name", "at", "before", "after", "undone"
               FROM (SELECT * FROM "change" WHERE "after"::text LIKE '%Ben Cole%' LIMIT 1) AS "one",
                    jsonb_array_elements_text($1::jsonb)"#,
        )
        .bind(Json((1..=12_000).collect::<Vec<i64>>()))
        .execute()
    });
    written.expect("a long history");
    goes_in_steps(&mut kit, "2", GivenTo::Nobody);
    assert_eq!(kit.rows_with("Ben Cole"), 0);
}

#[test]
fn more_charts_than_one_delivery_can_take_away_all_go() {
    let mut kit = Kit::private();
    let made: Vec<(i64,)> = kit
        .app
        .run(|| {
            db::statement(
                r#"INSERT INTO "chart" ("name", "owner", "zone", "leads_edit", "own_details", "hidden", "named_on", "made_at")
                   SELECT "name", "owner", "zone", "leads_edit", "own_details", "hidden", "named_on", "made_at"
                   FROM "chart", jsonb_array_elements_text($1::jsonb) RETURNING "id""#,
            )
            .bind(Json((1..=2_600).collect::<Vec<i64>>()))
            .rows()
        })
        .expect("charts are made");
    let registered = kit.app.run(|| {
        made.iter().try_for_each(|(chart,)| {
            acloud::sharing::Resource::new("orgchart", "chart", chart.to_string()).register()
        })
    });
    registered.expect("they are registered");
    goes_in_steps(&mut kit, "1", GivenTo::Nobody);
    let left = kit
        .app
        .run(|| db::statement(r#"SELECT count(*) FROM "chart""#).one::<(i64,)>());
    assert_eq!(left.expect("counted"), Some((0,)));
}

#[test]
fn every_row_marked_to_go_goes_with_the_person() {
    let mut kit = Kit::start();
    marked::all_marked_rows_go(&mut kit.app, ["2", "3"], &marked::Apart::default(), |app| {
        app.stand_ins().remove_person("2", GivenTo::Nobody);
        app.deliver(platform::PERSON_REMOVED, "2")
            .expect("it is heard");
        app.run_jobs().expect("the jobs run");
    })
    .expect("every table is asked");
}

#[test]
fn a_left_chart_belongs_to_whom_an_administrator_names() {
    let mut kit = Kit::start();
    kit.person("Mara Lindqvist", "Director", None);
    let chart = kit.left_alone(GivenTo::TeamFolder("5".to_owned()));
    let given = kit.app.hand_over_left("chart", &chart, "2");
    given.expect("it is given");

    assert_eq!(kit.owners(), ["2"]);
    let path = kit.at("/settings");
    let access = kit.ben().props(&path)["access"].clone();
    assert_eq!(access["owner"]["title"], "Ben Cole");
}

#[test]
fn a_left_chart_goes_when_an_administrator_deletes_it() {
    let mut kit = Kit::start();
    kit.person("Mara Lindqvist", "Director", None);
    let chart = kit.left_alone(GivenTo::TeamFolder("5".to_owned()));
    let gone = kit.app.delete_left("chart", &chart);
    gone.expect("it is deleted");

    assert_eq!(kit.owners(), [""; 0]);
    assert_eq!(kit.rows_with("Mara"), 0);
}

#[test]
fn a_chart_for_somebody_who_is_away_waits_for_an_administrator() {
    let mut kit = Kit::start();
    kit.app.stand_ins().send_away("2");
    kit.left_alone(GivenTo::Person("2".to_owned()));
    assert_eq!(kit.owners(), ["1"]);
}
