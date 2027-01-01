use acloud::db::statement;
use acloud::host::SettingValue;
use acloud::secrets;
use acloud::serde_json::json;
use acloud::testing::Server;

use super::kit::{Post, letter};
use super::signing::{check, delivered, pass, publish, signing, start};

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;

fn lost_key(post: &mut Post) {
    signing(post);
    post.app.run(|| secrets::remove("acloud-a")).unwrap();
}

fn write(post: &mut Post, subject: &str) {
    let mail = letter(subject, "lena@example.com", subject, "At noon");
    post.ask("/send", mail);
    post.deliver_all();
}

fn later(post: &mut Post, seconds: i64) {
    let sql = "UPDATE errand SET next_at = now(), until = until - $1 * interval '1 second'";
    let due = move || {
        statement(sql).bind(seconds).execute()?;
        mail::gate::call(mail::gate::OUTBOX)
    };
    post.app.run(due).unwrap();
    post.app.run_workers().unwrap();
}

fn count(post: &mut Post, sql: &'static str) -> i64 {
    let found = post.app.run(|| statement(sql).one::<(i64,)>());
    found.unwrap().unwrap().0
}

fn returned(post: &mut Post) -> Vec<String> {
    let text = "SELECT blob FROM letter WHERE address LIKE 'mailer-daemon@%' ORDER BY id";
    let read = || {
        let found = statement(text).rows::<(String,)>()?;
        let read = |(blob,): &(String,)| acloud::blobs::get(blob)?.bytes();
        found.iter().map(read).collect::<acloud::Result<Vec<_>>>()
    };
    let found = post.app.run(read).unwrap().into_iter();
    found
        .map(|one| String::from_utf8_lossy(&one).into_owned())
        .collect()
}

fn waiting(post: &mut Post) -> bool {
    post.page("/")["frame"]["alarm"]["waiting"] == true
}

fn leaves_nothing(server: &mut Server) {
    assert!(server.visitor().is_err());
}

#[test]
fn a_mail_that_waits_for_its_signature_is_told() {
    let (mut post, mut server) = start();
    lost_key(&mut post);
    write(&mut post, "Boat");
    post.app.run_workers().unwrap();
    assert!(!waiting(&mut post));
    later(&mut post, 16 * MINUTE);
    assert!(waiting(&mut post));
    assert_eq!(post.ben().page("/")["frame"]["alarm"]["waiting"], false);
    assert!(returned(&mut post).is_empty());

    later(&mut post, HOUR);
    later(&mut post, HOUR);
    let told = returned(&mut post);
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].contains("Subject: Delayed: Boat"), "{}", told[0]);
    assert!(told[0].contains("could not be signed"), "{}", told[0]);
    leaves_nothing(&mut server);

    later(&mut post, 5 * 24 * HOUR);
    assert!(returned(&mut post)[1].contains("Subject: Not delivered: Boat"));
    assert_eq!(count(&mut post, "SELECT count(*) FROM errand"), 0);
}

#[test]
fn automatic_mail_that_is_given_up_leaves_a_line_in_the_log() {
    let (mut post, _server) = start();
    lost_key(&mut post);
    write(&mut post, "Boat");
    let nobody = || statement("UPDATE errand SET sender = ''").execute();
    post.app.run(nobody).unwrap();
    later(&mut post, 5 * 24 * HOUR);
    let log = post.app.log().join("\n");
    assert!(
        log.contains("automatic mail to example.com is given up"),
        "{log}"
    );
    assert!(!log.contains("lena@"));
}

#[test]
fn a_mail_that_waits_does_not_leave_unsigned_when_the_key_is_changed_at_once() {
    let (mut post, mut server) = start();
    signing(&mut post);
    let mail = letter("Boat", "lena@example.com", "Boat", "At noon");
    post.ask("/send", mail);
    post.deliver_all();
    let whole = "SELECT count(*) FROM errand WHERE seal <> ''";
    assert_eq!(count(&mut post, whole), 1);

    post.post("/domains/key", json!({"exposed": true}));
    let fresh = "SELECT count(*) FROM errand WHERE seal IS NULL";
    assert_eq!(count(&mut post, fresh), 1);
    later(&mut post, 0);
    leaves_nothing(&mut server);

    publish(&mut post, 0);
    check(&mut post);
    pass(&mut post, HOUR + MINUTE);
    check(&mut post);
    later(&mut post, 0);
    let mail = delivered(&mut post, &mut server);
    assert!(mail.starts_with("DKIM-Signature"));
    assert!(mail.contains("s=acloud-b;"));
}

#[test]
fn a_mail_that_waits_leaves_unsigned_when_its_domain_is_no_longer_signed_on_purpose() {
    let (mut post, mut server) = start();
    lost_key(&mut post);
    write(&mut post, "Boat");
    post.app.run_workers().unwrap();
    leaves_nothing(&mut server);
    let other = SettingValue::Text("example.net".to_owned());
    post.app.set_setting("domains", other);
    later(&mut post, 0);
    let mail = delivered(&mut post, &mut server);
    assert!(!mail.contains("DKIM-Signature"));
    assert!(mail.contains("Subject: Boat"));
}

#[test]
fn a_piece_of_a_mail_that_is_signed_anew_is_not_given_out() {
    let (mut post, _server) = start();
    signing(&mut post);
    let mail = letter("Boat", "lena@example.com", "Boat", "At noon");
    post.ask("/send", mail);
    post.deliver_all();
    let load = post.app.run(mail::office::errands::next).unwrap().unwrap();
    let piece = || mail::office::errands::piece(load.errand, 0, 900);
    assert!(post.app.run(piece).is_ok());
    post.post("/domains/key", json!({"exposed": true}));
    assert!(post.app.run(piece).is_err());
}

#[test]
fn after_one_failure_the_other_mails_of_a_domain_are_put_off_unread() {
    let (mut post, _server) = start();
    lost_key(&mut post);
    for subject in ["Boat", "Oars", "Sails"] {
        write(&mut post, subject);
    }
    let before = post.app.log().len();
    later(&mut post, 0);
    let log = post.app.log().split_off(before);
    let failed = log
        .iter()
        .filter(|line| line.contains("waits for its signature"));
    assert_eq!(failed.count(), 1, "{log:?}");
    let put_off = "SELECT count(*) FROM errand WHERE seal IS NULL AND next_at > now()";
    assert_eq!(count(&mut post, put_off), 3);
}
