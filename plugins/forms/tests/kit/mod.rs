use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};
use acloud::testing::TestApp;
use forms as _;

pub struct Forms {
    pub app: TestApp,
}

pub const PICTURE: &[u8] = b"\x89PNG\r\n\x1a\nmade up";

impl Forms {
    pub fn start() -> Self {
        let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR")).expect("the test app starts");
        {
            let mut held = app.stand_ins();
            held.add_person("1", "Ada Berg");
            held.add_person("2", "Ben Cole");
            held.add_person("3", "Cleo Diaz");
            held.add_group("20", "Harbour crew", &["2"]);
        }
        app.sign_in("1", "Ada Berg");
        Self { app }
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

    pub fn get(&mut self, path: &str) -> Answer {
        self.app.visit(Method::Get, path, &json!({}))
    }

    pub fn post(&mut self, path: &str, input: Value) -> Answer {
        self.app.visit(Method::Post, path, &input)
    }

    pub fn put(&mut self, path: &str, input: Value) -> Answer {
        self.app.visit(Method::Put, path, &input)
    }

    pub fn delete(&mut self, path: &str) -> Answer {
        self.app.visit(Method::Delete, path, &json!({}))
    }

    #[track_caller]
    pub fn props(&mut self, path: &str) -> Value {
        match self.get(path) {
            Answer::Page(screen) => from_str(&screen.props).expect("properties are JSON"),
            other => panic!("{path} showed {other:?}"),
        }
    }

    #[track_caller]
    pub fn blank(&mut self) -> i64 {
        self.from("")
    }

    #[track_caller]
    pub fn from(&mut self, starter: &str) -> i64 {
        opened(&self.post("/forms", json!({ "starter": starter })))
    }

    #[track_caller]
    pub fn write(&mut self, form: i64, change: Value) -> i64 {
        let answer = self.put(&format!("/forms/{form}/paper"), change);
        said(&answer)["rev"].as_i64().expect("a number")
    }

    #[track_caller]
    pub fn form_of(&mut self, items: Value) -> i64 {
        let form = self.blank();
        let list = items.as_array().expect("a list");
        let order: Vec<&Value> = list.iter().map(|item| &item["id"]).collect();
        let change =
            json!({"head": {"title": "Harbour day"}, "put": items, "order": order, "gone": ["q1"]});
        self.write(form, change);
        form
    }

    #[track_caller]
    pub fn items(&mut self, form: i64) -> Vec<String> {
        let sheets = &self.props(&format!("/forms/{form}"))["sheets"]["items"];
        let items = sheets.as_array().expect("a list").iter();
        items
            .map(|item| item["id"].as_str().expect("an id").to_owned())
            .collect()
    }

    pub fn titles(&mut self, path: &str) -> Vec<String> {
        let list = &self.props(path)["forms"];
        let rows = list.as_array().expect("a list").iter();
        rows.map(|row| row["title"].as_str().expect("a title").to_owned())
            .collect()
    }
}

#[track_caller]
pub fn opened(answer: &Answer) -> i64 {
    match answer {
        Answer::Redirect(to) => to
            .trim_start_matches("/forms/")
            .parse()
            .expect("the id of a form"),
        other => panic!("no form was opened: {other:?}"),
    }
}

#[track_caller]
pub fn finished(answer: &Answer) {
    assert_eq!(*answer, Answer::Done);
}

pub fn said(answer: &Answer) -> Value {
    match answer {
        Answer::Data(value) => from_str(value).expect("data is JSON"),
        other => panic!("no data: {other:?}"),
    }
}

pub fn is_refused(answer: &Answer) -> bool {
    matches!(answer, Answer::Invalid(_))
}
