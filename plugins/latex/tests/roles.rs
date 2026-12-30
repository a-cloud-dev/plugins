use acloud::http::Method;
use acloud::pages::Answer;
use acloud::prelude::Grantee;
use acloud::serde_json::{Value, json};

use crate::kit::{Desk, zipped};

const VIEW: usize = 1;
const COMMENT: usize = 2;
const EDIT: usize = 3;
const OWNER: usize = 4;

struct Way {
    method: Method,
    path: String,
    input: Value,
    need: usize,
}

fn way(method: Method, path: &str, input: Value, need: usize) -> Way {
    Way {
        method,
        path: path.to_owned(),
        input,
        need,
    }
}

fn past_ways(version: &Value) -> Vec<Way> {
    let at = format!("/versions/{version}");
    let label = json!({"label": "Mine"});
    vec![
        way(Method::Get, "/versions", json!({}), VIEW),
        way(Method::Get, &at, json!({}), VIEW),
        way(Method::Get, &format!("{at}/changes"), json!({}), VIEW),
        way(Method::Get, &format!("?past={version}"), json!({}), VIEW),
        way(
            Method::Get,
            &format!("{at}/text?path=main.tex"),
            json!({}),
            VIEW,
        ),
        way(Method::Post, "/versions", label, EDIT),
        way(Method::Post, "/keep", json!({}), EDIT),
        way(
            Method::Post,
            "/late",
            json!({"path": "main.tex", "text": "x"}),
            EDIT,
        ),
        way(
            Method::Post,
            "/restore",
            json!({"version": version, "path": "main.tex"}),
            EDIT,
        ),
    ]
}

fn far_ways() -> Vec<Way> {
    vec![
        way(Method::Get, "/code", json!({}), EDIT),
        way(Method::Put, "/code", json!({"page": "x"}), OWNER),
        way(Method::Delete, "/code", json!({}), OWNER),
        way(Method::Put, "/code/key", json!({"key": "x"}), EDIT),
        way(Method::Get, "/code/change?q=main.tex", json!({}), EDIT),
        way(Method::Post, "/code/fetch", json!({}), EDIT),
        way(
            Method::Post,
            "/code/send",
            json!({"message": "x", "page": "x", "branch": "x", "files": []}),
            EDIT,
        ),
        way(Method::Get, "/zotero", json!({}), EDIT),
        way(Method::Put, "/zotero", json!({"key": "x"}), EDIT),
        way(
            Method::Post,
            "/zotero",
            json!({"source": "users/1", "name": "x"}),
            EDIT,
        ),
    ]
}

fn ways(entry: i64, spare: i64, linked: i64, packed: i64, version: &Value) -> Vec<Way> {
    let at = format!("/entries/{entry}");
    let zip = format!("/zip/{packed}");
    let share = json!({"id": "user:3", "role": "view"});
    let mut ways = vec![
        way(Method::Get, "", json!({}), VIEW),
        way(Method::Post, "/copy", json!({"title": "Copy"}), VIEW),
        way(Method::Post, "/wish", json!({}), VIEW),
        way(Method::Put, "/starred", json!({"on": true}), VIEW),
        way(Method::Put, "/archived", json!({"on": true}), VIEW),
        way(Method::Put, "/tags", json!({"tags": ["a"]}), VIEW),
        way(Method::Get, &at, json!({}), VIEW),
        way(Method::Get, "/people", json!({}), COMMENT),
        way(Method::Get, "/sources?q=x", json!({}), COMMENT),
        way(Method::Get, "/doi?q=x", json!({}), COMMENT),
        way(Method::Post, "/save", json!({}), EDIT),
        way(Method::Get, &zip, json!({}), EDIT),
        way(Method::Post, &zip, json!({"on": false}), EDIT),
        way(Method::Put, "/template", json!({"on": true}), OWNER),
        way(Method::Put, "", json!({"title": "Pier"}), EDIT),
        way(
            Method::Post,
            "/entries",
            json!({"path": "new.tex", "text": "x"}),
            EDIT,
        ),
        way(Method::Post, "/files", json!({}), EDIT),
        way(Method::Post, "/pictures", json!({}), EDIT),
        way(Method::Post, &format!("{at}/bring"), json!({}), EDIT),
        way(
            Method::Post,
            &format!("/entries/{linked}/own"),
            json!({}),
            EDIT,
        ),
        way(Method::Put, &at, json!({"path": "main.tex"}), EDIT),
        way(
            Method::Delete,
            &format!("/entries/{spare}"),
            json!({}),
            EDIT,
        ),
    ];
    ways.extend(past_ways(version));
    ways.extend(far_ways());
    ways.push(way(Method::Put, "/sharing", share, OWNER));
    ways.push(way(Method::Put, "/owner", json!({"id": "user:3"}), OWNER));
    ways.push(way(Method::Put, "/trashed", json!({"on": false}), OWNER));
    ways
}

fn is_refused(answer: &Answer, role: usize) -> bool {
    match answer {
        Answer::NotFound => role < VIEW,
        Answer::Denied => role >= VIEW,
        _ => false,
    }
}

