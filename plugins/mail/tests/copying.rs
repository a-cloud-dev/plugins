use acloud::Subject;
use acloud::db::statement;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use super::connecting::accounts;
use super::kit::{Post, refused};
use super::programs::{MANY, PLAIN};
use super::provider::{Provider, mail};

const WRITING: [&str; 12] = [
    " SELECT ",
    " STORE ",
    " EXPUNGE",
    " COPY ",
    " MOVE ",
    " APPEND ",
    " CREATE ",
    " DELETE ",
    " RENAME ",
    " SUBSCRIBE ",
    " CLOSE",
    "BODY[",
];

fn folder(post: &mut Post, name: &str) -> String {
    let page = post.page("/");
    let all = page["frame"]["folders"].as_array().unwrap().clone();
    let found = all
        .iter()
        .find(|one| one["name"] == name || one["full"] == name);
    let found = found.unwrap_or_else(|| panic!("no folder {name}: {all:?}"));
    format!("/?in=folder:{}", found["id"].as_str().unwrap())
}

fn sorted(post: &mut Post, path: &str) -> Vec<String> {
    let mut found = post.subjects(path);
    found.sort();
    found
}

fn is_read(post: &mut Post, path: &str, subject: &str) -> bool {
    post.row(path, subject)["unread"] == json!(false)
}

fn nothing_written(provider: &Provider) {
    for word in WRITING {
        assert!(!provider.said.contains(word), "{word}");
    }
}

fn wholes(post: &mut Post, owner: &str) -> Vec<Vec<u8>> {
    let owner = owner.to_owned();
    let found = post.app.run(|| {
        let text = "SELECT blob FROM letter WHERE person = $1 ORDER BY size";
        let blobs = statement(text).bind(owner).rows::<(String,)>()?;
        let all = blobs.iter().map(|(id,)| acloud::blobs::get(id)?.bytes());
        all.collect::<acloud::Result<Vec<_>>>()
    });
    found.unwrap()
}

#[test]
fn a_connected_mailbox_is_copied_whole_and_nothing_is_written_there() {
    let large = format!(
        "{}{}",
        mail("Large"),
        "All the words of the sea.\r\n".repeat(50_000)
    );
    let (mut post, mut provider) = Provider::start(|program| {
        program.append("INBOX", "(\\Seen)", PLAIN);
        program.append("INBOX", "(\\Flagged)", MANY);
        program.append("INBOX", "()", &large);
        program.append("Sent", "(\\Seen)", &mail("Sent"));
        program.append("Junk", "()", &mail("Junk"));
        program.done("CREATE \"Entw&APw-rfe/Boote\"");
        program.append("\"Entw&APw-rfe/Boote\"", "()", &mail("Sails"));
    });
    provider.pass(&mut post);

    assert_eq!(sorted(&mut post, "/"), ["Boat", "Large", "Plan"]);
    assert_eq!(post.subjects("/?in=sent"), ["Sent"]);
    assert_eq!(post.subjects("/?in=spam"), ["Junk"]);
    let boats = folder(&mut post, "Entwürfe/Boote");
    assert_eq!(post.subjects(&boats), ["Sails"]);
    assert!(is_read(&mut post, "/", "Boat") && !is_read(&mut post, "/", "Plan"));
    assert_eq!(post.row("/", "Plan")["starred"], true);
    let row = accounts(&mut post)[0].clone();
    assert_eq!(
        (&row["state"], &row["copied"], &row["skipped"]),
        (&json!("on"), &json!(true), &json!(0))
    );
    assert_eq!(row["count"], 6);
    assert!(row["fetched_at"].is_string(), "{row}");
    let owner = provider.owner();
    assert!(wholes(&mut post, &owner).last().unwrap() == large.as_bytes());

    nothing_written(&provider);
}

#[test]
fn the_settings_count_along_while_mail_arrives() {
    let (mut post, mut provider) = Provider::start(|program| {
        program.append("INBOX", "()", PLAIN);
    });
    let owner = provider.owner();
    let is_about = |about: &Subject| *about == Subject::new("box", &owner);
    post.app.stand_ins().changes.clear();
    provider.pass(&mut post);
    assert!(post.app.stand_ins().changes.iter().any(is_about));
    let Answer::Page(page) = post.get("/settings?tab=accounts") else {
        panic!("no page");
    };
    let mut watch = page.watch.iter().filter(|one| is_about(&one.about));
    assert!(watch.any(|one| one.only.iter().any(|part| part == "accounts")));
}

#[test]
fn an_unread_mail_stays_unread_there_and_out_of_the_own_mailbox() {
    let (mut post, mut provider) = Provider::start(|program| {
        program.append("INBOX", "()", PLAIN);
        program.append("INBOX", "()", MANY);
    });
    provider.pass(&mut post);
    let flags = provider.program.done("EXAMINE INBOX");
    assert!(flags.contains("2 EXISTS"), "{flags}");
    let flags = provider.program.done("FETCH 2 (FLAGS)");
    assert!(!flags.contains("\\Seen"), "{flags}");
    post.whose = None;
    assert!(post.subjects("/").is_empty());
}

