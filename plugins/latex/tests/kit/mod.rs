pub mod coded;

use std::io::{Cursor, Write};
use std::path::Path;
use std::{fs, thread};

use acloud::db::statement;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json, to_string};
use acloud::testing::TestApp;
use latex::tables::Project;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

pub struct Desk {
    pub app: TestApp,
}

pub fn zipped(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (path, bytes) in files {
        let options = SimpleFileOptions::default();
        writer.start_file(*path, options).expect("a file begins");
        writer.write_all(bytes).expect("a file is written");
    }
    writer.finish().expect("the zip ends").into_inner()
}

impl Desk {
    pub fn start() -> Self {
        Self::at(Path::new(env!("CARGO_MANIFEST_DIR")))
    }

    pub fn undeclared() -> Self {
        let plugin = Path::new(env!("CARGO_MANIFEST_DIR"));
        let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join("undeclared");
        fs::create_dir_all(place.join("migrations")).expect("a folder is made");
        let read = |name: &str| fs::read_to_string(plugin.join(name)).expect("a file is read");
        let write = |name: &str, text: String| {
            let made = place.join(format!("{name}.{:?}", thread::current().id()));
            fs::write(&made, text).expect("a file is written");
            fs::rename(made, place.join(name)).expect("a file is in place");
        };
        write("Cargo.toml", read("Cargo.toml"));
        for file in fs::read_dir(plugin.join("migrations")).expect("the migrations are listed") {
            let name = file.expect("a file").file_name();
            let name = format!("migrations/{}", name.to_string_lossy());
            write(&name, read(&name));
        }
        Self::at(&place)
    }

    fn at(plugin: &Path) -> Self {
        let mut app = TestApp::start(plugin).expect("the test app starts");
        {
            let mut held = app.stand_ins();
            held.add_person("1", "Ada Berg");
            held.add_person("2", "Ben Cole");
            held.add_person("3", "Cleo Diaz");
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
    pub fn data(&mut self, path: &str) -> Value {
        match self.get(path) {
            Answer::Data(value) => from_str(&value).expect("data is JSON"),
            other => panic!("{path} answered {other:?}"),
        }
    }

    pub fn send(&mut self, path: &str, input: Value, name: &str, bytes: &[u8]) -> Answer {
        self.app.stand_ins().attach(name, "application/pdf", bytes);
        self.post(path, input)
    }

    #[track_caller]
    pub fn answered(answer: &Answer) -> Value {
        match answer {
            Answer::Data(value) => from_str(value).expect("data is JSON"),
            other => panic!("no data: {other:?}"),
        }
    }

    #[track_caller]
    pub fn content(&mut self, project: i64, id: &Value) -> String {
        self.whole(&format!("/projects/{project}/contents/{id}/{{part}}"))
    }

    #[track_caller]
    pub fn whole(&mut self, path: &str) -> String {
        let mut text = String::new();
        for number in 0.. {
            let part = self.data(&path.replace("{part}", &number.to_string()));
            text.push_str(part["text"].as_str().expect("a text"));
            if part["is_last"] == true {
                break;
            }
        }
        text
    }

    pub fn count(&mut self, text: &'static str) -> i64 {
        let found = self.app.run(|| statement(text).one::<(i64,)>());
        found.expect("it is counted").expect("a row").0
    }

    #[track_caller]
    pub fn shared(&mut self, project: i64, person: &str, role: &str) {
        let input = json!({"id": format!("user:{person}"), "role": role});
        let answer = self.put(&format!("/projects/{project}/sharing"), input);
        assert_eq!(answer, Answer::Done);
    }

    #[track_caller]
    pub fn project(&mut self, template: &str) -> i64 {
        let answer = self.post(
            "/projects",
            json!({"title": "Harbour", "template": template}),
        );
        Self::made(&answer)
    }

    #[track_caller]
    pub fn made(answer: &Answer) -> i64 {
        let Answer::Redirect(to) = answer else {
            panic!("the project was not made: {answer:?}");
        };
        let id = to.trim_start_matches("/projects/");
        let id = id.split('?').next().expect("an id");
        id.parse().expect("an id")
    }

    #[track_caller]
    pub fn entry(&mut self, project: i64, path: &str) -> i64 {
        let desk = self.props(&format!("/projects/{project}"));
        let entries = desk["entries"].as_array().expect("entries").clone();
        let found = entries.iter().find(|entry| entry["path"] == path);
        found.expect("the entry is there")["id"]
            .as_i64()
            .expect("an id")
    }

    #[track_caller]
    pub fn paths(&mut self, project: i64) -> Vec<String> {
        let desk = self.props(&format!("/projects/{project}"));
        let entries = desk["entries"].as_array().expect("entries").clone();
        let path = |entry: &Value| entry["path"].as_str().expect("a path").to_owned();
        entries.iter().map(path).collect()
    }

    pub fn state(&mut self, project: i64) -> Value {
        let id = project.to_string();
        let held = self
            .app
            .run(|| Project::item(&id).live().read())
            .expect("the room is read");
        from_str(&held.snapshot.expect("the room holds a state")).expect("the state is JSON")
    }

    #[track_caller]
    pub fn typed(&mut self, project: i64, person: &str, files: Value) {
        self.stored(project, person, json!({"files": files}));
    }

    pub fn decided(&mut self, project: i64, files: Value, decided: Value) {
        self.stored(project, "1", json!({"files": files, "decided": decided}));
    }

    pub fn waiting(&mut self, project: i64, person: &str, state: Value) {
        let state = to_string(&state).expect("a state");
        let item = Project::item(project);
        self.app.stand_ins().page_stored(&item, person, &state);
    }

    pub fn stored(&mut self, project: i64, person: &str, state: Value) {
        self.waiting(project, person, state);
        let answer = self.post(&format!("/projects/{project}/save"), json!({"wrote": true}));
        assert!(matches!(answer, Answer::Data(_)), "{answer:?}");
    }
}
