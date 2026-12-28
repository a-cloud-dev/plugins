use acloud::serde_json::{Value, json};
use acloud::testing::TestApp;

use crate::dates;
use crate::zone::{Clock, within};

const HOUR: i64 = 3_600;
const THURSDAY: i32 = 3;
const FRIDAY: i32 = 4;
const EVERY_DAY: [i32; 7] = [0, 1, 2, 3, 4, 5, 6];

struct Far {
    zone: &'static str,
    behind: i64,
    day: i32,
    date: &'static str,
}

const NEW_YORK: Far = Far {
    zone: "America/New_York",
    behind: 5 * HOUR,
    day: THURSDAY,
    date: "2027-01-14",
};

const AUCKLAND: Far = Far {
    zone: "Pacific/Auckland",
    behind: -13 * HOUR,
    day: FRIDAY,
    date: "2027-01-15",
};

struct Home {
    app: TestApp,
}

fn read(response: acloud::http::Response) -> Value {
    assert!(response.status < 300, "{:?}", response.json());
    response.json().unwrap_or_default()
}

fn after(date: &str, days: i64) -> String {
    dates::date_text(dates::parse_date(date).unwrap() + days * dates::DAY)
}

impl Home {
    fn new(zone: &str, due: &str) -> Self {
        let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR")).unwrap();
        app.stand_ins().add_person("anna", "Anna");
        app.stand_ins().set_time_zone("anna", zone);
        app.sign_in("anna", "Anna");
        let pier = json!({"key": "PIER", "name": "Pier", "kind": "scrum"});
        read(app.post("/", &pier));
        let config = read(app.get("/PIER/config"));
        let kinds = config["types"].as_array().unwrap();
        let task = kinds.iter().find(|kind| kind["name"] == "Task").unwrap()["id"].clone();
        let rope = json!({"typeId": task, "summary": "Rope", "assigneeId": "anna", "dueDate": due});
        read(app.post("/PIER/issues", &rope));
        Self { app }
    }

    fn subscribe(&mut self, query: &str, days: &[i32]) {
        let filter = json!({"name": "Late", "query": query});
        let id = read(self.app.post("/filters", &filter))["id"].clone();
        let address = format!("/filters/{id}/subscription");
        read(self.app.put(&address, &json!({"days": days})));
    }

    fn told(&mut self, job: &str, now: i64) -> usize {
        let before = self.app.stand_ins().notifications.len();
        within(Clock { now, offset: 0 }, || {
            self.app.run_job(job, "null").unwrap();
            self.app.run_jobs().unwrap();
        });
        self.app.stand_ins().notifications.len() - before
    }

    fn around(&mut self, job: &str, far: &Far) -> [usize; 5] {
        let midnight = dates::parse_date(far.date).unwrap() + far.behind;
        let half = HOUR / 2;
        [
            midnight - 17 * HOUR + half,
            midnight - half,
            midnight + half,
            midnight + 7 * HOUR + half,
            midnight + 31 * HOUR + half,
        ]
        .map(|now| self.told(job, now))
    }

    fn mornings(&mut self, job: &str, from: &str, days: i64) -> Vec<String> {
        let start = dates::parse_date(from).unwrap();
        let hours = (0..days * 24).map(|hour| start + hour * HOUR);
        let told: Vec<i64> = hours.filter(|now| self.told(job, *now) > 0).collect();
        let text = |now: i64| {
            let hour = now.rem_euclid(dates::DAY) / HOUR;
            format!("{} {hour}", dates::date_text(now))
        };
        told.into_iter().map(text).collect()
    }
}

#[test]
fn a_filter_tells_on_the_morning_of_the_chosen_day_where_its_person_lives() {
    for far in [NEW_YORK, AUCKLAND] {
        let mut home = Home::new(far.zone, &after(far.date, -1));
        home.subscribe("due < startOfDay()", &[far.day]);
        let told = home.around("send_filters", &far);
        assert_eq!(told, [0, 0, 0, 1, 0], "{}", far.zone);
    }
}

#[test]
fn a_reminder_comes_on_the_morning_before_the_day_where_its_person_lives() {
    for far in [NEW_YORK, AUCKLAND] {
        let mut home = Home::new(far.zone, &after(far.date, 1));
        let told = home.around("remind_due", &far);
        assert_eq!(told, [0, 0, 0, 1, 0], "{}", far.zone);
    }
}

#[test]
fn no_morning_is_lost_or_told_twice_when_summer_time_begins() {
    let mut home = Home::new("America/Los_Angeles", "2027-03-15");
    home.subscribe("project = PIER", &EVERY_DAY);
    assert_eq!(
        home.mornings("send_filters", "2027-03-13", 3),
        ["2027-03-13 15", "2027-03-14 14", "2027-03-15 14"]
    );
    assert_eq!(
        home.mornings("remind_due", "2027-03-13", 3),
        ["2027-03-14 14"]
    );
}

#[test]
fn no_morning_is_lost_or_told_twice_when_summer_time_ends() {
    let mut home = Home::new("America/Los_Angeles", "2027-11-08");
    home.subscribe("project = PIER", &EVERY_DAY);
    assert_eq!(
        home.mornings("send_filters", "2027-11-06", 3),
        ["2027-11-06 14", "2027-11-07 15", "2027-11-08 15"]
    );
}

#[test]
fn who_keeps_no_time_zone_hears_in_the_morning_of_utc() {
    let mut home = Home::new("", "2027-01-15");
    home.subscribe("project = PIER", &[THURSDAY]);
    for job in ["send_filters", "remind_due"] {
        assert_eq!(home.mornings(job, "2027-01-13", 3), ["2027-01-14 7"]);
    }
}

#[test]
fn a_time_zone_nobody_knows_does_not_silence_the_others() {
    let mut home = Home::new("Pacific/Auckland", "2027-01-15");
    home.subscribe("project = PIER", &EVERY_DAY);
    home.app.stand_ins().add_person("ben", "Ben");
    home.app.stand_ins().set_time_zone("ben", "Harbour/Nowhere");
    home.app.sign_in("ben", "Ben");
    let quay = json!({"key": "QUAY", "name": "Quay", "kind": "scrum"});
    read(home.app.post("/", &quay));
    home.subscribe("project = QUAY", &EVERY_DAY);
    assert_eq!(
        home.mornings("send_filters", "2027-01-13", 1),
        ["2027-01-13 18"]
    );
}