fn linked(desk: &mut Desk, project: i64) -> i64 {
    let file = {
        let mut held = desk.app.stand_ins();
        let file = held.add_file(None, "quay.png", b"picture");
        held.give_file("1", &file, false);
        held.share_file(&file, Grantee::User("2".to_owned()), false);
        file
    };
    let input = json!({"file": file, "folder": ""});
    desk.post(&format!("/projects/{project}/from-files"), input);
    desk.entry(project, "quay.png")
}

#[test]
fn every_way_opens_for_whom_it_is_meant_and_for_nobody_else() {
    let mut desk = Desk::start();
    let names = ["", "view", "comment", "edit"];
    for (role, name) in names.into_iter().enumerate() {
        let project = desk.ada().project("article");
        if role > 0 {
            desk.shared(project, "2", name);
        }
        let entry = desk.entry(project, "main.tex");
        let spare = desk.entry(project, "sources.bib");
        let path = format!("/projects/{project}");
        let linked = linked(&mut desk, project);
        let zip = zipped(&[("a.tex", b"")]);
        desk.send(&format!("{path}/pictures"), json!({}), "a.zip", &zip);
        let packed = desk.entry(project, "a.zip");
        let past = desk.data(&format!("{path}/versions"));
        let version = past["versions"][0]["id"].clone();
        desk.ben();
        for Way {
            method,
            path: rest,
            input,
            need,
        } in ways(entry, spare, linked, packed, &version)
        {
            let answer = desk.app.visit(method, &format!("{path}{rest}"), &input);
            let is_open = matches!(
                answer,
                Answer::Page(_)
                    | Answer::Redirect(_)
                    | Answer::Data(_)
                    | Answer::Done
                    | Answer::Invalid(_)
            );
            assert_eq!(is_open, role >= need, "{name} {rest}: {answer:?}");
            assert!(
                is_open || is_refused(&answer, role),
                "{name} {rest}: {answer:?}"
            );
        }
    }
}

#[test]
fn a_file_or_a_version_of_another_project_is_not_reached_through_ones_own() {
    let mut desk = Desk::start();
    let secret = desk.project("article");
    let path = format!("/projects/{secret}");
    let entry = desk.entry(secret, "main.tex");
    let past = desk.data(&format!("{path}/versions"));
    let version = past["versions"][0]["id"].clone();
    let own = desk.ben().project("blank");
    for Way {
        method,
        path: rest,
        input,
        ..
    } in ways(entry, entry, entry, entry, &version)
    {
        let is_foreign = rest.contains("/entries/")
            || rest.starts_with("/zip/")
            || rest.starts_with("/versions/")
            || input.get("version").is_some();
        if is_foreign {
            let at = format!("/projects/{own}{rest}");
            let answer = desk.app.visit(method, &at, &input);
            assert_eq!(answer, Answer::NotFound, "{rest}");
        }
    }
    let foreign = json!({"entry": entry, "body": "x"});
    let answer = desk.post(&format!("/projects/{own}/remarks"), foreign);
    assert_eq!(answer, Answer::NotFound);
}

#[test]
fn a_file_of_files_and_a_pdf_are_only_for_who_may() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let (file, folder) = {
        let mut held = desk.app.stand_ins();
        let file = held.add_file(None, "quay.png", b"x");
        let folder = held.add_folder(None, "papers");
        for person in ["1", "2"] {
            held.share_file(&file, acloud::prelude::Grantee::User("2".to_owned()), true);
            held.share_file(
                &folder,
                acloud::prelude::Grantee::User("2".to_owned()),
                true,
            );
            held.give_file(person, &file, true);
            held.give_file(person, &folder, true);
        }
        (file, folder)
    };
    let path = format!("/projects/{project}");
    let take = json!({"file": file, "folder": ""});
    let keep = json!({"folder": folder});
    let stranger = desk.ben().post(&format!("{path}/from-files"), take.clone());
    assert_eq!(stranger, Answer::NotFound);
    let stranger = desk.send(&format!("{path}/pdf"), keep.clone(), "a.pdf", b"%PDF");
    assert_eq!(stranger, Answer::NotFound);
    desk.ada().shared(project, "2", "view");
    let reader = desk.ben().post(&format!("{path}/from-files"), take);
    assert_eq!(reader, Answer::Denied);
    let reader = desk.send(&format!("{path}/pdf"), keep, "a.pdf", b"%PDF");
    assert_eq!(reader, Answer::Done);
}

#[test]
fn a_text_that_was_kept_is_read_only_through_its_own_project() {
    let mut desk = Desk::start();
    let project = desk.project("article");
    let content = desk.count("SELECT min(id) FROM content");
    let at = format!("/projects/{project}/contents/{content}/0");
    assert!(matches!(desk.get(&at), Answer::Data(_)));
    let own = desk.ben().project("blank");
    assert_eq!(desk.get(&at), Answer::NotFound);
    let through = format!("/projects/{own}/contents/{content}/0");
    assert_eq!(desk.get(&through), Answer::NotFound);
    desk.ada().shared(project, "2", "view");
    assert!(matches!(desk.ben().get(&at), Answer::Data(_)));
}
