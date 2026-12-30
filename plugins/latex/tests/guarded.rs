use acloud::db::statement;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::Desk;
use crate::kit::coded::{API, Code, FIRST, MAIN, PAGE, SECOND, blob, far, mark};

const FLOW: &str = ".github/workflows/build.yml";
const POINTER: &[u8] =
    b"version https://git-lfs.github.com/spec/v1\noid sha256:4d7a2146\nsize 12345\n";

fn said(answer: &Answer) -> String {
    match answer {
        Answer::Invalid(wrong) => wrong[0].1.clone(),
        other => panic!("nothing was refused: {other:?}"),
    }
}

fn paths(tree: &[Value]) -> Vec<&str> {
    tree.iter().filter_map(|one| one["path"].as_str()).collect()
}

#[test]
fn hidden_folders_neither_come_nor_go() {
    let mut code = Code::start(&[("main.tex", MAIN.as_bytes()), (FLOW, b"on: push")]);
    assert_eq!(code.desk.paths(code.project), ["main.tex"]);
    let entries = format!("/projects/{}/entries", code.project);
    code.desk.post(&entries, json!({"path": ".gitlab/ci.tex"}));
    assert_eq!(code.desk.paths(code.project).len(), 3);
    code.typed("main.tex", "new");
    assert_eq!(
        code.kinds(),
        [("main.tex".to_owned(), "changed".to_owned())]
    );
}

#[test]
fn what_stands_there_and_was_left_out_is_never_written_over() {
    let mut code = Code::start(&[("main.tex", MAIN.as_bytes())]);
    code.also(&[
        json!({"path": "link.pdf", "type": "blob", "mode": "120000", "sha": mark(b"a")}),
        json!({"path": "part", "type": "blob", "mode": "120000", "sha": mark(b"b")}),
        json!({"path": "deep.pdf", "type": "tree", "mode": "040000", "sha": "t9"}),
        blob("deep.pdf/a.tex", b"a"),
    ]);
    code.put("", "link.pdf", b"%PDF 1");
    code.put("", "deep.pdf", b"%PDF 2");
    code.put("part", "a.pdf", b"%PDF 3");
    code.put("", "free.pdf", b"%PDF 4");
    code.takes(SECOND);
    let told = Desk::answered(&code.send("Mine"));
    assert_eq!(told["sent"], 1);
    assert_eq!(told["kept"], json!(["deep.pdf", "link.pdf", "part/a.pdf"]));
    assert_eq!(paths(&code.tree_sent()), ["free.pdf"]);
    let left = code.changed();
    assert_eq!(left.as_array().expect("a list").len(), 3);
}

#[test]
fn a_file_that_is_not_what_was_fetched_stays_as_it_is_there() {
    let mut code = Code::start(&[("main.tex", MAIN.as_bytes()), ("a.pdf", b"%PDF whole")]);
    code.far(FIRST, &[("main.tex", MAIN.as_bytes()), ("a.pdf", POINTER)]);
    code.delete("a.pdf");
    code.put("", "a.pdf", b"%PDF mine");
    code.takes(SECOND);
    let told = Desk::answered(&code.send("Mine"));
    assert_eq!(
        (&told["sent"], &told["kept"]),
        (&json!(0), &json!(["a.pdf"]))
    );
    assert!(code.sent().is_empty());
}

#[test]
fn a_pointer_to_a_large_file_is_left_out() {
    let mut code = Code::start(&[("main.tex", MAIN.as_bytes()), ("a.pdf", POINTER)]);
    assert_eq!(code.desk.paths(code.project), ["main.tex"]);
    code.put("", "a.pdf", b"%PDF mine");
    code.takes(SECOND);
    let told = Desk::answered(&code.send("Mine"));
    assert_eq!(told["kept"], json!(["a.pdf"]));
}