#[test]
fn a_second_look_asks_for_nothing_twice() {
    let (mut post, mut provider) = Provider::start(|program| {
        program.append("INBOX", "()", PLAIN);
    });
    provider.pass(&mut post);
    provider.said.clear();
    provider.again(&mut post);
    assert!(!provider.said.contains("BODY.PEEK"), "{}", provider.said);
    assert!(!provider.said.contains("SEARCH"), "{}", provider.said);
    assert_eq!(post.subjects("/"), ["Boat"]);
    assert!(!provider.visited());
}

#[test]
fn new_mail_marks_and_folders_come_over() {
    let (mut post, mut provider) = Provider::start(|program| {
        program.append("INBOX", "()", PLAIN);
        program.append("INBOX", "()", MANY);
    });
    provider.pass(&mut post);
    let told = post.app.stand_ins().notifications.len();
    let program = &mut provider.program;
    program.done("SELECT INBOX");
    program.done("STORE 1 +FLAGS (\\Seen)");
    program.done("STORE 2 +FLAGS (\\Flagged)");
    program.append("INBOX", "()", &mail("Fresh"));
    program.done("CREATE Boats");
    program.append("Boats", "()", &mail("Sails"));
    provider.again(&mut post);

    assert_eq!(sorted(&mut post, "/"), ["Boat", "Fresh", "Plan"]);
    assert!(is_read(&mut post, "/", "Boat") && !is_read(&mut post, "/", "Plan"));
    assert_eq!(post.row("/", "Plan")["starred"], true);
    let boats = folder(&mut post, "Boats");
    assert_eq!(post.subjects(&boats), ["Sails"]);
    let stand_ins = post.app.stand_ins();
    assert_eq!(stand_ins.notifications.len(), told + 1);
    let (people, _) = stand_ins.notifications.last().unwrap();
    assert_eq!(people, &["1".to_owned()]);
}

#[test]
fn what_was_done_here_stays_here() {
    let (mut post, mut provider) = Provider::start(|program| {
        program.append("INBOX", "()", PLAIN);
        program.append("INBOX", "()", MANY);
    });
    provider.pass(&mut post);
    let boat = post.row("/", "Boat")["id"].as_str().unwrap().to_owned();
    let plan = post.row("/", "Plan")["id"].as_str().unwrap().to_owned();
    post.deed("read", &[&boat], "inbox", "");
    post.deed("trash", &[&plan], "inbox", "");
    provider.program.append("INBOX", "()", &mail("Fresh"));
    provider.again(&mut post);
    assert_eq!(sorted(&mut post, "/"), ["Boat", "Fresh"]);
    assert!(is_read(&mut post, "/", "Boat"));
    assert_eq!(post.subjects("/?in=trash"), ["Plan"]);
}

#[test]
fn what_was_moved_or_deleted_there_is_moved_or_deleted_here() {
    let (mut post, mut provider) = Provider::start(|program| {
        program.done("CREATE Old");
        program.done("CREATE Boats");
        program.append("INBOX", "()", PLAIN);
        program.append("INBOX", "()", MANY);
        program.append("Old", "()", &mail("Rope"));
        program.append("Old", "()", &mail("Twice"));
        program.append("Boats", "()", &mail("Twice"));
    });
    provider.pass(&mut post);
    let count = "SELECT count(*) FROM letter WHERE person LIKE 'mailbox:%'";
    let count = |post: &mut Post| {
        post.app
            .run(|| statement(count).one::<(i64,)>())
            .unwrap()
            .unwrap()
            .0
    };
    assert_eq!(count(&mut post), 4);

    let program = &mut provider.program;
    program.done("SELECT INBOX");
    program.done("MOVE 1 Boats");
    program.done("STORE 1 +FLAGS (\\Deleted)");
    program.done("EXPUNGE");
    program.done("DELETE Old");
    provider.again(&mut post);
    assert!(post.subjects("/").is_empty());
    let boats = folder(&mut post, "Boats");
    assert_eq!(sorted(&mut post, &boats), ["Boat", "Twice"]);
    let page = post.page("/");
    assert!(!page["frame"]["folders"].to_string().contains("\"Old\""));
}

#[test]
fn a_folder_that_was_made_anew_is_copied_without_doubles() {
    let (mut post, mut provider) = Provider::start(|program| {
        program.append("INBOX", "()", PLAIN);
        program.append("INBOX", "()", MANY);
    });
    provider.pass(&mut post);
    let plan = post.row("/", "Plan")["id"].as_str().unwrap().to_owned();
    post.deed("trash", &[&plan], "inbox", "");
    let anew = "UPDATE shelf SET validity = validity + 7 WHERE person = '2'";
    post.app.run(|| statement(anew).execute()).unwrap();
    provider.again(&mut post);
    assert_eq!(post.subjects("/"), ["Boat"]);
    assert_eq!(post.subjects("/?in=trash"), ["Plan"]);
    provider.again(&mut post);
    assert_eq!(post.subjects("/"), ["Boat"]);
}

