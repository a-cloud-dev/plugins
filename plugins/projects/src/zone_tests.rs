use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{self, Value, json};
use acloud::testing::TestApp;

use crate::dates::{self, DAY};
use crate::zone::{Clock, within};

const HALF_HOUR: i64 = 1_800;

struct Wall {
    zone: &'static str,
    utc: &'static str,
    day: &'static str,
}

const EVENING_IN_NEW_YORK: Wall = Wall {
    zone: "America/New_York",
    utc: "2027-01-15T03:00",
    day: "2027-01-14",
};

const MORNING_IN_AUCKLAND: Wall = Wall {
    zone: "Pacific/Auckland",
    utc: "2027-01-14T19:00",
    day: "2027-01-15",
};

struct There {
    app: TestApp,
    clock: Clock,
    day: i64,
    issue: i64,
}

fn read(response: acloud::http::Response) -> Value {
    assert!(response.status < 300, "{:?}", response.json());
    response.json().unwrap_or_default()
}

impl There {
    fn new(wall: &Wall) -> Self {
        let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR")).unwrap();
        app.stand_ins().add_person("anna", "Anna");
        app.sign_in("anna", "Anna");
        read(app.post(
            "/",
            &json!({"key": "PIER", "name": "Pier", "kind": "scrum"}),
        ));
        let config = read(app.get("/PIER/config"));
        let kinds = config["types"].as_array().unwrap();
        let task = kinds.iter().find(|kind| kind["name"] == "Task").unwrap()["id"].clone();
        let made = app.post(
            "/PIER/issues",
            &json!({"typeId": task, "summary": "Rope", "assigneeId": "anna", "points": 3}),
        );
        let issue = read(made)["id"].as_i64().unwrap();
        let now = dates::parse_moment(wall.utc).unwrap();
        let clock = app.run(|| Clock::at(now, wall.zone)).unwrap();
        let day = dates::parse_date(wall.day).unwrap();
        let mut there = Self {
            app,
            clock,
            day,
            issue,
        };
        let just_now = now - HALF_HOUR;
        there.sql(&format!(
            r#"UPDATE "issue" SET "created_at" = {just_now}, "resolved_at" = {just_now}"#
        ));
        there.sql(&format!(r#"UPDATE "status_log" SET "at" = {just_now}"#));
        there
    }

    fn sql(&mut self, text: &str) {
        let text: &'static str = text.to_owned().leak();
        self.app
            .run(|| acloud::db::statement(text).execute())
            .unwrap();
    }

    fn page(&mut self, address: &str) -> Value {
        let visit = || self.app.visit(Method::Get, address, &json!({}));
        match within(self.clock, visit) {
            Answer::Page(screen) => serde_json::from_str(&screen.props).unwrap(),
            other => panic!("not a page: {other:?}"),
        }
    }

    fn get(&mut self, address: &str) -> Value {
        read(within(self.clock, || self.app.get(address)))
    }
}

fn both(check: impl Fn(There)) {
    [EVENING_IN_NEW_YORK, MORNING_IN_AUCKLAND]
        .iter()
        .for_each(|wall| check(There::new(wall)));
}

#[test]
fn a_report_ends_with_the_day_on_the_wall_and_counts_what_happened_on_it() {
    both(|mut there| {
        let created = there.get("/PIER/reports?kind=throughput&days=7");
        let last = created["throughput"].as_array().unwrap().last().unwrap();
        assert_eq!(
            (&last["at"], &last["created"], &last["resolved"]),
            (&json!(there.day), &json!(1), &json!(1))
        );
        let flow = there.get("/PIER/reports?kind=flow&days=7")["flow"].clone();
        let at = |n: usize| (flow[n]["at"].clone(), flow[n]["todo"].clone());
        assert_eq!(at(5), (json!(there.day - DAY), json!(0)));
        assert_eq!(at(6), (json!(there.day), json!(1)));
    });
}

#[test]
fn a_burndown_falls_on_the_day_the_work_was_done() {
    both(|mut there| {
        let sprint = read(there.app.post("/PIER/sprints", &json!({})))["id"].clone();
        let (start, end) = (there.day - 2 * DAY, there.day + 5 * DAY);
        there.sql(&format!(
            r#"UPDATE "sprint" SET "state" = 'active', "starts_at" = {start}, "ends_at" = {end}"#
        ));
        let issue = there.issue;
        there.sql(&format!(
            r#"UPDATE "issue" SET "sprint_id" = {sprint} WHERE "id" = {issue}"#
        ));
        let points =
            there.get(&format!("/PIER/reports?kind=burndown&sprint={sprint}"))["burndown"].clone();
        let left = |n: usize| points[n]["remaining"].clone();
        assert_eq!(
            [left(1), left(2), left(3)],
            [json!(3.0), json!(0.0), Value::Null]
        );
    });
}

#[test]
fn a_burndown_leaves_out_what_was_done_before_the_start() {
    both(|mut there| {
        let sprint = read(there.app.post("/PIER/sprints", &json!({})))["id"].clone();
        let (start, end) = (there.day, there.day + 5 * DAY);
        let before = there.day - 3 * DAY;
        there.sql(&format!(
            r#"UPDATE "sprint" SET "state" = 'active', "starts_at" = {start}, "ends_at" = {end}, "committed_points" = 3"#
        ));
        there.sql(&format!(
            r#"UPDATE "issue" SET "sprint_id" = {sprint}, "resolved_at" = {before}"#
        ));
        let address = format!("/PIER/reports?kind=burndown&sprint={sprint}");
        let report = there.get(&address);
        let first = &report["burndown"][0];
        assert_eq!(report["sprintEarly"], json!({"issues": 1, "points": 3.0}));
        assert_eq!(
            [&first["remaining"], &first["ideal"], &first["done"]],
            [&json!(0.0), &json!(0.0), &json!(0.0)]
        );
    });
}

#[test]
fn a_finished_sprint_without_a_start_begins_with_its_first_finished_issue() {
    both(|mut there| {
        let sprint = read(there.app.post("/PIER/sprints", &json!({})))["id"].clone();
        let end = there.day + DAY - 1;
        there.sql(&format!(
            r#"UPDATE "sprint" SET "state" = 'closed', "starts_at" = NULL, "ends_at" = {end}, "completed_at" = {end}"#
        ));
        let done = there.day - 2 * DAY;
        there.sql(&format!(
            r#"UPDATE "issue" SET "sprint_id" = {sprint}, "resolved_at" = {done}"#
        ));
        let address = format!("/PIER/reports?kind=burndown&sprint={sprint}");
        let report = there.get(&address);
        assert_eq!(report["sprintEarly"]["issues"], 0);
        assert_eq!(report["burndown"][0]["done"], 3.0);
        assert!(report["burndown"].as_array().unwrap().len() >= 3);
    });
}

#[test]
fn the_weeks_of_a_dashboard_end_with_the_day_on_the_wall() {
    both(|mut there| {
        for kind in ["trend", "age"] {
            let gadget = json!({"title": kind, "kind": kind, "query": "project = PIER"});
            read(there.app.post("/dashboard/gadgets", &gadget));
        }
        let shown = there.get("/dashboard");
        let first_day = json!(there.day - 6 * DAY);
        assert_eq!(shown[0]["weeks"][7]["at"], first_day);
        assert_eq!(shown[0]["weeks"][7]["created"], 1);
        assert_eq!(shown[1]["days"][7]["at"], first_day);
    });
}

#[test]
fn a_time_sheet_shows_the_week_and_the_last_days_of_the_person() {
    both(|mut there| {
        let sheet = there.page("/timesheet");
        let week = dates::date_text(dates::start_of_week(there.day));
        assert_eq!(sheet["sheet"]["from"], json!(week));
        let edge = dates::date_text(there.day - 28 * DAY);
        let before = dates::date_text(there.day - 29 * DAY);
        let issue = there.issue;
        for (day, shown) in [(before, 0), (edge, 1)] {
            there.sql(r#"DELETE FROM "worklog""#);
            let entry = json!({"minutes": 30, "workedOn": day, "note": ""});
            read(there.app.post(&format!("/issue/{issue}/worklogs"), &entry));
            let sheet = there.page("/timesheet");
            assert_eq!(
                sheet["sheet"]["lines"].as_array().unwrap().len(),
                shown,
                "{day}"
            );
        }
    });
}

#[test]
fn an_automation_counts_days_where_its_maker_lives() {
    for wall in [EVENING_IN_NEW_YORK, MORNING_IN_AUCKLAND] {
        let mut there = There::new(&wall);
        there.clock.offset = 0;
        there.sql(r#"UPDATE "issue" SET "resolved_at" = NULL"#);
        let steps = json!([{"actions": [{"kind": "due", "argument": "1"}, {"kind": "summary", "argument": "Rope {today}"}]}]);
        let rule = json!({"name": "Work", "event": "daily", "hour": 0, "zone": wall.zone, "query": "created >= startOfDay()", "steps": steps});
        let made = read(there.app.post("/PIER/rules", &rule))["id"].clone();
        within(there.clock, || {
            read(there.app.post(&format!("/rules/{made}/run"), &json!({})));
            there.app.run_jobs().unwrap();
        });
        let issue = there.get(&format!("/issue/{}", there.issue))["issue"].clone();
        assert_eq!(issue["summary"], json!(format!("Rope {}", wall.day)));
        assert_eq!(issue["dueDate"], json!(dates::date_text(there.day + DAY)));
    }
}
