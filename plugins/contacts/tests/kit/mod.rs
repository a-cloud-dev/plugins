use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};
use acloud::testing::TestApp;
use acloud::{Error, Result};
use contacts::journal::Step;
use contacts::shelf::{self, Changes, Party, Shelf, Version};

pub use contacts::shelf::Right;

pub struct Entry {
    pub uid: String,
    pub etag: String,
    pub data: String,
}

pub struct News {
    pub changed: Vec<Entry>,
    pub removed: Vec<String>,
    pub token: String,
    pub more: bool,
}

pub fn news(shelf: &Shelf, token: Option<&str>, limit: u32) -> Result<News> {
    let unknown = || Error::invalid("this place is not known");
    let round = shelf::changes(shelf, token, limit)?.ok_or_else(unknown)?;
    let read = shelf::read(round.heads)?.into_iter();
    let changed = read.map(|(head, data)| Entry {
        uid: head.uid,
        etag: head.etag,
        data,
    });
    let plain = |uri: String| uri.trim_end_matches(".vcf").to_owned();
    Ok(News {
        changed: changed.collect(),
        removed: round.gone.into_iter().map(plain).collect(),
        token: round.token,
        more: round.more,
    })
}

pub fn write(changes: Changes) -> Result<()> {
    changes.apply(&Step::elsewhere()?)
}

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
            held.name_account("1", "ada");
            held.name_account("2", "ben");
            held.name_account("3", "cleo");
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
    pub fn is_gone(&mut self, path: &str) -> bool {
        self.props(path)["person"].is_null()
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
    pub fn shelves(&mut self) -> Vec<Shelf> {
        self.app.run(shelf::readable).expect("address books")
    }

    #[track_caller]
    pub fn book(&mut self) -> String {
        self.shelves()[0].id.clone()
    }

    #[track_caller]
    fn change(&mut self, change: impl FnOnce(&mut Changes)) {
        let mut changes = Changes::default();
        change(&mut changes);
        self.app
            .run(|| write(changes))
            .expect("the change is taken");
    }

    #[track_caller]
    pub fn entries(&mut self, book: &str) -> Vec<Entry> {
        let shelves = self.shelves();
        let shelf = shelves.iter().find(|shelf| shelf.id == book);
        let shelf = shelf.expect("the address book");
        let news = self.app.run(|| news(shelf, None, 500));
        news.expect("contacts").changed
    }

    #[track_caller]
    pub fn phone_adds(&mut self, uid: &str, text: &str) {
        let book = self.book();
        self.change(|changes| changes.add(&book, uid, text.to_owned()));
    }

    #[track_caller]
    pub fn phone_changes(&mut self, uid: &str, change: impl Fn(&str) -> Option<String>) {
        let book = self.book();
        let held = self.entries(&book);
        let entry = held.iter().find(|entry| entry.uid == uid);
        let entry = entry.expect("the phone knows it");
        let version = Version {
            shelf: book,
            uid: uid.to_owned(),
            etag: entry.etag.clone(),
        };
        self.change(|changes| match change(&entry.data) {
            Some(text) => changes.replace(version, text),
            None => changes.remove(version),
        });
    }

    #[track_caller]
    pub fn stored(&mut self, book: &str) -> Vec<String> {
        let held = self.entries(book).into_iter();
        held.map(|entry| entry.data).collect()
    }

    #[track_caller]
    pub fn share(&mut self, book: &str, person: &str, right: Right) -> String {
        let shelves = self.shelves();
        let shelf = shelves.iter().find(|shelf| shelf.id == book);
        let shelf = shelf.expect("the address book");
        let party = Party::User(person.to_owned());
        let given = self.app.run(|| {
            shelf::grant(shelf, &party, right)?;
            shelf::shares(shelf)
        });
        let given = given.expect("shared").into_iter();
        let mut mine =
            given.filter(|share| matches!(&share.party, Party::User(id) if id == person));
        mine.next().expect("the share").id
    }

    pub fn share_with_group(&mut self, book: &str, group: &str, right: Right) {
        self.share_with(book, &Party::Group(group.to_owned()), right);
    }

    pub fn share_with(&mut self, book: &str, party: &Party, right: Right) {
        let shelves = self.shelves();
        let shelf = shelves.iter().find(|shelf| shelf.id == book);
        let shelf = shelf.expect("the address book");
        let given = self.app.run(|| shelf::grant(shelf, party, right));
        given.expect("shared");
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