#[test]
fn files_kept_elsewhere_by_the_list_of_git_are_left_out() {
    let mut code = Code::start(&[
        ("main.tex", MAIN.as_bytes()),
        (".gitattributes", b"*.pdf filter=lfs diff=lfs\n"),
        ("a.pdf", b"%PDF whole"),
    ]);
    assert_eq!(code.desk.paths(code.project), ["main.tex"]);
    code.put("", "a.pdf", b"%PDF mine");
    code.takes(SECOND);
    assert_eq!(Desk::answered(&code.send("Mine"))["kept"], json!(["a.pdf"]));
}

#[test]
fn large_files_are_fetched_one_by_one_and_too_much_is_refused() {
    let large: Vec<Vec<u8>> = (0..3).map(|one| vec![one; 6_000_000]).collect();
    let mut code = Code::start(&[
        ("main.tex", MAIN.as_bytes()),
        ("a.pdf", &large[0]),
        ("b.pdf", &large[1]),
        ("c.pdf", &large[2]),
    ]);
    assert_eq!(code.desk.paths(code.project).len(), 4);
    let alone = |code: &mut Code| {
        let held = code.desk.app.stand_ins();
        let asked = held.requests.iter();
        asked
            .filter(|one| one.url.contains("/git/blobs/"))
            .map(|one| one.url.clone())
            .collect::<Vec<_>>()
    };
    let asked = alone(&mut code);
    assert_eq!(asked, [format!("{API}/git/blobs/{}", mark(&large[2]))]);
    let many: Vec<(String, Vec<u8>)> = (0..30)
        .map(|one| (format!("f{one}.pdf"), vec![one; 2_000_000]))
        .collect();
    let many: Vec<(&str, &[u8])> = many
        .iter()
        .map(|(path, bytes)| (path.as_str(), bytes.as_slice()))
        .collect();
    code.far(SECOND, &many);
    let path = code.path("/fetch");
    let refused = code.desk.post(&path, json!({}));
    assert!(said(&refused).contains("too much at once"));
    assert_eq!(code.desk.paths(code.project).len(), 4);
}

#[test]
fn a_file_that_can_be_run_stays_one() {
    let mut code = Code::start(&[("main.tex", MAIN.as_bytes())]);
    let mut run = blob("main.tex", MAIN.as_bytes());
    run["mode"] = json!("100755");
    code.also(&[run]);
    code.typed("main.tex", "new");
    code.takes(SECOND);
    code.send("Mine");
    assert_eq!(code.tree_sent()[0]["mode"], "100755");
}

#[test]
fn left_out_there_is_not_deleted_here() {
    let mut code = Code::start(&[
        ("main.tex", MAIN.as_bytes()),
        ("a.tex", b"a"),
        ("b.tex", b"b"),
    ]);
    code.far(SECOND, &[("main.tex", MAIN.as_bytes())]);
    code.also(&[json!({"path": "a.tex", "type": "blob", "mode": "120000", "sha": mark(b"c")})]);
    let told = code.fetched(json!({}));
    assert_eq!(told["gone"], 1);
    assert_eq!(code.desk.paths(code.project), ["a.tex", "main.tex"]);
}

#[test]
fn a_file_that_became_a_folder_comes_as_one() {
    let mut code = Code::start(&[("main.tex", MAIN.as_bytes()), ("part", b"a")]);
    code.far(
        SECOND,
        &[("main.tex", MAIN.as_bytes()), ("part/a.tex", b"a")],
    );
    let told = code.fetched(json!({}));
    assert_eq!((&told["gone"], &told["left_out"]), (&json!(1), &json!(0)));
    let paths = code.desk.paths(code.project);
    assert_eq!(paths, ["main.tex", "part", "part/a.tex"]);
}

