use std::collections::BTreeMap;

use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};
use acloud::testing::TestApp;

pub const COMPANY: &[u8] = include_bytes!("../files/company.csv");
pub const WORKBOOK: &[u8] = include_bytes!("../files/firma.xlsx");

pub struct Kit {
    pub app: TestApp,
    pub chart: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub id: i64,
    pub name: String,
    pub title: String,
    pub department: String,
    pub place: String,
    pub lead: Option<i64>,
}

fn number(answer: &str) -> i64 {
    let last = answer.rsplit('/').next().and_then(|id| id.parse().ok());
    last.expect("an id at the end")
}

#[track_caller]
pub fn value(answer: Answer) -> Value {
    match answer {
        Answer::Data(text) => from_str(&text).expect("data is JSON"),
        other => panic!("no data but {other:?}"),
    }
}

#[track_caller]
pub fn reason(answer: Answer) -> String {
    match answer {
        Answer::Invalid(reasons) => reasons.into_iter().map(|(_, why)| why).collect(),
        other => panic!("not refused but {other:?}"),
    }
}

fn texts(value: &Value) -> Vec<String> {
    let all = value.as_array().into_iter().flatten();
    all.map(|one| one.as_str().unwrap_or_default().to_owned())
        .collect()
}

fn numbers(value: &Value) -> Vec<i64> {
    let all = value.as_array().into_iter().flatten();
    all.filter_map(Value::as_i64).collect()
}

fn join(all: &mut Value, mut part: Value) {
    let moved = texts(&all["words"]).len() as i64;
    for name in ["titles", "departments", "places", "roles"] {
        let shifted = numbers(&part[name]).into_iter().map(|at| at + moved);
        part[name] = shifted.collect();
    }
    for name in [
        "ids",
        "leads",
        "seconds",
        "names",
        "titles",
        "departments",
        "places",
        "roles",
        "words",
        "mine",
    ] {
        let more = part[name].as_array().cloned().unwrap_or_default();
        assert!(name != "ids" || !more.is_empty(), "a part is never empty");
        all[name].as_array_mut().expect("a column").extend(more);
    }
}

pub fn places(columns: &Value) -> Vec<Place> {
    let words = texts(&columns["words"]);
    let word = |list: &[i64], at: usize| words[usize::try_from(list[at]).expect("a word")].clone();
    let ids = numbers(&columns["ids"]);
    let names = texts(&columns["names"]);
    let [leads, titles, departments, places] =
        ["leads", "titles", "departments", "places"].map(|name| numbers(&columns[name]));
    let all = ids.iter().enumerate();
    all.map(|(at, id)| Place {
        id: *id,
        name: names[at].clone(),
        title: word(&titles, at),
        department: word(&departments, at),
        place: word(&places, at),
        lead: usize::try_from(leads[at]).ok().map(|lead| ids[lead]),
    })
    .collect()
}

impl Kit {
    pub fn empty() -> Self {
        let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR")).expect("the test app starts");
        {
            let mut held = app.stand_ins();
            for (id, name) in [("1", "Ada Berg"), ("2", "Ben Cole"), ("3", "Cleo Diaz")] {
                held.add_person(id, name);
            }
            held.add_person("4", "Gil Guest");
            held.add_group("10", "All staff", &["1", "2", "3"]);
            held.make_administrator("1");
            held.confirm_address("2", "ben.cole@example.org");
        }
        app.sign_in("1", "Ada Berg");
        Self { app, chart: 0 }
    }

    pub fn start() -> Self {
        let mut kit = Self::private();
        kit.let_in("group:10", Some("view"));
        kit
    }

    pub fn private() -> Self {
        let mut kit = Self::empty();
        kit.chart = match kit.post("/charts", json!({"name": "Harbour works"})) {
            Answer::Redirect(path) => number(&path),
            other => panic!("no chart but {other:?}"),
        };
        kit
    }

    pub fn ada(&mut self) -> &mut Self {
        self.app.sign_in("1", "Ada Berg");
        self
    }

    pub fn ben(&mut self) -> &mut Self {
        self.app.sign_in("2", "Ben Cole");
        self
    }

    pub fn cleo(&mut self) -> &mut Self {
        self.app.sign_in("3", "Cleo Diaz");
        self
    }

    pub fn guest(&mut self) -> &mut Self {
        self.app.sign_in("4", "Gil Guest");
        self
    }

    pub fn get(&mut self, path: &str) -> Answer {
        self.app.visit(Method::Get, path, &json!({}))
    }

    pub fn post(&mut self, path: &str, input: Value) -> Answer {
        self.app.visit(Method::Post, path, &input)
    }

