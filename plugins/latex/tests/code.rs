use acloud::fetch::{Body, HeaderValue};
use acloud::host::SettingValue;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_slice, json};

use crate::kit::{Desk, zipped};

const API: &str = "https://api.github.com/repos/harbour/thesis";
const PAGE: &str = "https://github.com/harbour/thesis";
const FIRST: &str = "1111111111111111111111111111111111111111";
const SECOND: &str = "2222222222222222222222222222222222222222";
const MAIN: &str =
    "\\documentclass{article}\n\\begin{document}\none\ntwo\nthree\nfour\n\\end{document}\n";

struct Code {
    desk: Desk,
    project: i64,
}

fn on() -> Desk {
    let mut desk = Desk::undeclared();
    desk.app
        .set_setting("code_hosts", SettingValue::Boolean(true));
    desk
}

fn far(desk: &mut Desk, head: &str, files: &[(&str, &[u8])]) {
    let within: Vec<(String, &[u8])> = files
        .iter()
        .map(|(path, bytes)| (format!("harbour-thesis-1/{path}"), *bytes))
        .collect();
    let within: Vec<(&str, &[u8])> = within
        .iter()
        .map(|(path, bytes)| (path.as_str(), *bytes))
        .collect();
    let mut held = desk.app.stand_ins();
    held.answer(API, 200, r#"{"default_branch":"main"}"#);
    let head = json!({"object": {"sha": head}}).to_string();
    held.answer(&format!("{API}/git/ref/heads/main"), 200, head);
    held.answer(&format!("{API}/zipball/"), 200, zipped(&within));
}

impl Code {
    fn start(files: &[(&str, &[u8])]) -> Self {
        let mut desk = on();
        far(&mut desk, FIRST, files);
        let answer = desk.post("/projects/code", json!({"page": PAGE, "key": "abc"}));
        let project = Desk::made(&answer);
        Self { desk, project }
    }

    fn path(&self, rest: &str) -> String {
        format!("/projects/{}/code{rest}", self.project)
    }

    #[track_caller]
    fn fetched(&mut self, input: Value) -> Value {
        let path = self.path("/fetch");
        Desk::answered(&self.desk.post(&path, input))
    }

    #[track_caller]
    fn text(&mut self, path: &str) -> String {
        let id = self.desk.entry(self.project, path);
        self.desk.state(self.project)["files"][id.to_string()]
            .as_str()
            .expect("a text")
            .to_owned()
    }

    fn typed(&mut self, path: &str, text: &str) {
        let id = self.desk.entry(self.project, path);
        self.desk
            .typed(self.project, "1", json!({id.to_string(): text}));
    }

    fn changed(&mut self) -> Value {
        let path = self.path("");
        self.desk.data(&path)["changed"].clone()
    }

    fn sent(&mut self) -> Vec<(Method, String, Value)> {
        let held = self.desk.app.stand_ins();
        let body = |body: &Body| match body {
            Body::Bytes(bytes) => from_slice(bytes).unwrap_or_default(),
            _ => Value::Null,
        };
        let told = held.requests.iter();
        let told = told.filter(|one| one.method != Method::Get);
        told.map(|one| (one.method, one.url.clone(), body(&one.body)))
            .collect()
    }

    fn takes(&mut self, head: &str) {
        let mut held = self.desk.app.stand_ins();
        held.answer(
            &format!("{API}/git/commits/"),
            200,
            r#"{"tree":{"sha":"t0"}}"#,
        );
        held.answer(&format!("{API}/git/blobs"), 201, r#"{"sha":"b1"}"#);
        held.answer(&format!("{API}/git/trees"), 201, r#"{"sha":"t1"}"#);
        let made = json!({"sha": head, "tree": {"sha": "t0"}}).to_string();
        held.answer(&format!("{API}/git/commits"), 201, made);
        held.answer(&format!("{API}/git/refs/heads/main"), 200, "{}");
    }
}

#[test]
fn a_repository_becomes_a_project_that_is_in_step() {
    let picture = vec![7; 900_000];
    let mut code = Code::start(&[
        ("main.tex", MAIN.as_bytes()),
        ("figures/quay.png", &picture),
        ("old.tex", b"M\xfcnchen"),
    ]);
    let shown = code.desk.props(&format!("/projects/{}", code.project));
    assert_eq!(shown["title"], "thesis");
    assert_eq!(shown["main"], "main.tex");
    assert_eq!(
        code.desk.paths(code.project),
        ["figures", "figures/quay.png", "main.tex", "old.tex"]
    );
    assert_eq!(code.changed(), json!([]));
    let path = code.path("");
    let shown = code.desk.data(&path);
    assert_eq!(shown["has_key"], true);
    assert_eq!(shown["server"], "github.com");
    let told = code.fetched(json!({}));
    assert_eq!(told["taken"], 0);
}

#[test]
fn a_key_goes_only_to_its_server_and_never_into_an_answer() {
    let mut code = Code::start(&[("main.tex", MAIN.as_bytes())]);
    let path = code.path("");
    assert!(!code.desk.data(&path).to_string().contains("abc"));
    let held = code.desk.app.stand_ins();
    assert!(!held.requests.is_empty());
    for request in &held.requests {
        let has_key = request
            .headers
            .iter()
            .any(|(_, value)| matches!(value, HeaderValue::Bearer(_)));
        assert_eq!(has_key, request.url.starts_with("https://api.github.com/"));
    }
}

#[test]
fn what_changed_there_comes_and_what_changed_here_stays() {
    let mut code = Code::start(&[
        ("main.tex", MAIN.as_bytes()),
        ("a.tex", b"a"),
        ("b.tex", b"b"),
        ("gone.tex", b"gone"),
    ]);
    code.typed("b.tex", "mine");
    code.typed("main.tex", &MAIN.replace("one", "ONE"));
    let theirs = MAIN.replace("four", "FOUR");
    far(
        &mut code.desk,
        SECOND,
        &[
            ("main.tex", theirs.as_bytes()),
            ("a.tex", b"new a"),
            ("b.tex", b"b"),
            ("c/d.tex", b"d"),
        ],
    );
    let told = code.fetched(json!({}));
    assert_eq!(told["conflicts"], json!([]));
    assert_eq!((&told["taken"], &told["merged"]), (&json!(2), &json!(1)));
    assert_eq!(told["gone"], 1);
    assert_eq!(code.text("main.tex"), theirs.replace("one", "ONE"));
    assert_eq!(code.text("a.tex"), "new a");
    assert_eq!(code.text("b.tex"), "mine");
    assert_eq!(code.text("c/d.tex"), "d");
    assert!(!code.desk.paths(code.project).contains(&"gone.tex".into()));
    let changed = json!([
        {"path": "b.tex", "what": "changed"},
        {"path": "main.tex", "what": "changed"},
    ]);
    assert_eq!(code.changed(), changed);
}

#[test]
fn two_versions_of_one_place_wait_for_a_choice() {
    for (choice, main, paths) in [
        ("ours", "mine", vec!["main.tex"]),
        ("theirs", "theirs", vec!["main.tex"]),
        ("both", "mine", vec!["main-2.tex", "main.tex"]),
    ] {
        let mut code = Code::start(&[("main.tex", MAIN.as_bytes())]);
        code.typed("main.tex", "mine");
        far(&mut code.desk, SECOND, &[("main.tex", b"theirs")]);
        let told = code.fetched(json!({}));
        assert_eq!(told["conflicts"], json!(["main.tex"]));
        assert_eq!(code.text("main.tex"), "mine");
        let input = json!({"head": told["head"], "choices": {"main.tex": choice}});
        let told = code.fetched(input);
        assert_eq!(told["conflicts"], json!([]));
        assert_eq!(code.text("main.tex"), main, "{choice}");
        assert_eq!(code.desk.paths(code.project), paths, "{choice}");
        assert_eq!(code.fetched(json!({}))["taken"], 0);
    }
}

#[test]
fn what_was_fetched_can_be_taken_back() {
    let mut code = Code::start(&[("main.tex", MAIN.as_bytes())]);
    far(&mut code.desk, SECOND, &[("main.tex", b"theirs")]);
    code.fetched(json!({}));
    let path = format!("/projects/{}", code.project);
    let past = code.desk.data(&format!("{path}/versions"));
    let version = past["versions"][0]["id"].clone();
    let back = json!({"version": version});
    assert_eq!(
        code.desk.post(&format!("{path}/restore"), back),
        Answer::Done
    );
    assert_eq!(code.text("main.tex"), MAIN);
}

#[test]
fn changes_are_sent_as_one_commit_on_what_was_fetched() {
    let mut code = Code::start(&[("main.tex", MAIN.as_bytes()), ("gone.tex", b"gone")]);
    code.typed("main.tex", "new");
    let gone = code.desk.entry(code.project, "gone.tex");
    let path = format!("/projects/{}/entries/{gone}", code.project);
    assert_eq!(code.desk.delete(&path), Answer::Done);
    let files = format!("/projects/{}/files", code.project);
    let sent = code
        .desk
        .send(&files, json!({"folder": ""}), "a.pdf", b"%PDF");
    assert!(matches!(sent, Answer::Data(_)), "{sent:?}");
    code.takes(SECOND);
    let path = code.path("/send");
    let told = code.desk.post(&path, json!({"message": " Second draft "}));
    let told = Desk::answered(&told);
    assert_eq!((&told["sent"], &told["more"]), (&json!(3), &json!(false)));
    let sent = code.sent();
    let tree = sent.iter().find(|one| one.1.ends_with("/git/trees"));
    let tree = &tree.expect("a tree").2;
    assert_eq!(tree["base_tree"], "t0");
    let find = |path: &str| {
        let files = tree["tree"].as_array().expect("files");
        files.iter().find(|one| one["path"] == path).cloned()
    };
    assert_eq!(find("main.tex").expect("main")["content"], "new");
    assert_eq!(find("a.pdf").expect("a file")["sha"], "b1");
    assert_eq!(find("gone.tex").expect("gone")["sha"], Value::Null);
    let commit = sent.iter().find(|one| one.1.ends_with("/git/commits"));
    let commit = &commit.expect("a commit").2;
    assert_eq!(commit["message"], "Second draft");
    assert_eq!(commit["parents"], json!([FIRST]));
    let (method, _, moved) = sent.last().expect("the branch moves");
    assert_eq!(*method, Method::Patch);
    assert_eq!(*moved, json!({"sha": SECOND, "force": false}));
    assert_eq!(code.changed(), json!([]));
}

#[test]
fn nothing_is_sent_over_what_somebody_else_sent() {
    let mut code = Code::start(&[("main.tex", MAIN.as_bytes())]);
    code.typed("main.tex", "mine");
    far(&mut code.desk, SECOND, &[("main.tex", b"theirs")]);
    let path = code.path("/send");
    let told = code.desk.post(&path, json!({"message": "Mine"}));
    assert_eq!(Desk::answered(&told)["is_behind"], true);
    assert!(code.sent().is_empty());
    let unnamed = code.desk.post(&path, json!({"message": " "}));
    assert!(matches!(unnamed, Answer::Invalid(_)), "{unnamed:?}");
}

#[test]
fn a_wrong_key_is_said_and_not_kept() {
    let mut desk = on();
    let project = desk.project("blank");
    desk.app.stand_ins().answer(API, 401, "{}");
    let path = format!("/projects/{project}/code");
    let answer = desk.put(&path, json!({"page": PAGE, "key": "wrong"}));
    let words = "github.com does not accept your key. Enter a new one";
    assert_eq!(
        answer,
        Answer::Invalid(vec![(String::new(), words.to_owned())])
    );
    assert!(desk.app.stand_ins().secrets.is_empty());
    assert_eq!(desk.data(&path), Value::Null);
}

#[test]
fn nothing_leaves_before_the_administrator_said_yes() {
    let mut desk = Desk::undeclared();
    let project = desk.project("blank");
    let input = json!({"page": PAGE, "key": "abc"});
    let path = format!("/projects/{project}/code");
    assert!(matches!(desk.put(&path, input.clone()), Answer::Invalid(_)));
    let made = desk.post("/projects/code", input);
    assert!(matches!(made, Answer::Invalid(_)));
    let shown = desk.props(&format!("/projects/{project}"));
    assert_eq!(shown["has_code"], false);
    assert!(desk.app.stand_ins().requests.is_empty());
    assert!(desk.app.stand_ins().secrets.is_empty());
}

#[test]
fn each_person_brings_an_own_key() {
    let mut code = Code::start(&[("main.tex", MAIN.as_bytes())]);
    code.desk.shared(code.project, "2", "edit");
    let path = code.path("");
    assert_eq!(code.desk.ben().data(&path)["has_key"], false);
    let own = code.desk.put(&code.path("/key"), json!({"key": "ben"}));
    assert_eq!(own, Answer::Done);
    assert_eq!(code.desk.data(&path)["has_key"], true);
    let away = code.desk.put(&code.path("/key"), json!({"key": ""}));
    assert_eq!(away, Answer::Done);
    assert_eq!(code.desk.data(&path)["has_key"], false);
    assert_eq!(code.desk.ada().data(&path)["has_key"], true);
}

fn own(kind: Value, api: &str) -> (Desk, Answer) {
    let mut desk = on();
    let mut held = desk.app.stand_ins();
    held.server("code", "git.example", 443);
    held.answer("https://git.example/api/v1/version", 200, kind.to_string());
    held.answer(api, 200, r#"{"default_branch":"main"}"#);
    let head = json!({"commit": {"id": FIRST}}).to_string();
    held.answer(
        &format!("{api}/repository/branches/main"),
        200,
        head.clone(),
    );
    held.answer(&format!("{api}/branches/main"), 200, head);
    let files = zipped(&[("a/main.tex", MAIN.as_bytes())]);
    held.answer(&format!("{api}/repository/archive.zip"), 200, files.clone());
    held.answer(&format!("{api}/archive/"), 200, files);
    drop(held);
    let input = json!({"page": "https://git.example/sea/thesis", "key": "abc"});
    let answer = desk.post("/projects/code", input);
    (desk, answer)
}

#[test]
fn an_own_gitlab_and_an_own_gitea_work_the_same_way() {
    let gitlab = "https://git.example/api/v4/projects/sea%2Fthesis";
    let gitea = "https://git.example/api/v1/repos/sea/thesis";
    for (kind, api, commits, reply) in [
        (
            json!({}),
            gitlab,
            "/repository/commits",
            json!({"id": SECOND}),
        ),
        (
            json!({"version": "1.25"}),
            gitea,
            "/contents",
            json!({"commit": {"sha": SECOND}}),
        ),
    ] {
        let (desk, answer) = own(kind, api);
        let project = Desk::made(&answer);
        let mut code = Code { desk, project };
        code.typed("main.tex", "new");
        let to = format!("{api}{commits}");
        code.desk
            .app
            .stand_ins()
            .answer(&to, 201, reply.to_string());
        let path = code.path("/send");
        let told = code.desk.post(&path, json!({"message": "Second"}));
        assert_eq!(Desk::answered(&told)["sent"], 1);
        let sent = code.sent();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].1, to);
        let body = &sent[0].2;
        assert_eq!(body["branch"], "main");
        if api == gitlab {
            let action = &body["actions"][0];
            assert_eq!(action["action"], "update");
            assert_eq!(action["last_commit_id"], FIRST);
            assert_eq!(action["content"], "new");
        } else {
            let file = &body["files"][0];
            assert_eq!(file["operation"], "update");
            assert_eq!(file["content"], "bmV3");
            assert!(file["sha"].is_string());
        }
        assert_eq!(code.changed(), json!([]));
    }
}

#[test]
fn a_server_nobody_entered_is_not_asked() {
    let mut desk = on();
    let input = json!({"page": "https://git.example/sea/thesis", "key": "abc"});
    let answer = desk.post("/projects/code", input);
    assert!(matches!(answer, Answer::Invalid(_)), "{answer:?}");
    assert!(desk.app.stand_ins().requests.is_empty());
    assert!(desk.app.stand_ins().secrets.is_empty());
}