#[test]
fn deleted_there_and_changed_here_is_asked() {
    for (choice, left, changed) in [
        ("ours", vec!["a.tex", "main.tex"], 1),
        ("theirs", vec!["main.tex"], 0),
    ] {
        let mut code = Code::start(&[("main.tex", MAIN.as_bytes()), ("a.tex", b"a")]);
        code.typed("a.tex", "mine");
        code.far(SECOND, &[("main.tex", MAIN.as_bytes())]);
        let told = code.fetched(json!({}));
        assert_eq!(told["gone_there"], json!(["a.tex"]));
        assert_eq!(told["conflicts"], json!([]));
        assert_eq!(code.text("a.tex"), "mine");
        let choices = json!({"head": told["head"], "choices": {"a.tex": choice}});
        assert_eq!(code.fetched(choices)["gone_there"], json!([]));
        assert_eq!(code.desk.paths(code.project), left, "{choice}");
        assert_eq!(code.changed().as_array().expect("a list").len(), changed);
    }
}

#[test]
fn only_what_was_shown_goes_out() {
    let mut code = Code::start(&[("main.tex", MAIN.as_bytes()), ("a.tex", b"a")]);
    code.typed("main.tex", "new");
    code.typed("a.tex", "secret");
    code.takes(SECOND);
    let shown = code.changed();
    let path = code.path("/send");
    let good = json!({"message": "Mine", "page": PAGE, "branch": "main", "files": [shown[1]]});
    let mut ways = Vec::new();
    for (name, other) in [
        ("page", json!("https://github.com/harbour/old")),
        ("branch", json!("next")),
        (
            "files",
            json!([shown[1], {"path": "a.tex", "what": "gone", "mark": ""}]),
        ),
        (
            "files",
            json!([{"path": "b.tex", "what": "new", "mark": "x"}]),
        ),
    ] {
        let mut input = good.clone();
        input[name] = other;
        ways.push(input);
    }
    for input in ways {
        let told = Desk::answered(&code.desk.post(&path, input.clone()));
        assert_eq!(
            (&told["is_other"], &told["sent"]),
            (&json!(true), &json!(0)),
            "{input}"
        );
    }
    code.typed("main.tex", "newer");
    let told = Desk::answered(&code.desk.post(&path, good));
    assert_eq!(told["is_other"], true);
    assert!(code.sent().is_empty());
    let shown = code.changed();
    let good = json!({"message": "Mine", "page": PAGE, "branch": "main", "files": [shown[1]]});
    assert_eq!(Desk::answered(&code.desk.post(&path, good))["sent"], 1);
    assert_eq!(paths(&code.tree_sent()), ["main.tex"]);
    let unseen = code.desk.post(&path, json!({"message": "Mine"}));
    assert!(matches!(unseen, Answer::Invalid(_)), "{unseen:?}");
}

#[test]
fn what_changed_inside_a_file_is_shown_before_it_goes_out() {
    let mut code = Code::start(&[("main.tex", MAIN.as_bytes()), ("a.pdf", b"%PDF")]);
    code.typed("main.tex", &MAIN.replace("two", "zwei"));
    code.put("", "a.pdf", b"%PDF 2");
    code.put("", "b.tex", b"fresh");
    let mut inside = |path: &str| {
        let at = code.path(&format!("/change?q={path}"));
        match code.desk.get(&at) {
            Answer::NotFound => None,
            answer => Some(Desk::answered(&answer)),
        }
    };
    let main = inside("main.tex").expect("a change");
    assert_eq!(main["before"], "\\begin{document}\none\ntwo\nthree\nfour\n");
    assert_eq!(main["after"], "\\begin{document}\none\nzwei\nthree\nfour\n");
    assert_eq!(inside("b.tex").expect("a change")["after"], "fresh");
    assert_eq!(inside("a.pdf").expect("a change")["is_text"], false);
    assert_eq!(inside("c.tex"), None);
}