    pub fn put(&mut self, path: &str, input: Value) -> Answer {
        self.app.visit(Method::Put, path, &input)
    }

    pub fn delete(&mut self, path: &str, input: Value) -> Answer {
        self.app.visit(Method::Delete, path, &input)
    }

    pub fn at(&self, path: &str) -> String {
        format!("/c/{}{path}", self.chart)
    }

    #[track_caller]
    pub fn props(&mut self, path: &str) -> Value {
        match self.get(path) {
            Answer::Page(screen) => from_str(&screen.props).expect("properties are JSON"),
            other => panic!("{path} showed {other:?}"),
        }
    }

    #[track_caller]
    pub fn places(&mut self) -> Vec<Place> {
        let path = self.at("");
        let mut all = self.props(&path)["columns"].clone();
        loop {
            let from = numbers(&all["ids"]).len();
            if all["total"].as_u64() == Some(from as u64) {
                return places(&all);
            }
            let path = self.at(&format!("/columns?from={from}"));
            join(&mut all, value(self.get(&path)));
        }
    }

    #[track_caller]
    pub fn named(&mut self, name: &str) -> Place {
        let all = self.places();
        let found = all.iter().find(|one| one.name == name || one.title == name);
        found
            .cloned()
            .unwrap_or_else(|| panic!("{name} is not there"))
    }

    #[track_caller]
    pub fn lead_of(&mut self, name: &str) -> Option<String> {
        let all = self.places();
        let names: BTreeMap<i64, String> =
            all.iter().map(|one| (one.id, one.name.clone())).collect();
        let found = all.iter().find(|one| one.name == name).expect("a person");
        found.lead.map(|lead| names[&lead].clone())
    }

    #[track_caller]
    pub fn add(&mut self, patch: Value) -> i64 {
        let path = self.at("/seats");
        let answer = self.post(&path, json!({"patch": patch}));
        let made = value(answer);
        made["seat"].as_i64().expect("a position")
    }

    #[track_caller]
    pub fn person(&mut self, name: &str, title: &str, lead: Option<i64>) -> i64 {
        self.add(json!({"title": title, "lead": lead, "holders": [holder(name)]}))
    }

    #[track_caller]
    pub fn account(&mut self, id: &str, title: &str, lead: Option<i64>) -> i64 {
        let mut one = holder("");
        one["person"] = json!(id);
        self.add(json!({"title": title, "lead": lead, "holders": [one]}))
    }

    pub fn change(&mut self, seat: i64, patch: Value) -> Answer {
        let path = self.at(&format!("/seats/{seat}"));
        self.put(&path, json!({"patch": patch}))
    }

    #[track_caller]
    pub fn changed(&mut self, seat: i64, patch: Value) -> String {
        let done = value(self.change(seat, patch));
        done["step"].as_str().expect("a step").to_owned()
    }

    #[track_caller]
    pub fn card(&mut self, seat: i64) -> Value {
        let path = self.at(&format!("/seats/{seat}"));
        value(self.get(&path))
    }

    pub fn undo(&mut self, step: &str) -> Answer {
        let path = self.at("/undo");
        self.post(&path, json!({"step": step}))
    }

    #[track_caller]
    pub fn let_in(&mut self, id: &str, role: Option<&str>) {
        let path = self.at("/access");
        let answer = self.put(&path, json!({"id": id, "role": role}));
        assert_eq!(answer, Answer::Done);
    }

    #[track_caller]
    pub fn settle(&mut self, leads_edit: bool, own_details: bool, hidden: &[&str]) {
        let path = self.at("/settings");
        let answer = self.put(
            &path,
            json!({"name": "Harbour works", "leads_edit": leads_edit, "own_details": own_details, "hidden": hidden}),
        );
        assert_eq!(answer, Answer::Done);
    }

    #[track_caller]
    pub fn bring(&mut self, name: &str, content: &[u8]) -> String {
        self.app.stand_ins().attach(name, "text/csv", content);
        let path = self.at("/import");
        match self.post(&path, json!({})) {
            Answer::Redirect(path) => path,
            other => panic!("{name} was not taken: {other:?}"),
        }
    }

    #[track_caller]
    pub fn preview(&mut self, path: &str) -> Value {
        self.props(path)["preview"].clone()
    }

    #[track_caller]
    pub fn import(&mut self, name: &str, content: &[u8]) -> String {
        let path = self.bring(name, content);
        self.post(&path, json!({}));
        let done = self.preview(&path);
        done["step"].as_str().expect("a step").to_owned()
    }
}

pub fn holder(name: &str) -> Value {
    json!({"person": null, "name": name, "address": "", "phone": "", "place": "", "since": ""})
}