#[test]
fn a_mail_the_bin_let_go_stays_at_the_provider_and_does_not_return() {
    let (mut post, mut provider) = Provider::start(|program| {
        program.append("INBOX", "()", PLAIN);
    });
    provider.pass(&mut post);
    let boat = post.row("/", "Boat")["id"].as_str().unwrap().to_owned();
    post.deed("trash", &[&boat], "inbox", "");
    let later = "UPDATE slot SET since = now() - interval '31 days'";
    post.app.run(|| statement(later).execute()).unwrap();
    post.app.run_job("sweep", "").unwrap();
    let owner = provider.owner();
    assert!(wholes(&mut post, &owner).is_empty());

    provider.program.append("INBOX", "()", MANY);
    provider.again(&mut post);
    assert_eq!(post.subjects("/"), ["Plan"]);
    let anew = "UPDATE shelf SET validity = validity + 7 WHERE person = '2'";
    post.app.run(|| statement(anew).execute()).unwrap();
    provider.again(&mut post);
    assert_eq!(post.subjects("/"), ["Plan"]);
    assert!(provider.program.done("EXAMINE INBOX").contains("2 EXISTS"));
    nothing_written(&provider);
}

#[test]
fn a_mailbox_disconnected_while_it_is_copied_gets_nothing_more() {
    let (mut post, mut provider) = Provider::start(|program| {
        for number in 0..30 {
            program.append("INBOX", "()", &mail(&format!("M{number}")));
        }
    });
    let mut both = provider.meet(&mut post);
    provider.carry(&mut both, 24);
    assert!(!post.subjects("/").is_empty());
    let id = provider.id;
    post.whose = None;
    post.delete(&format!("/mailboxes/{id}"));
    provider.carry(&mut both, 100_000);
    post.app.run_jobs().unwrap();
    let left = "SELECT count(*) FROM letter WHERE person LIKE 'mailbox:%'";
    let left = post.app.run(|| statement(left).one::<(i64,)>());
    assert_eq!(left.unwrap(), Some((0,)));
    assert_eq!(accounts(&mut post), Vec::<Value>::new());
}

#[test]
fn folders_of_a_connected_mailbox_are_not_changed_here() {
    let (mut post, mut provider) = Provider::start(|program| {
        program.done("CREATE Boats");
    });
    provider.pass(&mut post);
    let boats = folder(&mut post, "Boats");
    let path = format!("/folders/{}", &boats["/?in=folder:".len()..]);
    refused(post.post("/folders", json!({"name": "New"})));
    refused(post.put(&path, json!({"name": "New"})));
    refused(post.delete(&path));
    assert!(matches!(post.get("/"), Answer::Page(_)));
}

#[test]
fn opening_mail_looks_for_new_mail_at_once() {
    let (mut post, mut provider) = Provider::start(|program| {
        program.append("INBOX", "()", PLAIN);
    });
    provider.pass(&mut post);
    let rows = post.page("/")["frame"]["mailboxes"].clone();
    assert_eq!(rows[0]["id"], Value::Null);
    assert_eq!(
        (&rows[1]["unread"], &rows[1]["copied"]),
        (&json!(1), &json!(true))
    );
    assert!(!provider.visited());

    let earlier = "UPDATE connected SET fetched_at = now() - interval '2 minutes'";
    post.app.run(|| statement(earlier).execute()).unwrap();
    provider.program.append("INBOX", "()", &mail("Fresh"));
    post.whose = None;
    post.page("/");
    provider.pass(&mut post);
    post.whose = Some(provider.id);
    assert_eq!(sorted(&mut post, "/"), ["Boat", "Fresh"]);
}

#[test]
fn opening_mail_does_not_disturb_a_copy_that_runs() {
    let (mut post, mut provider) = Provider::start(|program| {
        program.append("INBOX", "()", PLAIN);
    });
    let mut both = provider.meet(&mut post);
    provider.carry(&mut both, 6);
    let earlier = "UPDATE connected SET fetched_at = now() - interval '2 minutes'";
    post.app.run(|| statement(earlier).execute()).unwrap();
    post.page("/");
    assert!(!provider.visited());
    provider.carry(&mut both, 100_000);
    assert_eq!(post.subjects("/"), ["Boat"]);
}

#[test]
fn the_source_of_a_mail_names_its_mailbox() {
    let (mut post, mut provider) = Provider::start(|program| {
        program.append("INBOX", "()", PLAIN);
    });
    provider.pass(&mut post);
    let id = post.row("/", "Boat")["message"]
        .as_str()
        .unwrap()
        .to_owned();
    let original = post.page(&format!("/original/{id}"));
    assert_eq!(original["person"], provider.owner());
}