#[test]
fn a_file_another_one_took_the_place_of_is_not_deleted_there() {
    let mut code = Code::start(&[("main.tex", MAIN.as_bytes()), ("a.tex", b"a")]);
    code.delete("a.tex");
    code.far(FIRST, &[("main.tex", MAIN.as_bytes()), ("a.tex", b"other")]);
    code.takes(SECOND);
    let told = Desk::answered(&code.send("Mine"));
    assert_eq!(
        (&told["kept"], &told["sent"]),
        (&json!(["a.tex"]), &json!(0))
    );
}

#[test]
fn an_unreadable_commit_ends_the_sending() {
    let mut code = Code::start(&[("main.tex", MAIN.as_bytes())]);
    code.typed("main.tex", "new");
    code.takes(SECOND);
    let commit = format!("{API}/git/commits/");
    code.desk.app.stand_ins().answer(&commit, 200, "{}");
    assert!(said(&code.send("Mine")).contains("could not be read"));
    assert!(code.sent().is_empty());
    code.takes(SECOND);
    let tree = r#"{"tree": [], "truncated": true}"#;
    let trees = format!("{API}/git/trees/t0");
    code.desk.app.stand_ins().answer(&trees, 200, tree);
    assert!(said(&code.send("Mine")).contains("too many files"));
    assert!(code.sent().is_empty());
}

#[test]
fn a_new_key_takes_the_place_of_the_old_one_only_when_it_works() {
    let mut code = Code::start(&[("main.tex", MAIN.as_bytes())]);
    let kept = |code: &mut Code| {
        let held = code.desk.app.stand_ins();
        held.secrets.values().cloned().collect::<Vec<_>>()
    };
    assert_eq!(kept(&mut code), ["abc"]);
    let path = code.path("/key");
    code.desk.app.stand_ins().answer(API, 401, "{}");
    let wrong = code.desk.put(&path, json!({"key": "wrong"}));
    assert!(said(&wrong).contains("does not accept"));
    assert_eq!(kept(&mut code), ["abc"]);
    let page = code.path("");
    let input = json!({"page": "https://github.com/harbour/thesis", "key": "wrong"});
    said(&code.desk.put(&page, input));
    assert_eq!(kept(&mut code), ["abc"]);
    far(&mut code.desk, FIRST, &[("main.tex", MAIN.as_bytes())]);
    assert_eq!(code.desk.put(&path, json!({"key": "better"})), Answer::Done);
    assert_eq!(kept(&mut code), ["better"]);
}

#[test]
fn a_text_that_is_replaced_gives_its_room_back() {
    let part = "a line of words\n".repeat(70_000);
    let names: Vec<String> = (0..5).map(|one| format!("t{one}.tex")).collect();
    let files = |text: &'static str| -> Vec<(&str, &[u8])> {
        names
            .iter()
            .map(|name| (name.as_str(), text.as_bytes()))
            .collect()
    };
    let old: &'static str = part.leak();
    let new: &'static str = old.replace("words", "terms").leak();
    let mut code = Code::start(&files(old));
    let mut mixed = files(old);
    mixed[..3].copy_from_slice(&files(new)[..3]);
    code.far(SECOND, &mixed);
    assert_eq!(code.fetched(json!({}))["taken"], 3);
    let project = code.project;
    let texts = code.desk.app.run(|| {
        statement("SELECT count(*) FROM entry WHERE project = $1 AND kind = 'text'")
            .bind(project)
            .one::<(i64,)>()
    });
    assert_eq!(texts.expect("counted").expect("a row").0, 5);
}

#[test]
fn nothing_goes_out_but_by_asking_first() {
    let mut code = Code::start(&[("main.tex", MAIN.as_bytes())]);
    code.typed("main.tex", "new");
    code.takes(SECOND);
    code.desk.app.stand_ins().requests.clear();
    code.send("Mine");
    let held = code.desk.app.stand_ins();
    let first = held
        .requests
        .iter()
        .position(|one| one.method != Method::Get);
    let tree = held
        .requests
        .iter()
        .position(|one| one.url.contains("/git/trees/t0"));
    assert!(tree.expect("the tree is read") < first.expect("something is sent"));
}
