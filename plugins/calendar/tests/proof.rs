use crate::common::mail::Sent;
use crate::common::*;
use acloud::http::Method;
use acloud::pages::{Answer, FileSource};
use acloud::serde_json::{Value, json};
use calendar::api::dates::{self, Reply};

const MARCH: i64 = 1_803_859_200;
const APRIL: i64 = 1_806_537_600;
const CARA: &str = "cara@outside.example";
const DAN: &str = "dan@outside.example";
const SERVER: &str = "cloud@theirs.example";

fn proof_in(file: &str) -> String {
    let flat = file.replace("\r\n ", "");
    let line = flat
        .lines()
        .find_map(|line| line.strip_prefix("X-ACLOUD-PROOF:"));
    line.unwrap_or_default().to_owned()
}

fn answer(uid: &Value, guest: &str, status: &str, proof: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nMETHOD:REPLY\r\nBEGIN:VEVENT\r\nUID:{}\r\nSEQUENCE:0\r\nX-ACLOUD-PROOF:{proof}\r\nORGANIZER:mailto:anna@example.org\r\nATTENDEE;PARTSTAT={status}:mailto:{guest}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
        uid.as_str().unwrap()
    )
}

fn invitation(method: &str, sequence: u8, title: &str, proof: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nMETHOD:{method}\r\nBEGIN:VEVENT\r\nUID:theirs-1\r\nSEQUENCE:{sequence}\r\nDTSTAMP:20270101T00000{sequence}Z\r\nDTSTART:20270302T090000Z\r\nDURATION:PT1H\r\nSUMMARY:{title}\r\nX-ACLOUD-PROOF:{proof}\r\nORGANIZER:mailto:{CARA}\r\nATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:anna@example.org\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

impl World {
    fn gets(&mut self, from: &str, file: &str) {
        let mail = |w: &mut Self| w.app.stand_ins().mail.receive(ANNA.0, from, "Plan", "");
        let id = mail(self);
        self.app.stand_ins().add_mail_attachment(
            ANNA.0,
            &id,
            "invite.ics",
            "text/calendar",
            file.as_bytes(),
        );
        self.call(Method::Post, "/answers", &json!({}));
    }

    fn only(&mut self) -> Value {
        self.events(MARCH, APRIL)[0].clone()
    }

    fn exported(&mut self) -> String {
        let own = self.own();
        let path = format!("/calendars/{own}/export");
        let Answer::Page(screen) = self.visit(Method::Get, &path, &json!({})) else {
            panic!("no file");
        };
        let FileSource::Blob(id) = &screen.files[0].source else {
            panic!("no blob");
        };
        let stand_ins = self.app.stand_ins();
        let (bytes, _) = stand_ins.blob(id).unwrap();
        String::from_utf8_lossy(bytes).replace("\r\n ", "")
    }
}

#[test]
fn every_guest_gets_a_secret_of_their_own_that_stays_and_is_shown_nowhere() {
    let mut w = World::new();
    let own = w.own();
    let wanted = with_guests(&mut w, "Planning", &[CARA, DAN]);
    let made = w.create(&own, wanted, json!([]));
    let sent = w.sent();
    let of = |sent: &[_], who: &str| {
        let mail: &Sent = sent.iter().find(|one: &&Sent| one.to == [who]).unwrap();
        proof_in(&mail.file)
    };
    let (cara, dan) = (of(&sent, CARA), of(&sent, DAN));

    assert_eq!((sent.len(), cara.len(), dan.len()), (2, 64, 64));
    assert_ne!(cara, dan);
    w.change(&made, "all", None, json!({"title": "Anew"}));
    assert_eq!(of(&w.sent(), CARA), cara);

    let other = with_guests(&mut w, "Second", &[CARA]);
    w.create(&own, other, json!([]));
    assert_ne!(of(&w.sent(), CARA), cara);
    let seen = Value::from(w.events(MARCH, APRIL)).to_string() + &w.exported();
    assert!(w.exported().contains("Second"));
    assert!(!seen.contains(&cara) && !seen.contains("PROOF"), "{seen}");
}

#[test]
fn an_answer_from_the_address_of_a_server_counts_with_the_secret_of_that_guest() {
    let mut w = World::new();
    w.call(Method::Post, "/answers", &json!({}));
    let own = w.own();
    let wanted = with_guests(&mut w, "Planning", &[CARA, DAN]);
    let uid = w.create(&own, wanted, json!([]))["uid"].clone();
    let sent = w.sent();
    let of = |who: &str| proof_in(&sent.iter().find(|one| one.to == [who]).unwrap().file);
    let said = |w: &mut World| w.only()["participants"][CARA]["participationStatus"].clone();

    for wrong in ["", "00", &of(DAN), &of(CARA)[1..]] {
        w.gets(SERVER, &answer(&uid, CARA, "DECLINED", wrong));
        assert_eq!(said(&mut w), "needs-action", "{wrong}");
    }

    w.gets(SERVER, &answer(&uid, CARA, "ACCEPTED", &of(CARA)));
    assert_eq!(said(&mut w), "accepted");
    w.gets(CARA, &answer(&uid, CARA, "TENTATIVE", ""));
    assert_eq!(said(&mut w), "tentative");
}

#[test]
fn a_change_from_a_server_needs_the_first_secret_and_the_first_sender() {
    let mut w = World::new();
    w.call(Method::Post, "/answers", &json!({}));
    let first = invitation("REQUEST", 0, "Garden", "first-secret");
    let said = w
        .app
        .run(|| dates::respond_to(first.clone(), SERVER.to_owned(), Reply::Yes));
    said.unwrap();
    assert_eq!(proof_in(&w.sent()[0].file), "first-secret");
    assert!(!w.exported().contains("first-secret"));

    let changed = |title: &str, proof: &str| invitation("REQUEST", 1, title, proof);
    w.gets("eve@outside.example", &changed("Eve", "first-secret"));
    w.gets(SERVER, &changed("Wrong", "other-secret"));
    w.gets(SERVER, &changed("None", ""));
    w.gets(
        "eve@outside.example",
        &invitation("CANCEL", 2, "Garden", "first-secret"),
    );
    let now = w.only();
    assert_eq!(
        (&now["title"], &now["status"]),
        (&json!("Garden"), &json!("confirmed"))
    );

    w.gets(SERVER, &changed("Shed", "first-secret"));
    assert_eq!(w.only()["title"], "Shed");
    w.gets(SERVER, &invitation("CANCEL", 2, "Shed", "first-secret"));
    assert_eq!(w.only()["status"], "cancelled");
}

#[test]
fn an_answer_without_a_known_sender_trusts_no_server_later() {
    let mut w = World::new();
    w.call(Method::Post, "/answers", &json!({}));
    let first = invitation("REQUEST", 0, "Garden", "first-secret");
    w.app.run(|| dates::respond(first, Reply::Yes)).unwrap();

    w.gets(SERVER, &invitation("CANCEL", 1, "Garden", "first-secret"));
    assert_eq!(w.only()["status"], "confirmed");

    w.gets(CARA, &invitation("CANCEL", 2, "Garden", ""));
    assert_eq!(w.only()["status"], "cancelled");
}
