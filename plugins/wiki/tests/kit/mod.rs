#![allow(dead_code)]

use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};
use acloud::testing::TestApp;
use wiki as _;

pub struct Wiki {
    pub app: TestApp,
}

pub fn paragraph(text: &str) -> Value {
    json!({"type": "paragraph", "content": [{"type": "text", "text": text}]})
}

pub fn text(value: &str) -> Value {
    json!({"type": "doc", "content": [paragraph(value)]})
}

pub fn linked(page: i64) -> Value {
    json!({"type": "doc", "content": [{"type": "paragraph", "content": [
        {"type": "text", "text": "see", "marks": [{"type": "link", "attrs": {"href": format!("/apps/wiki/pages/{page}")}}]}
    ]}]})
}

pub fn mention(person: i64) -> Value {
    json!({"type": "doc", "content": [{"type": "paragraph", "content": [
        {"type": "text", "text": "ask "},
        {"type": "mention", "attrs": {"userId": person, "label": "@someone"}}
    ]}]})
}

impl Wiki {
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
    pub fn is_closed(&mut self, page: i64) -> bool {
        let Answer::Page(screen) = self.get(&format!("/pages/{page}")) else {
            return false;
        };
        let props: Value = from_str(&screen.props).expect("properties are JSON");
        let names: Vec<&String> = props.as_object().expect("an object").keys().collect();
        names == ["frame", "id"]
    }

    #[track_caller]
    pub fn data(&mut self, path: &str) -> Value {
        match self.get(path) {
            Answer::Data(value) => from_str(&value).expect("data is JSON"),
            other => panic!("{path} answered {other:?}"),
        }
    }

    #[track_caller]
    pub fn space(&mut self, key: &str, more: Value) -> i64 {
        let mut input = json!({"key": key, "name": format!("Space {key}")});
        for (name, value) in more.as_object().into_iter().flatten() {
            input[name] = value.clone();
        }
        let answer = self.post("/spaces", input);
        assert_eq!(
            answer,
            Answer::Redirect(format!("/spaces/{}", key.to_uppercase()))
        );
        let path = format!("/spaces/{}/pages", key.to_uppercase());
        self.props(&path)["frame"]["space"]["id"]
            .as_i64()
            .expect("an id")
    }

    #[track_caller]
    pub fn draft(&mut self, space: i64, parent: Option<i64>, title: &str) -> i64 {
        let input = json!({"space": space, "parent": parent, "title": title});
        match self.post("/pages", input) {
            Answer::Redirect(to) => {
                let id = to.trim_start_matches("/pages/").trim_end_matches("/edit");
                id.parse().expect("an id")
            }
            other => panic!("the page was not made: {other:?}"),
        }
    }

    #[track_caller]
    pub fn publish(&mut self, page: i64, title: &str, doc: Value) {
        let input = json!({"title": title, "doc": doc});
        let answer = self.post(&format!("/pages/{page}/publish"), input);
        assert_eq!(answer, Answer::Redirect(format!("/pages/{page}")));
    }

    #[track_caller]
    pub fn page(&mut self, space: i64, parent: Option<i64>, title: &str, body: &str) -> i64 {
        let page = self.draft(space, parent, title);
        self.publish(page, title, text(body));
        page
    }

    #[track_caller]
    pub fn grant(&mut self, key: &str, kind: &str, id: &str, role: &str) {
        let role = (role != "none").then_some(role);
        let input = json!({"party": {"kind": kind, "id": id}, "role": role});
        let answer = self.put(&format!("/spaces/{key}/grants"), input);
        assert_eq!(answer, Answer::Done);
    }

    #[track_caller]
    pub fn home(&mut self, key: &str) -> i64 {
        self.props(&format!("/spaces/{key}/pages"))["frame"]["space"]["home"]
            .as_i64()
            .expect("a home page")
    }

    pub fn titles(&mut self, path: &str, list: &str) -> Vec<String> {
        titles(&self.props(path)[list])
    }

    pub fn found(&mut self, query: &str) -> Vec<String> {
        self.titles(&format!("/search?{query}"), "hits")
    }

    pub fn notified(&mut self) -> Vec<(String, Vec<String>)> {
        let mut held = self.app.stand_ins();
        let sent = held.notifications.drain(..);
        sent.map(|(people, note)| (note.kind, people)).collect()
    }
}

pub fn titles(list: &Value) -> Vec<String> {
    let rows = list.as_array().into_iter().flatten();
    rows.filter_map(|row| row["title"].as_str())
        .map(str::to_owned)
        .collect()
}

pub fn is_refused(answer: &Answer) -> bool {
    matches!(answer, Answer::Invalid(_))
}

pub fn save(wiki: &mut Wiki, page: i64, title: &str, doc: Value) -> Answer {
    wiki.put(
        &format!("/pages/{page}/draft"),
        json!({"title": title, "doc": doc}),
    )
}

pub fn stored(file: &acloud::pages::ShownFile) -> String {
    match &file.source {
        acloud::pages::FileSource::Blob(id) => id.clone(),
        acloud::pages::FileSource::File(_) => panic!("a file of the plugin"),
    }
}
