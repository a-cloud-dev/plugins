pub use acloud::collections::Role;
use acloud::collections::{self, Batch, Kind};
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::prelude::Grantee;
use acloud::serde_json::{Value, from_str, json};
use acloud::testing::TestApp;
use contacts as _;

pub struct Kit {
    pub app: TestApp,
}

pub fn card(uid: &str, name: &str, more: &str) -> String {
    let more: String = more.lines().map(|line| format!("{line}\r\n")).collect();
    let (given, family) = name.rsplit_once(' ').unwrap_or((name, ""));
    format!(
        "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:{uid}\r\nN:{family};{given};;;\r\nFN:{name}\r\n{more}END:VCARD\r\n"
    )
}

impl Kit {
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

    #[track_caller]
    pub fn whole(&mut self, method: Method, path: &str, input: Value) -> usize {
        let mut next = input;
        for calls in 1..100 {
            match self.app.visit(method, path, &next) {
                Answer::Done => return calls,
                answer => next = value(answer)["rest"].clone(),
            }
            if next.is_null() {
                return calls;
            }
        }
        panic!("{path} never ends")
    }

    #[track_caller]
    pub fn props(&mut self, path: &str) -> Value {
        match self.get(path) {
            Answer::Page(screen) => from_str(&screen.props).expect("properties are JSON"),
            other => panic!("{path} showed {other:?}"),
        }
    }

    #[track_caller]
    pub fn data(&mut self, path: &str) -> Value {
        value(self.get(path))
    }

    #[track_caller]
    pub fn create(&mut self, fields: Value) -> i64 {
        self.create_in("", fields)
    }

    #[track_caller]
    pub fn create_in(&mut self, book: &str, fields: Value) -> i64 {
        let made = value(self.post("/c", json!({"fields": fields, "book": book})));
        made.as_i64().expect("an id")
    }

    #[track_caller]
    pub fn person(&mut self, id: i64) -> Value {
        self.props(&format!("/c/{id}"))["person"].clone()
    }

    #[track_caller]
    pub fn names(&mut self, path: &str) -> Vec<String> {
        let rows = self.props(path)["found"]["rows"].clone();
        let rows = rows.as_array().cloned().unwrap_or_default();
        rows.iter()
            .map(|row| row["name"].as_str().unwrap_or_default().to_owned())
            .collect()
    }

    #[track_caller]
    pub fn id(&mut self, name: &str) -> i64 {
        let rows = self.props("/")["found"]["rows"].clone();
        let rows = rows.as_array().cloned().unwrap_or_default();
        let found = rows.iter().find(|row| row["name"] == name);
        found.and_then(|row| row["id"].as_i64()).expect("a contact")
    }

    #[track_caller]
    pub fn book(&mut self) -> String {
        let found = self
            .app
            .run(|| collections::all(Kind::AddressBook))
            .expect("address books");
        found[0].id.clone()
    }

    #[track_caller]
    pub fn phone_adds(&mut self, uid: &str, text: &str) {
        let book = self.book();
        self.app
            .run(|| Batch::new().add(&book, uid, text).apply())
            .expect("the phone may add");
    }

    #[track_caller]
    pub fn phone_changes(&mut self, uid: &str, change: impl Fn(&str) -> Option<String>) {
        let book = self.book();
        self.app
            .run(|| {
                let found = collections::get(&[collections::Key::new(&book, uid)])?;
                let object = &found.items[0];
                let batch = match change(&object.data) {
                    Some(text) => Batch::new().replace(object, text),
                    None => Batch::new().remove(object),
                };
                batch.apply()
            })
            .expect("the phone may change");
    }

    #[track_caller]
    pub fn stored(&mut self, book: &str) -> Vec<String> {
        let found = self
            .app
            .run(|| collections::objects(book, None, 500))
            .expect("objects");
        found.items.into_iter().map(|one| one.data).collect()
    }

    #[track_caller]
    pub fn share(&mut self, book: &str, person: &str, role: Role) -> String {
        self.app
            .run(|| collections::grant(book, &Grantee::User(person.to_owned()), role))
            .expect("shared")
            .id
    }
}

#[track_caller]
pub fn value(answer: Answer) -> Value {
    match answer {
        Answer::Data(value) => from_str(&value).expect("data is JSON"),
        other => panic!("no data but {other:?}"),
    }
}

pub fn is_refused(answer: &Answer) -> bool {
    matches!(answer, Answer::Invalid(_))
}
